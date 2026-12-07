// The smoking boots left of those the vortex caught (lib/character/boots.ts): cut out of each model, hollow and scorched; their
// smoke, the same for everyone; which are here, and for how long.
import { BOOTS_STAY, FIGURES, MOST_BOOTS, type Boots } from '@stargate/shared';
import { afterEach, describe, expect, it } from 'vitest';
import { SMOKES, bodyLeft, bootsHere, bootsOf, forgetBoots, leaveBoots, smokeOf, sweepBoots, takeBoots } from '../src/lib/character/boots.ts';
import { STRIDE, type Model } from '../src/lib/character/rig/model.ts';
import { people } from './people.ts';

const places = (m: Model) => Array.from({ length: m.corners.byteLength / STRIDE }, (_, i) => new Float32Array(m.corners.slice(i * STRIDE, i * STRIDE + 12)));

describe('the boots', () => {
  it.each(FIGURES)('are all there is of the %s: to the ankle, two of them, each hollow', (who) => {
    const whole = people[who];
    const { model, mouths } = bootsOf(whole)!;
    const all = places(model);
    const top = Math.max(...all.map((p) => p[1]!));
    expect(top).toBeGreaterThan(0.18);
    expect(top).toBeLessThan(0.3);
    expect(model.triangles.length).toBeLessThan(whole.triangles.length / 2);
    expect(Math.max(...model.triangles)).toBe(all.length - 1);
    // (The model they are cut out of stays as it was.)
    expect(Math.max(...places(whole).map((p) => p[1]!))).toBeGreaterThan(1.5);
    expect(mouths.map((m) => Math.sign(m.at[0]))).toEqual([1, -1]);
    for (const { at } of mouths) {
      const inside = all.filter((p) => Math.hypot(p[0]! - at[0], p[2]! - at[2]) < 0.02);
      expect(inside.length).toBeGreaterThan(3);
      expect(inside.some((p) => p[1]! > top - 0.05)).toBe(false);
    }
    expect(bootsOf(whole)!.model).toBe(model);
    expect(bootsOf({ ...whole, parts: whole.parts.filter((p) => p.name !== 'boots') })).toBeNull();
  });
});

describe('him', () => {
  it('dissolves in the vortex little by little, gone well before it draws back', () => {
    const left = [0, 100, 300, 500, 700].map(bodyLeft);
    expect([left[0], left[1], left[4]]).toEqual([1, 1, 0]);
    expect([...left].sort((a, b) => b - a)).toEqual(left);
  });
});

describe('their smoke', () => {
  const mouths = [[0.1, 0.25, 2], [-0.1, 0.25, 2]] as [number, number, number][];
  const smoke = (ms: number, air = 1, wind = { x: 0, z: 0 }) => smokeOf({ id: 3 }, mouths, ms, [1, 1, 1], air, wind);
  it('rises out of each, thick at first, then less and less until there is none', () => {
    const much = [3000, 40_000, 70_000].map((ms) => smoke(ms).reduce((sum, p) => sum + p.alpha, 0));
    expect(much[0]!).toBeGreaterThan(much[1]!);
    expect(much[1]!).toBeGreaterThan(much[2]!);
    expect(smoke(SMOKES + 5000)).toEqual([]);
    expect(smoke(1000)).toEqual([]);
    expect(SMOKES).toBeLessThan(BOOTS_STAY);
    for (const p of smoke(5000)) expect(p.y > 0.2 && p.y < 1.6 && Math.abs(p.x) < 0.25).toBe(true);
    expect(smoke(5000)).toEqual(smoke(5000));
    expect(smoke(5000).length).toBeLessThan(40);
  });
  it('goes with the wind; without air there is none; under the sea, small bubbles', () => {
    const mean = (x: number) => smoke(5000, 1, { x, z: 0 }).reduce((sum, p, _, all) => sum + p.x / all.length, 0);
    expect(mean(4)).toBeGreaterThan(mean(0) + 0.15);
    expect(smoke(5000, 0)).toEqual([]);
    for (const p of smoke(5000, 30, { x: 4, z: 0 })) expect(p.r < 0.03 && p.grows === 0 && Math.abs(p.x) < 0.25).toBe(true);
  });
});

describe('which are here', () => {
  afterEach(forgetBoots);
  const pair = (id: number, since = 0): Boots => ({ id, by: 'him', x: 0, z: 2, facing: 0, figure: 'man', since });
  it('those the server tells of on this planet, each once, the last few, for a while', () => {
    takeBoots({ planetId: 1, boots: [pair(1), pair(2, 5000)] }, 1);
    takeBoots({ planetId: 2, boots: [pair(3)] }, 1);
    takeBoots({ planetId: 1, boots: [pair(2, 5000)] }, 1);
    expect(bootsHere().map((b) => b.id)).toEqual([1, 2]);
    sweepBoots(BOOTS_STAY + 1);
    expect(bootsHere().map((b) => b.id)).toEqual([2]);
    leaveBoots(Array.from({ length: 20 }, (_, i) => pair(10 + i)));
    expect(bootsHere().length).toBe(MOST_BOOTS);
    forgetBoots();
    expect(bootsHere()).toEqual([]);
  });
});
