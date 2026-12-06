// Biomes and bedrock in the landscape: every biome on every rock draws, the rock shapes the stones and the
// far land, the species have their real proportions.
import { BIOMES, ROCKS, biomeColors, deriveEnvironment, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { buildMount } from '../src/lib/mount.ts';
import { GLOW_SLOTS, buildScene } from '../src/lib/scene.ts';
import { nearBroadleaf, stone } from '../src/lib/shapes.ts';
import { plantsIn } from '../src/lib/sway.ts';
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
          const all = [...s.far, ...s.hills, ...s.details, ...m.shapes, ...m.behind].map((sh) => sh.d).join('');
          expect(all, `${biome} ${rock}`).not.toMatch(/NaN|Infinity|undefined/);
          for (const sh of [...s.far, ...s.hills, ...s.details, ...m.shapes, ...m.behind]) {
            for (const slot of [sh.fill, sh.stroke, sh.texture?.fill]) if (slot && slot !== 'haze' && slot !== 'sky') expect(s.palette[slot as keyof typeof s.palette] ?? ((GLOW_SLOTS as readonly string[]).includes(slot) ? 1 : undefined), `${biome}: slot ${slot}`).toBeDefined();
          }
        }
      }
    }
  }, 60_000); // every biome × rock × mount: seconds on a busy machine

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
  // (Its plant's mark aside, lib/sway.ts.)
  const crown = (kind: Parameters<typeof nearBroadleaf>[4]) => bounds(plantsIn(nearBroadleaf(0, 1000, 600, seededRandom(3, 3), kind).shade).map((p) => p.d).join(''));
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

describe("plants by the planet's gravity", () => {
  it('grow taller on a small, light world and shorter on a big, heavy one; stone does not', () => {
    // The trees' crowns and trunks (merged by colour): how far they reach above the ground they stand on.
    const reach = (env: Environment) => {
      const m = mount(env, 6);
      const ys = [...m.shapes, ...m.behind]
        .filter((sh) => sh.d && /^(t\d|bark\d|birch)/.test(sh.fill ?? ''))
        .flatMap((sh) => [...sh.d.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((p) => Number(p[2])));
      return ys.length ? Math.max(...ys) - Math.min(...ys) : 0;
    };
    const forest = { ...base, biome: 'forest' as const, detail: 1, world: 'chosen' as const };
    const light = reach({ ...forest, body: { radius: 0.4 } });
    const heavy = reach({ ...forest, body: { radius: 1.9 } });
    expect(heavy).toBeGreaterThan(0);
    expect(light / heavy).toBeGreaterThan(1.2);
    expect(light / heavy).toBeLessThan(1.6);
    // Stone stays as it is.
    const rocks = (env: Environment) => mount(env, 6).shapes.filter((sh) => sh.fill === 'stone').map((sh) => sh.d);
    const rocky = { ...base, biome: 'rocky' as const, detail: 1, world: 'chosen' as const };
    expect(rocks({ ...rocky, body: { radius: 0.4 } })).toEqual(rocks({ ...rocky, body: { radius: 1.9 } }));
  });
});

