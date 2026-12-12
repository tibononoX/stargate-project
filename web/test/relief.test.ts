// The relief laid on the jumper's surfaces (src/tuner/ships/relief.ts): outlines' areas, their insets, the strips of grooves.
import { describe, expect, it } from 'vitest';
import { area2, cells, inset, keepSide, plain, ribbon, triangles, type P2 } from '../src/tuner/ships/relief.ts';

const square: P2[] = [[0, 0], [2, 0], [2, 2], [0, 2]];

describe('relief', () => {
  it('measures an outline and cuts it into triangles that cover it', () => {
    expect(area2(square)).toBeCloseTo(8, 9);
    const L: P2[] = [[0, 0], [3, 0], [3, 1], [1, 1], [1, 3], [0, 3]];
    const tris = triangles(L);
    expect(tris.length).toBe(L.length - 2);
    const covered = tris.reduce((m, [a, b, c]) => m + Math.abs(area2([L[a]!, L[b]!, L[c]!])), 0);
    expect(covered).toBeCloseTo(Math.abs(area2(L)), 9);
  });

  it('drops the corners that change nothing of an outline, so that it can be cut into triangles', () => {
    // (Each corner twice, and one in the middle of each side, as an outline put together out of several has them.)
    const L: P2[] = [[0, 0], [3, 0], [3, 1], [1, 1], [1, 3], [0, 3]];
    const all = L.flatMap((p, i): P2[] => {
      const q = L[(i + 1) % L.length]!;
      return [p, [...p], [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2]];
    });
    expect(plain(all)).toEqual(L);
    expect(plain(L)).toEqual(L);
    expect(plain([...L].reverse())).toEqual([...L].reverse());
    // (A corner a hair off a straight side is one all the same.)
    expect(plain([[0, 0], [1, -0.001], [2, 0], [2, 2], [0, 2]]).length).toBe(5);
  });

  it('keeps the part of a polygon, or of a line, on one side of a line across it', () => {
    const corner = keepSide(square, ([x, y]) => 2 - x - y);
    expect(Math.abs(area2(corner)) / 2).toBeCloseTo(2, 9);
    expect(corner.every(([x, y]) => x + y <= 2 + 1e-9)).toBe(true);
    expect(keepSide(square, ([x]) => x - 3)).toEqual([]);
    expect(keepSide([[0, 0], [4, 0]], ([x]) => 1 - x)).toEqual([[0, 0], [1, 0]]);
    expect(keepSide([[0, 0], [4, 0]], ([x]) => -1 - x)).toEqual([]);
  });

  it('insets an outline by as much on every side, and outsets it the other way', () => {
    const inner = inset(square, 0.25);
    expect(inner).toEqual([[0.25, 0.25], [1.75, 0.25], [1.75, 1.75], [0.25, 1.75]].map((p) => p.map((v) => expect.closeTo(v, 9))));
    const outer = inset(square, -0.25);
    expect(Math.abs(area2(outer)) / 2).toBeCloseTo(2.5 * 2.5, 9);
  });

  it('closes up the loops a sharp corner with short edges by it would make, so no inset edge turns back', () => {
    // (A floor's edge meeting a steep side with short edges at the corner: the face's outline at its foot.)
    const outline: P2[] = [[-1.6, 0], [-1.2, 0], [1.2, 0], [1.555, 0], [1.587, 0.018], [1.607, 0.068], [1.625, 0.119], [1.66, 0.22], [1.7, 0.5], [1.7, 1.5], [-1.7, 1.5], [-1.7, 0.5]];
    const inner = inset(outline, 0.22);
    expect(inner.length).toBe(outline.length);
    for (let i = 0; i < outline.length; i++) {
      const [a, b] = [outline[i]!, outline[(i + 1) % outline.length]!];
      const [c, d] = [inner[i]!, inner[(i + 1) % inner.length]!];
      expect((d[0] - c[0]) * (b[0] - a[0]) + (d[1] - c[1]) * (b[1] - a[1])).toBeGreaterThanOrEqual(-1e-12);
    }
    // (Nothing of it comes nearer the floor than the inset.)
    for (const p of inner) expect(p[1]).toBeGreaterThan(0.22 - 1e-9);
  });

  it('cuts polygons side by side into squares on one grid, all of them and nothing more, the squares they fill whole', () => {
    const outline: P2[] = [[-0.13, 0.02], [0.31, 0.07], [0.35, 0.5], [0.05, 0.43]];
    const cut = cells(triangles(outline).map((t) => t.map((i) => outline[i]!)), 0.1);
    expect(cut.reduce((m, q) => m + Math.abs(area2(q)), 0)).toBeCloseTo(Math.abs(area2(outline)), 9);
    for (const q of cut)
      for (const k of [0, 1] as const) {
        const [lo, hi] = [Math.min(...q.map((p) => p[k])), Math.max(...q.map((p) => p[k]))];
        expect(Math.floor(lo / 0.1 + 1e-6)).toBe(Math.ceil(hi / 0.1 - 1e-6) - 1);
      }
    // (The line the two triangles share runs through this square: one piece all the same.)
    const within = cut.filter((q) => q.every(([a, b]) => a > 0.1 - 1e-9 && a < 0.2 + 1e-9 && b > 0.2 - 1e-9 && b < 0.3 + 1e-9));
    expect(within.length).toBe(1);
    expect(within[0]!.length).toBe(4);
  });

  it('lays a groove as strips along its line, as wide as asked', () => {
    const strips = ribbon([[0, 0], [1, 0], [1, 1]], 0.05);
    expect(strips.length).toBe(2);
    for (const q of strips) for (const p of q) expect(Math.min(Math.abs(p[1]), Math.abs(p[0] - 1))).toBeLessThan(0.05 + 1e-9);
  });
});
