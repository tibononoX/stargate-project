// Play in 3D's forest (src/tuner/camera/forest.ts): which tree stands where, how big, how far apart; the far woods' firs told apart.
import { describe, expect, it } from 'vitest';
import { CROWN, PLANT, POOL, farPlantedOf, nameOf, plantedOf, scaleFor, treeFor } from '../src/tuner/camera/forest.ts';
import { KAWOOSH, KAWOOSH_MARGIN, THING } from '../src/tuner/camera/land.ts';
import { KINDS, type Kind } from '../src/tuner/camera/things.ts';
import { STRIDE, VARIANTS, makeTree } from '../src/tuner/trees/make.ts';

const thingsWith = (kind: Kind, places: number[][]) => {
  const things = Object.fromEntries(KINDS.map((k) => [k, new Float32Array(0)])) as Record<Kind, Float32Array>;
  things[kind] = new Float32Array(places.flatMap(([x, z]) => [x!, 0, z!, 6.5, 0.3, 1]));
  return things;
};

describe('the forest', () => {
  it('stands a spruce for a fir, a broadleaf for a leafy tree, any of its shapes, the same one at the same place every time', () => {
    const used = new Set<number>();
    for (let i = 0; i < 400; i++) {
      const [x, z] = [i * 7.3 - 400, i * 3.1 + 50];
      expect(nameOf(treeFor('fir', x, z))).toBe('spruce');
      expect(['oak', 'beech']).toContain(nameOf(treeFor('tree', x, z)));
      expect(['birch', 'beech']).toContain(nameOf(treeFor('tree2', x, z)));
      expect(treeFor('broadleaf', x, z)).toBe(treeFor('broadleaf', x, z));
      for (const kind of ['fir', 'tree', 'tree2'] as const) used.add(treeFor(kind, x, z));
    }
    // (Every tree of the pool, each of its shapes, stands somewhere.)
    expect(used.size).toBe(POOL.length);
    expect(POOL.length).toBe(4 * VARIANTS);
  });

  it('makes each tree from three quarters to six fifths of its own size, by the size the trial gave it', () => {
    expect(scaleFor(6.5 * 0.55, 6.5)).toBeCloseTo(0.75, 6);
    expect(scaleFor(6.5 * 1.35, 6.5)).toBeCloseTo(1.2, 6);
    expect(scaleFor(100, 6.5)).toBeCloseTo(1.2, 6);
  });

  it('thins the trial\'s woods (laid for slim trees) so broad crowns only just touch, none over the gate or in front of it', () => {
    // (A dense grid of leafy trees, a metre apart, round the gate.)
    const grid: number[][] = [];
    for (let x = -30; x <= 30; x += 1) for (let z = -30; z <= 30; z += 1) grid.push([x, z]);
    const planted = plantedOf(thingsWith('tree', grid));
    const trees: { x: number; z: number; reach: number }[] = [];
    for (let i = 0; i < planted.length; i += PLANT) trees.push({ x: planted[i]!, z: planted[i + 2]!, reach: CROWN[nameOf(planted[i + 6]!)] * planted[i + 3]! });
    expect(trees.length).toBeGreaterThan(4);
    expect(trees.length).toBeLessThan(grid.length / 20);
    let worst = Infinity;
    for (const a of trees) for (const b of trees) if (a !== b) worst = Math.min(worst, Math.hypot(a.x - b.x, a.z - b.z) / (a.reach + b.reach));
    expect(worst).toBeGreaterThan(0.69);
    // (In front of the gate, where the kawoosh comes out and 2 m more, no crown reaches.)
    const [wide, long] = [KAWOOSH.wide + KAWOOSH_MARGIN, KAWOOSH.long + KAWOOSH_MARGIN];
    for (const t of trees) expect(Math.abs(t.x) >= wide + t.reach || t.z >= long + t.reach || t.z <= -t.reach, `${t.x}, ${t.z}`).toBe(true);
  });

  it("tells the far woods' firs from their leafy trees (far.ts gives a fir's turn 100 more)", () => {
    const far = new Float32Array([10, 0, 20, 8.5, 1.2 + 100, 1, 30, 0, 40, 7, 2.5, 1]);
    const planted = farPlantedOf(far);
    expect(planted.length).toBe((far.length / THING) * PLANT);
    expect(nameOf(planted[6]!)).toBe('spruce');
    expect(planted[4]).toBeCloseTo(1.2, 5);
    expect(nameOf(planted[PLANT + 6]!)).not.toBe('spruce');
    expect(planted[PLANT + 4]).toBeCloseTo(2.5, 5);
  });

  it("knows how far its trees' crowns reach (make.ts's own, the spruce's and the birch's measured)", () => {
    for (const name of ['spruce', 'birch'] as const) {
      const t = makeTree(name);
      let reach = 0;
      for (let i = 0; i < t.full.length; i += STRIDE) reach = Math.max(reach, Math.hypot(t.full[i]!, t.full[i + 2]!));
      expect(CROWN[name] / reach).toBeGreaterThan(0.75);
      expect(CROWN[name] / reach).toBeLessThan(1.05);
    }
  });
});
