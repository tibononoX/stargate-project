// The land's own relief up close (relief.ts; docs/LAND_UP_CLOSE_PLAN.md phase 2): no step anywhere in it, and its crests rounded to the grid that
// draws them, never where nothing is faded (the land walked on).
import { describe, expect, it } from 'vitest';
import { ownAt } from '../src/tuner/camera/land.ts';
import { CREASE, cracks, footed, FORMED, formedBy, FROST, frostAt, heldRelief, LATTICES, PEAT, peatAt, reliefAbout, reliefAt, UNFORMED } from '../src/tuner/camera/relief.ts';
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

  it("rounds its crests where it is wet and thaws, to a top's radius over 12 m; wears its slopes' feet back into pediments where it is dry (part 10)", () => {
    // (Its wets its rain over its dry edge: a desert's 0.13, a wet wood's 5, a wet frozen land's no soil to creep.)
    for (const [[mean, rain, term], [round, foot]] of [[[25, 0.1, 0.3], [0, FORMED.foot]], [[15, 2, 0.1], [FORMED.round, 1]]] as const) {
      expect(formedBy(mean, rain, term).round).toBeCloseTo(round, 9);
      expect(formedBy(mean, rain, term).foot).toBeCloseTo(foot, 9);
    }
    expect(formedBy(-8, 1, 0.1).round).toBe(0);
    expect(footed(10, 20, 0.2)).toBeCloseTo(18, 9);
    expect(footed(30, 20, 0.2)).toBe(30);
    // (Across mountains' crests, a step of 0.5 m: its curvature, 1 over a top's radius, by second differences.)
    const g = [0, 0, 0, 0, 0, 0];
    const line = (round: number) => Array.from({ length: 6000 }, (_, k) => heldRelief([12_000 + 0.5 * k, -800, 3_000 + 0.31 * k], 1, 0.6, 0, 0, g, { round, foot: 1 }));
    const bent = (h: number[]) => Math.max(...h.slice(1, -1).map((v, k) => Math.abs(h[k]! - 2 * v + h[k + 2]!) / 0.25));
    expect(bent(line(0))).toBeGreaterThan(1);
    expect(bent(line(FORMED.round))).toBeLessThan(1 / 12 + 0.02);
    // (A dry land's feet: what lies under what its relief rises about falls a fifth as steeply, the rest as it was.)
    const at = (k: number, form = UNFORMED) => {
      const h = heldRelief([5_000 + 2 * k, 400, -7_000 + 1.3 * k], 0, 0, 0, 0, g, form);
      return [h, footed(h, reliefAbout(0, g), form.foot)] as const;
    };
    const dry = formedBy(25, 0.1, 0.3);
    const [under, over] = [[] as number[], [] as number[]];
    for (let k = 0; k < 3000; k++) {
      const [[h0, a0], [, a1]] = [at(k, dry), at(k + 1, dry)];
      (h0 < reliefAbout(0, g) ? under : over).push(Math.abs(a1 - a0) / Math.abs(at(k + 1)[0] - at(k)[0] || 1e-9));
    }
    expect(under.length).toBeGreaterThan(200);
    expect(under.filter((r) => r < FORMED.foot + 0.05).length / under.length).toBeGreaterThan(0.95);
    expect(over.filter((r) => r > 0.95).length / over.length).toBeGreaterThan(0.95);
  });

  it("cuts a wet, cool land's peat into hags, gullies 1.6 m deep round blocks some 30 m across, none where it is warm, frozen, dry or steep (part 10)", () => {
    const line = (mean: number, summer: number, wets: number, sq: number) => Array.from({ length: 4000 }, (_, k) => peatAt([2.1 + 0.25 * k, 3.3, -4.4 + 0.1 * k], mean, summer, wets, sq));
    for (const [mean, summer, wets, sq] of [[8, 16, 3, 0], [-6, 6, 3, 0], [2, 7, 1, 0], [2, 7, 3, 0.3]] as const) expect(line(mean, summer, wets, sq).every((h) => h === 0), `${mean} ${summer} ${wets} ${sq}`).toBe(true);
    const wet = line(2, 7, 3, 0);
    expect(Math.min(...wet)).toBeLessThan(-0.95 * PEAT.depth);
    expect(Math.min(...wet)).toBeGreaterThanOrEqual(-PEAT.depth);
    const low = wet.filter((h) => h < -0.5 * PEAT.depth).length / wet.length;
    expect(low).toBeGreaterThan(0.05);
    expect(low).toBeLessThan(0.35);
    let crossings = 0;
    for (let k = 1; k < wet.length; k++) if (wet[k - 1]! >= -0.5 * PEAT.depth && wet[k]! < -0.5 * PEAT.depth) crossings++;
    const metres = Math.hypot(0.25, 0.1) * wet.length;
    expect(metres / crossings).toBeGreaterThan(15);
    expect(metres / crossings).toBeLessThan(60);
    expect(LATTICES[PEAT.lattice]).toBe(32);
  });
});
