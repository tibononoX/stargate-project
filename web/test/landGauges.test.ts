// The land up close's gauges (src/tuner/camera/gauges.ts; docs/LAND_UP_CLOSE_PLAN.md phase 0), checked on made-up land whose answers are known
// before they measure Play in 3D's.
import { describe, expect, it } from 'vitest';
import { descend, gridOf, histogram, peakOf, peaksOf, pitDepth, shareOver, slopesOf, spreadOf } from '../src/tuner/camera/gauges.ts';

const TAN33 = Math.tan((33 * Math.PI) / 180);
/** A cone 33° steep, 600 m high. */
const cone = (x: number, z: number) => Math.max(0, 600 - Math.hypot(x, z) * TAN33);
/** Two cones 45° steep, 1,000 and 600 m high, 1 km apart: they meet at a saddle 300 m high, the lower 600 m from ground higher than itself. */
const two = (x: number, z: number) => Math.max(0, 1000 - Math.hypot(x + 500, z), 600 - Math.hypot(x - 500, z));

describe('the land up close’s gauges', () => {
  it("find a cone's slopes at its angle", () => {
    const slopes = slopesOf(cone, -800, -800, 1600, 10).filter((s) => s > 1);
    const bins = histogram(slopes);
    expect(peakOf(bins)).toBe(32.5);
    expect(shareOver(slopes, 35)).toBeLessThan(0.01);
  });

  it('see no spread on a smooth slope, and the bumps on a rough one', () => {
    const plane = (x: number, z: number) => 0.3 * x - 0.1 * z;
    expect(Math.max(...spreadOf(plane, 0, 0, 400).map((w) => w.spread))).toBeLessThan(1e-6);
    const rough = (x: number, z: number) => plane(x, z) + 2 * Math.sin(x / 7) * Math.sin(z / 5);
    const spread = spreadOf(rough, 0, 0, 400).map((w) => w.spread);
    for (const s of spread) expect(s).toBeGreaterThan(0.6);
    expect(spreadOf(plane, 0, 0, 200)[0]!.slope).toBeCloseTo((Math.atan(Math.hypot(0.3, 0.1)) * 180) / Math.PI, 3);
  });

  it('go down to the bottom of a bowl, and know how deep it is', () => {
    const bowl = (x: number, z: number) => Math.min(80, 0.002 * (x * x + z * z)) - 0.0001 * x;
    const end = descend(bowl, 150, -120);
    expect(Math.hypot(end.x, end.z)).toBeLessThan(15);
    const pit = pitDepth(bowl, end.x, end.z, 400);
    expect(pit.closed).toBe(true);
    expect(pit.depth).toBeGreaterThan(70);
    // (A slope with a dimple: a shallow pit, left by lower ground beyond it.)
    const dimple = (x: number, z: number) => 0.2 * x - 3 * Math.exp(-(x * x + z * z) / 400);
    const p = pitDepth(dimple, descend(dimple, 10, 5, 2).x, 0, 300, 5);
    expect(p.closed).toBe(false);
    expect(p.depth).toBeLessThan(3);
  });

  it("measure two peaks' prominences and the lower one's isolation", () => {
    const step = 10;
    const n = 241;
    const peaks = peaksOf(gridOf(two, -1200, -1200, n, step), n, step).sort((a, b) => b.y - a.y);
    expect(peaks).toHaveLength(2);
    expect(peaks[0]!.prominence).toBeCloseTo(1000, -1);
    expect(peaks[1]!.prominence).toBeGreaterThan(290);
    expect(peaks[1]!.prominence).toBeLessThan(310);
    expect(peaks[1]!.isolation).toBeGreaterThan(590);
    expect(peaks[1]!.isolation).toBeLessThan(615);
  });
});
