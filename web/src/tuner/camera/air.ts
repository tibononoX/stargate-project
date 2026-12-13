// The planet's air as light crosses it, from the ground to space: the 2D sky's own optics (lib/atmosphere.ts `optics`: what its gases, its dust and its haze scatter and
// absorb), each laid over its height as it really is (docs/REAL_SKY_PLAN.md phase 4): the gas thinning out by its scale height, its ozone a layer high up (what keeps
// the twilight's zenith blue), its dust low (well mixed when there is much of it, as on Mars), its haze higher; each as thick, straight up, as the 2D's says. How much
// sunlight is left at each height, by the sun's, as a table for the card: its optical depth, never underflowing at the horizon. Pure.
import { normalizedGases, type Environment } from '@stargate/shared';
import { DUST_ALBEDO, DUST_G, HAZE_ALBEDO, HAZE_G, optics } from '../../lib/atmosphere.ts';

type V3 = [number, number, number];
/**
 * In the planet's radius: how fast the gas, the dust and the haze thin out (their scale heights), the ozone layer's middle and half width, where the air ends; per
 * radius where each is thickest (the ground, the ozone layer's middle): what each scatters, and what each takes of the light (scattered or absorbed); how each sends
 * light on (its asymmetry, per colour).
 */
export type AirLayers = {
  gas: number;
  dust: number;
  haze: number;
  ozone: [number, number];
  top: number;
  gasScatters: V3;
  gasTakes: V3;
  ozoneTakes: V3;
  dustScatters: V3;
  dustTakes: V3;
  hazeScatters: V3;
  hazeTakes: V3;
  dustG: V3;
  hazeG: number;
  /** Its own glow at night (airglow, the green line of oxygen at Earth's): its layer's middle and half width. */
  glow: [number, number];
};
/** Dust stays low, m: unless there is much of it, when the wind mixes it up through the gas (Mars: some 11 km). */
const DUST_HIGH = 1500;
/** Earth's ozone layer: its middle and its half width, m, for a gas whose scale height is Earth's. */
const OZONE_AT = 25_000;
const OZONE_WIDE = 15_000;
const EARTH_SCALE = 8000;
/** A haze of droplets (no methane to make tholins): its albedo, how far forward it sends light (Earth's aerosols). */
const WHITE_HAZE = [0.96, 0.95, 0.93];
/**
 * What ozone takes of each colour, as a share of green: the Chappuis band, averaged over what each of the eye's colours sees (its peak at 600 nm, where red is
 * seen the most), so the sky overhead at dusk stays blue, as it does (the blue hour), not purple (the 2D's own shares, at one wavelength each, lib/atmosphere.ts).
 */
const OZONE_BANDS = [0.85, 1, 0.06];
const WHITE_HAZE_G = 0.75;
/** Earth's airglow layer: its middle and half width, m (the oxygen line at 557.7 nm). */
const GLOW_AT = 95_000;
const GLOW_WIDE = 10_000;
/** The air ends so many of its scale heights up: nothing of it shows there. */
const ENDS = 12;
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

/**
 * The scale height an airless world's layers are shaped by, m: a world with no air (a black hole's planets, the disc's X-rays took it; a moon) has none,
 * and each layer's share of what it takes was 0 / 0: NaN in its tables, its meter, its eye and its glare, the whole view black (world 126, P3W-451,
 * 2026-12-13). Its optics are nothing there: it takes and scatters nothing, whatever the shape.
 */
export const EMPTY_AIR_HEIGHT = 1000;
export function airLayers(env: Environment, scaleHeight: number, radius: number): AirLayers {
  const o = optics(env.atmosphere);
  scaleHeight = Math.max(scaleHeight, EMPTY_AIR_HEIGHT);
  const gas = scaleHeight / radius;
  // (A dusty world's dust as high as its gas; a thin dust low. A haze high, more so the thicker it is: Titan's.)
  const dust = (DUST_HIGH + (scaleHeight - DUST_HIGH) * smooth(0.1, 0.6, env.atmosphere.dust)) / radius;
  const haze = (scaleHeight * (0.5 + 1.5 * smooth(0.2, 0.8, env.atmosphere.haze))) / radius;
  const ozone: [number, number] = [(OZONE_AT * scaleHeight) / EARTH_SCALE / radius, (OZONE_WIDE * scaleHeight) / EARTH_SCALE / radius];
  const glow: [number, number] = [(GLOW_AT * scaleHeight) / EARTH_SCALE / radius, (GLOW_WIDE * scaleHeight) / EARTH_SCALE / radius];
  // (Its haze as what makes it: under methane, the orange tholins of Titan the 2D's haze is (HAZE_ALBEDO); else droplets, sulphates or sea salt, pale and
  // sending light on as Earth's aerosols do.)
  const tholin = smooth(0.002, 0.03, normalizedGases(env.atmosphere).ch4);
  const hazeAlbedo = [0, 1, 2].map((c) => WHITE_HAZE[c]! + (HAZE_ALBEDO[c]! - WHITE_HAZE[c]!) * tholin);
  const each = (f: (c: 0 | 1 | 2) => number): V3 => [f(0), f(1), f(2)];
  return {
    gas,
    dust,
    haze,
    ozone,
    top: Math.max(ENDS * gas, ozone[0] + ozone[1], glow[0] + 2 * glow[1]),
    glow,
    gasScatters: each((c) => o.rayleigh[c] / gas),
    gasTakes: each((c) => (o.rayleigh[c] + o.absorb[c] - o.ozone[c]) / gas),
    // (A tent as thick, straight up, as its half width.)
    ozoneTakes: each((c) => (o.ozone[1] * OZONE_BANDS[c]!) / ozone[1]),
    dustScatters: each((c) => (o.dust[c] * DUST_ALBEDO[c]) / dust),
    dustTakes: each((c) => o.dust[c] / dust),
    hazeScatters: each((c) => (o.haze[c] * hazeAlbedo[c]!) / haze),
    hazeTakes: each((c) => o.haze[c] / haze),
    dustG: [...DUST_G],
    hazeG: WHITE_HAZE_G + (HAZE_G - WHITE_HAZE_G) * tholin,
  };
}

/** How thick each is so high up (radii): the gas, the dust, the haze, the ozone (its tent). As GLSL `densities`. */
export function densities(a: AirLayers, high: number): [number, number, number, number] {
  return [Math.exp(-high / a.gas), Math.exp(-high / a.dust), Math.exp(-high / a.haze), Math.max(0, 1 - Math.abs(high - a.ozone[0]) / a.ozone[1])];
}
/** What all of it takes of the light per radius, so thick: as GLSL `takesAt`. */
export function takesAt(a: AirLayers, d: readonly number[]): V3 {
  return [0, 1, 2].map((c) => a.gasTakes[c]! * d[0]! + a.dustTakes[c]! * d[1]! + a.hazeTakes[c]! * d[2]! + a.ozoneTakes[c]! * d[3]!) as V3;
}

/** The table's size: by how high the sun is (its sine, finer near the horizon), by the height. */
export const TABLE = { sun: 256, high: 64 } as const;
/** Where a row or a column is, 0 to 1, and back: what the shader reads by (globeGlsl.ts `sunThrough`). */
export const sunOf = (u: number) => Math.sign(u - 0.5) * (2 * Math.abs(u - 0.5)) ** 2;
export const highOf = (v: number, top: number) => v * v * top;

/**
 * The air between a place `high` up (radii) and the sun (its height's sine `sun`): its optical depth, and how much of the sun's disc is over the planet's edge from
 * there (`shows`, 0 to 1; `wide`: the sun's radius, radians: the last of it sinks little by little).
 */
export function sunPath(a: AirLayers, high: number, sun: number, wide = 0.0047): { depth: V3; shows: number } {
  const r = 1 + high;
  const dip = -Math.sqrt(Math.max(0, 1 - 1 / (r * r)));
  const shows = Math.min(1, Math.max(0, (sun - dip) / (2 * wide) + 0.5));
  const b = r * Math.max(sun, dip);
  const far = Math.max(0, -b + Math.sqrt(Math.max(0, b * b - r * r + (1 + a.top) ** 2)));
  const depth: V3 = [0, 0, 0];
  const steps = 80;
  for (let i = 0; i < steps; i++) {
    // (Closer steps near by, where the air is thickest when the sun is up.)
    const [t0, t1] = [far * (i / steps) ** 1.5, far * ((i + 1) / steps) ** 1.5];
    const t = (t0 + t1) / 2;
    const h = Math.max(0, Math.sqrt(r * r + 2 * b * t + t * t) - 1);
    const k = takesAt(a, densities(a, h));
    for (let c = 0; c < 3; c++) depth[c] = depth[c]! + k[c]! * (t1 - t0);
  }
  return { depth, shows };
}
/** How much of the sun's light is left `high` up (radii), the sun's height's sine `sun`. */
export function sunLeft(a: AirLayers, high: number, sun: number): V3 {
  const { depth, shows } = sunPath(a, high, sun);
  return depth.map((d) => shows * Math.exp(-d)) as V3;
}

/** The whole table, four numbers a place: the optical depth towards the sun, how much of its disc shows. */
export function airMassTable(a: AirLayers, wide = 0.0047): Float32Array {
  const out = new Float32Array(TABLE.sun * TABLE.high * 4);
  for (let j = 0; j < TABLE.high; j++)
    for (let i = 0; i < TABLE.sun; i++) {
      const { depth, shows } = sunPath(a, highOf(j / (TABLE.high - 1), a.top), sunOf(i / (TABLE.sun - 1)), wide);
      // (Half floats hold up to 65504: deeper than that is dark anyway.)
      out.set([...depth.map((d) => Math.min(d, 6e4)), shows], (j * TABLE.sun + i) * 4);
    }
  return out;
}
