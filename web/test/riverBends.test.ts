// How the rivers near one wind and how a braided one parts (src/tuner/camera/riverBends.ts; docs/biomes-plan/12): aside by the planet's own noise, the same for every
// river; the card's rule by the same numbers. (The two sides' land measured against each other in the game: compareTerrain().)
import { describe, expect, it } from 'vitest';
import { FACE } from '../src/tuner/camera/globeMap.ts';
import { NO_WATER_HERE, RIVER, THREADS_AT, WIDE_AT, YET } from '../src/tuner/camera/nearWater.ts';
import { LATTICES, SHAPE } from '../src/tuner/camera/relief.ts';
import { BENDS, BENDS_MOST, bendsAt, bendsIn, bent, RIVER_BENDS_GLSL, threadAt, THREADING } from '../src/tuner/camera/riverBends.ts';
import { MAKER_FS } from '../src/tuner/camera/terrainGlsl.ts';

const along = (n: number, step: number) => Array.from({ length: n }, (_, k) => [k * step, 120 + 0.31 * k * step, -700 + 0.17 * k * step] as const);

describe('a river’s bends', () => {
  it('take it some way aside, never further than its land holds its map round it', () => {
    const off = along(4000, 37).map((q) => Math.hypot(...bendsAt(q)));
    expect(Math.max(...off)).toBeLessThan(BENDS_MOST * Math.SQRT2);
    expect(BENDS_MOST * Math.SQRT2).toBeLessThan(SHAPE.ring);
    expect(off.reduce((a, b) => a + b, 0) / off.length).toBeGreaterThan(60);
  });
  it('are gentle: from a metre to the next less than a metre aside nearly everywhere, so that a river seldom doubles back', () => {
    const at = along(6000, 41);
    const steep = at.filter(([x, y, z]) => {
      const [a, b] = [bendsAt([x, y, z]), bendsAt([x + 1, y, z])];
      return Math.hypot(a[0] - b[0], a[1] - b[1]) > 1;
    });
    expect(steep.length / at.length).toBeLessThan(0.06);
  });
  it('fade out at the edge of the map’s faces, whose ways turn there', () => {
    expect([bendsIn(0, 500, 1000), bendsIn(500, 1000, 1000), bendsIn(BENDS.edge, 500, 1000)]).toEqual([0, 0, 1]);
    expect(bendsIn(1, 500, 1000)).toBeLessThan(0.1);
  });
  it('move its rivers alone: its lakes, its salt, its gravel and its calm are its own', () => {
    const [own, aside] = [Float32Array.from({ length: 14 }, (_, k) => k), Float32Array.from({ length: 14 }, (_, k) => 100 + k)];
    expect([...bent(own, aside)]).toEqual([0, 1, 2, 3, 104, 105, 106, 7, 108, 109, 110, 111, 112, 113]);
  });
});

describe('a braided river’s threads', () => {
  const river = (wide: number, threads = 1) => {
    const w = Float32Array.from(NO_WATER_HERE);
    for (const k of WIDE_AT) w[k] = wide;
    [w[THREADS_AT], w[YET], w[YET + 1]] = [threads, 1, 1];
    return w;
  };
  it('take some of its bed, in threads many to its width, whatever its width; none asked of a river in one', () => {
    for (const wide of [13, 31, 80, 300]) {
      const at = along(8000, wide / 12).map((q) => threadAt(q, river(wide)));
      const wet = at.map((v) => v < RIVER.braided.line);
      const share = wet.filter(Boolean).length / at.length;
      expect(share, String(wide)).toBeGreaterThan(0.12);
      expect(share, String(wide)).toBeLessThan(0.45);
      // (From one thread to the next, in its half widths.)
      const threads = wet.filter((v, k) => v && !wet[k - 1]).length;
      const apart = (at.length * (1 / 12) * Math.hypot(1, 0.31, 0.17)) / threads;
      expect(apart, String(wide)).toBeGreaterThan(0.8);
      expect(apart, String(wide)).toBeLessThan(6);
    }
    expect(threadAt([5, 5, 5], river(31, 0))).toBe(0.5);
  });
});

describe('the card’s rule', () => {
  it('is the same by the same numbers, read last where a river is near', () => {
    const text = RIVER_BENDS_GLSL(FACE * 256);
    for (const [i, by] of BENDS.of) {
      expect(LATTICES[i]).toBeGreaterThan(0);
      expect(text).toContain(String(by));
    }
    for (const v of [BENDS.salt, THREADING.salt, THREADING.size]) expect(text).toContain(String(v));
    expect(MAKER_FS).toContain(text);
    expect(MAKER_FS).toContain('if (i == 7 && water.b.y <= 0.0 && water.c.y <= 0.0) break;');
    expect(MAKER_FS).toContain('if (i == 7) local_ += bendsAt(own);');
  });
});
