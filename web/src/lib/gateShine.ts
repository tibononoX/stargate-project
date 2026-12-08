// The gate's own light on what stands in front of it (docs/CHARACTER_PLAN.md phase 3): the characters
// (lib/character/glPerson.ts) and, on Earth, the SGC's ramp (lib/glRamp.ts). The same lights as the land's
// (lib/gateLight.ts), here as lamps in metres (lib/character/ground.ts: x to the right, y up, z towards the viewer from
// the ring's plane): the event horizon a wide blue disc, the lit chevrons small orange ones. Pure.
import { HORIZON } from './eventHorizon.ts';
import { CHEVRON_CENTERS, CHEVRON_LIGHT, type GateLights } from './gateLight.ts';
import { LIGHTING_DEFAULTS, onWorld, type LampShares } from './gateLighting.ts';
import type { Rgb01 } from './horizonGlow.ts';
import { GROUND_LINE, PLATFORM, RING_BOTTOM, RING_METRES } from './mount.ts';
import { RAISED } from './gate3d/layout.ts';
import { RAMP } from './sgcRamp.ts';
import type { Footing, Place } from './character/ground.ts';
import { plumeLamp, type Vortex } from './vortex.ts';

type V3 = [number, number, number];

/** Metres a unit of the gate art, and the event horizon's radius, m. */
const UNIT = RING_METRES / 756;
export const HORIZON_RADIUS = HORIZON.r * UNIT;

/** How much the gate's light shows in the SGC's dim gate room (a planet's noon 0.2, its darkest night 1). */
export const ROOM_EXPOSURE = 0.75;

/** The gate's lamps: the event horizon's light at the flicker's top (null: none), its middle's height; where the lit chevrons are, and the light of one. */
export type Shine = { horizon: Rgb01 | null; centre: number; chevrons: V3[]; orange: Rgb01; /** The opening whose kawoosh shows, and how strong its light is. */ vortex: Vortex | null; plume: number; /** How far a chevron's light goes (1: as it is), how much the waves show. */ reach: number; waves: number };

/** How high over the ground the ring meets what it stands on. */
const upOf = (footing: Footing) => (footing === 'ramp' ? PLATFORM.height : footing === 'sgc' ? RAMP.top : 0);
/** The gate's middle over the ground, m; `raised`: lib/mount.ts GateBox. */
export const centreOf = (footing: Footing, raised = 0) => upOf(footing) + ((footing === 'floor' ? RING_BOTTOM : GROUND_LINE + raised) * 800 - HORIZON.cy) * UNIT;

/** The gate's lamps as lit, or null when none is; `exposure`: the eye's adaptation, `horizon`: the event horizon's light at the flicker's top; `shares`: how strongly each shows there (lib/gateLighting.ts). */
export function shineOf(lights: GateLights | undefined, footing: Footing, exposure: number, horizon: Rgb01, raised = 0, shares: LampShares = onWorld(LIGHTING_DEFAULTS)): Shine | null {
  if (!lights || (!lights.horizon && lights.chevrons.length === 0)) return null;
  const centre = centreOf(footing, raised);
  // (Those in the platform, under the deck or in the ground light nothing.)
  const chevrons = lights.chevrons.map((i) => CHEVRON_CENTERS[i]!).filter(([, y]) => footing === 'floor' || y < (GROUND_LINE + raised) * 800);
  return {
    horizon: lights.horizon ? (horizon.map((c) => c * exposure * shares.horizon) as Rgb01) : null,
    centre,
    chevrons: chevrons.map(([x, y]) => [(x - HORIZON.cx) * UNIT, centre - (y - HORIZON.cy) * UNIT, 0.12]),
    orange: CHEVRON_LIGHT.split(',').map((c) => (Number(c) / 255) * 0.9 * exposure * shares.chevrons) as Rgb01,
    vortex: lights.vortex ?? null,
    plume: lights.horizon ? Math.max(...horizon) * exposure * shares.kawoosh : 0,
    reach: shares.reach,
    waves: shares.waves,
  };
}

/** A light on someone: the way to it, its colour times how much of it arrives, how far round them it reaches (a wide lamp, further). */
export type Glow = { from: V3; color: V3; round: number };
export const NO_GLOWS: readonly [Glow, Glow] = [{ from: [0, 0, -1], color: [0, 0, 0], round: 0 }, { from: [0, 0, -1], color: [0, 0, 0], round: 0 }];

const unit = ([x, y, z]: V3): V3 => {
  const n = Math.hypot(x, y, z) || 1;
  return [x / n, y / n, z / n];
};
/** A chevron's light is down to half this far from it, m. */
const CHEVRON_REACH = 0.9;

/** The kawoosh's blue on whoever stands by it. */
const PLUME_ON: V3 = [0.6, 0.78, 1.15];

/** The event horizon's light and the chevrons' on someone whose feet are at `p`; `level`: the event horizon's flicker, 0 to 1; `ms`, the server's time: the kawoosh's, as the gate opens. */
export function shineOn(s: Shine | null, p: Place, level: number, ms?: number): readonly [Glow, Glow] {
  if (!s) return NO_GLOWS;
  const r = HORIZON_RADIUS;
  let horizon = NO_GLOWS[0];
  if (s.horizon && level > 0) {
    const chest = p.y + 1.25;
    // (It shines behind it as in front.)
    const z = Math.max(0.3, Math.abs(p.z));
    // Past its rim it is seen from the side.
    const past = Math.max(0, Math.hypot(p.x, s.centre - chest) - r);
    const arrives = ((r * r) / (r * r + z * z + past * past)) * (z / (z + past));
    const near = Math.min(0.8 * r, Math.max(-0.8 * r, 0.6 * p.x));
    const k = arrives * level;
    horizon = { from: unit([near - p.x, s.centre - chest, p.z < -0.3 ? z : -z]), color: [s.horizon[0] * k, s.horizon[1] * k, s.horizon[2] * k], round: 0.12 + 0.34 * arrives };
    // The kawoosh, out in front of it: a big lamp of its own, with the disc's light.
    const plume = ms === undefined || !s.vortex ? null : plumeLamp(s.vortex, ms - s.vortex.at);
    if (plume) {
      const d: V3 = [-p.x, s.centre - chest, plume.z - p.z];
      const by = (plume.power * plume.r ** 2) / (plume.r ** 2 + d[0] ** 2 + d[1] ** 2 + d[2] ** 2) * (p.z < 0 ? 0.35 : 1) * s.plume;
      const way = unit(d);
      horizon = { from: unit([0, 1, 2].map((i) => horizon.from[i]! * k + way[i]! * by) as V3), color: horizon.color.map((c, i) => c + PLUME_ON[i]! * by) as V3, round: Math.max(horizon.round, 0.4) };
    }
  }
  let sum = 0;
  const way: V3 = [0, 0, 0];
  for (const [x, y, z] of s.chevrons) {
    // From what of them is nearest to it.
    const at = Math.min(p.y + 1.7, Math.max(p.y + 0.2, y));
    const d: V3 = [x - p.x, y - at, z - (p.z < -0.3 ? p.z : Math.max(0.3, p.z))];
    const k = 1 / (1 + (Math.hypot(...d) / (CHEVRON_REACH * Math.max(0.05, s.reach))) ** 2);
    sum += k;
    unit(d).forEach((v, i) => (way[i] = way[i]! + v * k));
  }
  // (Those far off, all together: next to nothing.)
  const k = Math.min(0.7, Math.max(0, sum - 0.04 * s.chevrons.length));
  return [horizon, k > 0.004 ? { from: unit(way), color: [s.orange[0] * k, s.orange[1] * k, s.orange[2] * k], round: 0.4 } : NO_GLOWS[1]];
}

/** GLSL: how much of the event horizon's light arrives at a place facing `n`: the disc's light from two dozen points of it, none from under the deck. */
export const HORIZON_GLSL = `
float horizonOn(vec3 p, vec3 n) {
  float e = 0.0;
  for (int i = 0; i < 24; i++) {
    float r = sqrt((float(i) + 0.5) / 24.0) * ${HORIZON_RADIUS.toFixed(3)};
    float a = float(i) * 2.39996;
    vec3 v = vec3(cos(a) * r, ${centreOf('sgc', RAISED).toFixed(3)} + sin(a) * r, 0.0);
    float shows = step(${RAMP.top.toFixed(3)}, v.y);
    v -= p;
    float d2 = dot(v, v) + 0.8;
    e += shows * max(0.0, dot(n, v)) * max(0.0, -v.z) / (d2 * d2);
  }
  return min(1.0, e * ${((HORIZON_RADIUS * HORIZON_RADIUS) / 24).toFixed(4)});
}`;
