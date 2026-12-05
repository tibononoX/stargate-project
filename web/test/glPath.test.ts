// SVG paths as the graphics card draws them (lib/glPath.ts): flattened, filled by winding, stroked.
import { describe, expect, it } from 'vitest';
import { boundsOf, fans, flatten, lumOpacity, parseColor, strokes } from '../src/lib/glPath.ts';
import { circle, ellipse } from '../src/lib/shapes.ts';

/** Twice the signed area of a flat polygon (positive: clockwise on screen). */
const area = (p: number[]) => {
  let a = 0;
  for (let k = 0; k + 1 < p.length; k += 2) {
    const j = (k + 2) % p.length;
    a += p[k]! * p[j + 1]! - p[j]! * p[k + 1]!;
  }
  return a / 2;
};

describe('flatten', () => {
  it('keeps lines, absolute and relative, H and V, and closes subpaths', () => {
    const [a, b] = flatten('M0,0L10,0l0,10h-10Z M20,0 30,0 30,10');
    expect(a).toEqual({ points: [0, 0, 10, 0, 10, 10, 0, 10], closed: true });
    expect(b!.points).toEqual([20, 0, 30, 0, 30, 10]);
    expect(b!.closed).toBe(false);
  });

  it('cuts curves and arcs finely enough to stray under the tolerance, and they end where they should', () => {
    const [q] = flatten('M0,0Q50,-50 100,0', 0.2);
    expect(q!.points.slice(-2)).toEqual([100, 0]);
    // The parabola's top is at y = -25 (x = 50): the polygon comes within the tolerance of it.
    expect(Math.min(...q!.points.filter((_, k) => k % 2 === 1))).toBeLessThan(-24.8);
    // A flatter curve gets fewer points than a tight one.
    expect(flatten('M0,0Q50,-5 100,0')[0]!.points.length).toBeLessThan(q!.points.length);
    // A circle drawn as two arcs (shapes.ts) comes out round: its area that of the circle, its points on it.
    const [c] = flatten(circle(50, 50, 20), 0.02);
    expect(Math.abs(area(c!.points))).toBeCloseTo(Math.PI * 400, -1);
    for (let k = 0; k < c!.points.length; k += 2) expect(Math.hypot(c!.points[k]! - 50, c!.points[k + 1]! - 50)).toBeCloseTo(20, 1);
    const [e] = flatten(ellipse(0, 0, 30, 10), 0.05);
    // Even a tiny dot is round, not a diamond.
    expect(flatten(circle(0, 0, 1.4))[0]!.points.length / 2).toBeGreaterThanOrEqual(6);
    expect(boundsOf(e!.points)!.map((v) => Math.round(v))).toEqual([-30, -10, 30, 10]);
  });

  it('mirrors the last handle for S and T', () => {
    const [s] = flatten('M0,0C0,-10 10,-10 10,0S20,10 20,0');
    expect(s!.points.slice(-2)).toEqual([20, 0]);
    // The second half goes below the line, as the first went above it.
    expect(Math.max(...s!.points.filter((_, k) => k % 2 === 1))).toBeGreaterThan(5);
    const [t] = flatten('M0,0Q5,-10 10,0T20,0');
    expect(Math.max(...t!.points.filter((_, k) => k % 2 === 1))).toBeGreaterThan(3);
  });
});

describe('what is drawn', () => {
  it('fans each polygon from its first point', () => {
    const tri = fans(flatten('M0,0L10,0L10,10L0,10Z'));
    expect(tri).toEqual([0, 0, 10, 0, 10, 10, 0, 0, 10, 10, 0, 10]);
  });

  it('strokes a line with its width and round ends', () => {
    const xy = strokes(flatten('M0,0L100,0'), 4);
    const [x0, y0, x1, y1] = boundsOf(xy)!;
    expect(y0).toBeCloseTo(-2);
    expect(y1).toBeCloseTo(2);
    expect(x0).toBeCloseTo(-2);
    expect(x1).toBeCloseTo(102);
  });

  it('reads the scene\'s colours, and lights a glowing plant at its own step of the night', () => {
    expect(parseColor('rgb(255, 0, 51)')).toEqual([1, 0, 0.2, 1]);
    expect(parseColor('#ff8000')[1]).toBeCloseTo(128 / 255);
    expect(lumOpacity('scene-lum scene-lum-0', 0)).toBeCloseTo(0.03);
    expect(lumOpacity('scene-lum scene-lum-0', 1)).toBe(1);
    expect(lumOpacity('scene-lum scene-lum-7', 0.5)).toBeCloseTo(0.03);
  });
});
