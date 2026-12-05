// Where the sky's bodies are drawn. The gate's view faces the equator; the sky is projected as a wide-angle
// camera would (stereographic, from the point straight behind the view): a body's daily path, a circle on
// the sky, is drawn as a round curve turning about a point below the horizon; what goes behind the view
// (a summer sun setting in the north-west, far from the equator) leaves by the screen's side instead of
// folding back across it; the horizon stays a straight line. The star field turns about the pole in front
// of the view, below the horizon (the pole of the planet's own hemisphere is behind the viewer). Pure, tested.
import { westIsRight } from '@stargate/shared';

const RAD = Math.PI / 180;

/** The share of the screen's width a body at the view's side (90° from ahead) is from its middle, and of the horizon's height the zenith is above it. */
export const ACROSS = 0.46;
export const UP = 0.95;

/**
 * Where a body is drawn, px: `vw` the screen's width, `horizon` the horizon's height on it (y down). `ahead`,
 * the share of its direction in front of the view (`Body.ahead`), when it is known; otherwise it is taken to be
 * in front (a giant placed by its altitude and across).
 */
export function skyPoint(body: { altitude: number; across: number; ahead?: number }, vw: number, horizon: number): { x: number; y: number } {
  const up = Math.sin(body.altitude * RAD);
  const right = body.across;
  const ahead = body.ahead ?? Math.sqrt(Math.max(0, 1 - right * right - up * up));
  // Straight behind is infinitely far out: a body near it is far off the screen (kept finite, never squeezed back in).
  const d = Math.max(1e-6, 1 + ahead);
  // Far off the screen is as good as anywhere off it: kept within ten screens, for the SVG's sake.
  const off = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));
  return { x: off(vw / 2 + (right / d) * vw * ACROSS, -10 * vw, 11 * vw), y: off(horizon - (up / d) * horizon * UP, -10 * horizon, 11 * horizon) };
}

/** The pole the star field turns about: in front of the view, as far below the horizon as the latitude. */
export function starPole(vw: number, horizon: number, latitude: number): { x: number; y: number } {
  return { x: vw / 2, y: horizon + Math.tan((Math.abs(latitude) / 2) * RAD) * horizon * UP };
}

/** Which way the stars turn on the screen: clockwise (1) in the north, the other way (-1) in the south. */
export const starTurn = westIsRight;

/**
 * Which way a body's lit side faces on the screen, radians (0 right, π/2 down, as the screen's y): towards the
 * sun along the sky, as this projection draws the arc between them, not straight at where the sun is drawn
 * (far below the horizon at night, that pointed the moons' crescents one way and the gas giant's another). The
 * same for every body, so the moons and the giant are lit alike.
 */
export function litToward(body: { altitude: number; across: number; ahead?: number }, sun: { altitude: number; across: number; ahead?: number }, vw: number, horizon: number): number {
  const vec = (b: { altitude: number; across: number; ahead?: number }): [number, number, number] => {
    const up = Math.sin(b.altitude * RAD);
    return [b.across, up, b.ahead ?? Math.sqrt(Math.max(0, 1 - b.across * b.across - up * up))];
  };
  const b = vec(body);
  const s = vec(sun);
  // The direction towards the sun, along the sky at the body: the sun's part square to the body's direction.
  const dot = s[0] * b[0] + s[1] * b[1] + s[2] * b[2];
  const t = [s[0] - dot * b[0], s[1] - dot * b[1], s[2] - dot * b[2]];
  const len = Math.hypot(t[0]!, t[1]!, t[2]!);
  if (len < 1e-9) return 0;
  // A small step that way, as drawn on this screen (its width and its sky's height scale the two ways apart).
  const e = 1e-4 / len;
  const p = [b[0] + t[0]! * e, b[1] + t[1]! * e, b[2] + t[2]! * e];
  const n = Math.hypot(p[0]!, p[1]!, p[2]!);
  const step = { across: p[0]! / n, altitude: Math.asin(Math.max(-1, Math.min(1, p[1]! / n))) / RAD, ahead: p[2]! / n };
  const from = skyPoint({ ...body, ahead: b[2] }, vw, horizon);
  const to = skyPoint(step, vw, horizon);
  return Math.atan2(to.y - from.y, to.x - from.x);
}
