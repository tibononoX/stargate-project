// A lava world's channels and lakes (lib/lava.ts): seen in perspective, nothing standing in them, drawn clockwise.
import { biomeColors, deriveEnvironment, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { LEVEE, channel, groundLava, lavaShapes, layLava, onLava, toGround, toScreen, type GroundView } from '../src/lib/lava.ts';
import { buildMount, nearLava } from '../src/lib/mount.ts';
import { buildScene } from '../src/lib/scene.ts';
import { buildTerrain, horizonOf } from '../src/lib/terrain.ts';
import { seededRandom } from '@stargate/shared';

const base: Environment = { ...deriveEnvironment(4242, { front: 'black', mid: 'black', sky: 'blue' }), sky: 'atmosphere' };
const lavaWorld = (mount: 'ramp' | 'buried' = 'ramp'): Environment => ({ ...base, biome: 'volcanic', variant: 'lava', detail: 1, mount });
const gate = { cx: 960, top: 54, size: 650 };
const box = { width: 1920, height: 1080, viewportWidth: 1920, viewportHeight: 1080 };
const SEEDS = [7, 4242, 12487, 99, 31, 555];
const view: GroundView = { cx: 960, horizon: 480, focal: 1000, eye: 1.7 };

/** Each subpath's points. */
// A quadratic curve's handle is not on the outline (a foot's curve, shapes.ts footBack, has its handle below it).
const subpaths = (d: string) => d.split('M').filter(Boolean).map((p) => ({ arcs: p.includes('a'), pts: [...`M${p}`.replace(/Q-?[\d.]+,-?[\d.]+ /g, 'Q').matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((m) => [Number(m[1]), Number(m[2])] as [number, number]) }));
/** Where a shape stands: the middle of its lowest points. */
const foot = (pts: [number, number][]) => {
  const low = Math.max(...pts.map(([, y]) => y));
  const xs = pts.filter(([, y]) => y > low - 3).map(([x]) => x);
  return [(Math.min(...xs) + Math.max(...xs)) / 2, low - 2] as const;
};

describe('lava on the ground', () => {
  it('sees the ground in perspective: a point and its ground spot agree, nearer is lower and wider', () => {
    const g = toGround(view, 1200, 700)!;
    const [x, y] = toScreen(view, g);
    expect(x).toBeCloseTo(1200, 6);
    expect(y).toBeCloseTo(700, 6);
    expect(toGround(view, 500, 400)).toBeNull();
    const far = toScreen(view, { x: 1, z: 20 });
    const near = toScreen(view, { x: 1, z: 5 });
    expect(near[1]).toBeGreaterThan(far[1]);
    expect(near[0] - view.cx).toBeGreaterThan(far[0] - view.cx);
  });

  it('draws the horizon where the land has it', () => {
    for (const seed of SEEDS) {
      const t = buildTerrain({ seed, environment: lavaWorld(), width: 1920, height: 1080, viewportWidth: 1920, temperature: 900 });
      expect(horizonOf(seed, 1080, 1920)).toBe(t.horizon);
    }
  });

  it('runs a channel towards the eye until it leaves the view, and knows where its lava is', () => {
    const c = channel({ x: 2, z: 20 }, 0.3, 1.5, seededRandom(1, 1), (p) => p.z < 4);
    expect(c.points.length).toBeGreaterThan(20);
    expect(c.points.at(-1)!.z).toBeLessThan(4.2);
    const field = { view, channels: [c], lakes: [] };
    const mid = c.points[Math.floor(c.points.length / 2)]!;
    const [x, y] = toScreen(view, mid);
    expect(onLava(field, x, y)).toBe(true);
    // Well off to the side, clear of it.
    expect(onLava(field, x + (view.focal * c.widths[0]! * LEVEE * 3) / mid.z, y)).toBe(false);
    // A margin keeps wide things further off.
    const beside = x + (view.focal * c.widths[0]! * (LEVEE + 0.4)) / mid.z;
    expect(onLava(field, beside, y, 0)).toBe(false);
    expect(onLava(field, beside, y, 200)).toBe(true);
  });

  it('lays lakes and channels apart, clear of the way from the gate, below the ground edge', () => {
    for (const seed of SEEDS) {
      const field = layLava({ view, random: seededRandom(seed, 3), top: () => 560, visible: 1920, bottom: 1080, lakes: 2, lakeSize: [1, 2], channels: 3, width: [0.4, 1], out: (x) => Math.abs(x - 960) < 400, turn: 0.6, outward: true });
      for (const c of field.channels) {
        for (let i = 0; i < c.points.length; i++) {
          const [x, y] = toScreen(view, c.points[i]!);
          if (y < 1080) expect(Math.abs(x - 960)).toBeGreaterThan(400);
          if (i > 2) expect(y).toBeGreaterThan(558);
        }
      }
      for (const l of field.lakes) expect(Math.abs(toScreen(view, l)[0] - 960)).toBeGreaterThan(400);
    }
  });

  it('turns every outline clockwise, so merged ones never cut holes in each other', () => {
    for (const seed of SEEDS) {
      const shapes = lavaShapes(groundLava(seed, 1920, 1080, 1920), { crust: 'f0', bank: 'f1', random: seededRandom(seed, 45) });
      for (const s of shapes) {
        for (const { arcs, pts } of subpaths(s.d)) {
          if (arcs || pts.length < 3) continue;
          let area = 0;
          for (let i = 0; i < pts.length; i++) area += pts[i]![0] * pts[(i + 1) % pts.length]![1] - pts[(i + 1) % pts.length]![0] * pts[i]![1];
          expect(area).toBeGreaterThanOrEqual(-1e-6);
        }
      }
    }
  });

  it('finds lakes on most lava worlds and draws their crust', () => {
    const fields = SEEDS.map((seed) => groundLava(seed, 1920, 1080, 1920));
    expect(fields.filter((f) => f.lakes.length > 0).length).toBeGreaterThanOrEqual(3);
    expect(fields.every((f) => f.channels.length > 0)).toBe(true);
  });
});

describe('nothing stands in the lava', () => {
  it('keeps the stones on the ground beyond the gate off it', () => {
    for (const seed of SEEDS) {
      const env = lavaWorld();
      const field = groundLava(seed, 1920, 1080, 1920);
      const g = buildScene({ seed, environment: env, colors: { ...biomeColors(env, seed), sky: 'blue' }, ...box, temperature: 900 });
      const stones = g.details.find((s) => s.fill === 'f1' && !s.clip)!;
      expect(stones).toBeTruthy();
      for (const { pts } of subpaths(stones.d)) {
        const [x, y] = foot(pts);
        expect(onLava(field, x, y), `seed ${seed} stone at ${x},${y}`).toBe(false);
      }
    }
  });

  it('keeps the stones, pebbles and boulders round the gate off it, on both mounts', () => {
    for (const mount of ['ramp', 'buried'] as const) {
      for (const seed of SEEDS) {
        const env = lavaWorld(mount);
        const m = buildMount({ seed, environment: env, gate, ...box });
        const field = m.lava!;
        expect(field).toBeTruthy();
        const s = gate.size;
        const way = mount === 'ramp' ? 400 : 0.62 * s;
        let lavaShapesSeen = 0;
        for (const shape of m.shapes) {
          if (shape.fill === 'lava') lavaShapesSeen++;
          if (!shape.fill || !['stone', 'stoneDark', 'stoneTop', 'f2'].includes(shape.fill) || shape.clip) continue;
          for (const { pts } of subpaths(shape.d)) {
            if (pts.length < 3) continue;
            const [x, y] = foot(pts);
            // The platform and the stairs are stone too: only what lies off the gate's way.
            if (Math.abs(x - gate.cx) < way + 0.05 * s) continue;
            expect(onLava(field, x, y), `${mount} seed ${seed} at ${x},${y}`).toBe(false);
          }
        }
        expect(lavaShapesSeen).toBeGreaterThan(0);
      }
    }
  });

  it('leaves the other volcanic worlds as they were: no lava field', () => {
    const env: Environment = { ...lavaWorld(), variant: 'ash' };
    const g = buildScene({ seed: 7, environment: env, colors: { ...biomeColors(env, 7), sky: 'blue' }, ...box, temperature: 900 });
    expect(g.details.some((s) => s.clip)).toBe(false);
    expect(nearLava({ seed: 7, environment: env, gate }, [[0, 700], [1920, 700]], { width: 1920, height: 1080 }, 1.02, 400)).toBeNull();
  });
});

