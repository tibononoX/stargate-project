// The land as it is drawn, looked up (src/tuner/camera/drawnLand.ts): what stands far off stands on the very piece drawn there, at its place in that piece's
// grid, whatever the eye's height, over the edges and the corners of the cube too.
import { describe, expect, it } from 'vitest';
import { blockOn, drawnGlsl, markPiece, pieceAt, pieceCode, WINDOW, windowAt, windowDepth } from '../src/tuner/camera/drawnLand.ts';
import { DETAIL_RANGES, PRESETS } from '../src/tuner/camera/detail.ts';
import { RADIUS } from '../src/tuner/camera/globe.ts';
import { faceWay, wayFace, type V3 } from '../src/tuner/camera/globeMap.ts';
import { across, apartOf, childOf, FINE, GRID, LEAF, nearer, nearest, nodeSide, rangesOf, selected, type Drawn } from '../src/tuner/camera/quadtree.ts';
import { BORDER, SIDE } from '../src/tuner/camera/terrain.ts';
import { COLS, PATCHES } from '../src/tuner/camera/terrainGlsl.ts';
import { BLOCK, latticeOf, wayOfCell } from '../src/tuner/camera/treePlaces.ts';
import { TREE_SEEN_GLSL } from '../src/tuner/camera/treePlacesGlsl.ts';

/** The eye so high (m) over a place of a face, what is drawn round it, and its windows. */
function over(face: number, s: number, t: number, high: number) {
  const up = faceWay(face, s, t);
  const eye = up.map((c) => c * (RADIUS + high)) as unknown as V3;
  const drawn = selected(eye, RADIUS, 0, rangesOf(RADIUS));
  const depth = windowDepth(RADIUS);
  const windows = new Map<number, { base: [number, number]; map: Uint32Array }>();
  for (let f = 0; f < 6; f++) {
    const base = windowAt(eye, f, depth);
    if (base) windows.set(f, { base, map: new Uint32Array(WINDOW * WINDOW) });
  }
  drawn.forEach(({ node, quarters }, slot) => {
    const w = windows.get(node.face);
    if (w) markPiece(w.map, w.base, depth, node, quarters, pieceCode(slot % PATCHES, node.depth, 1));
  });
  return { up, depth, drawn, windows };
}
/** The piece drawn at a place of a face: the one whose quarter there is its own. */
const pieceOf = (drawn: readonly Drawn[], face: number, s: number, t: number) =>
  drawn.findIndex(({ node: n, quarters }) => {
    const [a, b] = [s * across(n.depth) - n.i, t * across(n.depth) - n.j];
    return n.face === face && a >= 0 && a < 1 && b >= 0 && b < 1 && (quarters & (1 << ((a >= 0.5 ? 1 : 0) + (b >= 0.5 ? 2 : 0)))) > 0;
  });

describe('the land as it is drawn, looked up', () => {
  it('looks up the pieces too coarse to hold the land as it is, and those alone', () => {
    const d = windowDepth(RADIUS);
    expect(nodeSide(d, RADIUS) / GRID).toBeLessThan(10);
    expect(nodeSide(d - 1, RADIUS) / GRID).toBeGreaterThan(10);
    expect(d).toBeLessThan(LEAF);
    // (As far as trees are drawn at their farthest, wherever on its face: a square is half as wide by a corner of the cube.)
    expect((WINDOW / 2) * nodeSide(d, RADIUS) * 0.45).toBeGreaterThan(DETAIL_RANGES.trees[1] * 1000);
  });

  it('finds the very piece drawn at any place round the eye, and where that is in its grid: in the middle of a face, by an edge, by a corner', () => {
    const places: readonly (readonly [number, number, number, number])[] = [[0, 0.5, 0.5, 300], [2, 0.31, 0.77, 5000], [4, 0.9996, 0.4, 1200], [1, 0.0004, 0.9995, 2500], [5, 0.5, 0.0002, 60]];
    for (const [face, s, t, high] of places) {
      const { up, depth, drawn, windows } = over(face, s, t, high);
      expect(windows.size, `${face}`).toBeGreaterThan(0);
      let [found, finer, faces] = [0, 0, new Set<number>()];
      for (let k = 0; k < 1500; k++) {
        // (Round the eye to 12 km.)
        const [far, a] = [(12_000 * Math.sqrt(k / 1500)) / RADIUS, k * 2.4];
        const side: V3 = Math.abs(up[1]) < 0.9 ? [up[2], 0, -up[0]] : [0, -up[2], up[1]];
        const n = Math.hypot(...side);
        const e = side.map((c) => c / n) as unknown as V3;
        const g: V3 = [up[1] * e[2] - up[2] * e[1], up[2] * e[0] - up[0] * e[2], up[0] * e[1] - up[1] * e[0]];
        const d = up.map((c, i) => c + far * (Math.cos(a) * e[i]! + Math.sin(a) * g[i]!)) as unknown as V3;
        const [f, u, v] = wayFace(d);
        const w = windows.get(f)!;
        const own = pieceOf(drawn, f, u, v);
        expect(own).toBeGreaterThanOrEqual(0);
        const { node } = drawn[own]!;
        const [x, y] = [u * across(depth) - w.base[0], v * across(depth) - w.base[1]];
        const at = pieceAt(w.map, w.base, depth, x, y);
        if (node.depth >= depth) {
          // (Too fine: the land as it is.)
          expect(at).toBeNull();
          finer++;
          continue;
        }
        expect(at && [at.slot, at.depth]).toEqual([own % PATCHES, node.depth]);
        expect(at!.a).toBeCloseTo((u * across(node.depth) - node.i) * GRID, 4);
        expect(at!.b).toBeCloseTo((v * across(node.depth) - node.j) * GRID, 4);
        found++;
        faces.add(f);
      }
      expect(found).toBeGreaterThan(700);
      if (high < 1000) expect(finer).toBeGreaterThan(5);
      // (By an edge or a corner, on the faces across it as well.)
      if (Math.min(s, t, 1 - s, 1 - t) < 0.01) expect(faces.size).toBeGreaterThan(1);
    }
  });

  it("has no window where the eye is far from a face, nor writes a piece out of it", () => {
    const depth = windowDepth(RADIUS);
    const up = faceWay(0, 0.5, 0.5);
    expect([0, 1, 2, 3, 4, 5].filter((f) => windowAt(up, f, depth))).toEqual([0]);
    const map = new Uint32Array(WINDOW * WINDOW);
    expect(markPiece(map, [1000, 1000], depth, { face: 0, depth: depth - 1, i: 10, j: 10 }, 15, 7)).toBe(false);
    expect(map.every((v) => v === 0)).toBe(true);
    // (A piece wider than the window fills it.)
    expect(markPiece(map, [1000, 1000], depth, { face: 0, depth: 0, i: 0, j: 0 }, 15, 7)).toBe(true);
    expect(map.every((v) => v === 7)).toBe(true);
  });

  it("puts a block of the woods in its window by six numbers, to the centimetre", () => {
    for (const [face, s, t] of [[0, 0.5, 0.5], [3, 0.02, 0.93], [4, 0.7, 0.2]] as const) {
      const depth = windowDepth(RADIUS);
      const way = faceWay(face, s, t);
      const [, i, j] = latticeOf(way);
      const [bi, bj] = [Math.floor(i / BLOCK), Math.floor(j / BLOCK)];
      const base = windowAt(way, face, depth)!;
      const on = blockOn(bi, bj, base, depth, 2);
      expect(on[3]).toBe(2);
      for (const [p, q] of [[0, 0], [-1, 1], [0.37, -0.81], [1, 1]] as const) {
        const [, u, v] = wayFace(wayOfCell(face, (bi + (p + 1) / 2) * BLOCK, (bj + (q + 1) / 2) * BLOCK));
        expect((on[0]! + p * (on[1]! + p * on[2]!) - (u * across(depth) - base[0])) * nodeSide(depth, RADIUS)).toBeCloseTo(0, 1);
        expect((on[4]! + q * (on[5]! + q * on[6]!) - (v * across(depth) - base[1])) * nodeSide(depth, RADIUS)).toBeCloseTo(0, 1);
      }
    }
  });

  it('has them begin as far off as its first piece looked up is, whatever the detail the land is drawn in, its points no farther apart than told', () => {
    const depth = windowDepth(RADIUS);
    // (In a face's middle, and by a corner of the cube, where its pieces have room for a share of their distances alone: quadtree.ts shareFor.)
    for (const { K, finest, morph } of Object.values(PRESETS))
      for (const [share, s, t] of [[1, 0.5, 0.5], [0.66, 0.02, 0.4], [0.43, 0.001, 0.999]] as const) {
        const lod = nearer({ K, finest, morph }, share);
        const ranges = rangesOf(RADIUS, lod);
        const eye = faceWay(2, s, t).map((c) => c * (RADIUS + 20)) as unknown as V3;
        let first = Infinity;
        for (const { node, quarters } of selected(eye, RADIUS, 0, ranges))
          for (let q = 0; q < 4; q++) {
            if (!(quarters & (1 << q)) || node.depth === LEAF) continue;
            const off = nearest(childOf(node, q), eye, RADIUS);
            if (node.depth < depth) first = Math.min(first, off);
            expect(nodeSide(node.depth, RADIUS) / GRID, `depth ${node.depth}, ${off} m`).toBeLessThanOrEqual(apartOf(lod) * off * (1 + 1e-9));
          }
        expect(first).toBeGreaterThanOrEqual(ranges.range[depth]!);
        expect(first).toBeLessThan(1.5 * ranges.range[depth]!);
      }
    // (Where a tree is wholly on the land as it is drawn.)
    expect(TREE_SEEN_GLSL).toContain('float from = u_range[u_windowDepth];');
    expect(TREE_SEEN_GLSL).toContain('smoothstep(0.5 * from, from, sqrt(off2))');
  });

  it("reads them as the terrain keeps them: its slots, its grid, its border", () => {
    const glsl = drawnGlsl(COLS);
    for (const n of [`slot % ${COLS}`, `* ${SIDE} + ${BORDER} + g`, `>= ${WINDOW}`, `u_range[${FINE + 1}]`]) expect(glsl, n).toContain(n);
    const code = pieceCode(PATCHES - 1, LEAF, 0.5);
    expect([(code & 4095) - 1, (code >> 12) & 31, code >> 17]).toEqual([PATCHES - 1, LEAF, 128]);
  });
});
