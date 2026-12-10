// The forest's trees (src/tuner/trees/): their middle level, their impostor's grid of ways, and the fades between their levels.
import { describe, expect, it } from 'vitest';
import { FADE_OVER, FRAMES, LEVEL_AT, frameAt, levelsAt } from '../src/tuner/trees/glTrees.ts';
import { LEAVES, STRIDE, makeTree } from '../src/tuner/trees/make.ts';

const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;

describe("the impostor's pictures", () => {
  it('are each seen from a way over the ground, in a frame of its own (right, up, the way: square to each other)', () => {
    for (let j = 0; j < FRAMES; j++)
      for (let i = 0; i < FRAMES; i++) {
        const { way, right, up } = frameAt(i, j);
        expect(way[1]).toBeGreaterThanOrEqual(-1e-9);
        for (const v of [way, right, up]) expect(Math.hypot(...v)).toBeCloseTo(1, 6);
        expect(Math.abs(dot(way, right)) + Math.abs(dot(way, up)) + Math.abs(dot(right, up))).toBeLessThan(1e-6);
      }
  });

  it('go from straight overhead (the middle) to the horizon all round (the edges)', () => {
    const middle = (FRAMES - 1) / 2;
    if (Number.isInteger(middle)) expect(frameAt(middle, middle).way[1]).toBeCloseTo(1, 6);
    expect(frameAt(0, 0).way[1]).toBeCloseTo(0, 6);
    expect(frameAt(FRAMES - 1, 0).way[1]).toBeCloseTo(0, 6);
    expect(frameAt(0, FRAMES - 1).way[1]).toBeCloseTo(0, 6);
  });
});

/** How far nineteen leaves in twenty are from the nearest corner of wood, m (corners in cells of half a metre, looked for ring by ring). */
function farFromWood(data: Float32Array): number {
  const cell = 0.5;
  const wood = new Map<string, number[][]>();
  const leaves: number[][] = [];
  for (let i = 0; i < data.length; i += STRIDE) {
    const p = [data[i]!, data[i + 1]!, data[i + 2]!];
    if (LEAVES.includes(Math.round(data[i + 9]!))) leaves.push(p);
    else {
      const k = p.map((v) => Math.floor(v / cell)).join();
      wood.set(k, [...(wood.get(k) ?? []), p]);
    }
  }
  const nearest = (p: number[]) => {
    const [x, y, z] = p.map((v) => Math.floor(v / cell));
    let best = Infinity;
    for (let r = 0; r < 16 && best > (r - 1) * cell; r++)
      for (let a = -r; a <= r; a++)
        for (let b = -r; b <= r; b++)
          for (let c = -r; c <= r; c++) {
            if (Math.max(Math.abs(a), Math.abs(b), Math.abs(c)) !== r) continue;
            for (const q of wood.get([x! + a, y! + b, z! + c].join()) ?? []) best = Math.min(best, Math.hypot(p[0]! - q[0]!, p[1]! - q[1]!, p[2]! - q[2]!));
          }
    return best;
  };
  const far = leaves.filter((_, i) => i % 6 === 0).map(nearest).sort((a, b) => a - b);
  return far[Math.floor(far.length * 0.95)]!;
}

describe("a tree's middle level", () => {
  const tree = makeTree('spruce');
  const leaves = (data: Float32Array) => {
    let n = 0;
    for (let i = 0; i < data.length; i += STRIDE) if (LEAVES.includes(Math.round(data[i + 9]!))) n++;
    return n;
  };

  it('is the same tree, much lighter: fewer triangles, fewer leaves', () => {
    expect(tree.mid.length).toBeLessThan(tree.full.length * 0.4);
    expect(leaves(tree.mid)).toBeLessThan(leaves(tree.full) * 0.5);
    expect(leaves(tree.mid)).toBeGreaterThan(leaves(tree.full) * 0.3);
  });

  it("keeps every limb and bough that holds leaves: none float (the owner's, 2026-12-10)", () => {
    // How far most of its leaves are from the nearest wood, m: the middle level's as near as the full tree's. (The birch's: a broadleaf, its
    // thin limbs the ones the middle level once left out; the spruce's boughs.)
    for (const t of [tree, makeTree('birch')]) expect(farFromWood(t.mid)).toBeLessThan(farFromWood(t.full) * 1.25);
  });

  it('fits in the sphere its impostor is baked in', () => {
    for (const data of [tree.full, tree.mid])
      for (let i = 0; i < data.length; i += STRIDE)
        if (data[i + 1]! >= 0) expect(Math.hypot(data[i]! - tree.centre[0], data[i + 1]! - tree.centre[1], data[i + 2]! - tree.centre[2])).toBeLessThanOrEqual(tree.radius + 1e-4);
  });
});

describe('the levels by distance', () => {
  it('go from in full to the middle level to the impostor as the eye goes back', () => {
    expect(levelsAt(5).map((l) => l.level)).toEqual(['full']);
    expect(levelsAt(50).map((l) => l.level)).toEqual(['mid']);
    expect(levelsAt(500).map((l) => l.level)).toEqual(['impostor']);
  });

  it('fade into each other, sharing out the pixels: never doubled, never thinned, never a jump', () => {
    // (Checked with plain code, step by step; the worst of each expected once.)
    let [worstShare, worstSeam, worstStep] = [0, 0, 0];
    let last = levelsAt(0);
    for (let far = 0; far <= 120; far += 0.05) {
      const levels = levelsAt(far);
      // Between them they draw each pixel once.
      worstShare = Math.max(worstShare, Math.abs(levels.reduce((s, l) => s + (l.shown[1] - l.shown[0]), 0) - 1));
      if (levels.length === 2) worstSeam = Math.max(worstSeam, Math.abs(levels[0]!.shown[0] - levels[1]!.shown[1]));
      // A small step back moves a small share of them.
      if (levels.length === 2 && last.length === 2 && levels[0]!.level === last[0]!.level) worstStep = Math.max(worstStep, Math.abs(levels[0]!.shown[0] - last[0]!.shown[0]));
      last = levels;
    }
    expect(worstShare).toBeLessThan(1e-9);
    expect(worstSeam).toBeLessThan(1e-12);
    expect(worstStep).toBeLessThan(0.02);
  });

  it('change round the distances set for them, over the fades', () => {
    expect(levelsAt(LEVEL_AT.full - FADE_OVER.full / 2 - 0.01)).toHaveLength(1);
    expect(levelsAt(LEVEL_AT.full)).toHaveLength(2);
    expect(levelsAt(LEVEL_AT.mid)).toHaveLength(2);
    expect(levelsAt(LEVEL_AT.mid + FADE_OVER.mid / 2 + 0.01)).toHaveLength(1);
  });
});
