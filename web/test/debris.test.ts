// What a violent storm tears loose and throws past (lib/debris.ts).
import { describe, expect, it } from 'vitest';
import { DEBRIS_KINDS, DEBRIS_NUMBERS, Debris, MOST_DEBRIS, debrisOf, flying, type DebrisLook } from '../src/lib/debris.ts';

const GREY = { r: 90, g: 90, b: 90 };
const LOOK: DebrisLook = { kinds: debrisOf('beach', 'forest'), plant: GREY, dry: GREY, stone: GREY, amount: 1, way: 1, ground: 620, horizon: 460, view: { width: 1920, height: 1080 } };
/** How many are in the air on average in such a wind, over `seconds` from the start. */
const count = (gust: number, look = LOOK, seconds = 30) => {
  const d = new Debris();
  let n = 0;
  for (let k = 0; k < seconds * 20; k++) n += d.at(look, k / 20, gust);
  return n / (seconds * 20);
};

describe("a violent storm's debris", () => {
  it('flies in the squalls, hardly any of it in the lulls, none where the storm tears nothing loose', () => {
    expect(count(0.5)).toBeLessThan(5);
    expect(count(2)).toBeGreaterThan(8 * count(0.5));
    expect(count(2)).toBeGreaterThan(25);
    expect(count(2, { ...LOOK, amount: 0 })).toBe(0);
    expect(flying(0.5)).toBeLessThan(flying(1.2));
  });

  it('crosses the whole view the way the wind blows, smoothly, never on the ground and never huge', () => {
    for (const way of [-1, 1] as const) {
      const d = new Debris();
      const x: number[] = [];
      for (let k = 0; k < 1200; k++) {
        const n = d.at({ ...LOOK, way }, k / 60, 2);
        if (n > MOST_DEBRIS) throw new Error(`${n} of them`);
        for (let i = 0; i < n; i++) {
          const [px, py, half, , face, kind] = d.numbers.subarray(i * DEBRIS_NUMBERS) as unknown as number[];
          if (!(px! >= -250 && px! <= 2170 && py! < 1280 && half! <= 85 && Math.abs(face!) <= 1 && DEBRIS_KINDS[kind!])) throw new Error([px, py, half, face, kind].join(' '));
        }
        x.push(n > 0 ? d.numbers[0]! : NaN);
      }
      // (The first in the list goes on its way from one frame to the next, at most 60 px: the eye can follow it.)
      const steps = x.slice(1).map((v, k) => way * (v - x[k]!)).filter((s) => s > 0 && s < 400);
      expect(steps.length).toBeGreaterThan(600);
      expect([...steps].sort((a, b) => a - b)[Math.floor(steps.length / 2)]).toBeLessThan(60);
    }
  });

  it('is what grows there: fronds on a beach, straw on the plains, grit where nothing grows', () => {
    expect(debrisOf('beach', 'forest')).toContain('frond');
    expect(debrisOf('forest', 'forest')).toContain('leaf');
    expect(debrisOf('plains', 'grass')).not.toContain('frond');
    expect(debrisOf('desert', 'rock')).toEqual(['grit']);
  });
});
