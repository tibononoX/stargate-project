// The air's turbulence over every body beyond it (features/AirShimmer.tsx): by height, a few pixels at most.
import { describe, expect, it } from 'vitest';
import { airLook, airSway, MAX_SWAY } from '../src/features/AirShimmer.tsx';

describe("the air's turbulence on the sky's bodies", () => {
  it('flattens and stirs a body near the horizon, leaves one high up steady', () => {
    const low = airLook(1, 1, 0.3, 0.5);
    const high = airLook(50, 1, 0.3, 0.5);
    expect(low.ratio).toBeLessThan(0.98);
    expect(low.shimmer).toBeGreaterThan(0.05);
    expect(high.ratio).toBeCloseTo(1, 3);
    expect(high.shimmer).toBeLessThan(0.005);
    // No air, no turbulence.
    expect(airLook(1, 0, 0.3, 0.5).shimmer).toBe(0);
    // A body many degrees across is hardly flattened: refraction squashes only its lowest fraction of a degree.
    expect(airLook(1, 1, 0.3, 20).ratio).toBeGreaterThan(0.99);
  });

  it('moves a body a pixel and a half at most, its edges no more, and not at all in still or cold air', () => {
    const low = airLook(1, 1, 0.3, 0.5);
    for (let t = 0; t < 20; t += 0.37) {
      for (const r of [10, 600]) {
        const { shift, shear } = airSway(t, low, r, 42);
        expect(Math.abs(shift)).toBeLessThanOrEqual(MAX_SWAY);
        // The shear moves its top and bottom edges no more than the sway does.
        expect(Math.abs(Math.tan((shear * Math.PI) / 180) * r)).toBeLessThanOrEqual(MAX_SWAY);
      }
    }
    // High up, or in the cold: it hardly moves.
    expect(airLook(50, 1, 0.3, 0.5).sway).toBeLessThan(0.01);
    expect(airLook(1, 1, 0.3, 0.5, 0.1).sway).toBeLessThan(airLook(1, 1, 0.3, 0.5, 1).sway);
    const still = airSway(3, { sway: 0 }, 600, 42);
    expect(Math.abs(still.shift) + Math.abs(still.shear)).toBe(0);
  });
});
