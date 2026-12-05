// The air's turbulence on a body beyond it, by its height (features/AirShimmer.tsx moves SVG and HTML bodies with it,
// lib/glSky.ts the sky's bodies on the graphics card): pure.
import { REAL_SUN_RADIUS, sunFlattening, sunShimmer } from './sunShimmer.ts';

/**
 * How the air shows a body: its height over its width (refraction: real, and as big as drawn), how strongly the air
 * shimmers in front of it (0 to 1), and how far that moves it (px). Real seeing is a fraction of an arcminute, less
 * than a pixel here: only a body near the horizon, through dense, warm, windy air, is moved, a pixel and a half at
 * most at its edges, however big it is (the owner's request, 2026-12-05: "realistic, based on the air: heat,
 * density"). The star's own disc keeps its rippled edge (lib/sunShimmer.ts), tuned on its own.
 */
export type AirLook = { ratio: number; shimmer: number; sway: number };

/** The most the air moves a body's edge, px. */
export const MAX_SWAY = 1.5;

/**
 * The air's look on a body `degrees` in radius at `altitude`, through air of `pressure` bar in `wind` (0 to 1);
 * `heat` (0 to 1): how much the ground warms the air near it (hot by day, little in the cold or at night).
 */
export const airLook = (altitude: number, pressure: number, wind: number, degrees: number, heat = 1): AirLook => {
  const shimmer = sunShimmer(altitude, pressure, wind, degrees);
  // Refraction lifts the lowest fraction of a degree most: a body as big as the Sun is flattened by a fifth near the
  // horizon, one many degrees across by the same fraction of a degree, hardly at all.
  const squash = (1 - sunFlattening(altitude, pressure, degrees)) * Math.min(1, REAL_SUN_RADIUS / Math.max(1e-3, degrees));
  return { ratio: 1 - squash, shimmer, sway: MAX_SWAY * shimmer * Math.min(1, Math.max(0, heat)) };
};

/** Its sway (px) and its shear (degrees, its edges moved at most half as far) at `seconds`: slow. Pure. */
export function airSway(seconds: number, look: Pick<AirLook, 'sway'>, r: number, seed: number): { shift: number; shear: number } {
  const t = seconds * 0.6;
  const phase = (seed % 1000) * 0.37;
  const shift = look.sway * (0.6 * Math.sin(4.7 * t + phase) + 0.4 * Math.sin(-7.3 * t + 2 * phase));
  const edge = 0.5 * look.sway * Math.sin(3.1 * t + 1.3 * phase);
  return { shift, shear: (Math.atan(edge / Math.max(1, r)) * 180) / Math.PI };
}
