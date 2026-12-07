// The gusts crossing the view, on what falls (lib/gusts.ts): the sound's and the plants' own, each place at its moment.
import { gustFactor } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { GustTrail, MOST_LATER, STEADY, TRAIL, frontPace, gustLater } from '../src/lib/gusts.ts';

const NOW = 1_800_000_000_123;

describe('the gusts about the moment', () => {
  it('are the ones every player hears, past and to come, as the time goes on or is picked anew', () => {
    const trail = new GustTrail();
    for (const ms of [0, 16, 260, 900, 5000, 60_000, 59_000]) {
      const gusts = trail.about(46, 0.35, NOW + ms);
      for (const later of [-MOST_LATER - 0.35, -1, 0, 0.6, MOST_LATER + 0.35]) expect(Math.abs(gustLater(gusts, later) - gustFactor(46, NOW + ms + 1000 * later, 0.35)), `${ms} ${later}`).toBeLessThan(0.06);
    }
    // Another planet's, at once.
    expect(gustLater(trail.about(47, 0.35, NOW), 0)).toBeCloseTo(gustFactor(47, NOW, 0.35), 1);
    expect(STEADY.at).toHaveLength(TRAIL.count);
    expect(gustLater(STEADY, 2)).toBe(1);
  });

  it('works out one more each quarter of a second, not all of them at each frame', () => {
    const trail = new GustTrail();
    const first = Float32Array.from(trail.about(46, 0.35, NOW).at);
    expect(Float32Array.from(trail.about(46, 0.35, NOW + 250).at).subarray(0, -1)).toEqual(first.subarray(1));
  });
});

describe("a gust's front", () => {
  it('reaches the side the wind blows from first, and crosses as fast as it blows', () => {
    // Blowing to the right: a place on the left (px from the middle) is ahead of the moment.
    const later = (px: number, sweep: number, near = false) => -px * frontPace(sweep, near);
    expect(later(-800, 700)).toBeGreaterThan(0.5);
    expect(later(800, 700)).toBeLessThan(-0.5);
    expect(later(-800, -700)).toBeLessThan(0);
    expect(later(-800, 1200)).toBeLessThan(later(-800, 500));
    expect(later(-800, 700, true)).toBeLessThan(later(-800, 700));
    expect(Number.isFinite(later(-800, 0))).toBe(true);
  });
});
