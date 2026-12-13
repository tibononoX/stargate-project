// Play in 3D's map, from the planet down to the ground and back (src/tuner/camera/dive.ts; the owner's request, 2026-12-13).
import { describe, expect, it } from 'vitest';
import { CLIMB_MS, CLIMB_TURN, DIVE_MS, DIVE_TURN, FADE_MS, RISE_FADE_MS, between, eased, handoff, overhead, type Basis, type PlanetShot } from '../src/tuner/camera/dive.ts';
import type { V3 } from '../src/tuner/camera/globe.ts';

const R = 7_000_000;
const unit = (v: V3): V3 => {
  const n = Math.hypot(...v);
  return [v[0] / n, v[1] / n, v[2] / n];
};
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
/** Where a point (from the planet's middle) falls in a view from `c`, px, CameraTrial's focal length. */
const seen = (c: { at: V3; ahead: V3; up: V3 }, p: V3, fov: number, w: number, h: number) => {
  const f = Math.min(h, w * 0.95) / 2 / Math.tan((fov * Math.PI) / 360);
  const right: V3 = [c.ahead[1] * c.up[2] - c.ahead[2] * c.up[1], c.ahead[2] * c.up[0] - c.ahead[0] * c.up[2], c.ahead[0] * c.up[1] - c.ahead[1] * c.up[0]];
  const d: V3 = [p[0] - c.at[0], p[1] - c.at[1], p[2] - c.at[2]];
  const z = dot(d, c.ahead);
  return { x: w / 2 + (f * dot(d, right)) / z, y: h / 2 - (f * dot(d, c.up)) / z };
};
// (A planet seen as the map sees it: its north up and a little towards the eye, its prime meridian to the right.)
const basis: Basis = { meridian: [0, 1, 0], east: [0, 0, -1], axis: [-1, 0, 0] };
// (Its axes as seen: a turn, not a mirror; east is north crossed with the meridian.)
const shot: PlanetShot = { x: 620, y: 480, r: 250, X: unit([0.9, 0, 0.43]), Y: unit([0.43, 0, -0.9]), Z: [0, 1, 0] };

describe("Play in 3D's map: from the planet down to the ground", () => {
  it("puts the 3D view's camera where it sees the planet as the map draws it: its middle there, as big", () => {
    const c = handoff(shot, basis, 35, 1600, 950, R);
    const middle = seen(c, [0, 0, 0], 35, 1600, 950);
    expect(middle.x).toBeCloseTo(shot.x, 0);
    expect(middle.y).toBeCloseTo(shot.y, 0);
    // (Its size: its edge as far from its middle as the map has it, within a few percent: the map's ball is drawn flat.)
    const f = Math.min(950, 1600 * 0.95) / 2 / Math.tan((35 * Math.PI) / 360);
    const angle = Math.asin(R / Math.hypot(...c.at));
    expect(Math.tan(angle) * f).toBeCloseTo(shot.r, 0);
    // (Turned as the map is: its north up the view.)
    const north = seen(c, [-R * 0.999, 0, 0], 35, 1600, 950);
    expect(north.y).toBeLessThan(middle.y - 100);
  });

  it('goes between two cameras by the logarithm of its height, from one to the other exactly', () => {
    const top = overhead([0, 1, 0], [-1, 0, 0], 2 * R, R);
    const low = overhead(unit([0.0001, 1, 0]), [-1, 0, 0], 900, R);
    const start = between(top, low, 0, R);
    const end = between(top, low, 1, R);
    for (let i = 0; i < 3; i++) {
      expect(start.at[i]).toBeCloseTo(top.at[i]!, 0);
      expect(end.at[i]).toBeCloseTo(low.at[i]!, 0);
      expect(end.up[i]).toBeCloseTo(low.up[i]!, 6);
      expect(end.ahead[i]).toBeCloseTo(low.ahead[i]!, 6);
    }
    // (Halfway, as high as the two heights' geometric mean.)
    const mid = between(top, low, 0.5, R);
    expect(Math.hypot(...mid.at) - R).toBeCloseTo(Math.sqrt(2 * R * 900), -2);
    expect(eased(0.5)).toBe(0.5);
    expect(FADE_MS).toBeLessThan(DIVE_MS);
    expect(CLIMB_MS).toBeGreaterThan(DIVE_MS);
    expect(RISE_FADE_MS).toBeGreaterThan(FADE_MS);
  });

  it('turns its view near the ground: climbing within its first part, going down within its last, exactly there at both ends', () => {
    const top = overhead([0, 1, 0], [-1, 0, 0], 2 * R, R);
    // (Low, looking down at a slant the other way round: a view turned.)
    const low = { at: [0, R + 900, 0] as V3, ahead: unit([0.3, -0.95, 0]), up: unit([0.95, 0.3, 0]) };
    const climbing = (u: number) => between(low, top, u, R, CLIMB_TURN);
    for (let i = 0; i < 3; i++) expect(climbing(CLIMB_TURN[1]).ahead[i]).toBeCloseTo(top.ahead[i]!, 6);
    for (let i = 0; i < 3; i++) expect(climbing(1).up[i]).toBeCloseTo(top.up[i]!, 6);
    const diving = (u: number) => between(top, low, u, R, DIVE_TURN);
    for (let i = 0; i < 3; i++) expect(diving(DIVE_TURN[0]).ahead[i]).toBeCloseTo(top.ahead[i]!, 6);
    for (let i = 0; i < 3; i++) expect(diving(1).ahead[i]).toBeCloseTo(low.ahead[i]!, 6);
  });

  it('looks straight down at the place it is over, its north up the view', () => {
    const c = overhead([0, 1, 0], [-1, 0, 0], 1000, R);
    expect(c.ahead).toEqual([-0, -1, -0]);
    expect(c.up[0]).toBeCloseTo(-1);
  });
});
