import { describe, expect, it } from 'vitest';
import { depthOrder, outside, overlaps } from '../src/lib/occlusion.ts';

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

  it('draws the moons farthest first: the smaller, the farther', () => {
    expect(depthOrder([1.2, 0.6, 2])).toEqual([1, 0, 2]);
    expect(depthOrder([1, 1])).toEqual([0, 1]);
  });
});
