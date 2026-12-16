// How the rivers near one wind and how a braided one parts (src/tuner/camera/riverBends.ts; docs/biomes-plan/12): aside by the planet's own noise, the same for every
// river; the card's rule by the same numbers. (The two sides' land measured against each other in the game: compareTerrain().)
import { describe, expect, it } from 'vitest';
import { FACE } from '../src/tuner/camera/globeMap.ts';
import { NO_WATER_HERE, RIVER, THREADS_AT, WIDE_AT, YET } from '../src/tuner/camera/nearWater.ts';
import { LATTICES, SHAPE } from '../src/tuner/camera/relief.ts';
import { BENDS, BENDS_MOST, bendsAt, bendsIn, bent, RIVER_BENDS_GLSL, THREADING, threadsAt } from '../src/tuner/camera/riverBends.ts';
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
  it('follow it: from one bank to the other they hardly change, along it they swing from side to side, so that none runs aside into a bank', () => {
    for (const wide of [13, 31, 80, 300, 900]) {
      const w = river(wide);
      const bed = 2 * wide * (1 + RIVER.braided.wide);
      let [aside, sides, crossed, last] = [0, 0, 0, 0];
      const n = 1500;
      for (let k = 0; k < n; k++) {
        const q = [k * wide * 0.5, 120, -700] as const;
        const [a, b] = [threadsAt(q, w), threadsAt([q[0], q[1], q[2] + 1], w)];
        // (How far its side thread's way moves across a metre across: under one, all but nowhere more, it is never met twice from bank to bank.)
        if (Math.hypot(b[0] - a[0], b[1] - a[1]) * RIVER.braided.side.off * wide > 1) aside++;
        if (Math.abs(a[1]) > 0.6) sides++;
        const apart = a[1];
        if (apart * last < 0) crossed++;
        last = apart;
      }
      expect(aside / n, String(wide)).toBeLessThan(0.03);
      expect(sides / n, String(wide)).toBeGreaterThan(0.15);
      // (Its islands: so many of its bed's widths from where its threads cross to where they cross again.)
      const long = (n * wide * 0.5) / crossed / bed;
      expect(long, String(wide)).toBeGreaterThan(1.5);
      expect(long, String(wide)).toBeLessThan(12);
    }
    expect(threadsAt([5, 5, 5], river(31, 0))).toEqual([0, 0]);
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
