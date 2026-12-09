// The planet's air as light crosses it, from the ground to space: the 2D sky's own optics (lib/atmosphere.ts `optics`: what its gases, its dust and its haze scatter and
// absorb) spread over its height, thinner and thinner by its scale height; how much sunlight is left at each height, by the sun's, as a table for the card. Pure.
import type { Environment } from '@stargate/shared';
import { optics } from '../../lib/atmosphere.ts';

type V3 = [number, number, number];
/** In the planet's radius: how fast the air and the dust thin out, where it ends; per radius, at the ground: what the air and the dust scatter, what is lost in each. */
export type AirLayers = { gas: number; dust: number; top: number; gasScatters: V3; dustScatters: V3; gasTakes: V3; dustTakes: V3 };
/** (As lib/atmosphere.ts's dust and haze.) */
const DUST_ALBEDO: V3 = [0.97, 0.85, 0.6];
const HAZE_ALBEDO: V3 = [0.95, 0.72, 0.42];
/** Dust and haze stay low: their scale height, m. */
const DUST_HIGH = 1500;
/** The air ends so many of its scale heights up: nothing of it shows there. */
const ENDS = 11;

export function airLayers(env: Environment, scaleHeight: number, radius: number): AirLayers {
  const o = optics(env.atmosphere);
  const [gas, dust] = [scaleHeight / radius, DUST_HIGH / radius];
  const each = (f: (c: 0 | 1 | 2) => number): V3 => [f(0), f(1), f(2)];
  return {
    gas,
    dust,
    top: ENDS * gas,
    gasScatters: each((c) => o.rayleigh[c] / gas),
    dustScatters: each((c) => (o.dust[c] * DUST_ALBEDO[c] + o.haze[c] * HAZE_ALBEDO[c]) / dust),
    gasTakes: each((c) => (o.rayleigh[c] + o.absorb[c]) / gas),
    dustTakes: each((c) => (o.dust[c] + o.haze[c]) / dust),
  };
}

/** The table's size: by how high the sun is (its sine, finer near the horizon), by the height. */
export const TABLE = { sun: 256, high: 48 } as const;
/** Where a row or a column is, 0 to 1, and back: what the shader reads by (globeGlsl.ts `sunThrough`). */
export const sunOf = (u: number) => Math.sign(u - 0.5) * (2 * Math.abs(u - 0.5)) ** 2;
export const highOf = (v: number, top: number) => v * v * top;

/** How much of the sun's light is left `high` up (radii), the sun's height's sine `sun`: none where the planet is in its way. */
export function sunLeft(a: AirLayers, high: number, sun: number): V3 {
  const r = 1 + high;
  // (The last of its disc, half a degree, sinks little by little.)
  const dip = -Math.sqrt(Math.max(0, 1 - 1 / (r * r)));
  const shows = Math.min(1, Math.max(0, (sun - dip) / 0.009 + 0.5));
  if (shows === 0) return [0, 0, 0];
  const b = r * Math.max(sun, dip);
  const far = -b + Math.sqrt(Math.max(0, b * b - r * r + (1 + a.top) ** 2));
  let [gas, dust] = [0, 0];
  const steps = 64;
  for (let i = 0; i < steps; i++) {
    // (Closer steps near by, where the air is thickest when the sun is up.)
    const [t0, t1] = [far * (i / steps) ** 1.5, far * ((i + 1) / steps) ** 1.5];
    const t = (t0 + t1) / 2;
    const h = Math.max(0, Math.sqrt(r * r + 2 * b * t + t * t) - 1);
    gas += Math.exp(-h / a.gas) * (t1 - t0);
    dust += Math.exp(-h / a.dust) * (t1 - t0);
  }
  return [0, 1, 2].map((c) => shows * Math.exp(-a.gasTakes[c]! * gas - a.dustTakes[c]! * dust)) as V3;
}

/** The whole table, four numbers a place. */
export function airMassTable(a: AirLayers): Float32Array {
  const out = new Float32Array(TABLE.sun * TABLE.high * 4);
  for (let j = 0; j < TABLE.high; j++) for (let i = 0; i < TABLE.sun; i++) out.set([...sunLeft(a, highOf(j / (TABLE.high - 1), a.top), sunOf(i / (TABLE.sun - 1))), 1], (j * TABLE.sun + i) * 4);
  return out;
}
