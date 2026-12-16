// Trees grown from a seed (src/tuner/trees/growth.ts, species.ts, grownMesh.ts; docs/SEEDED_TREES_PLAN.md): the same for the same seed, near what their
// species asks, sound, and never over their triangles, whatever their numbers.
import { describe, expect, it } from 'vitest';
import { agedBy, ANCIENT, CROWN_AT, DEAD, fateOf, GROWN, HALF, isDead, OLD, RELIC, YOUNG } from '../src/tuner/trees/ageing.ts';
import { barkAt, barkNumbers, barkOf, type BarkKind } from '../src/tuner/trees/bark.ts';
import { cutter } from '../src/tuner/trees/breaks.ts';
import { growSpire, spireFaults } from '../src/tuner/trees/spire.ts';
import { growForked, growPlume, plumeFaults, type Forked, type Plume } from '../src/tuner/trees/plume.ts';
import { tuftAt } from '../src/tuner/trees/tufts.ts';
import { castOf, coverFor, eldersOf, standingShare, unlike } from '../src/tuner/trees/cast.ts';
import { leafNumbers, leafOf, leafWays, sprayFor, type LeafPlace } from '../src/tuner/trees/foliage.ts';
import { FLORA_SOURCES, GROWN_SOURCES } from '../src/tuner/trees/glTrees.ts';
import { faults, grow, outlineAt, stepOf, stream, type Genes } from '../src/tuner/trees/growth.ts';
import { LAND_GLSL, landAt, LANDS, leanOf, metAt, slopeAt, type Land } from '../src/tuner/trees/lay.ts';
import { layWood, LIMITS } from '../src/tuner/trees/grownMesh.ts';
import { APART } from '../src/tuner/camera/treePlaces.ts';
import { LEAVES, MAT, STRIDE } from '../src/tuner/trees/make.ts';
import { EVEN } from '../src/tuner/trees/kinds.ts';
import { ENDINGS, namesOf, STEMS, traitsOf } from '../src/tuner/trees/names.ts';
import { coloursOf, inWorld } from '../src/tuner/trees/pigment.ts';
import { ACROSS, CROWN_OF, patchOf, type PatchAsk } from '../src/tuner/trees/patch.ts';
import { realWorld } from '../src/tuner/trees/realWorld.ts';
import { CLIMATES, footFor, genesAt, lookOf, makeGrown, seedIn, speciesOf, type ClimateName, type Species } from '../src/tuner/trees/species.ts';
import { EARTH, markOf, saidOf, type TreePlace, type TreeWorld } from '../src/tuner/trees/world.ts';
import { asks, habitOf, leafYear, yearOf } from '../src/tuner/trees/year.ts';
import { lapOf, measuresOf } from '../src/tuner/trees/standMeasures.ts';
import { standsOf } from '../src/tuner/trees/stands.ts';
import type { Stands } from '../src/tuner/trees/patch.ts';

const triangles = (data: Float32Array) => data.length / STRIDE / 3;
const matsOf = (tree: { full: Float32Array }) => [...new Set(Array.from({ length: tree.full.length / STRIDE }, (_, i) => Math.round(tree.full[i * STRIDE + 9]!)))].sort();
const PLACES = Object.keys(CLIMATES) as ClimateName[];
/** A broad tree by numbers of our own, whatever the rules make of a seed: what the grower and the mesher are held to. */
const BROAD: Species = {
  ...speciesOf(3, CLIMATES.mild),
  seed: 1,
  habit: 'cold',
  year: leafYear(yearOf(CLIMATES.mild), 'cold'),
  genes: { tall: 22, wide: 14, base: 0.3, foot: 0.46, widest: 0.5, under: 2.2, over: 2.1, flat: 0, lead: 0.482, angle: 0.85, space: 0.5, rise: 0.12, riseSide: 0.04, stems: 1, bottle: 0, stilts: 0, planks: 0, shed: 0.28, wander: 0.3, crook: 0.06, lop: 0.5, years: 20, vigour: 1.9 },
};

describe('a tree grown from a seed', () => {
  it('is the same tree for the same seed and another for another', () => {
    const g = speciesOf(3, CLIMATES.mild).genes;
    expect(grow(5, g)).toEqual(grow(5, g));
    expect(grow(6, g).joints.length).not.toBe(grow(5, g).joints.length);
    expect(speciesOf(3, CLIMATES.mild)).toEqual(speciesOf(3, CLIMATES.mild));
    expect(speciesOf(4, CLIMATES.mild).genes).not.toEqual(g);
  });

  it('is one tree: each joint on the one before it, thinner the further out, no bough turned sharply on itself', () => {
    const { joints } = grow(7919, BROAD.genes);
    const step = stepOf(BROAD.genes);
    joints.forEach((j, i) => {
      if (!i) return expect(j.parent).toBe(-1);
      const on = joints[j.parent]!;
      expect(j.parent).toBeLessThan(i);
      expect(on.main === i || on.sides.includes(i)).toBe(true);
      expect(Math.hypot(j.p[0] - on.p[0], j.p[1] - on.p[1], j.p[2] - on.p[2])).toBeCloseTo(step, 5);
      expect(j.r).toBeLessThanOrEqual(on.r * 1.0001);
      if (on.main !== i || on.parent < 0 || joints[on.parent]!.main !== j.parent) return;
      const before = joints[on.parent]!, way = (a: typeof j, b: typeof j) => [0, 1, 2].map((k) => (a.p[k]! - b.p[k]!) / step);
      const [a, b] = [way(j, on), way(on, before)];
      expect(a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!).toBeGreaterThan(Math.cos(0.5));
    });
  });

  it('stands as high and as wide as its species, its crown where it should be, for nearly every seed at once and for all in the end', { timeout: 120000 }, () => {
    let [first, all] = [0, 0];
    for (const place of PLACES)
      for (let seed = 1; seed <= 6; seed++) {
        const s = speciesOf(seed, CLIMATES[place]);
        const { tree, facts } = makeGrown(s, 1, GROWN);
        all++;
        if (facts.tries === 1) first++;
        expect(facts.wrong.length, `${place} ${seed}: ${facts.wrong.join('; ')}`).toBeLessThan(facts.tries);
        expect(facts.tall).toBeGreaterThan(0.6 * s.genes.tall);
        expect(facts.tall).toBeLessThan(1.6 * s.genes.tall);
        expect(triangles(tree.full)).toBeLessThanOrEqual(LIMITS[GROWN][0]);
        expect(triangles(tree.mid)).toBeLessThanOrEqual(LIMITS[GROWN][1]);
      }
    expect(first / all).toBeGreaterThan(0.8);
  });

  it('never goes over its triangles, young, grown or old, nor when its numbers are absurd', { timeout: 120000 }, () => {
    const most: Partial<Genes>[] = [{}, { tall: 45, wide: 40, vigour: 4, years: 40, shed: 0 }, { tall: 40, foot: 2.5, wander: 0.8, crook: 0.5 }, { tall: 2, wide: 40 }, { tall: 45, wide: 1, foot: 0.03 }];
    for (const genes of most)
      for (const age of [YOUNG, HALF, GROWN, OLD, ANCIENT, DEAD, RELIC]) {
        const s: Species = { ...BROAD, genes: { ...BROAD.genes, ...genes }, matter: { ...BROAD.matter, leaf: { ...BROAD.matter.leaf, area: 40, long: genes.tall === 2 ? 0.01 : 0.1 } } };
        const { tree } = makeGrown(s, 0, age);
        expect(triangles(tree.full), JSON.stringify({ genes, age })).toBeLessThanOrEqual(LIMITS[age]![0]);
        expect(triangles(tree.mid), JSON.stringify({ genes, age })).toBeLessThanOrEqual(LIMITS[age]![1]);
        for (const v of tree.full) if (!Number.isFinite(v)) throw new Error(`not a number: ${JSON.stringify({ genes, age })}`);
      }
  });

  it('holds together at every level, however simple: each limb and each twig starts on wood that is drawn', { timeout: 60000 }, () => {
    const near = (p: readonly number[], a: readonly number[], b: readonly number[]) => {
      const d = [0, 1, 2].map((k) => b[k]! - a[k]!), v = [0, 1, 2].map((k) => p[k]! - a[k]!);
      const s = Math.min(1, Math.max(0, (d[0]! * v[0]! + d[1]! * v[1]! + d[2]! * v[2]!) / (d[0]! ** 2 + d[1]! ** 2 + d[2]! ** 2 || 1)));
      return Math.hypot(...[0, 1, 2].map((k) => v[k]! - d[k]! * s));
    };
    for (const place of PLACES)
      for (const [mid, coarse] of [[false, 1], [true, 1], [true, 2.2], [false, 3]] as const) {
        const t = grow(11, speciesOf(2, CLIMATES[place]).genes), laid = layWood(t, mid, coarse);
        const lines = [...laid.segs.map((s) => [s.a, s.b] as const), ...laid.tubes.flatMap((u) => u.pts.slice(1).map((p, n) => [u.pts[n]!, p] as const)), ...laid.cards.map((c) => [c.a, c.b] as const)];
        const off = (p: readonly number[], but: readonly (readonly number[])[]) => Math.min(...lines.filter(([a]) => !but.includes(a)).map(([a, b]) => near(p, a, b)));
        const what = `${place}, ${mid ? 'middle' : 'full'}, ${coarse}`;
        expect(laid.tubes.length, what).toBeGreaterThan(5);
        for (const u of laid.tubes) expect(off(u.pts[0]!, u.pts), what).toBeLessThan(0.02 + u.radii[0]!);
        for (const c of laid.cards) expect(off(c.a, [c.a]), `a twig, ${what}`).toBeLessThan(0.05);
        // Every bough and every end there, none left out: as many as it grew.
        expect(laid.cards.length, what).toBe(t.joints.filter((j) => j.main < 0).length);
        expect(laid.on.filter((p, i) => !p && t.joints[i]!.sides.length).length, what).toBe(0);
      }
  });

  it('has bark, twigs and leaves the game can paint, each leaf with its own number for its year', () => {
    const { tree } = makeGrown(BROAD, 0, GROWN);
    const known = new Set<number>(Object.values(MAT));
    const own: number[] = [];
    for (let i = 9; i < tree.full.length; i += STRIDE * 6) {
      const mat = tree.full[i]!, m = Math.round(mat);
      expect(known.has(m)).toBe(true);
      if (LEAVES.includes(m)) own.push((mat - m) / 0.449);
      else if (m !== MAT.twig) expect(mat).toBe(m);
    }
    expect(own.length).toBeGreaterThan(500);
    expect(own.filter((k) => k < 0.5).length / own.length).toBeGreaterThan(0.42);
    expect(own.filter((k) => k < 0.5).length / own.length).toBeLessThan(0.58);
  });

  it('is said to be wrong when it is', () => {
    const g = BROAD.genes, t = grow(7919, g);
    expect(faults(t, g)).toEqual([]);
    expect(faults({ ...t, top: 5 }, g)).toEqual(['too low']);
    expect(faults({ ...t, emptiest: 0 }, g)).toEqual(['a hole in its crown']);
    expect(faults({ ...t, ends: 3, off: 1 }, g)).toEqual(['hardly any shoots', 'leaning off its foot']);
  });
});

describe('a species made up from a seed', () => {
  const mean = (place: ClimateName, of: (s: Species) => number) => Array.from({ length: 40 }, (_, i) => of(speciesOf(i, CLIMATES[place]))).reduce((a, b) => a + b, 0) / 40;
  it("follows its place: tall where it is warm and wet, low and broad where it is dry and open; larger leaves in the wet", () => {
    expect(mean('wet', (s) => s.genes.tall)).toBeGreaterThan(1.3 * mean('mild', (s) => s.genes.tall));
    expect(mean('dry', (s) => s.genes.tall)).toBeLessThan(0.7 * mean('mild', (s) => s.genes.tall));
    expect(mean('dry', (s) => s.genes.wide / s.genes.tall)).toBeGreaterThan(1.4 * mean('mild', (s) => s.genes.wide / s.genes.tall));
    const blade = (s: Species) => s.matter.leaf.long / (s.matter.leaf.leaflets ? 2.4 : 1);
    expect(mean('wet', blade)).toBeGreaterThan(1.5 * mean('dry', blade));
    expect(mean('wet', blade)).toBeGreaterThan(1.3 * mean('cold', blade));
  });
  it('has a trunk as thick as its height asks, stouter in the open', () => {
    expect(2 * footFor(21.4, 0, false)).toBeCloseTo(0.3, 5);
    expect(footFor(12, 1, false)).toBeGreaterThan(2 * footFor(12, 0, false));
  });
  it('is slender and led by one stem when young, broader and stouter when old', () => {
    const g = BROAD.genes, [young, half, old] = [genesAt(g, YOUNG), genesAt(g, HALF), genesAt(g, OLD)];
    for (const key of ['tall', 'wide', 'foot', 'base'] as const) {
      expect(half[key], key).toBeGreaterThan(young[key]);
      expect(half[key], key).toBeLessThan(g[key]);
    }
    for (const [age, wide] of [[YOUNG, young.wide], [HALF, half.wide], [OLD, old.wide], [ANCIENT, genesAt(g, ANCIENT).wide]] as const) expect(wide / g.wide).toBeCloseTo(CROWN_AT[age], 2);
    expect(young.lead).toBeGreaterThan(0.52);
    expect(young.wide / young.tall).toBeLessThan(g.wide / g.tall);
    expect(old.wide / old.tall).toBeGreaterThan(g.wide / g.tall);
    expect(old.foot / old.tall).toBeGreaterThan(g.foot / g.tall);
  });
  it('has an outline as its numbers say: widest where it is told, an umbrella at its top', () => {
    const o = { widest: 0.4, under: 2, over: 2, flat: 0 };
    expect(outlineAt(o, 0.4)).toBeCloseTo(1, 5);
    expect(outlineAt(o, 1)).toBeLessThan(0.2);
    expect(outlineAt({ ...o, flat: 1 }, 1)).toBeCloseTo(1, 5);
  });
});

describe("a species' leaves", () => {
  const here: LeafPlace = { mean: 11, hottest: 24, moist: 1.2, wind: 3, air: 1, gravity: 1, light: 1, poor: 0, tall: 22, kept: false };
  const at = (p: Partial<LeafPlace>) => leafWays({ ...here, ...p });
  it('are as long, as wide and as toothed as six places ask (docs/seeded-trees-plan/06)', () => {
    const wet = at({ mean: 26, hottest: 31, moist: 2.2, wind: 2, tall: 32, kept: true }), dry = at({ mean: 25, hottest: 34, moist: 0.4, tall: 9 });
    const coast = at({ mean: 6, hottest: 16, moist: 1.2, wind: 8, tall: 9 }), dim = at({ light: 0.2 });
    expect(100 * at({}).long).toBeGreaterThan(6);
    expect(100 * at({}).long).toBeLessThan(10);
    expect(wet.long).toBeGreaterThan(1.5 * at({}).long);
    expect(dry.long).toBeLessThan(at({}).long);
    expect(coast.long).toBeLessThan(0.75 * at({}).long);
    expect(dim.long).toBeGreaterThan(1.1 * at({}).long);
    expect(at({}).toothed).toBeGreaterThan(60);
    expect(wet.toothed).toBeLessThan(35);
    expect(wet.lobed).toBeLessThan(5);
    expect(dim.area).toBeLessThan(0.6 * at({}).area);
    expect(dim.tilt).toBeLessThan(at({}).tilt);
    expect(at({ tall: 100 }).long).toBeLessThan(0.2);
  });
  it('are a little smaller on a heavy world and sink more; more oxygen changes nothing', () => {
    const heavy = at({ gravity: 1.9 });
    expect(heavy.long).toBeGreaterThan(0.8 * at({}).long);
    expect(heavy.long).toBeLessThan(0.95 * at({}).long);
    expect(heavy.sink).toBeGreaterThan(1.5 * at({}).sink);
    expect(Object.keys(here)).not.toContain('oxygen');
  });
  it('no lobed leaves in a rainforest but a few, drip tips on most there, none in a cold land', () => {
    const many = (p: Partial<LeafPlace>) => Array.from({ length: 200 }, (_, i) => leafOf({ ...here, ...p }, stream(i, 13)));
    const [wet, cold] = [many({ mean: 26, moist: 2.2, kept: true }), many({ mean: 3 })];
    expect(wet.filter((l) => l.lobes).length).toBeLessThan(16);
    expect(wet.filter((l) => l.tip > 0).length).toBeGreaterThan(100);
    expect(cold.filter((l) => l.tip > 0).length).toBe(0);
    expect(wet.filter((l) => l.leaflets).length).toBeGreaterThan(30);
  });
  it('stay themselves on their card, whatever their size: smaller ones more to a card', () => {
    const shape = { ratio: 0.5, belly: 1, lobes: 0, deep: 0, teeth: 0, tip: 0, leaflets: 0 };
    const [small, large] = [sprayFor(shape, 0.1, 0.8), sprayFor(shape, 0.35, 0.8)];
    expect(small.pairs).toBeGreaterThan(large.pairs);
    for (const s of [small, large]) {
      expect(s.half).toBeLessThan(0.6);
      expect(leafNumbers(shape, s)).toHaveLength(12);
    }
  });
  it("are drawn by a program of their own: the flora's, Play in 3D's, keeps its text", () => {
    expect(FLORA_SOURCES()[1]).not.toContain('sprayOf');
    const grown = GROWN_SOURCES()[1];
    for (const part of ['int sprayOf(vec2 uv, out vec2 q)', `return m == ${MAT.spray} ||`, `if (m == ${MAT.spray}) { vec2 q;`, `if (mat == ${MAT.spray}) {`]) expect(grown).toContain(part);
    // (A word GLSL keeps for itself: the program would not compile.)
    expect(grown.replace(/\/\/.*/g, '')).not.toMatch(/\b(float|int|,)\s+long\b/);
  });
});

describe('what a world makes of its trees (docs/seeded-trees-plan/02)', () => {
  const on = (w: Partial<TreeWorld>, p: TreePlace = CLIMATES.dry) => markOf({ ...EARTH, ...w }, p);
  it('is the Earth on the Earth, and nothing is said of it', () => {
    for (const place of PLACES) {
      const m = markOf(EARTH, CLIMATES[place]);
      for (const k of [m.height, m.stout, m.reach, m.young]) expect(k).toBeCloseTo(1, 5);
      expect([m.burnt, m.mossy, m.dim]).toEqual([0, 0, 0]);
      expect(saidOf(EARTH, CLIMATES[place])).toEqual([]);
    }
  });
  it('is as the plan has it: a 25 m wood of the Earth, world by world, within a metre and a half', () => {
    const table: [Partial<TreeWorld>, number, number][] = [[{ oxygen: 0.28 }, 20.5, 1], [{ oxygen: 0.28, gravity: 1.9 }, 18.7, 1.2], [{ gravity: 1.9 }, 22.8, 1.2], [{ gravity: 0.6 }, 26.4, 0.89], [{ co2: 4200 }, 26.5, 1], [{ gravity: 0.6, oxygen: 0.17, co2: 4200 }, 30, 0.89], [{ star: 3000 }, 20.9, 1], [{ pressure: 1.7 }, 23.2, 1.16]];
    for (const [w, high, stout] of table) {
      expect(Math.abs(25 * on(w).height - high), JSON.stringify(w)).toBeLessThan(1.6);
      expect(on(w).stout, JSON.stringify(w)).toBeCloseTo(stout, 1);
    }
  });
  it('more oxygen: lower, thick-barked, never higher; where it never dries, hardly any fire', () => {
    expect(on({ oxygen: 0.28 }).height).toBeLessThan(on({}).height);
    expect(on({ oxygen: 0.28 }).bark).toBeGreaterThan(2 * on({}).bark);
    expect(on({ oxygen: 0.28 }, CLIMATES.wet).burnt).toBeLessThan(0.1);
    expect(on({ oxygen: 0.17 }, CLIMATES.wet).mossy).toBeGreaterThan(0.5);
  });
  it('a heavy one: stout, narrow crowns, its young stouter still, no giants; a light one the other way', () => {
    const of = (gravity: number) => Array.from({ length: 30 }, (_, i) => speciesOf(i, CLIMATES.wet, { ...EARTH, gravity }));
    const mean = (all: Species[], f: (s: Species) => number) => all.reduce((s, x) => s + f(x), 0) / all.length;
    const [heavy, light] = [of(2), of(0.6)];
    expect(mean(heavy, (s) => s.genes.wide / s.genes.tall)).toBeLessThan(0.75 * mean(light, (s) => s.genes.wide / s.genes.tall));
    expect(mean(heavy, (s) => s.genes.foot / s.genes.tall)).toBeGreaterThan(1.15 * mean(light, (s) => s.genes.foot / s.genes.tall));
    expect(markOf({ ...EARTH, gravity: 2 }, CLIMATES.wet).young).toBeGreaterThan(1.05);
    for (const s of heavy) expect(s.genes.tall).toBeLessThan(0.91 * (187 / 2.5));
  });
  it('says what each of its numbers did, and of those that are its own only', () => {
    const said = saidOf({ ...EARTH, gravity: 2, oxygen: 0.27 }, CLIMATES.dry);
    expect(said.map((s) => s.key)).toEqual(['gravity', 'oxygen']);
    expect(said[0]!.did).toMatch(/lower; \d+ % stouter; boughs \d+ % shorter/);
    expect(said[1]!.did).toMatch(/lower; it burns often: bark/);
  });
});

describe("a species' year, by its place", () => {
  const atMoment = (place: ClimateName, moment: number) => Array.from({ length: 24 }, (_, i) => lookOf(speciesOf(i, CLIMATES[place]), moment).leaves);
  const bare = (v: number[]) => v.filter((l) => l < 0.15).length;
  it('mild woods are green in summer and mostly bare in winter; a warm wet one is never bare; a dry one in its dry season, in part', () => {
    expect(bare(atMoment('mild', 0.25))).toBe(0);
    expect(bare(atMoment('mild', 0.75))).toBeGreaterThan(14);
    for (const m of [0, 0.25, 0.5, 0.75]) expect(bare(atMoment('wet', m))).toBe(0);
    expect(bare(atMoment('dry', 0.25))).toBe(0);
    expect(bare(atMoment('dry', 0.9))).toBeGreaterThan(4);
    expect(bare(atMoment('dry', 0.9))).toBeLessThan(20);
  });
  it('turns before it falls, in autumn, some weeks apart; opens again in spring', () => {
    const here = yearOf(CLIMATES.mild), [first, last] = [leafYear(here, 'cold', -1), leafYear(here, 'cold', 1)];
    for (const y of [first, last]) {
      const [turns, falls, opens] = [y.turned.findIndex((v) => v > 0.5), y.leaves.findIndex((v, k) => k > 24 && v < 0.5), y.leaves.findIndex((v) => v > 0.5)];
      expect(turns).toBeGreaterThan(36);
      expect(falls).toBeGreaterThan(turns);
      expect(falls).toBeLessThan(72);
      expect(opens).toBeLessThan(24);
    }
    const fell = [first, last].map((y) => y.leaves.findIndex((v, k) => k > 24 && v < 0.5));
    expect(Math.abs(fell[0]! - fell[1]!)).toBeGreaterThan(2);
  });
  it('no broad leaf is kept through a hard winter; needles are phase 3', () => {
    const hard = yearOf({ ...CLIMATES.mild, warmth: [16, 2, -14, 2] });
    for (let i = 0; i < 20; i++) expect(habitOf(hard, i / 20)).toBe('cold');
    expect(asks(yearOf(CLIMATES.wet)).cold).toBe(0);
  });
  it('is drawn as painted in high summer, as dead leaves once turned and nearly all gone', () => {
    const s = BROAD;
    expect(lookOf(s, 0.3)).toEqual(EVEN);
    expect(lookOf(s, 0.75)).toEqual({ tone: s.colours.dead, leaves: s.colours.held });
  });
});

describe("a species' colours and names, by its world", () => {
  const red: TreeWorld = { ...EARTH, star: 3200, sun: 0.9 };
  it("are green under our Sun, violet to wine under a red dwarf, as the world's plants are", () => {
    const green = inWorld([0.288, 0.398, 0.201], EARTH), wine = inWorld([0.288, 0.398, 0.201], red);
    expect(green[0]).toBeCloseTo(0.288, 2);
    expect(green[1]).toBeCloseTo(0.398, 2);
    expect(wine[1]).toBeLessThan(0.5 * Math.min(wine[0], wine[2]));
  });
  it('are never white, nor neon, nor pale under a dim star', () => {
    const bright = (c: readonly number[]) => 0.3 * c[0]! + 0.59 * c[1]! + 0.11 * c[2]!;
    for (const star of [2700, 3500, 4500, 5778, 7500, 10000])
      for (const sun of [0.4, 1, 1.4])
        for (const place of PLACES)
          for (let i = 0; i < 12; i++) {
            const s = speciesOf(i, CLIMATES[place], { ...EARTH, star, sun, harsh: 0.5 }), what = `${star} K, ${sun}, ${place} ${i}, ${s.colours.guise}`;
            for (const c of s.matter.cols) {
              expect(Math.max(...c), what).toBeLessThan(0.63);
              expect(Math.min(...c), what).toBeGreaterThan(0);
              if (star < 3600) expect(bright(c), what).toBeLessThan(0.5);
            }
          }
  });
  it('wax and silver hairs in dry or flared lands, none in a mild wood under a quiet Sun', () => {
    const guises = (w: TreeWorld, p: TreePlace) => Array.from({ length: 200 }, (_, i) => coloursOf([[0.29, 0.4, 0.2], [0.23, 0.31, 0.16]], w, p, 'keeps', stream(i, 16)).guise).filter((g) => g === 'wax' || g === 'silver').length;
    expect(guises(EARTH, CLIMATES.mild)).toBe(0);
    expect(guises(EARTH, CLIMATES.dry)).toBeGreaterThan(40);
    expect(guises({ ...EARTH, harsh: 1 }, CLIMATES.mild)).toBeGreaterThan(40);
  });
  it('have a name of two words, true of them, no two alike on a world, the same each time', () => {
    for (const world of [0, 3000, 3001, 3007])
      for (const place of PLACES) {
        const all = Array.from({ length: 24 }, (_, i) => speciesOf(seedIn(world, i), CLIMATES[place])), names = namesOf(all, world);
        expect(names).toEqual(namesOf(all, world));
        expect(new Set(names.map((n) => n.latin)).size).toBe(24);
        names.forEach((n, i) => {
          const s = all[i]!, [genus, epithet] = n.latin.split(' ') as [string, string];
          expect(genus.endsWith(ENDINGS[s.form]), n.latin).toBe(true);
          expect(traitsOf(s).some(([latin]) => latin === epithet), n.latin).toBe(true);
          if (epithet === 'pinnata') expect(s.matter.leaf.leaflets).toBeGreaterThan(0);
          if (epithet === 'rutila') expect(s.habit).toBe('cold');
        });
      }
  });
  it('are made of stems told apart', () => {
    expect(new Set(STEMS).size).toBe(STEMS.length);
    expect(STEMS.length).toBeGreaterThan(85);
  });
});

describe('a real world, by its seed', () => {
  it('has its lands where trees stand, each with its own year from its own summer on', { timeout: 60000 }, () => {
    const w = realWorld(3000);
    expect(w.lands.length).toBeGreaterThan(3);
    expect(w.lands.map((l) => l.share)).toEqual([...w.lands.map((l) => l.share)].sort((a, b) => b - a));
    const woods = w.lands.find((l) => l.cover === 'woods')!, jungle = w.lands.find((l) => l.cover === 'jungle')!;
    expect(woods.place.warmth[0]).toBeGreaterThan(woods.place.warmth[2] + 8);
    expect(Math.min(...jungle.place.warmth)).toBeGreaterThan(15);
    expect(w.world.gravity).toBeCloseTo(1.14, 2);
  });
  it('says so where nothing grows', () => {
    expect(realWorld(3004)).toMatchObject({ lands: [], none: expect.stringContaining('microbes') as string });
  });
});

describe('a patch of forest, as the game stands its trees (src/tuner/trees/patch.ts, by camera/treePlaces.ts)', () => {
  const of = (place: ClimateName, spot = 0, world: TreeWorld = EARTH) => {
    const p = CLIMATES[place], all = Array.from({ length: 12 }, (_, i) => speciesOf(i, p, world)), cover = coverFor(p), parts = castOf(all, cover);
    const ask: PatchAsk = { cover, share: standingShare(world, p, true), spot, world: 0, giants: parts.some((c) => c.giant), cast: parts.map((c) => ({ share: c.share, reach: all[c.nth]!.genes.wide / 2, ...all[c.nth]!.ways })), ...eldersOf(world, p, cover), rule: 'now' };
    return { ask, all, parts, stands: patchOf(ask), hectares: (ACROSS * 5) ** 2 / 1e4 };
  };
  it('is the same patch each time, another at another spot', () => {
    expect(patchOf(of('mild').ask)).toEqual(of('mild').stands);
    expect(of('mild', 1).stands.length).not.toBe(of('mild').stands.length);
  });
  // (The game's woods 140 to 195, its taiga 165 to 235: test/treePlaces.test.ts; more here where a land's own species have narrower crowns, a cold one's most.)
  it('has about as many trees a hectare as the game has: woods and taiga thick, a savanna open', () => {
    for (const [place, low, high] of [['mild', 140, 230], ['cold', 220, 360], ['wet', 70, 170], ['dry', 30, 90]] as const) {
      // (Over some spots: one may be a taiga's young stand after a fire, small and dense, or a wood's gaps.)
      const spots = Array.from({ length: 8 }, (_, spot) => of(place, spot)), many = spots.reduce((s, o) => s + o.stands.length / o.hectares, 0) / spots.length;
      expect(many, place).toBeGreaterThan(low);
      expect(many, place).toBeLessThan(high);
    }
  });
  it('none too near another, by both their crowns', () => {
    const { stands, ask } = of('mild'), reach = (s: (typeof stands)[number]) => ask.cast[s.who]!.reach * CROWN_OF * s.size * (s.age === ANCIENT ? 1.7 : 1);
    for (const [i, a] of stands.entries()) for (const b of stands.slice(i + 1)) expect(Math.hypot(a.at[0] - b.at[0], a.at[1] - b.at[1])).toBeGreaterThanOrEqual(APART * (reach(a) + reach(b)) - 1e-6);
    expect(stands.some((s) => s.age === ANCIENT)).toBe(true);
  });
  it('of every age, each species about its share over many spots, hardly any giant', () => {
    const many = Array.from({ length: 12 }, (_, spot) => of('mild', spot)), stands = many.flatMap((m) => m.stands), share = (f: (s: (typeof stands)[number]) => boolean) => stands.filter(f).length / stands.length;
    for (const age of [YOUNG, GROWN, OLD]) expect(share((s) => s.age === age), `age ${age}`).toBeGreaterThan(0.08);
    const { parts } = many[0]!;
    // (Slim crowns stand nearer, so more of them: within a half of what was asked.)
    parts.forEach((c, who) => c.giant || expect(Math.abs(share((s) => s.who === who) - c.share / 100), `${who}`).toBeLessThan(0.16));
    // (The very old sparingly, some one or two a hectare; the dead a few in a hundred: none of the rarer species'.)
    const ancients = stands.filter((s) => s.age === ANCIENT).length / (many.length * many[0]!.hectares);
    expect(ancients).toBeGreaterThan(0.4);
    expect(ancients).toBeLessThan(3);
    expect(share((s) => isDead(s.age))).toBeGreaterThan(0.01);
    expect(share((s) => isDead(s.age))).toBeLessThan(0.05);
    expect(share((s) => !!parts[s.who]!.giant)).toBeLessThan(0.04);
  });
  it('fewer where its world burns often', () => {
    expect(of('dry', 0, { ...EARTH, oxygen: 0.29 }).stands.length).toBeLessThan(0.9 * of('dry').stands.length);
    const [often, never] = [eldersOf({ ...EARTH, oxygen: 0.28 }, CLIMATES.dry, 'savanna'), eldersOf(EARTH, CLIMATES.dry, 'savanna')];
    expect(often.ancient).toBeLessThan(0.3 * never.ancient);
    expect(often.dead).toBeLessThan(0.4 * never.dead);
  });
  it("a wood's main species are unlike, none of them a giant or a red one", () => {
    for (const place of PLACES) {
      const { all, parts } = of(place), mains = parts.filter((c) => !c.giant).slice(0, -1);
      expect(mains.length).toBeGreaterThan(1);
      expect(new Set(parts.map((c) => c.nth)).size).toBe(parts.length);
      for (const c of mains) expect(all[c.nth]!.form === 'giant' || all[c.nth]!.colours.guise === 'red').toBe(false);
      expect(unlike(all[mains[0]!.nth]!, all[mains[1]!.nth]!), place).toBeGreaterThan(1);
    }
  });
});

describe('a tree past its prime (src/tuner/trees/ageing.ts)', () => {
  const t = grow(7919, BROAD.genes);
  it('is one tree still: every joint on one before it, its lines whole, the same for the same seed', () => {
    for (const age of [ANCIENT, DEAD, RELIC])
      for (let seed = 1; seed <= 12; seed++) {
        const { joints, top } = agedBy(t, age, seed);
        expect(agedBy(t, age, seed)).toEqual(agedBy(t, age, seed));
        expect(joints.length).toBeLessThan(t.joints.length);
        expect(top).toBeLessThanOrEqual(t.top);
        joints.forEach((j, i) => {
          // (A trunk's fallen top has a foot of its own.)
          if (!i || (isDead(age) && j.parent < 0)) return expect(j.parent).toBe(-1);
          expect(j.parent).toBeLessThan(i);
          expect(joints[j.parent]!.main === i || joints[j.parent]!.sides.includes(i)).toBe(true);
          if (j.broke) expect([j.main, j.sides.length, j.bare]).toEqual([-1, 0, true]);
        });
      }
  });
  it('ancient: vaster and far thicker than the old, some of its crown dead wood, most of it in leaf', () => {
    const [old, vast] = [genesAt(BROAD.genes, OLD), genesAt(BROAD.genes, ANCIENT)];
    expect(vast.tall).toBeGreaterThan(old.tall);
    expect(vast.foot).toBeGreaterThan(1.4 * old.foot);
    expect(genesAt(BROAD.genes, ANCIENT, 1, 24).tall).toBe(24);
    for (let seed = 1; seed <= 12; seed++) {
      const { joints } = agedBy(t, ANCIENT, seed), bare = joints.filter((j) => j.main < 0 && j.bare).length / joints.filter((j) => j.main < 0).length;
      expect(bare).toBeGreaterThan(0.01);
      expect(bare).toBeLessThan(0.35);
    }
  });
  it('dead: not a leaf on it at any time of the year, from a whole skeleton to a pole', () => {
    const left = Array.from({ length: 24 }, (_, seed) => agedBy(t, DEAD, seed).joints);
    for (const joints of left) expect(joints.every((j) => j.bare)).toBe(true);
    const many = left.map((j) => j.length / t.joints.length);
    expect(Math.max(...many)).toBeGreaterThan(0.45);
    expect(Math.min(...many)).toBeLessThan(0.12);
    for (const age of [DEAD, RELIC]) {
      const { tree } = makeGrown(BROAD, 1, age);
      for (const data of [tree.full, tree.mid]) for (let i = 9; i < data.length; i += STRIDE) if (LEAVES.includes(Math.round(data[i]!))) throw new Error('a leaf on a dead tree');
      for (const when of [0, 0.25, 0.5, 0.75]) expect(lookOf(BROAD, when, age).leaves).toBe(0);
    }
    // (The ancient dead as thick as the ancient.)
    expect(genesAt(BROAD.genes, RELIC)).toEqual(genesAt(BROAD.genes, ANCIENT));
  });
  it('dead: whole at first, then its trunk snapped, split or fallen, a stump in the end; never a thin shoot standing on a thick broken trunk', () => {
    expect([fateOf(0.1, 0.5), fateOf(0.95, 0.5)]).toEqual(['whole', 'stump']);
    expect(new Set(Array.from({ length: 50 }, (_, i) => fateOf(0.5, i / 50)))).toEqual(new Set(['snapped', 'hanging', 'split', 'fallen']));
    let [lie, broken, split, bear] = [0, 0, 0, 0];
    for (let seed = 0; seed < 60; seed++) {
      const d = agedBy(t, seed % 2 ? DEAD : RELIC, seed), { joints, cuts = [] } = d, foot = joints[0]!.r;
      // (What goes on from a thick joint of it, together, near as thick as it.)
      for (let i = 0; i >= 0 && joints[i]!.main >= 0; i = joints[i]!.main) if (i && joints[i]!.r > 0.4 * foot) expect([joints[i]!.main, ...joints[i]!.sides].reduce((s, k) => s + joints[k]!.r ** 2.35, 0) ** (1 / 2.35), `seed ${seed}`).toBeGreaterThan(0.55 * joints[i]!.r);
      if (d.lies) lie++;
      if (cuts.some((c) => c.across)) split++;
      else if (cuts.length) broken++;
      if (d.perch) bear++;
      if (d.perch) expect(d.perch[1]).toBeLessThan(3.2);
      // (What lies of it lies on the ground, not in it.)
      for (const j of joints) expect(j.p[1]).toBeGreaterThanOrEqual(-0.01);
      if (d.end) expect(d.end[1]).toBeLessThan(1);
    }
    for (const n of [lie, broken, split, bear]) expect(n).toBeGreaterThan(3);
  });
  it('a break takes what is past it, and only near it; a cleft opens upwards', () => {
    const snap = cutter({ p: [0, 5, 0], way: [0, 1, 0], r: 0.4, seed: 3, rough: 1 }).at;
    expect(snap([0, 4, 0])).toBeLessThan(0);
    expect(snap([0, 5.9, 0])).toBeGreaterThan(0);
    expect(snap([2, 5.5, 0])).toBe(-Infinity);
    const cleft = cutter({ p: [0, 2, 0], way: [0, 1, 0], r: 0.4, seed: 3, rough: 1, across: [1, 0, 0], open: 0.2 }).at;
    expect(cleft([0, 1, 0])).toBeLessThan(0);
    expect(cleft([0, 5, 0])).toBeGreaterThan(0);
    expect(cleft([1.2, 5, 0])).toBeLessThan(0);
  });
  it('leaves nothing hanging in the air (the owner saw "flying roots"): each piece of its wood touches the ground or another', { timeout: 120000 }, () => {
    for (const place of ['mild', 'dry'] as const)
      for (let seed = 0; seed < 5; seed++)
        for (const age of [DEAD, RELIC]) {
          const { tree } = makeGrown(speciesOf(seed, CLIMATES[place]), seed, age);
          for (const data of [tree.full, tree.mid]) expect(hanging(data), `${place} ${seed} ${age}`).toBe(0);
        }
  });
});

/** How many pieces of a tree's wood touch neither the ground nor the box of any other. */
function hanging(data: Float32Array): number {
  const on = new Map<string, string>(), root = (k: string): string => {
    let a = k;
    while (on.get(a) !== a) a = on.get(a)!;
    on.set(k, a);
    return a;
  };
  const key = (i: number) => `${data[i]!.toFixed(3)},${data[i + 1]!.toFixed(3)},${data[i + 2]!.toFixed(3)}`;
  for (let i = 0; i < data.length; i += 3 * STRIDE) {
    const mat = Math.round(data[i + 9]!);
    if (mat !== MAT.bark && mat !== MAT.torn) continue;
    const three = [0, 1, 2].map((k) => key(i + k * STRIDE));
    for (const k of three) if (!on.has(k)) on.set(k, k);
    for (const k of three.slice(1)) on.set(root(k), root(three[0]!));
  }
  const boxes = new Map<string, number[]>();
  for (const k of on.keys()) {
    const p = k.split(',').map(Number), b = boxes.get(root(k)) ?? [9e9, 9e9, 9e9, -9e9, -9e9, -9e9];
    boxes.set(root(k), b.map((v, q) => (q < 3 ? Math.min(v, p[q]!) : Math.max(v, p[q - 3]!))));
  }
  const all = [...boxes.values()], apart = (a: number[], b: number[]) => [0, 1, 2].some((q) => b[q]! > a[q + 3]! + 0.02 || b[q + 3]! < a[q]! - 0.02);
  return all.filter((a) => a[1]! > 0.12 && all.every((b) => b === a || apart(a, b))).length;
}

describe('several trunks from one foot (growth.ts stems)', () => {
  it('is one tree: so many trunks on its one foot (but any that came to nothing, a bare stick beside the others), one crown, within the triangles any tree may have', { timeout: 60000 }, () => {
    for (const stems of [2, 3, 4]) {
      const g = { ...BROAD.genes, stems }, t = grow(7919, g), one = grow(7919, BROAD.genes);
      const trunks = [t.joints[0]!.main, ...t.joints[0]!.sides];
      expect(trunks.length).toBeLessThanOrEqual(stems);
      expect(trunks.length).toBeGreaterThanOrEqual(Math.max(2, stems - 1));
      const under = (i: number): number => 1 + [t.joints[i]!.main, ...t.joints[i]!.sides].filter((k) => k >= 0).reduce((n, k) => n + under(k), 0);
      for (const i of trunks) expect(under(i) / t.joints.length).toBeGreaterThan(0.05);
      expect(faults(t, g)).toEqual([]);
      expect(t.top / one.top).toBeGreaterThan(0.8);
      const { tree } = makeGrown({ ...BROAD, genes: g }, 0, GROWN);
      expect(triangles(tree.full)).toBeLessThanOrEqual(LIMITS[GROWN][0]);
      expect(triangles(tree.mid)).toBeLessThanOrEqual(LIMITS[GROWN][1]);
      for (const age of [DEAD, RELIC]) for (let seed = 0; seed < 12; seed++) expect(agedBy(t, age, seed).joints.length, `${age} ${seed}`).toBeGreaterThan(2);
    }
  });
  it('is rare in a wood, common where it is dry', () => {
    const share = (p: TreePlace) => Array.from({ length: 300 }, (_, i) => speciesOf(i, p)).filter((s) => s.genes.stems > 1).length / 300;
    expect(share(CLIMATES.mild)).toBeLessThan(0.15);
    expect(share(CLIMATES.dry)).toBeGreaterThan(0.25);
  });
});

describe('every kind of tree (docs/seeded-trees-plan/08-every-kind-of-tree.md)', () => {
  const many = (place: ClimateName, n = 300) => Array.from({ length: n }, (_, i) => speciesOf(i, CLIMATES[place]));
  const share = (place: ClimateName, of: (s: Species) => unknown) => many(place).filter(of).length / 300;
  const first = (place: ClimateName, of: (s: Species) => unknown): Species => many(place).find(of)!;
  const KINDS: [string, Species][] = [
    ['a spire of needles', first('cold', (s) => s.form === 'spire' && s.matter.leaf.needles?.make === 'comb')],
    ['a larch', first('cold', (s) => s.matter.leaf.needles?.make === 'knot')],
    ['a pine', first('meadow', (s) => s.matter.leaf.needles?.make === 'tuft')],
    ['a feather palm', first('wet', (s) => s.matter.frond?.make === 'feather')],
    ['a fan palm', first('dry', (s) => s.matter.frond?.make === 'fan')],
    ['a tree fern', first('wet', (s) => s.matter.frond?.make === 'lace')],
    ['a forked one', first('dry', (s) => s.matter.frond?.make === 'sword')],
    ['a bottle', first('dry', (s) => s.genes.bottle)],
    ['one on props', first('wet', (s) => s.genes.stilts)],
    ['one with planks', first('wet', (s) => s.genes.planks)],
  ];

  it('each where it grows on the Earth: spires in the cold, palms and bottles never where it freezes, ferns in the wet, planks under a jungle', () => {
    const needles = (s: Species) => s.matter.leaf.needles;
    expect(share('cold', needles)).toBeGreaterThan(0.7);
    expect(share('mild', needles)).toBeLessThan(0.35);
    expect(share('wet', needles)).toBeLessThan(0.08);
    for (const place of ['cold', 'mild', 'meadow'] as const) expect(share(place, (s) => s.matter.frond || s.genes.bottle || s.genes.stilts || s.genes.planks), place).toBe(0);
    expect(share('wet', (s) => s.form === 'palm')).toBeGreaterThan(0.06);
    expect(share('wet', (s) => s.form === 'fern')).toBeGreaterThan(0.02);
    expect(share('dry', (s) => s.form === 'fern')).toBe(0);
    expect(share('dry', (s) => s.genes.bottle)).toBeGreaterThan(0.04);
    expect(share('wet', (s) => s.genes.bottle)).toBe(0);
    expect(share('wet', (s) => s.genes.planks)).toBeGreaterThan(0.2);
    expect(share('dry', (s) => s.genes.planks)).toBe(0);
  });
  it('good at each of its ages, within its triangles, its wood all held; dead, without a leaf', { timeout: 240000 }, () => {
    for (const [what, s] of KINDS) {
      expect(s, what).toBeDefined();
      for (const age of [YOUNG, HALF, GROWN, OLD, ANCIENT, DEAD, RELIC]) {
        const { tree, facts } = makeGrown(s, 0, age), said = `${what}, ${age}: ${facts.wrong.join('; ')}`;
        if (!isDead(age)) expect(facts.wrong.length, said).toBeLessThan(facts.tries);
        expect(triangles(tree.full), said).toBeLessThanOrEqual(LIMITS[age]![0]);
        expect(triangles(tree.mid), said).toBeLessThanOrEqual(LIMITS[age]![1]);
        expect(triangles(tree.mid), said).toBeLessThan(triangles(tree.full));
        for (const v of tree.full) if (!Number.isFinite(v)) throw new Error(`${said}: a point that is nowhere`);
        expect(matsOf(tree).some((m) => m === MAT.spray || m === MAT.plume), said).toBe(!isDead(age));
      }
    }
  });
  it('a spire: one straight stem to its top, its boughs in rings, shorter the higher; its dead leader gone or not, never two', () => {
    const s = KINDS[0]![1], g = genesAt(s.genes, GROWN);
    if (s.build.as !== 'spire') throw new Error('not a spire');
    const t = growSpire(5, g, s.build.spire), stem = t.joints.filter((j) => j.order === 0);
    expect(spireFaults(t, g)).toEqual([]);
    for (const j of stem) expect(Math.hypot(j.p[0], j.p[2])).toBeLessThan(0.06 * g.tall);
    const reach = (from: number, to: number) => Math.max(0, ...t.joints.filter((j) => j.order === 1 && j.p[1] >= from * t.top && j.p[1] < to * t.top).map((j) => Math.hypot(j.p[0], j.p[2])));
    expect(reach(0.8, 1)).toBeLessThan(0.6 * reach(0.2, 0.5));
  });
  it('a palm: leaves before a stem, then a stem no thicker with age, one tuft on each; a forked one, more tufts at each age', () => {
    const palm = KINDS[3]![1], forked = KINDS[6]![1];
    const at = (s: Species, age: number) => tuftAt(s.genes, s.matter.frond!, (s.build as { plume: Plume }).plume, (s.build as { forked: Forked }).forked, age);
    const [young, grown, old] = [YOUNG, GROWN, OLD].map((age) => at(palm, age)) as [ReturnType<typeof at>, ReturnType<typeof at>, ReturnType<typeof at>];
    expect(young.genes.tall).toBeLessThan(0.1 * grown.genes.tall);
    expect(young.frond.long).toBeGreaterThan(0.5 * grown.frond.long);
    expect(old.genes.foot).toBe(grown.genes.foot);
    const t = growPlume(3, grown.genes, grown.plume);
    expect(t.joints.filter((j) => j.head).length).toBe(Math.max(1, Math.round(grown.genes.stems)));
    expect(plumeFaults(t, grown.genes)).toEqual([]);
    const tufts = [YOUNG, GROWN, OLD].map((age) => { const a = at(forked, age); return growForked(3, a.genes, a.forked).joints.filter((j) => j.head).length; });
    expect(tufts[0]).toBe(1);
    expect(tufts[1]).toBeGreaterThan(tufts[0]!);
    expect(tufts[2]).toBeGreaterThan(tufts[1]!);
  });
  it('a bottle: its trunk several times as thick as another its height, its limbs not', () => {
    const g = KINDS[7]![1].genes, full = grow(3, g), slim = grow(3, { ...g, bottle: 0 }), at = (t: typeof full) => t.joints.filter((j) => j.order === 0 && j.p[1] < 0.5 * t.base).at(-1)!.r;
    expect(at(full)).toBeGreaterThan(2.5 * at(slim));
    const tips = (t: typeof full) => t.joints.filter((j) => j.main < 0).map((j) => j.r).sort((a, b) => a - b)[0]!;
    expect(tips(full)).toBeLessThan(2 * tips(slim));
  });
  it('props and planks reach well under the ground, for a slope', () => {
    for (const [, s] of KINDS.slice(8)) {
      const { tree } = makeGrown(s, 0, GROWN);
      let low = 0;
      for (let i = 1; i < tree.full.length; i += STRIDE) low = Math.min(low, tree.full[i]!);
      expect(low).toBeLessThan(-0.8);
    }
  });
  it('a pine is named a needlewood, never a broadwood', () => {
    const pine = KINDS[2]![1];
    expect(namesOf([{ ...pine, form: 'broad' }, BROAD], 3).map((n) => n.plain.split(' ').at(-1))).toEqual(['needlewood', 'broadwood']);
  });
  it('ferns and palms of a close wood stand under it more than in its roof', () => {
    const ways = (k: number) => KINDS[k]![1].ways;
    expect(ways(5).roof).toBeLessThan(0.2);
    expect(ways(0).roof).toBe(1);
  });
});

describe('how trees stand, the new rule (src/tuner/trees/stands.ts; docs/seeded-trees-plan/07)', () => {
  const side = ACROSS * 5;
  const of = (place: ClimateName, set: number, spot: number) => {
    const p = CLIMATES[place], all = Array.from({ length: 12 }, (_, i) => speciesOf(i + 12 * set, p)), cover = coverFor(p), parts = castOf(all, cover);
    const ask: PatchAsk = { cover, share: standingShare(EARTH, p, true), spot, world: 0, giants: parts.some((c) => c.giant), cast: parts.map((c) => ({ share: c.share, reach: all[c.nth]!.genes.wide / 2, ...all[c.nth]!.ways })), ...eldersOf(EARTH, p, cover), rule: 'new' };
    return { ask, stands: standsOf(ask) };
  };
  const mean = (place: ClimateName) => {
    const all = [0, 1, 2].flatMap((set) => [0, 1, 2, 3].map((spot) => measuresOf(of(place, set, spot).stands, side)));
    return (f: (m: (typeof all)[number]) => number) => all.reduce((s, m) => s + f(m), 0) / all.length;
  };
  it('is the same wood whoever asks', () => {
    const { ask, stands } = of('mild', 0, 0);
    expect(standsOf(ask)).toEqual(stands);
  });
  // (Measured in real old beech and mixed woods: all trees 0.94 to 1.2, the roof's 1.1 to 1.34, those under it 0.6 to 0.9; a savanna's clumped.)
  it("stands as measured woods do: its roof a little even, what is under it in clumps, a savanna's trees too", () => {
    const wood = mean('mild'), open = mean('dry');
    expect(wood((m) => m.R)).toBeGreaterThan(1);
    expect(wood((m) => m.R)).toBeLessThan(1.22);
    expect(wood((m) => m.roofR)).toBeLessThan(1.36);
    expect(wood((m) => m.underR)).toBeLessThan(0.95);
    expect(wood((m) => m.many)).toBeGreaterThan(180);
    expect(wood((m) => m.many)).toBeLessThan(340);
    expect(wood((m) => m.under)).toBeGreaterThan(60);
    expect(wood((m) => m.kin)).toBeGreaterThan(wood((m) => m.chance) + 3);
    expect(open((m) => m.R)).toBeLessThan(0.95);
    expect(open((m) => m.many)).toBeGreaterThan(40);
    expect(open((m) => m.many)).toBeLessThan(100);
  });
  it('never stands one crown mostly inside another of its storey (the owner: "they load one onto another fully")', () => {
    for (const place of ['mild', 'dry', 'wet', 'cold'] as const) for (const spot of [0, 1, 2]) expect(measuresOf(of(place, 0, spot).stands, side).stacked, place).toBeLessThan(1);
  });
  it('has every species in every age', () => {
    const seen = new Set<string>(), { ask } = of('mild', 0, 0);
    for (let spot = 0; spot < 60; spot++) for (const s of standsOf({ ...ask, spot })) seen.add(`${s.who} ${s.age}`);
    for (let who = 0; who < 3; who++) for (const age of [YOUNG, HALF, GROWN, OLD, ANCIENT, DEAD, RELIC]) expect(seen.has(`${who} ${age}`), `${who} ${age}`).toBe(true);
  });
  it('now and then a young tree on a dead one, right after it', () => {
    let on = 0;
    for (let spot = 0; spot < 8; spot++) of('mild', 0, spot).stands.forEach((s, i, all) => {
      if (!s.on) return;
      on++;
      expect(isDead(all[i - 1]!.age)).toBe(true);
      expect(s.at).toEqual(all[i - 1]!.at);
      expect(s.age).toBe(YOUNG);
    });
    expect(on).toBeGreaterThan(8);
  });
  it('measures: a grid is even, chance is 1, a crown laps another by how near it is', () => {
    const one = (x: number, z: number): Stands => ({ who: 0, age: GROWN, at: [x, z], size: 1, turn: 0, reach: 2 }), r = stream(5, 1);
    const grid = Array.from({ length: 900 }, (_, i) => one(((i % 30) - 14.5) * 8, (Math.floor(i / 30) - 14.5) * 8)), chance = Array.from({ length: 2000 }, () => one((r() - 0.5) * 240, (r() - 0.5) * 240));
    expect(measuresOf(grid, 240).R).toBeCloseTo(2, 1);
    expect(measuresOf(chance, 240).R).toBeGreaterThan(0.93);
    expect(measuresOf(chance, 240).R).toBeLessThan(1.07);
    expect([lapOf(5, 2, 8), lapOf(5, 2, 1)]).toEqual([0, 1]);
    expect(lapOf(5, 5, 4.04)).toBeCloseTo(0.5, 1);
  });
});

describe("the tree maker's ground (src/tuner/trees/lay.ts)", () => {
  it('is flat, hilly or a mountain side, the same numbers in the shader', () => {
    for (const [x, z] of [[0, 0], [40, -70], [-110, 15]] as const) expect(landAt('flat', x, z)).toBeCloseTo(0, 9);
    for (const land of ['hills', 'steep'] as const) expect(landAt(land, 0, 0)).toBeCloseTo(0, 9);
    const steepest = (land: Land) => Math.max(...Array.from({ length: 900 }, (_, i) => Math.hypot(...slopeAt(land, (i % 30) * 8 - 120, Math.floor(i / 30) * 8 - 120))));
    expect(steepest('hills')).toBeGreaterThan(0.2);
    expect(steepest('steep')).toBeGreaterThan(0.4);
    expect(steepest('steep')).toBeLessThan(1);
    for (const n of ['0.052', '0.021', '0.6', '4.4', '0.071', '0.033', '2.6', '27.0', '0.0094', '0.0126']) expect(LAND_GLSL).toContain(n);
    expect(Object.keys(LANDS)).toEqual(['flat', 'hills', 'steep']);
  });
  it('a fallen trunk lies along it, its far end on the ground or over a hump; a standing tree meets the slope at its foot', () => {
    for (const land of ['hills', 'steep'] as const)
      for (let k = 0; k < 40; k++) {
        const [x, z] = [(k * 37) % 200 - 100, (k * 53) % 200 - 100], end = [9 * Math.cos(k), 9 * Math.sin(k)] as const, [a, b] = leanOf(land, x, z, end);
        const over = landAt(land, x, z) + a * end[0] + b * end[1] - landAt(land, x + end[0], z + end[1]);
        expect(over).toBeGreaterThan(-0.01);
        expect(over).toBeLessThan(2.5);
        expect(leanOf(land, x, z)).toEqual(slopeAt(land, x, z));
      }
  });
  it('is met where the eye looks', () => {
    const at = metAt('hills', [0, 30, 0], [0.6, -0.8, 0])!;
    expect(30 - (0.8 / 0.6) * at[0]).toBeCloseTo(landAt('hills', ...at), 1);
    expect(metAt('flat', [0, 2, 0], [0, 1, 0])).toBe(null);
  });
  it("moves the grown trees' program alone, not the flora's", () => {
    expect(GROWN_SOURCES()[0]).toContain('shadowOn(q, u_sunWorld)');
    expect(GROWN_SOURCES()[0]).toContain('q.y += dot(u_lean, q.xz - u_offset.xz)');
    expect(FLORA_SOURCES()[0]).not.toContain('u_lean');
  });
});

describe("a species' bark, from its place and its world (src/tuner/trees/bark.ts)", () => {
  const kinds = (p: TreePlace, w: TreeWorld = EARTH) => {
    const many: Partial<Record<BarkKind, number>> = {};
    for (let i = 0; i < 400; i++) {
      const { kind } = barkOf(p, markOf(w, p), stream(i, 19));
      many[kind] = (many[kind] ?? 0) + 1 / 400;
    }
    return (k: BarkKind) => many[k] ?? 0;
  };
  it('cork where it burns, paper in the cold, smooth or shedding where it is warm and wet, plates where it is dry', () => {
    expect(kinds(CLIMATES.dry, { ...EARTH, oxygen: 0.28 })('corky')).toBeGreaterThan(0.5);
    expect(kinds(CLIMATES.dry)('corky')).toBeLessThan(0.2);
    expect(kinds(CLIMATES.cold)('paper')).toBeGreaterThan(2 * kinds(CLIMATES.wet)('paper'));
    expect(kinds(CLIMATES.wet)('smooth') + kinds(CLIMATES.wet)('shedding')).toBeGreaterThan(0.55);
    expect(kinds(CLIMATES.dry)('plated')).toBeGreaterThan(1.5 * kinds(CLIMATES.wet)('plated'));
    for (const k of ['ridged', 'plated', 'paper', 'shedding', 'smooth'] as const) expect(kinds(CLIMATES.mild)(k), k).toBeGreaterThan(0.02);
  });
  it('is smoother on the young, deeper on the ancient, weathered on the dead; its numbers all sound', () => {
    for (let i = 0; i < 60; i++) {
      const b = barkOf(CLIMATES.mild, markOf(EARTH, CLIMATES.mild), stream(i, 19));
      expect(barkAt(b, 0).furrow).toBeLessThanOrEqual(b.furrow);
      expect(barkAt(b, ANCIENT).furrow).toBeGreaterThanOrEqual(b.furrow);
      for (const age of [YOUNG, HALF, GROWN, OLD, ANCIENT, DEAD, RELIC]) {
        const n = barkNumbers(barkAt(b, age));
        expect(n).toHaveLength(12);
        for (const v of [...n, ...barkAt(b, age).col]) expect(v >= 0 && Number.isFinite(v)).toBe(true);
        for (const share of [n[0]!, n[3]!, n[7]!, n[8]!, n[9]!]) expect(share).toBeLessThanOrEqual(1);
      }
    }
  });
  it('nothing of a grown tree is taken from the hand-made ones: no colour, no bark of theirs', async () => {
    const { readFileSync } = await import('node:fs');
    for (const file of ['species', 'bark', 'pigment', 'foliage', 'ageing', 'growth', 'cast', 'patch']) {
      const text = readFileSync(new URL(`../src/tuner/trees/${file}.ts`, import.meta.url), 'utf8');
      expect(text, file).not.toMatch(/import \{[^}]*\} from '\.\/(make|kinds)\.ts'/);
    }
    // (An evergreen's end twigs are never seen bare: they are not drawn, its leaves have their triangles.)
    const shed = makeGrown({ ...BROAD, matter: { ...BROAD.matter, kept: false } }, 0, GROWN).tree, kept = makeGrown({ ...BROAD, matter: { ...BROAD.matter, kept: true } }, 0, GROWN).tree;
    expect(matsOf(shed)).toEqual([MAT.twig, MAT.spray, MAT.bark].sort());
    expect(matsOf(kept)).toEqual([MAT.spray, MAT.bark].sort());
    expect(GROWN_SOURCES()[1]).toContain(`if (mat == ${MAT.bark}) { foliage = 0.0; return grownBark(at, colour, sun, n); }`);
    expect(FLORA_SOURCES()[1]).not.toContain('grownBark');
  });
});
