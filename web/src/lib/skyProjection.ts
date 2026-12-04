// Where the sky's bodies are drawn. The gate's view faces the equator; the sky is projected onto the plane it
// faces (orthographic): across from a body's rightward part (`Body.across`), up from the sine of its altitude.
// A body's daily path is a circle on the sky; projected so, it is an ellipse on the screen, as it looks: the
// sun's arc is round at its top, not peaked. The star field turns about the pole in front of the view, below
// the horizon (the pole of the planet's own hemisphere is behind the viewer), so the stars wheel up over the
// sky with the sun and the moons. Pure, tested.
import { westIsRight } from '@stargate/shared';

const RAD = Math.PI / 180;

/** The share of the screen's width the sky spans either side of its middle, and of the horizon's height above it. */
const ACROSS = 0.46;
const UP = 0.95;

/** Where a body is drawn, px: `vw` the screen's width, `horizon` the horizon's height on it (y down). */
export function skyPoint(body: { altitude: number; across: number }, vw: number, horizon: number): { x: number; y: number } {
  return { x: vw / 2 + body.across * vw * ACROSS, y: horizon - Math.sin(body.altitude * RAD) * horizon * UP };
}

/** The pole the star field turns about: in front of the view, as far below the horizon as the latitude. */
export function starPole(vw: number, horizon: number, latitude: number): { x: number; y: number } {
  return { x: vw / 2, y: horizon + Math.sin(Math.abs(latitude) * RAD) * horizon * UP };
}

/** Which way the stars turn on the screen: clockwise (1) in the north, the other way (-1) in the south. */
export const starTurn = westIsRight;
