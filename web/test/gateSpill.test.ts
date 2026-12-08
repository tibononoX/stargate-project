// The gate's light on what is round it (lib/gateSpill.ts): how much arrives where, the kawoosh as a lamp, the ring's stone in it, and how a dark
// layer is drawn brighter for it. (Its look was compared with the owner's clip and pictures of the show, 2026-12-08.)
import { describe, expect, it } from 'vitest';
import { SHIMMER, discOn, shimmerAt } from '../src/lib/gateSpill.ts';
import { gateLights, gateTint, stoneLit } from '../src/lib/gateLight.ts';
import { centreOf, shineOf, shineOn } from '../src/lib/gateShine.ts';
import { brighter } from '../src/lib/glLand.ts';
import { spillCells } from '../src/lib/glSpill.ts';
import { WHEN, plumeLamp } from '../src/lib/vortex.ts';

const centre = centreOf('buried');
const UP = [0, 1, 0] as const;
const AT_US = [0, 0, 1] as const;
const vortex = { at: 1_765_000_000_000, clear: true };

describe("the event horizon's light on the scene", () => {
  it('falls off along the ground, and to the sides', () => {
    const along = [1, 2, 4, 7, 11].map((z) => discOn([0, 0, z], UP, centre, 0));
    along.slice(1).forEach((v, i) => expect(v).toBeLessThan(along[i]!));
    expect(along[0]).toBeGreaterThan(0.15);
    expect(along[4]).toBeLessThan(0.05);
    expect(discOn([6, 0, 2], UP, centre, 0)).toBeLessThan(discOn([0, 0, 2], UP, centre, 0) / 3);
  });

  it('shines behind it as in front', () => {
    expect(discOn([1, 0, -3], UP, centre, 0)).toBeCloseTo(discOn([1, 0, 3], UP, centre, 0), 6);
    // What stands behind turns its lit side to us; what stands in front, its dark one.
    expect(discOn([0, 1, -6], AT_US, centre, 0)).toBeGreaterThan(0.1);
    expect(discOn([0, 1, 6], AT_US, centre, 0)).toBe(0);
  });

  it('never more than leaves it, and none from under what it stands in', () => {
    for (let z = 0; z < 3; z += 0.25) expect(discOn([0, centre, z], [0, 0, -1], centre, 0)).toBeLessThanOrEqual(1);
    expect(discOn([0, 0, 2], UP, centre, centre)).toBeLessThan(discOn([0, 0, 2], UP, centre, 0));
  });

  it('throws its waves nowhere against it, most a few metres off, less and less beyond; never the light whole away', () => {
    expect(shimmerAt(0)).toBe(0);
    expect(shimmerAt(2)).toBeGreaterThan(shimmerAt(0.5));
    expect(shimmerAt(30)).toBeLessThan(shimmerAt(2));
    expect(SHIMMER).toBeLessThan(0.8);
  });
});

describe('the kawoosh as a lamp', () => {
  const lamps = Array.from({ length: 160 }, (_, i) => plumeLamp(vortex, i * 50));

  it('comes out once and goes back in once, never a flicker', () => {
    expect(lamps[0]).toBeNull();
    expect(plumeLamp(vortex, WHEN.flat + 1)).toBeNull();
    const power = lamps.map((l) => l?.power ?? 0);
    let turns = 0;
    let way = 1;
    power.slice(1).forEach((v, i) => {
      const d = v - power[i]!;
      if (Math.abs(d) > 1e-6 && Math.sign(d) !== way) {
        turns++;
        way = Math.sign(d);
      }
    });
    expect(turns).toBe(1);
    expect(Math.max(...lamps.map((l) => l?.z ?? 0))).toBeGreaterThan(2);
  });

  it('is none behind an iris, or with no opening', () => {
    expect(plumeLamp({ ...vortex, clear: false }, WHEN.full)).toBeNull();
    expect(plumeLamp(null, WHEN.full)).toBeNull();
  });

  it('lights whoever stands by it, and the stone of the ring at night, not by day', () => {
    const s = shineOf(gateLights(7, true, true, vortex), 'buried', 1, [0.4, 0.64, 1.1]);
    const by = (ms?: number) => shineOn(s, { x: 4, y: 0, z: 3 }, 1, ms)[0].color[2];
    expect(by(vortex.at + WHEN.full)).toBeGreaterThan(1.3 * by());
    expect(by(vortex.at + WHEN.flat + 500)).toBeCloseTo(by(), 6);
    const night = gateTint([0.15, 0.16, 0.2], null);
    const calm = stoneLit(night, null, 1, 0)!;
    const burst = stoneLit(night, vortex, 1, vortex.at + WHEN.full)!;
    expect(calm.k[2]).toBeGreaterThan(night!.k[2]);
    expect(burst.k[2]).toBeGreaterThan(calm.k[2] + 0.2);
    expect(burst.k[2]).toBeGreaterThan(burst.k[0]);
    expect(stoneLit(night, vortex, 0, vortex.at)).toBe(night);
    expect(stoneLit(null, vortex, 1, vortex.at + WHEN.full)).toBeNull();
  });
});

describe('what it lights', () => {
  it('is drawn brighter in the dark, by doubling, never past white', () => {
    expect(brighter([[0.04, 0.06, 0.03, 1]])).toBe(16);
    expect(brighter([[0.2, 0.1, 0.1, 1]])).toBe(4);
    expect(brighter([[0.9, 0.5, 0.4, 1]])).toBe(1);
    for (const v of [0.002, 0.01, 0.12, 0.13, 0.3, 0.51, 1]) expect(brighter([[v, v, v, 1]]) * v).toBeLessThanOrEqual(1);
  });

  it('has its light worked out on a small grid where it lies flat', () => {
    expect(spillCells(2560, 1310)).toEqual([128, 66]);
    expect(spillCells(0.5, 0.5)).toEqual([1, 1]);
  });
});
