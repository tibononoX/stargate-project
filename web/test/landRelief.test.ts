// The land's own relief up close (relief.ts; docs/LAND_UP_CLOSE_PLAN.md phase 2): no step anywhere in it, and its crests rounded to the grid that
// draws them, never where nothing is faded (the land walked on).
import { describe, expect, it } from 'vitest';
import { ownAt } from '../src/tuner/camera/land.ts';
import { CREASE, cracks, FROST, frostAt, LATTICES, reliefAt } from '../src/tuner/camera/relief.ts';
import { GEOMETRY } from '../src/tuner/camera/terrain.ts';

type V3 = [number, number, number];
// (Lines across its relief in space, each 20 km from its start at most, the same every run.)
let seed = 12345;
const rnd = () => (seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648;
const LINES = Array.from({ length: 200 }, () => {
  const o: V3 = [rnd() * 4e6 - 2e6, rnd() * 4e5, rnd() * 4e6 - 2e6];
  const a = rnd() * Math.PI * 2;
  return (t: number): V3 => [o[0] + Math.cos(a) * t, o[1], o[2] + Math.sin(a) * t];
});
// (Full massifs over full uplands: every size of it there.)
const land = (q: V3, px: number) => reliefAt(q, 1, 1, px);
const crease = CREASE as { px: number; size: number };
/** f, its crests rounded so much (CREASE's px and size: none, both 0). */
const rounded = <T>(px: number, size: number, f: () => T): T => {
  const was = { ...crease };
  Object.assign(crease, { px, size });
  try {
    return f();
  } finally {
    Object.assign(crease, was);
  }
};

describe("the land's own relief", () => {
  it('never steps: each size held by the slopes of the larger ones, each slope its own', () => {
    // (A rise over 0.5 m that stays over a centimetre, halved twelve times about its steeper half, is a step, not a slope. Held by the uplands'
    // two crests' slope summed, it stepped 23 times in 100 km of these lines, by up to 20 m: 11 times in the 50 km read here.)
    let steps = 0;
    for (const at of LINES.slice(0, 100)) {
      let prev = land(at(0), 0);
      for (let k = 1; k <= 1000; k++) {
        const h = land(at(k * 0.5), 0);
        if (Math.abs(h - prev) > 0.05) {
          let [a, b, ha, hb] = [(k - 1) * 0.5, k * 0.5, prev, h];
          for (let i = 0; i < 12; i++) {
            const m = (a + b) / 2;
            const hm = land(at(m), 0);
            if (Math.abs(hm - ha) > Math.abs(hb - hm)) [b, hb] = [m, hm];
            else [a, ha] = [m, hm];
          }
          if (Math.abs(hb - ha) > 0.01) steps++;
        }
        prev = h;
      }
    }
    expect(steps).toBe(0);
  }, 30_000);

  it('keeps the land walked on as sharp as ever: nothing rounded where nothing is faded', () => {
    // (Against its crests never rounded at all, as land.ts reads it where one walks.)
    for (const at of LINES)
      for (const t of [0, 7_000, 19_000]) {
        expect(land(at(t), 0)).toBe(rounded(0, 0, () => land(at(t), 0)));
        expect(ownAt(at(t), 0.8, 0.6)).toBe(rounded(0, 0, () => ownAt(at(t), 0.8, 0.6)));
      }
  });

  it('rounds its crests to the grid that draws them: between two of its vertices, the land strays far less from their line', () => {
    // (A piece's spacing of 50 m, its noises faded as its maker fades them: terrainGlsl.ts GEOMETRY. The mesh draws the straight line between two
    // vertices; how far the land there is from it, over the spacing, is how big its teeth are.)
    const spacing = 50;
    const px = GEOMETRY * spacing;
    const strays = (on: number) =>
      rounded(on, CREASE.size, () => {
        const all: number[] = [];
        for (const at of LINES) {
          let prev = land(at(0), px);
          for (let k = 1; k <= 40; k++) {
            const h = land(at(k * spacing), px);
            all.push(Math.abs(land(at((k - 0.5) * spacing), px) - (prev + h) / 2) / spacing);
            prev = h;
          }
        }
        return all.sort((a, b) => a - b);
      });
    const [sharp, soft] = [strays(0), strays(CREASE.px)];
    const rare = (s: number[]) => s[Math.floor(s.length * 0.999)]!;
    expect(soft.at(-1)!).toBeLessThan(0.5 * sharp.at(-1)!);
    expect(rare(soft)).toBeLessThan(0.6 * rare(sharp));
  });

  it("cracks the frozen ground into polygons 10 to 30 m across where its year is cold, none where it is not or under lasting ice (part 10)", () => {
    // (TERRAIN_RULES 3.3: polygons 10 to 30 m across; their troughs as deep and as wide as FROST says.)
    const line = (mean: number, summer: number) => Array.from({ length: 4000 }, (_, k) => frostAt([3.1 + 0.25 * k, -1.2, 7.7 + 0.1 * k], mean, summer));
    // (A year's mean over -3 °C; a summer under -2 °C, its ice lasting.)
    for (const [mean, summer] of [[8, 20], [-2, 9], [-20, -3]] as const) expect(line(mean, summer).every((h) => h === 0), `${mean}, ${summer}`).toBe(true);
    const cold = line(-10, 4);
    expect(Math.min(...cold)).toBeLessThan(-0.9 * FROST.depth);
    expect(Math.min(...cold)).toBeGreaterThanOrEqual(-FROST.depth);
    // (Its troughs some tenth of the ground; crossed some every 10 to 30 m along a line.)
    const low = cold.filter((h) => h < -0.5 * FROST.depth).length / cold.length;
    expect(low).toBeGreaterThan(0.04);
    expect(low).toBeLessThan(0.3);
    let crossings = 0;
    for (let k = 1; k < cold.length; k++) if (cold[k - 1]! >= -0.5 * FROST.depth && cold[k]! < -0.5 * FROST.depth) crossings++;
    const metres = Math.hypot(0.25, 0.1) * cold.length;
    expect(metres / crossings).toBeGreaterThan(10);
    expect(metres / crossings).toBeLessThan(30);
    // (Its cracks where two cells meet: none farther than a cell from one.)
    expect(cracks([0, 0, 0])).toBeLessThan(LATTICES[FROST.lattice]!);
  });
});
