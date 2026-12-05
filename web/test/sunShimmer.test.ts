import { describe, expect, it } from 'vitest';
import { sunFlattening, sunGrain, sunOutline, sunShimmer } from '../src/lib/sunShimmer.ts';

/** The outline's points, [x, y]. */
const points = (d: string) =>
  d
    .replace(/[MZ]/g, '')
    .split('L')
    .map((p) => p.trim().split(' ').map(Number) as [number, number]);

describe("the low sun's shimmer", () => {
  it('is round high in the sky, flattened by about a fifth on an Earth horizon, round in no air', () => {
    expect(sunFlattening(30, 1)).toBe(1);
    expect(sunShimmer(30, 1)).toBe(0);
    expect(sunFlattening(0, 1)).toBeGreaterThan(0.78);
    expect(sunFlattening(0, 1)).toBeLessThan(0.86);
    expect(sunFlattening(0, 0)).toBe(1);
    expect(sunShimmer(0, 0)).toBe(0);
    // Lower, more of it; a thick air bends more, but never folds the disc.
    expect(sunShimmer(1, 1)).toBeGreaterThan(sunShimmer(4, 1));
    expect(sunFlattening(0, 90)).toBeGreaterThanOrEqual(0.7);
  });

  it("reaches as high as the game's big sun: a few of its own radii over the horizon", () => {
    expect(sunShimmer(10, 1)).toBe(0);
    expect(sunShimmer(10, 1, 0, 7)).toBeGreaterThan(0.2);
    expect(sunShimmer(7, 1, 0, 7)).toBeGreaterThan(sunShimmer(10, 1, 0, 7));
    expect(sunShimmer(25, 1, 0, 7)).toBe(0);
  });

  it('draws a plain ellipse with no shimmer, its height the ratio of its width', () => {
    const p = points(sunOutline(100, 50, 20, 0.8, 0, 0));
    const xs = p.map(([x]) => x);
    const ys = p.map(([, y]) => y);
    expect(Math.max(...xs) - Math.min(...xs)).toBeCloseTo(40, 0);
    expect(Math.max(...ys) - Math.min(...ys)).toBeCloseTo(32, 5);
    expect(sunOutline(100, 50, 20, 0.8, 0, 0)).toBe(sunOutline(100, 50, 20, 0.8, 0, 7));
  });

  it('ripples and pinches when low, changing smoothly, with no broken numbers', () => {
    const a = sunOutline(100, 50, 20, 0.82, 1, 3, 42);
    expect(a).not.toMatch(/NaN|Infinity/);
    expect(a).not.toBe(sunOutline(100, 50, 20, 0.82, 0, 3, 42));
    // A pinch: somewhere in its lower half a slice narrower than the plain disc's by a good part.
    const rippled = points(a);
    const plain = points(sunOutline(100, 50, 20, 0.82, 0, 3, 42));
    const rows = rippled.length / 2;
    let pinch = 0;
    for (let i = Math.floor(rows / 2); i < rows - 2; i++) {
      const w = rippled[i]![0] - rippled[rippled.length - 1 - i]![0];
      const w0 = plain[i]![0] - plain[plain.length - 1 - i]![0];
      pinch = Math.max(pinch, 1 - w / w0);
    }
    expect(pinch).toBeGreaterThan(0.3);
    // A 60th of a second later, nothing has jumped.
    const next = points(sunOutline(100, 50, 20, 0.82, 1, 3 + 1 / 60, 42));
    for (let i = 0; i < rippled.length; i++) expect(Math.abs(next[i]![0] - rippled[i]![0])).toBeLessThan(1.5);
  });

  it('shakes a small sun hard and fast, a big one gently and slowly, mostly at its sides', () => {
    expect(sunGrain(1)).toBeGreaterThan(sunGrain(4));
    expect(sunGrain(4)).toBeCloseTo(1, 5);
    expect(sunGrain(12)).toBeLessThan(sunGrain(4));
    // The deepest pinch (against the plain disc) and how far the outline moves in a tenth of a second.
    const measure = (grain: number) => {
      const plain = points(sunOutline(100, 50, 20, 0.82, 0, 3, 42));
      const at = (t: number) => points(sunOutline(100, 50, 20, 0.82, 1, t, 42, undefined, grain));
      const now = at(3);
      const later = at(3.1);
      const rows = now.length / 2;
      let pinch = 0;
      let centre = 0;
      let moved = 0;
      for (let i = 1; i < rows - 1; i++) {
        const j = now.length - 1 - i;
        pinch = Math.max(pinch, 1 - (now[i]![0] - now[j]![0]) / (plain[i]![0] - plain[j]![0]));
        centre = Math.max(centre, Math.abs((now[i]![0] + now[j]![0]) / 2 - 100));
        moved = Math.max(moved, Math.abs(later[i]![0] - now[i]![0]));
      }
      return { pinch, centre, moved };
    };
    const small = measure(sunGrain(1.5));
    const big = measure(sunGrain(12));
    expect(big.pinch).toBeLessThan(small.pinch / 2);
    expect(big.centre).toBeLessThan(small.centre / 2);
    expect(big.moved).toBeLessThan(small.moved);
    // A big sun still ripples at its sides.
    expect(big.pinch).toBeGreaterThan(0.02);
  });
});
