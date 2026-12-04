// Biomes and bedrock in the landscape: every biome on every rock draws, the rock shapes the stones and the
// far land, the species have their real proportions.
import { BIOMES, ROCKS, biomeColors, deriveEnvironment, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { buildMount } from '../src/lib/mount.ts';
import { GLOW_SLOTS, buildScene } from '../src/lib/scene.ts';
import { nearBroadleaf, stone } from '../src/lib/shapes.ts';
import { seededRandom } from '@stargate/shared';

const base: Environment = { ...deriveEnvironment(4242, { front: 'green', mid: 'green', sky: 'blue' }), sky: 'atmosphere' };
const gate = { cx: 960, top: 54, size: 650 };
const box = { width: 1920, height: 1080, viewportWidth: 1920, viewportHeight: 1080 };
const scene = (env: Environment, seed = 7) => buildScene({ seed, environment: env, colors: { ...biomeColors(env, seed), sky: 'blue' }, ...box, temperature: 15 });
const mount = (env: Environment, seed = 7) => buildMount({ seed, environment: env, gate, ...box });
const numbers = (d: string) => (d.match(/-?[\d.]+/g) ?? []).map(Number);
const bounds = (d: string) => {
  const pts = [...d.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((m) => [Number(m[1]), Number(m[2])] as const);
  const xs = pts.map(([x]) => x);
  const ys = pts.map(([, y]) => y);
  return { w: Math.max(...xs) - Math.min(...xs), h: Math.max(...ys) - Math.min(...ys) };
};

describe('every biome on every rock', () => {
  it('draws, with no broken numbers in any path', () => {
    for (const biome of BIOMES) {
      for (const rock of ROCKS) {
        for (const mountKind of ['ramp', 'buried'] as const) {
          const env = { ...base, biome, rock, mount: mountKind, detail: 1 };
          const s = scene(env);
          const m = mount(env);
          const all = [...s.far, ...s.details, ...m.shapes, ...m.behind].map((sh) => sh.d).join('');
          expect(all, `${biome} ${rock}`).not.toMatch(/NaN|Infinity|undefined/);
          for (const sh of [...s.details, ...m.shapes, ...m.behind]) {
            for (const slot of [sh.fill, sh.stroke]) if (slot) expect(s.palette[slot as keyof typeof s.palette] ?? ((GLOW_SLOTS as readonly string[]).includes(slot) ? 1 : undefined), `${biome}: slot ${slot}`).toBeDefined();
          }
        }
      }
    }
  });

  it('gives each new biome its own things to draw', () => {
    for (const biome of ['savanna', 'taiga', 'tundra', 'mediterranean'] as const) {
      expect(scene({ ...base, biome, detail: 1 }).details.length, biome).toBeGreaterThan(3);
      expect(mount({ ...base, biome, detail: 1 }).shapes.length, biome).toBeGreaterThan(5);
    }
  });
});

describe('the bedrock', () => {
  it('breaks into its own stones: granite rounded, sandstone in layers, slate in thin flat plates', () => {
    const r = () => 0.5;
    expect(stone('granite', 0, 0, 20, 10, r)).toContain('C');
    expect(stone('sandstone', 0, 0, 20, 10, seededRandom(1, 1)).match(/M/g)!.length).toBeGreaterThanOrEqual(2);
    const plate = bounds(stone('slate', 0, 0, 20, 10, r));
    expect(plate.h).toBeLessThan(plate.w / 2);
  });

  it('shapes the far land: sandstone mesas show their beds, granite domes, limestone towers', () => {
    const strata = (env: Environment) => [1, 2, 3, 4, 5, 6, 7, 8].some((seed) => scene(env, seed).far.some((sh) => sh.stroke === 'farShade'));
    expect(strata({ ...base, biome: 'rocky', rock: 'sandstone' })).toBe(true);
    expect(strata({ ...base, biome: 'rocky', rock: 'granite' })).toBe(true);
    const towers = [1, 2, 3, 4, 5, 6, 7, 8].map((seed) => scene({ ...base, biome: 'jungle', rock: 'limestone' }, seed).far.length);
    expect(Math.max(...towers)).toBeGreaterThanOrEqual(4);
    expect(scene({ ...base, biome: 'jungle', rock: 'granite' }).far).toHaveLength(0);
  });

  it('colours the stone: basalt dark, limestone pale', () => {
    const stoneOf = (rock: Environment['rock']) => {
      const c = scene({ ...base, biome: 'rocky', rock }).palette.stone;
      return c.r + c.g + c.b;
    };
    expect(stoneOf('basalt')).toBeLessThan(stoneOf('granite'));
    expect(stoneOf('limestone')).toBeGreaterThan(stoneOf('granite'));
  });
});

describe('trees of the new biomes', () => {
  const crown = (kind: Parameters<typeof nearBroadleaf>[4]) => bounds(nearBroadleaf(0, 1000, 600, seededRandom(3, 3), kind).shade);
  it('spreads an acacia flat and wide, stands a cypress narrow and tall', () => {
    const acacia = crown('acacia');
    expect(acacia.w).toBeGreaterThan(2.5 * acacia.h);
    const cypress = crown('cypress');
    expect(cypress.w).toBeLessThan(0.4 * cypress.h);
  });

  it('gives a baobab its fat trunk', () => {
    const trunk = (kind: 'baobab' | 'oak') => numbers(nearBroadleaf(0, 1000, 600, seededRandom(3, 3), kind).bark.split('Z')[0]!);
    const width = (n: number[]) => Math.abs(n[n.length - 2]! - n[0]!);
    expect(width(trunk('baobab'))).toBeGreaterThan(2.5 * width(trunk('oak')));
  });
});

describe('puddles', () => {
  it('lie on the near ground, never on the platform or its stairs, flatter further away', () => {
    for (let seed = 1; seed <= 20; seed++) {
      const m = mount({ ...base, biome: 'forest', mount: 'ramp' }, seed);
      expect(m.puddles.length).toBeGreaterThan(3);
      for (const p of m.puddles) {
        const onStairs = Math.abs(p.x - gate.cx) < 0.25 * gate.size && p.y < m.cut + 0.12 * gate.size;
        expect(onStairs, `seed ${seed}`).toBe(false);
        expect(p.ry).toBeLessThan(p.rx * 0.3);
      }
      const [near, far] = [m.puddles[m.puddles.length - 1]!, m.puddles[0]!];
      expect(near.ry / near.rx).toBeGreaterThanOrEqual(far.ry / far.rx - 0.02);
    }
  });
});
