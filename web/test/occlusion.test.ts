import { describe, expect, it } from 'vitest';
import { covered, depthOrder, outside, overlaps, sharedArea } from '../src/lib/occlusion.ts';

describe('bodies hiding one another in the sky', () => {
  const a = { x: 100, y: 100, r: 20 };
  const b = { x: 130, y: 110, r: 25 };
  const far = { x: 400, y: 100, r: 20 };

  it('knows when two discs touch', () => {
    expect(overlaps(a, b)).toBe(true);
    expect(overlaps(a, far)).toBe(false);
  });

  it('clips a body to the sky outside the nearer discs that touch it, and not at all when none does', () => {
    expect(outside(800, 600, a, [far])).toBeNull();
    const d = outside(800, 600, a, [b, far])!;
    expect(d.startsWith('M0,0H800V600H0Z')).toBe(true);
    // Only the disc that touches it: one circle, at b.
    expect(d.match(/a25,25/g)).toHaveLength(2);
    expect(d).not.toContain('a20,20');
  });

  it("can give the same clip from an element's corner (a CSS clip-path)", () => {
    const d = outside(800, 600, a, [b], { x: 80, y: 90 })!;
    // The box moved by the corner, and the disc at b with it.
    expect(d.startsWith('M-80,-90H720V510H-80Z')).toBe(true);
    expect(d).toContain('M25,20a25,25');
  });

  it('draws the moons farthest first: the smaller, the farther', () => {
    expect(depthOrder([1.2, 0.6, 2])).toEqual([1, 0, 2]);
    expect(depthOrder([1, 1])).toEqual([0, 1]);
  });
});

describe('eclipses', () => {
  const sun = { x: 0, y: 0, r: 10 };
  it('measures how much of the sun is covered: none, part, all', () => {
    expect(covered(sun, [{ x: 50, y: 0, r: 10 }])).toBe(0);
    expect(covered(sun, [{ x: 0, y: 0, r: 30 }])).toBe(1);
    // A disc as big, half a radius off: about a third left uncovered... most of it covered.
    const part = covered(sun, [{ x: 10, y: 0, r: 10 }]);
    expect(part).toBeGreaterThan(0.35);
    expect(part).toBeLessThan(0.45);
    expect(sharedArea(sun, { x: 0, y: 0, r: 5 })).toBeCloseTo(Math.PI * 25, 6);
    expect(covered(sun, [{ x: 10, y: 0, r: 10 }, { x: -10, y: 0, r: 10 }, { x: 0, y: 0, r: 4 }])).toBeLessThanOrEqual(1);
  });
});
