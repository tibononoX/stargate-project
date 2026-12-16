// Trees grown from a seed (src/tuner/trees/growth.ts, species.ts, grownMesh.ts; docs/SEEDED_TREES_PLAN.md): the same for the same seed, near what their
// species asks, sound, and never over their triangles, whatever their numbers.
import { describe, expect, it } from 'vitest';
import { leafNumbers, leafOf, leafWays, sprayFor, type LeafPlace } from '../src/tuner/trees/foliage.ts';
import { FLORA_SOURCES, GROWN_SOURCES } from '../src/tuner/trees/glTrees.ts';
import { faults, grow, outlineAt, stepOf, stream, type Genes } from '../src/tuner/trees/growth.ts';
import { layWood, LIMITS } from '../src/tuner/trees/grownMesh.ts';
import { LEAVES, MAT, STRIDE } from '../src/tuner/trees/make.ts';
import { CLIMATES, footFor, genesAt, LIKE, makeGrown, speciesOf, type ClimateName, type Species } from '../src/tuner/trees/species.ts';

const triangles = (data: Float32Array) => data.length / STRIDE / 3;
const PLACES = Object.keys(CLIMATES) as ClimateName[];

describe('a tree grown from a seed', () => {
  it('is the same tree for the same seed and another for another', () => {
    const g = speciesOf(3, CLIMATES.mild).genes;
    expect(grow(5, g)).toEqual(grow(5, g));
    expect(grow(6, g).joints.length).not.toBe(grow(5, g).joints.length);
    expect(speciesOf(3, CLIMATES.mild)).toEqual(speciesOf(3, CLIMATES.mild));
    expect(speciesOf(4, CLIMATES.mild).genes).not.toEqual(g);
  });

  it('is one tree: each joint on the one before it, thinner the further out, no bough turned sharply on itself', () => {
    const { joints } = grow(7919, LIKE.oak.genes);
    const step = stepOf(LIKE.oak.genes);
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
        const { tree, facts } = makeGrown(s, 1, 1);
        all++;
        if (facts.tries === 1) first++;
        expect(facts.wrong.length, `${place} ${seed}: ${facts.wrong.join('; ')}`).toBeLessThan(facts.tries);
        expect(facts.tall).toBeGreaterThan(0.6 * s.genes.tall);
        expect(facts.tall).toBeLessThan(1.6 * s.genes.tall);
        expect(triangles(tree.full)).toBeLessThanOrEqual(LIMITS[1][0]);
        expect(triangles(tree.mid)).toBeLessThanOrEqual(LIMITS[1][1]);
      }
    expect(first / all).toBeGreaterThan(0.8);
  });

  it('never goes over its triangles, young, grown or old, nor when its numbers are absurd', { timeout: 120000 }, () => {
    const most: Partial<Genes>[] = [{}, { tall: 45, wide: 40, vigour: 4, years: 40, shed: 0 }, { tall: 40, foot: 2.5, wander: 0.8, crook: 0.5 }, { tall: 2, wide: 40 }, { tall: 45, wide: 1, foot: 0.03 }];
    for (const genes of most)
      for (const age of [0, 1, 2]) {
        const s: Species = { ...(LIKE.oak as Species), genes: { ...LIKE.oak.genes, ...genes }, matter: { ...(LIKE.oak as Species).matter, leaf: { ...LIKE.oak.matter.leaf, area: 40, long: genes.tall === 2 ? 0.01 : 0.1 } } };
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
    const { tree } = makeGrown(LIKE.oak as Species, 0, 1);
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
    const g = LIKE.oak.genes, t = grow(7919, g);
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
  it('is bare in winter in mild woods, keeps its leaves where it is always warm and wet', () => {
    for (let i = 0; i < 20; i++) {
      expect(speciesOf(i, CLIMATES.mild).year[3].leaves).toBe(0);
      expect(speciesOf(i, CLIMATES.wet).year[3].leaves).toBe(1);
    }
  });
  it('has a trunk as thick as its height asks, stouter in the open', () => {
    expect(2 * footFor(21.4, 0, false)).toBeCloseTo(0.3, 5);
    expect(footFor(12, 1, false)).toBeGreaterThan(2 * footFor(12, 0, false));
  });
  it('is slender and led by one stem when young, broader and stouter when old', () => {
    const g = LIKE.oak.genes, [young, old] = [genesAt(g, 0), genesAt(g, 2)];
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
