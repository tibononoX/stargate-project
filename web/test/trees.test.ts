// The forest's trees (src/tuner/trees/): their middle level and their impostor's grid of ways.
import { describe, expect, it } from 'vitest';
import { FRAMES, frameAt } from '../src/tuner/trees/glTrees.ts';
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

  it('fits in the sphere its impostor is baked in', () => {
    for (const data of [tree.full, tree.mid])
      for (let i = 0; i < data.length; i += STRIDE)
        if (data[i + 1]! >= 0) expect(Math.hypot(data[i]! - tree.centre[0], data[i + 1]! - tree.centre[1], data[i + 2]! - tree.centre[2])).toBeLessThanOrEqual(tree.radius + 1e-4);
  });
});
