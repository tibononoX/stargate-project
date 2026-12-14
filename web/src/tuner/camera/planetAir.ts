// One of a system's other planets as its own air shows it from far off (docs/real-sky-plan/08 phase 3; the owner, 2026-12-14: "so it can have its real
// texture in the sky (and atmosphere ..."): how its light lies over its disc and round it. The model the giant's air is drawn by (glSky360.ts giantSunAt,
// giantAirAt: the 2D game's lib/limbAir.ts worked out in three dimensions), each planet's own numbers from its real air (air.ts airLayers, neighbours.ts
// airOf), its heights as they are (not the giant's, drawn twenty times thicker): one layer thinning out by its scale height over its ground, or over a
// thick air's cloud deck. What it sends the eye at a place of its face: its ground (or its clouds, a veil by their share: their two-stream reflectance over
// the ground's) lit through its air and seen through it, as much as two streams let through (Bohren 1987: what its air scatters goes on, what it swallows
// does not), and its air's own light, once scattered (its gas's blue, Rayleigh's; its dust's and its haze's colour, mostly forward, Henyey and Greenstein's),
// lit as it is there, each height by the sunlight that reaches it: past its terminator its high air still lit a while, reddened, a soft terminator; round
// its limb what a way grazing it meets. Airless, its ground as the Moon's (Lommel and Seeliger's: as bright to its rim as it is full, as the sky
// draws its moons). How bright the planet is on the whole stays what it reflects (phase 2): this lays that light over its disc (`spreadOf`, by its
// phase). The shader's functions (PLANET_AIR_GLSL) and their twins here. Pure.
import type { V3 } from './heavens.ts';

/**
 * A planet's air as the sky draws it far off: its scale height over its radius (its scattering's, by what each layer scatters: air.ts); straight up, what
 * its gas scatters (Rayleigh's), what its dust and its haze scatter, what all of it takes (scattered or swallowed), by colour; how far forward its dust and
 * haze send light (their g); its clouds' share of its face and what their deck reflects alone (two streams, over nothing). None: airless (its ground as the
 * Moon's). `lambert`: no air drawn, its face a Lambert ball's (a giant, till its own look).
 */
export type PlanetAir = { height: number; rayleigh: V3; mie: V3; takes: V3; g: number; clouds: number; deck: number };
/** A way grazing its air: what of it is lit and drawn, in scale heights over its ground (its limb's light fades out from 7 to 9, as the giant's). */
export const AIR_REACH = 9;
/** How far out its air is drawn round its disc, in its radii (1 airless or a plain ball). */
export const reachOf = (air: PlanetAir | null) => 1 + (air ? AIR_REACH * air.height : 0);

const PI = Math.PI;
const RAY = 3 / (16 * PI);
const HG = 1 / (4 * PI);
const each = (f: (c: number) => number) => [f(0), f(1), f(2)] as unknown as V3;
const chapOf = (air: PlanetAir) => Math.sqrt(PI / 2 / air.height);
/** What its air takes of the sunlight on its way, less what its dust and haze send on forward (which goes on). */
const forward = (air: PlanetAir) => each((c) => air.takes[c]! - air.g * air.mie[c]!);

/**
 * The way the sunlight comes to its air where its sun is `e` (its cosine) over the horizon: how many times its air straight up it crosses, and the share of
 * its air it lights (from the top down): all of it under a sun over its horizon; under it, only the air over its planet's shadow, the light grazing lower
 * on its way (from one side of the place to both).
 */
function sunWay(air: PlanetAir, e: number): { m0: number; top: number; high: number } {
  const chap = chapOf(air);
  if (e >= 0) return { m0: Math.min(chap, 1 / Math.max(e, 1e-3)), top: 1, high: 0 };
  const high = (1 / Math.sqrt(Math.max(1 - e * e, 1e-6)) - 1) / air.height;
  return { m0: chap * (2 - Math.exp(-high)), top: Math.exp(-high), high };
}
/** What its air scatters towards the eye, as a share of all it takes, by colour (`c`: the cosine between its sun and the way the eye looks). */
function scattered(air: PlanetAir, c: number): V3 {
  const hg = (HG * (1 - air.g * air.g)) / Math.max(1 + air.g * air.g - 2 * air.g * c, 1e-6) ** 1.5;
  return each((k) => (air.rayleigh[k]! * RAY * (1 + c * c) + air.mie[k]! * hg) / Math.max(air.takes[k]!, 1e-6));
}
/**
 * The light its air sends the eye over a place of its face, the eye's way crossing `m` times its air straight up: once scattered, in a layer lit from the
 * top down (Chandrasekhar's single scattering in a flat layer: as much as its air sends that way, m over m + m0 of it as it saturates), the sunlight on
 * its way swallowed less what its dust and haze send on.
 */
export function faceAir(air: PlanetAir, e: number, m: number, c: number): V3 {
  const { m0, top } = sunWay(air, e);
  const f = forward(air);
  const s = scattered(air, c);
  return each((k) => {
    const t = Math.max(air.takes[k]!, 1e-6);
    const m1 = (m0 * f[k]!) / t;
    return ((s[k]! * m) / (m + m1)) * (1 - Math.exp(-t * top * (m + m1)));
  });
}
/** The light its air sends the eye along a way grazing it `z` scale heights up, `column` times its air straight up, lit as it is there (its limb). */
export function limbAir(air: PlanetAir, e: number, z: number, column: number, c: number): V3 {
  const { m0, high } = sunWay(air, e);
  const f = forward(air);
  const s = scattered(air, c);
  const lit = e >= 0 ? 1 : Math.exp(-Math.max(0, high - z));
  return each((k) => s[k]! * lit * Math.exp(-f[k]! * m0 * Math.exp(-Math.max(high, z))) * (1 - Math.exp(-air.takes[k]! * column)));
}
/**
 * What of the light goes through its air along a way `m` times its air straight up, by colour, by two streams (Bohren 1987: a layer that scatters as much as
 * (1 - g) tau sends back (1 - g) tau / (2 + (1 - g) tau) of it, the rest goes on), less what it swallows.
 */
export function throughAir(air: PlanetAir, m: number): V3 {
  return each((k) => {
    const scatters = air.rayleigh[k]! + (1 - air.g) * air.mie[k]!;
    const swallows = Math.max(0, air.takes[k]! - air.rayleigh[k]! - air.mie[k]!);
    return (Math.exp(-swallows * m) * 2) / (2 + scatters * m);
  });
}
/** What its air sends back of what comes up from below, by two streams (its light between its ground and its air bounced again: Bohren 1987). */
export function backAir(air: PlanetAir): V3 {
  return each((k) => {
    const scatters = air.rayleigh[k]! + (1 - air.g) * air.mie[k]!;
    return scatters / (2 + scatters);
  });
}
/** What its ground and its clouds reflect where its ground reflects `g`: its clouds' share a veil over it (their deck's reflectance, and the ground's under it). */
export function underAir(air: PlanetAir, g: number): number {
  const d = air.deck;
  return air.clouds * (d + ((1 - d) * (1 - d) * g) / (1 - d * g)) + (1 - air.clouds) * g;
}
/**
 * The light of a place of its face, per light on it (by colour): its ground reflecting `ground` there, its sun `mu0` (cosine) over its horizon, the eye
 * `mu` over it, `c` the cosine between its sun and the way the eye looks.
 */
export function faceLight(air: PlanetAir | null, lambert: boolean, ground: V3, mu: number, mu0: number, c: number): V3 {
  const lit = Math.max(mu0, 0);
  if (lambert) return each((k) => (ground[k]! * lit) / PI);
  if (!air) return each((k) => (ground[k]! * lit) / (lit + Math.max(mu, 1e-3)) / (4 * PI));
  const chap = chapOf(air);
  const m = Math.min(chap, 1 / Math.max(mu, 1e-3));
  const light = faceAir(air, mu0, m, c);
  const [down, up, back] = [throughAir(air, Math.min(chap, 1 / Math.max(lit, 1e-3))), throughAir(air, m), backAir(air)];
  return each((k) => {
    const under = underAir(air, ground[k]!);
    return ((under * lit) / PI) * (down[k]! * up[k]!) / (1 - back[k]! * under) + light[k]!;
  });
}
/** The light round its limb `q` of its radii from its middle, per light on it: what a way grazing its air there meets, `e` its sun's cosine at the place under it. */
export function limbLight(air: PlanetAir, q: number, e: number, c: number): V3 {
  const z = (q - 1) / air.height;
  const fade = 1 - smooth(AIR_REACH - 2, AIR_REACH, z);
  const light = limbAir(air, e, z, 2 * chapOf(air) * Math.exp(-z), c);
  return each((k) => light[k]! * fade);
}
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

/**
 * How its light lies over its disc and round it, by its phase (`alpha`, radians, 0 full): all its face's and its limb's light summed (its radii squared),
 * over pi, by colour: what the sky divides by so that the whole is all its light (glSky360.ts: as a Lambert ball's (2/3) Russell's law was), its ground its
 * mean (`ground`). Seen from far off along its own -z, its sun towards +x.
 */
export function spreadOf(air: PlanetAir | null, lambert: boolean, ground: V3, alpha: number): V3 {
  const s = [Math.sin(alpha), 0, Math.cos(alpha)];
  const c = -Math.cos(alpha);
  const sum = [0, 0, 0];
  const [RINGS, ROUND] = [24, 48];
  for (let k = 0; k < RINGS; k++) {
    const q = Math.sqrt((k + 0.5) / RINGS);
    const mu = Math.sqrt(1 - q * q);
    for (let j = 0; j < ROUND; j++) {
      const phi = ((j + 0.5) / ROUND) * 2 * PI;
      const [x, y] = [q * Math.cos(phi), q * Math.sin(phi)];
      const l = faceLight(air, lambert, ground, mu, x * s[0]! + y * s[1]! + mu * s[2]!, c);
      for (let n = 0; n < 3; n++) sum[n]! += (l[n]! * PI) / (RINGS * ROUND);
    }
  }
  if (air && !lambert) {
    const reach = reachOf(air);
    const STEPS = 16;
    for (let k = 0; k < STEPS; k++) {
      const q = 1 + ((k + 0.5) / STEPS) * (reach - 1);
      for (let j = 0; j < ROUND; j++) {
        const phi = ((j + 0.5) / ROUND) * 2 * PI;
        const l = limbLight(air, q, Math.cos(phi) * s[0]!, c);
        for (let n = 0; n < 3; n++) sum[n]! += (l[n]! * q * ((reach - 1) / STEPS) * 2 * PI) / ROUND;
      }
    }
  }
  return each((n) => Math.max(sum[n]! / PI, 1e-12));
}

/**
 * The same on the graphics card: each planet's air read from its row of the sky's picture of them (`a0` its gas's scattering and its height, `a1` its dust's
 * and haze's and their g, `a2` all it takes and its clouds' share, its deck's reflectance in `a3.w`); its height 0 airless, under 0 a plain Lambert ball.
 */
export const PLANET_AIR_GLSL = `
// The way the sunlight comes to its air: how many times its air straight up it crosses (x), the share of it lit from the top down (y), where its shadow ends (z).
vec3 planetSunWay(vec4 a0, float e) {
  float chap = sqrt(1.5707963 / a0.w);
  if (e >= 0.0) return vec3(min(chap, 1.0 / max(e, 1e-3)), 1.0, 0.0);
  float high = (inversesqrt(max(1.0 - e * e, 1e-6)) - 1.0) / a0.w;
  return vec3(chap * (2.0 - exp(-high)), exp(-high), high);
}
vec3 planetScattered(vec4 a0, vec4 a1, vec4 a2, float c) {
  float g = a1.w;
  return (a0.rgb * ${RAY.toFixed(7)} * (1.0 + c * c) + a1.rgb * ${HG.toFixed(7)} * (1.0 - g * g) / pow(max(1.0 + g * g - 2.0 * g * c, 1e-6), 1.5)) / max(a2.rgb, vec3(1e-6));
}
vec3 planetFaceAir(vec4 a0, vec4 a1, vec4 a2, float e, float m, float c) {
  vec3 w = planetSunWay(a0, e);
  vec3 t = max(a2.rgb, vec3(1e-6));
  vec3 m1 = w.x * (a2.rgb - a1.w * a1.rgb) / t;
  return planetScattered(a0, a1, a2, c) * m / (m + m1) * (1.0 - exp(-t * w.y * (m + m1)));
}
vec3 planetLimbAir(vec4 a0, vec4 a1, vec4 a2, float e, float z, float column, float c) {
  vec3 w = planetSunWay(a0, e);
  float lit = e >= 0.0 ? 1.0 : exp(-max(0.0, w.z - z));
  return planetScattered(a0, a1, a2, c) * lit * exp(-(a2.rgb - a1.w * a1.rgb) * w.x * exp(-max(w.z, z))) * (1.0 - exp(-a2.rgb * column));
}
vec3 planetThrough(vec4 a0, vec4 a1, vec4 a2, float m) {
  return exp(-max(a2.rgb - a0.rgb - a1.rgb, vec3(0.0)) * m) * 2.0 / (2.0 + (a0.rgb + (1.0 - a1.w) * a1.rgb) * m);
}
vec3 planetFace(vec4 a0, vec4 a1, vec4 a2, float deck, vec3 ground, float mu, float mu0, float c) {
  float lit = max(mu0, 0.0);
  if (a0.w < 0.0) return ground * lit / 3.1415927;
  if (a0.w == 0.0) return ground * lit / (lit + max(mu, 1e-3)) / 12.566371;
  float chap = sqrt(1.5707963 / a0.w);
  float m = min(chap, 1.0 / max(mu, 1e-3));
  vec3 under = a2.w * (deck + (1.0 - deck) * (1.0 - deck) * ground / (1.0 - deck * ground)) + (1.0 - a2.w) * ground;
  vec3 scatters = a0.rgb + (1.0 - a1.w) * a1.rgb;
  vec3 back = scatters / (2.0 + scatters);
  return under * lit / 3.1415927 * planetThrough(a0, a1, a2, min(chap, 1.0 / max(lit, 1e-3))) * planetThrough(a0, a1, a2, m) / (1.0 - back * under) + planetFaceAir(a0, a1, a2, mu0, m, c);
}
vec3 planetLimb(vec4 a0, vec4 a1, vec4 a2, float q, float e, float c) {
  float z = (q - 1.0) / a0.w;
  return planetLimbAir(a0, a1, a2, e, z, 2.0 * sqrt(1.5707963 / a0.w) * exp(-z), c) * (1.0 - smoothstep(${AIR_REACH - 2}.0, ${AIR_REACH}.0, z));
}`;
