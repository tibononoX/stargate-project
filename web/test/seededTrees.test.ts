// Trees grown from a seed (src/tuner/trees/growth.ts, species.ts, grownMesh.ts; docs/SEEDED_TREES_PLAN.md): the same for the same seed, near what their
// species asks, sound, and never over their triangles, whatever their numbers.
import { describe, expect, it } from 'vitest';
import { faults, grow, outlineAt, stepOf, type Genes } from '../src/tuner/trees/growth.ts';
import { LIMITS } from '../src/tuner/trees/grownMesh.ts';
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
        const s: Species = { ...(LIKE.oak as Species), genes: { ...LIKE.oak.genes, ...genes }, matter: { ...(LIKE.oak as Species).matter, thick: 40 } };
        const { tree } = makeGrown(s, 0, age);
        expect(triangles(tree.full), JSON.stringify({ genes, age })).toBeLessThanOrEqual(LIMITS[age]![0]);
        expect(triangles(tree.mid), JSON.stringify({ genes, age })).toBeLessThanOrEqual(LIMITS[age]![1]);
        for (const v of tree.full) if (!Number.isFinite(v)) throw new Error(`not a number: ${JSON.stringify({ genes, age })}`);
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
      else expect(mat).toBe(m);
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
    expect(mean('wet', (s) => s.matter.leafLong)).toBeGreaterThan(mean('dry', (s) => s.matter.leafLong));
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
