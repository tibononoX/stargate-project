// Where the sky's bodies are drawn. The gate's view faces the equator; the sky is projected as a wide-angle
// camera would (stereographic, from the point straight behind the view): a body's daily path, a circle on
// the sky, is drawn as a round curve turning about a point below the horizon; what goes behind the view
// (a summer sun setting in the north-west, far from the equator) leaves by the screen's side instead of
// folding back across it; the horizon stays a straight line. The star field turns about the pole in front
// of the view, below the horizon (the pole of the planet's own hemisphere is behind the viewer). Pure, tested.
import { westIsRight } from '@stargate/shared';

const RAD = Math.PI / 180;

/** The share of the screen's width a body at the view's side (90° from ahead) is from its middle, and of the horizon's height the zenith is above it. */
const ACROSS = 0.46;
const UP = 0.95;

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
