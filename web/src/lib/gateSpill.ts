// The gate's light on what is round it (the owner's request, 2026-12-08, with a clip and pictures of the show: "a shader that
// lits up the environment accurately when the gate is open: chevrons, kawoosh and event horizon"). The same lamps as on the
// characters (lib/gateShine.ts), in metres (lib/character/ground.ts: x to the right, y up, z towards the viewer from the ring's
// plane): the event horizon a wide disc shining in front of it and behind, the lit chevrons small orange lamps, and as the gate
// opens the kawoosh, a bright mass that comes out and goes back. The event horizon throws its own waves on what it lights, out of
// focus ("project its waves in front and behind it, in an unfocused way"): soft patches of light that slide and swell, broader the
// farther it falls; measured in the clip, some twice as bright as others, while the whole stays evenly lit (no flicker of it all).
// The graphics card works it out at each pixel (lib/glSpill.ts); here what it is given, and the same sums for the tests. Pure.
import type { Eye } from './character/ground.ts';
import { HORIZON_RADIUS, type Shine } from './gateShine.ts';
import type { Vortex } from './vortex.ts';

type V3 = readonly [number, number, number];

/** What the gate's light on the scene is made from: its lamps, the eye that sees it, the opening whose kawoosh shows, the light the scene is already in (0 to 1), how high the disc's lowest visible point is (m). */
export type Spill = { shine: Shine; eye: Eye; vortex: Vortex | null; ambient: V3; low: number };

/** How what is lit stands: `ground` lies flat; `things` stand on it, each place at the ground's distance there, between `near` and `far` (m from the ring's plane); `wall` faces the viewer `far` m from it. */
export type SpillOn = { on: 'ground' | 'things' | 'wall'; near: number; far: number };

/** How strong it shows, over what really arrives: the eye is used to the dark. */
export const SPILL_GAIN = 12;
/** The points the disc's light is summed from. */
export const SPILL_POINTS = 7;
/** How far its waves have spread to twice their size, m; how much they show at most. */
export const SPREADS = 3;
export const SHIMMER = 0.72;
/** How much longer its patches are on the ground than wide, along the way the light goes. */
export const STRETCH = 1.6;

/** A point of the disc, from its middle, m. */
export function discPoint(i: number): [number, number] {
  const r = Math.sqrt((i + 0.5) / SPILL_POINTS) * HORIZON_RADIUS;
  return [Math.cos(i * 2.39996) * r, Math.sin(i * 2.39996) * r];
}

/** How much of the disc's light arrives at a place facing `n` (1: all that leaves it), its middle `centre` m up, nothing from under `low`. */
export function discOn([px, py, pz]: V3, [nx, ny, nz]: V3, centre: number, low: number): number {
  let sum = 0;
  for (let i = 0; i < SPILL_POINTS; i++) {
    const [x, y] = discPoint(i);
    if (centre + y < low) continue;
    const v = [x - px, centre + y - py, -pz] as const;
    const d2 = v[0] ** 2 + v[1] ** 2 + v[2] ** 2 + 0.5;
    sum += (Math.max(0, nx * v[0] + ny * v[1] + nz * v[2]) * (Math.abs(v[2]) + 0.35)) / (d2 * d2);
  }
  return Math.min(1, (sum * HORIZON_RADIUS ** 2) / SPILL_POINTS);
}

/** How much its waves show on what is `z` m from it: none against it (all of the disc shines there), less and less far off. */
export const shimmerAt = (z: number) => (SHIMMER * Math.min(1, Math.abs(z) / 1.6)) / (1 + Math.abs(z) / 22);

/** (Bluer than it is seen: in the show it turns the whole room blue.) */
export const PLUME_COLOR = [0.42, 0.6, 1.1] as const;
/** What falls on the scene against the surface's measured light: a little more violet, as on the walls in the owner's clip. */
export const SPILL_TINT = [1, 0.88, 1.12] as const;
