// The sky and its bodies on the graphics card (docs/GL_PLAN.md, phase 1): what PlanetScene drew with CSS and SVG
// behind the gas giant's light, on one canvas over the part of the scene on screen. In order:
//  - the sky: the painted sky of the old planets (their CSS gradient, read once), the computed one over it (by the
//    air, lib/atmosphere.ts), the aureoles round the sun and a close pair's second sun;
//  - the stars, points turning about the pole with the planet's day, the bright ones twinkling;
//  - the system's other lights (a second sun, a companion, the bright planets, a quiet black hole's ring, the near
//    planets' discs with their air's glow, lib/limbAir.ts), added to the sky (screen);
//  - the sun's glare and disc (its low outline from lib/sunShimmer.ts, the same figures, smeared by the air), or a
//    black hole sun, drawn once into a texture from lib/blackHole.ts's shape and blurred there; added (screen);
//  - the gas giant's dark side and the moons, over it all.
// Everything farther than the gas giant and the moons is hidden behind them (their discs, `holes`); the air's
// turbulence on each body (lib/airShimmer.ts) is undone per pixel. Drawn as the sky changes (a React render) and on
// the game clock's beat only while something in it moves: the stars turning (as often as their outermost moves a
// quarter of a pixel), the twinkle (a fortieth of its swing), a low sun's outline, the air's sway, a pulsar.
// Pure helpers are tested (test/glSky.test.ts); the shaders mirror them.
import { cssColors, seededRandom, type HoleView, type Rgb } from '@stargate/shared';
import { airSway, type AirLook } from './airShimmer.ts';
import { ARM_BAND_OPACITY, ARM_BANDS, BLACK_HOLE, type ArcStreak, DOME_PROFILE, DOME_SLOPES, edgeColors, edgeStreaks, faceArms, faceColors, holeBlur } from './blackHole.ts';
import type { Box } from './bounds.ts';
import { GLOW_IN, GLOW_OUT, type LimbGlow } from './limbAir.ts';
import type { Disc } from './occlusion.ts';
import { SHIMMER_DEFAULTS as SHIMMER } from './sunShimmer.ts';
import { canvasOf, releaseSurface, surfaceFor, type Surface } from './glSurface.ts';
import { requestProgram, resolveAll, type Program, type ProgramRef } from './glProgram.ts';

/** A colour, 0-1 channels and alpha (not premultiplied). */
export type Rgba = [number, number, number, number];
/** A gradient's stop: where (in the gradient's own units), and its colour. */
export type GradStop = { at: number; color: Rgba };

/** The air's turbulence on a body (lib/airShimmer.ts), its radius (px) and its own seed. */
export type Seeing = { look: AirLook; seed: number; r: number };

export type SkyLight =
  /** A point of light: a star or a planet, its glare round it; `cover`: what else hides it (a close pair's first sun in front of its second). */
  | { kind: 'point'; x: number; y: number; r: number; glow: number; halo: Rgba; color: Rgba; opacity: number; seeing: Seeing | null; cover?: Disc[] }
  /** A quiet black hole far off: a thin ring of bent light. */
  | { kind: 'ring'; x: number; y: number; r: number; width: number; color: Rgba; opacity: number }
  /**
   * A near planet's disc: lit on its sun's side (`toward`, radians), its glare and its air's glow; a giant's `bands`
   * (`skyBands`): how strong, its poles' tilt (radians), how many, where they start.
   */
  | { kind: 'disc'; x: number; y: number; r: number; halo: number; haloOpacity: number; haloColor: Rgba; color: Rgba; lit: number; toward: number; glow: LimbGlow | null; opacity: number; seeing: Seeing | null; bands?: Bands | null };

/** A giant neighbour's bands across its disc: how strong (0 none), its poles' tilt (radians), how many from pole to pole, where they start. */
export type Bands = { strength: number; tilt: number; count: number; phase: number };

/**
 * A near giant neighbour's bands, as its disc shows them (shared sky.ts `neighbourLook`'s air): a gas giant's belts
 * and zones plain, an ice giant's faint; its poles tilted by its own seed (`hash`), none where the disc is too small
 * to show them (px).
 */
export function skyBands(air: string | undefined, r: number, hash: number): Bands | null {
  const strength = air === 'giant' ? 0.2 : air === 'ice giant' ? 0.06 : 0;
  const shows = Math.min(1, Math.max(0, (r - 4) / 8));
  if (strength * shows <= 0) return null;
  const random = seededRandom(hash, 180);
  const tilt = (random() - 0.5) * 0.6;
  const count = air === 'giant' ? 7 + Math.floor(random() * 5) : 3 + Math.floor(random() * 3);
  return { strength: strength * shows, tilt, count, phase: random() * 2 * Math.PI };
}

export type SkySun = {
  x: number;
  y: number;
  /** Its radius as drawn (px), how much its wide glare spreads along the horizon, its height over its width. */
  radius: number;
  spread: number;
  ratio: number;
  /** The wide glare's and the close glare's colours, their alpha times their opacity. */
  bloom: Rgba;
  corona: Rgba;
  /** How far the wide and the close glare reach (its radii), and how bright it is as a light for the bloom (`sunGlare`). */
  reach: [number, number];
  light: number;
  /** A pulsar's flicker: its period (s). */
  pulse: number | null;
  /** What else hides it: a close pair's second sun passing in front of it. */
  cover?: Disc[];
  /** Its disc (lib/sunShimmer.ts): radius, height ratio, shimmer, grain, seed, the horizon (px), its colour, its limb's (its alpha how far it goes that way), where its rim fades, the air's smear (px), opacity. */
  disc: { r: number; ratio: number; shimmer: number; grain: number; seed: number; horizon: number; core: Rgba; limb: Rgba; rim: number; smear: [number, number]; opacity: number } | null;
  /** A black hole instead (lib/blackHole.ts): its radius as drawn, its disc's light (0-255), tilt (degrees), opacity, seed, view, the air's smear and sway. */
  hole: { r: number; color: Rgb; tilt: number; opacity: number; seed: number; view: HoleView; smear: [number, number]; seeing: Seeing } | null;
};

export type SkyMoon = { x: number; y: number; r: number; lit: number; toward: number; tint: Rgba; opacity: number; holes: Disc[]; seeing: Seeing | null };

export type SkyFrame = {
  /** The part of the scene the canvas covers (px in the scene). */
  box: Box;
  /** A painted sky (`linearGradientOf`), or none. */
  painted: LinearGradient | null;
  /** The computed sky: stops by height (px), and how much of it shows over a painted one. */
  sky: { stops: GradStop[]; opacity: number };
  /** The aureoles: centre, radii (px) and stops by the distance (1 at the radii). */
  aureoles: { x: number; y: number; rx: number; ry: number; stops: GradStop[] }[];
  /** What hides the stars, the lights and the sun: the gas giant and the moons. */
  holes: Disc[];
  /** The stars: their path data (lib/scene.ts), the pole, the scale, how much shows, their angle now (degrees), which way they turn, the day (ms), how far the outermost is from the pole (px), and whether they hold still (a time set by hand). */
  stars: { dim: string; bright: string; pole: { x: number; y: number }; k: number; opacity: number; angle: number; turn: number; dayMs: number; reach: number; still: boolean } | null;
  lights: SkyLight[];
  sun: SkySun | null;
  /** The gas giant's dark side: its disc, how dark, the air's mask by height, the moons in front, its turbulence. */
  giantDark: { x: number; y: number; r: number; opacity: number; air: { y: number; a: number }[] | null; holes: Disc[]; seeing: Seeing | null } | null;
  /** The moons, farthest first, each hidden where a nearer one covers it. */
  moons: SkyMoon[];
  /** Under the sea (lib/realms.ts): the sun's place across (px), how bright the day above is (0 to 1), the floor's height (px). */
  water: { sunX: number; day: number; floor: number } | null;
  /** A cavern's opening in its vault (px), and the open sky's stops (by height, px) seen through it. */
  cave: { opening: { x: number; y: number; rx: number; ry: number }; stops: GradStop[] } | null;
};

/** A CSS colour as 0-1 channels and alpha (null: unreadable). */
export function rgbaOf(css: string): Rgba | null {
  const c = cssColors(css)[0];
  return c ? [c.r / 255, c.g / 255, c.b / 255, c.a] : null;
}

export const rgba01 = (c: Rgb, a = 1): Rgba => [c.r / 255, c.g / 255, c.b / 255, a];

/** A linear gradient on the scene: t = (p - start) · (dx, dy), 0 at its start, 1 at its end. */
export type LinearGradient = { x: number; y: number; dx: number; dy: number; stops: GradStop[] };

/** Splits a list at its top-level commas. */
function splitTop(s: string): string[] {
  const out: string[] = [];
  let depth = 0;
  let from = 0;
  for (let i = 0; i < s.length; i++) {
    const c = s[i];
    if (c === '(') depth++;
    else if (c === ')') depth--;
    else if (c === ',' && depth === 0) {
      out.push(s.slice(from, i).trim());
      from = i + 1;
    }
  }
  out.push(s.slice(from).trim());
  return out.filter(Boolean);
}

const COLOR_RE = /#[0-9a-f]{3,8}\b|\b(?:rgba?|hsla?)\([^()]*\)|\b[a-z]+\b/i;

/**
 * A CSS linear-gradient (or a plain colour) over a box `w` × `h`, as the browser lays it out: its angle (degrees, or
 * `to` a side or a corner), its line as long as the box needs, its stops where CSS puts them (missing positions
 * spread evenly, none before the one before). Null if it can't be read.
 */
export function linearGradientOf(css: string, w: number, h: number): LinearGradient | null {
  const m = /^\s*linear-gradient\(([\s\S]*)\)\s*$/i.exec(css);
  if (!m) {
    if (/gradient\(/i.test(css)) return null;
    const c = rgbaOf(css);
    return c ? { x: 0, y: 0, dx: 0, dy: 0, stops: [{ at: 0, color: c }] } : null;
  }
  const parts = splitTop(m[1]!);
  let angle = Math.PI;
  const first = parts[0] ?? '';
  const unit = /^(-?[\d.]+)(deg|turn|rad|grad)$/i.exec(first);
  if (unit) {
    const v = Number(unit[1]);
    const u = unit[2]!.toLowerCase();
    angle = u === 'deg' ? (v * Math.PI) / 180 : u === 'turn' ? v * 2 * Math.PI : u === 'grad' ? (v * Math.PI) / 200 : v;
    parts.shift();
  } else if (/^to\s/i.test(first)) {
    const sides = first.toLowerCase();
    const top = sides.includes('top');
    const bottom = sides.includes('bottom');
    const left = sides.includes('left');
    const right = sides.includes('right');
    const corner = Math.atan2(h, w);
    if ((top || bottom) && (left || right)) angle = top ? (right ? corner : -corner) : right ? Math.PI - corner : Math.PI + corner;
    else angle = top ? 0 : right ? Math.PI / 2 : left ? (3 * Math.PI) / 2 : Math.PI;
    parts.shift();
  }
  const sin = Math.sin(angle);
  const cos = Math.cos(angle);
  const len = Math.max(1e-6, Math.abs(w * sin) + Math.abs(h * cos));
  const raw: { at: number | null; color: Rgba }[] = [];
  for (const part of parts) {
    const cm = COLOR_RE.exec(part);
    if (!cm) continue;
    const color = rgbaOf(cm[0]);
    if (!color) continue;
    const rest = part.slice(0, cm.index) + part.slice(cm.index + cm[0].length);
    const at = [...rest.matchAll(/(-?[\d.]+)(%|px)/g)].map((p) => (p[2] === '%' ? Number(p[1]) / 100 : Number(p[1]) / len));
    if (at.length === 0) raw.push({ at: null, color });
    for (const a of at) raw.push({ at: a, color });
  }
  if (raw.length === 0) return null;
  if (raw[0]!.at === null) raw[0]!.at = 0;
  if (raw[raw.length - 1]!.at === null) raw[raw.length - 1]!.at = 1;
  let most = -Infinity;
  for (const s of raw) if (s.at !== null) s.at = most = Math.max(most, s.at);
  for (let i = 0; i < raw.length; i++) {
    if (raw[i]!.at !== null) continue;
    let j = i;
    while (raw[j]!.at === null) j++;
    const a = raw[i - 1]!.at!;
    const b = raw[j]!.at!;
    for (let k = i; k < j; k++) raw[k]!.at = a + ((b - a) * (k - i + 1)) / (j - i + 1);
    i = j;
  }
  const dx = sin;
  const dy = -cos;
  return { x: w / 2 - (dx * len) / 2, y: h / 2 - (dy * len) / 2, dx: dx / len, dy: dy / len, stops: raw.map((s) => ({ at: s.at!, color: s.color })) };
}

/** The stars' places from their path data (lib/scene.ts: a dot `M x,y h0.01` each), x and y in turn. */
export function starPoints(d: string): Float32Array {
  const out: number[] = [];
  for (const m of d.matchAll(/M\s*(-?[\d.]+)[\s,]+(-?[\d.]+)/g)) out.push(Number(m[1]), Number(m[2]));
  return new Float32Array(out);
}

/** The bright stars' twinkle (app.css `scene-twinkle`): 1 to 0.55 and back over 3.5 s each way, eased, a fortieth of the swing at a time. */
const TWINKLE = [1, 0.991, 0.963, 0.916, 0.851, 0.775, 0.699, 0.634, 0.587, 0.559, 0.55];
export const TWINKLE_SECONDS = 3.5;
export function twinkleAt(seconds: number): number {
  const cycle = seconds / TWINKLE_SECONDS;
  const turn = ((cycle % 2) + 2) % 2;
  const f = turn < 1 ? turn : 2 - turn;
  const x = f * 10;
  const i = Math.min(9, Math.floor(x));
  const v = TWINKLE[i]! + (TWINKLE[i + 1]! - TWINKLE[i]!) * (x - i);
  return 1 - (Math.round(((1 - v) / 0.45) * 40) / 40) * 0.45;
}

/** A pulsar's flicker (app.css `sun-pulse`): 1 to 0.45 and back each `period` seconds, eased, in 64 steps of its swing. */
export function pulseAt(seconds: number, period: number): number {
  const f = (((seconds / period) % 1) + 1) % 1;
  const half = f < 0.5 ? f * 2 : 2 - f * 2;
  const e = half * half * (3 - 2 * half);
  return 1 - Math.round(e * 64) / 64 * 0.55;
}

/** The sun's glares' fade (PlanetScene's `fadeStops`): a bright core and a long tail, no edge. */
export const FADE_T = [0, 0.04, 0.09, 0.15, 0.22, 0.31, 0.42, 0.55, 0.7, 0.85, 1];
const fall = (t: number) => 0.6 * Math.exp(-t / 0.12) + 0.4 * Math.exp(-t / 0.35);
export const FADE_A = FADE_T.map((t) => Math.min(1, Math.max(0, (fall(t) - fall(1) * t) / (1 - fall(1)))));

/** An aureole's stops (PlanetScene's `aureole`): from its inner colour by the sun to its outer one, fading with no edge. */
export function aureoleStops(glow: { inner: string; outer: string }): { t: number; r: number; g: number; b: number; a: number }[] {
  const parse = (css: string) => {
    const n = css.match(/[\d.]+/g)!.map(Number);
    return { r: n[0]!, g: n[1]!, b: n[2]!, a: n[3] ?? 1 };
  };
  const inner = parse(glow.inner);
  const outer = parse(glow.outer);
  const curve = (t: number) => 0.55 * Math.exp(-t / 0.1) + 0.45 * Math.exp(-t / 0.33);
  const end = curve(1);
  return [0, 0.03, 0.07, 0.12, 0.18, 0.26, 0.36, 0.48, 0.62, 0.8, 1].map((t) => {
    const m = Math.min(1, t / 0.35);
    const mix = (u: number, v: number) => u + (v - u) * m;
    const strength = Math.max(0, (curve(t) - end * t) / (1 - end));
    return { t, r: mix(inner.r, outer.r), g: mix(inner.g, outer.g), b: mix(inner.b, outer.b), a: Math.min(1, mix(inner.a, outer.a / 0.25) * strength) };
  });
}

/** The air's hold on a body at `seconds`: its sway (px), the tangent of its shear, its height ratio. */
export function airNow(s: Seeing | null, seconds: number, still: boolean): [number, number, number] {
  if (!s) return [0, 0, 1];
  const ratio = s.look.ratio < 0.999 ? s.look.ratio : 1;
  if (still || s.look.sway <= 0.05) return [0, 0, ratio];
  const { shift, shear } = airSway(seconds, s.look, s.r, s.seed);
  return [shift, Math.tan((shear * Math.PI) / 180), ratio];
}

/** Where a point `p` of a body centred at `c` shows through the air (features/AirShimmer.tsx's transform). */
export function throughAir(p: { x: number; y: number }, c: { x: number; y: number }, air: [number, number, number]): { x: number; y: number } {
  const ry = (p.y - c.y) * air[2];
  return { x: c.x + (p.x - c.x) + air[1] * ry + air[0], y: c.y + ry };
}

/** And back: the body's own point that shows at `p` (the shaders' `unair`). */
export function backThroughAir(p: { x: number; y: number }, c: { x: number; y: number }, air: [number, number, number]): { x: number; y: number } {
  let x = p.x - c.x - air[0];
  const y = p.y - c.y;
  x -= air[1] * y;
  return { x: c.x + x, y: c.y + y / air[2] };
}

/** The black hole's texture: its half-size (px) round its centre, as the shape and its blur need. */
export function holeExtent(r: number, view: HoleView, sigma: number): number {
  const u = BLACK_HOLE.ring * r;
  return (view === 'face' ? BLACK_HOLE.swirl * 1.12 : BLACK_HOLE.disc * 1.06) * u + 3 * sigma + 2;
}

/** The passes the day/night bench can switch off (bench/DayNight.tsx). */
export type SkyPass = 'sky' | 'stars' | 'lights' | 'sun' | 'giant' | 'moons';

/**
 * How much brighter than white the sun's disc is as a light for the bloom (lib/glBloom.ts): the lens's bloom, over the
 * glare the sky draws round it (the air's: its aureole, spread along the horizon when low, coloured by the air).
 */
export const SUN_BLOOM = 12;

/**
 * The glare of a sun `size` times as wide in the sky as ours (the owner's request, 2026-12-06: a red dwarf's, seen near
 * and big, drowned the picture in white: it should fit in it): how far its wide and its close glare reach (its radii),
 * how bright it is for the bloom, how much it takes the colour of the sky it stands in (`sunIn`), 0 to 1. A wide sun
 * gives its planet no more light than ours does, spread over its whole face: it dazzles less.
 */
export function sunGlare(size: number): { reach: [number, number]; light: number; blend: number } {
  const big = Math.max(1, size);
  return { reach: [1 + 3 / Math.sqrt(big), 1 + 1.4 / Math.sqrt(big)], light: SUN_BLOOM / big ** 3.8, blend: Math.min(1, 1.2 * Math.log2(big)) };
}

/** A sun's face, limb and glare in the hue of the sky it stands in (`sky`), as much as `blend`: nearly white in its middle, more of that hue towards its limb and round it. */
export function sunIn(sky: Rgb, blend: number, own: { core: Rgba; corona: Rgba; bloom: Rgba }): { core: Rgba; limb: Rgba; corona: Rgba; bloom: Rgba } {
  const top = Math.max(1, sky.r, sky.g, sky.b);
  const lifted = (up: number) => [sky.r, sky.g, sky.b].map((c) => c / top + (1 - c / top) * up);
  const towards = (c: Rgba, up: number): Rgba => {
    const to = lifted(up);
    return [c[0] + (to[0]! - c[0]) * blend, c[1] + (to[1]! - c[1]) * blend, c[2] + (to[2]! - c[2]) * blend, c[3]];
  };
  const limb = lifted(0.42);
  return { core: towards(own.core, 0.82), limb: [limb[0]!, limb[1]!, limb[2]!, blend], corona: towards(own.corona, 0.4), bloom: towards(own.bloom, 0.1) };
}
const passesOff = new Set<SkyPass>();
let passesChanged = 0;
export function setSkyPassOff(pass: SkyPass, off: boolean) {
  if (off) passesOff.add(pass);
  else passesOff.delete(pass);
  passesChanged++;
}

const f = (n: number) => n.toFixed(6);

const VS = `#version 300 es
layout(location = 0) in vec2 a_unit;
uniform vec4 u_view;
uniform vec4 u_quad;
out vec2 v_pos;
void main() {
  v_pos = u_quad.xy + a_unit * u_quad.zw;
  vec2 c = (v_pos - u_view.xy) / u_view.zw;
  gl_Position = vec4(c.x * 2.0 - 1.0, 1.0 - c.y * 2.0, 0.0, 1.0);
}`;

const COMMON = `#version 300 es
precision highp float;
uniform vec3 u_holes[8];
uniform int u_holeCount;
uniform float u_px;
out vec4 o;
// Coverage of a fill whose signed distance (negative inside) is d; w: a pixel in the same units.
float fillCov(float d, float w) { return clamp(0.5 - d / max(w, 1e-6), 0.0, 1.0); }
// Coverage of a line 'width' wide whose middle is d away (a pixel's box over it).
float lineCov(float d, float width, float w) {
  d = abs(d);
  w = max(w, 1e-6);
  return clamp((min(d + 0.5 * w, 0.5 * width) - max(d - 0.5 * w, -0.5 * width)) / w, 0.0, 1.0);
}
float ellipseSd(vec2 p, vec2 r) {
  float k0 = length(p / r);
  float k1 = length(p / (r * r));
  return k1 < 1e-9 ? -min(r.x, r.y) : k0 * (k0 - 1.0) / k1;
}
vec4 over(vec4 src, vec4 dst) { return src + dst * (1.0 - src.a); }
vec4 pm(vec4 c) { return vec4(c.rgb * c.a, c.a); }
// A body's lit shape (GasGiant.tsx litShape), in its radii, lit towards +x.
float litSd(vec2 q, float lit) {
  float rx = max(1e-4, abs(1.0 - 2.0 * lit));
  float disc = length(q) - 1.0;
  float ell = ellipseSd(q, vec2(rx, 1.0));
  return lit > 0.5 ? min(max(-q.x, disc), ell) : max(max(-q.x, disc), -ell);
}
// The body's own point seen at p through the air (sway, shear, flattening about c).
vec2 unair(vec2 p, vec2 c, vec3 air) {
  vec2 r = p - c;
  r.x -= air.x;
  r.x -= air.y * r.y;
  r.y /= air.z;
  return r;
}
// What the nearer bodies leave of p.
float unhidden(vec2 p) {
  float k = 1.0;
  for (int i = 0; i < 8; i++) {
    if (i >= u_holeCount) break;
    vec3 h = u_holes[i];
    k *= 1.0 - fillCov(length(p - h.xy) - h.z, u_px);
  }
  return k;
}
`;

const MAX_STOPS = 48;
const FS_SKY = `${COMMON}
in vec2 v_pos;
uniform vec4 u_stop[${MAX_STOPS}];
uniform float u_at[${MAX_STOPS}];
uniform ivec2 u_grad[5];
uniform vec4 u_painted;
uniform float u_skyOpacity;
uniform vec4 u_aur[2];
uniform vec4 u_water;
uniform vec4 u_waterBox;
uniform vec4 u_opening;
vec4 grad(int g, float t) {
  ivec2 r = u_grad[g];
  if (r.y == 0) return vec4(0.0);
  if (t <= u_at[r.x]) return u_stop[r.x];
  for (int i = 1; i < ${MAX_STOPS}; i++) {
    if (i >= r.y) break;
    int j = r.x + i;
    if (t <= u_at[j]) {
      float a = u_at[j - 1];
      float b = u_at[j];
      return mix(u_stop[j - 1], u_stop[j], b > a ? (t - a) / (b - a) : 1.0);
    }
  }
  return u_stop[r.x + r.y - 1];
}
void main() {
  vec4 c = grad(0, dot(v_pos - u_painted.xy, u_painted.zw));
  c = over(grad(1, v_pos.y) * u_skyOpacity, c);
  for (int i = 0; i < 2; i++) {
    if (u_grad[2 + i].y > 0) c = over(grad(2 + i, length((v_pos - u_aur[i].xy) / u_aur[i].zw)), c);
  }
  // A cavern's opening: the open sky through it, its ragged edge left to the vault drawn over it.
  if (u_opening.z > 0.0) c = mix(c, grad(4, v_pos.y), 1.0 - smoothstep(0.9, 1.25, length((v_pos - u_opening.xy) / u_opening.zw)));
  // Under the sea: straight rays slanting down from the surface (leaning away from the sun), fading with depth; the
  // surface's bright underside shimmering along it (stripes, never contours); the bright window over the sun.
  if (u_water.x > 0.5) {
    float t = u_water.y;
    float day = u_water.w;
    float slant = -0.5 * clamp((u_water.z - 0.5 * u_waterBox.z) / u_waterBox.z, -0.6, 0.6);
    float xr = v_pos.x + v_pos.y * slant;
    float r1 = 0.5 + 0.5 * sin(xr * 0.011 + t * 0.19);
    float r2 = 0.5 + 0.5 * sin(xr * 0.027 - t * 0.13 + 1.7);
    float r3 = 0.5 + 0.5 * sin(xr * 0.0063 + t * 0.07 + 4.1);
    float rays = pow(r1 * r2, 2.0) * (0.4 + 0.6 * r3);
    float depth = clamp(v_pos.y / max(u_waterBox.y, 1.0), 0.0, 1.5);
    vec3 light = vec3(0.8, 0.96, 1.0) * rays * exp(-depth * 1.6) * 0.3;
    float window = exp(-pow((v_pos.x - u_water.z) / (u_waterBox.z * 0.18), 2.0)) * exp(-v_pos.y / max(1.0, u_waterBox.y * 0.14));
    light += vec3(0.9, 1.0, 1.0) * window * 0.45;
    float band = exp(-v_pos.y / max(1.0, u_waterBox.y * 0.05));
    float shimmer = 0.6 + 0.4 * sin(v_pos.x * 0.04 + t * 0.8) * sin(v_pos.x * 0.011 - t * 0.5);
    light += vec3(0.85, 1.0, 1.0) * band * shimmer * 0.3;
    c.rgb += light * day * c.a;
  }
  o = c;
}`;

const VS_STARS = `#version 300 es
layout(location = 0) in vec2 a_pos;
uniform vec4 u_view;
uniform vec2 u_pole;
uniform vec2 u_rot;
uniform float u_size;
out vec2 v_center;
void main() {
  vec2 r = a_pos - u_pole;
  vec2 p = u_pole + vec2(u_rot.x * r.x - u_rot.y * r.y, u_rot.y * r.x + u_rot.x * r.y);
  v_center = p;
  vec2 c = (p - u_view.xy) / u_view.zw;
  gl_Position = vec4(c.x * 2.0 - 1.0, 1.0 - c.y * 2.0, 0.0, 1.0);
  gl_PointSize = u_size;
}`;

const FS_STARS = `${COMMON}
in vec2 v_center;
uniform vec4 u_view;
uniform float u_canvasH;
uniform float u_radius;
uniform vec4 u_color;
void main() {
  vec2 p = u_view.xy + vec2(gl_FragCoord.x, u_canvasH - gl_FragCoord.y) * u_px;
  float a = fillCov(length(p - v_center) - u_radius, u_px);
  o = u_color * a * unhidden(p);
}`;

const FS_LIGHT = `${COMMON}
in vec2 v_pos;
uniform int u_kind;
uniform vec4 u_body;
uniform vec4 u_halo;
uniform vec4 u_haloColor;
uniform vec4 u_color;
uniform vec3 u_air;
uniform vec4 u_limb;
uniform vec4 u_limbStop[9];
uniform vec4 u_bands;
float glowProfile(float rho) {
  float h = u_limb.y;
  float z = rho - 1.0;
  if (z >= 0.0) {
    if (z >= ${GLOW_OUT.toFixed(1)} * h) return 0.0;
    float fade = 1.0 - smoothstep(${(GLOW_OUT - 2).toFixed(1)} * h, ${GLOW_OUT.toFixed(1)} * h, z);
    return (1.0 - exp(-u_limb.z * exp(-z / h))) * fade;
  }
  if (z <= -${GLOW_IN.toFixed(1)} * h) return 0.0;
  float mu = sqrt(max(0.0, 1.0 - rho * rho));
  return (1.0 - exp(-u_limb.z * min(1.0, 1.0 / max(2.0 * u_limb.w * mu, 1e-4)))) * exp(z / (2.0 * h));
}
vec4 glowAt(float t) {
  float x = clamp(t, 0.0, 1.0) * 8.0;
  int i = int(min(floor(x), 7.0));
  return mix(u_limbStop[i], u_limbStop[i + 1], x - float(i));
}
void main() {
  vec2 q = unair(v_pos, u_body.xy, u_air);
  float len = length(q);
  vec4 c = vec4(0.0);
  if (u_kind == 1) {
    c = pm(u_color) * lineCov(len - u_body.z, u_halo.x, u_px);
  } else {
    c = pm(u_haloColor) * 0.6 * max(0.0, 1.0 - len / max(u_halo.x, 1e-3)) * u_halo.y;
    if (u_kind == 0) {
      c = over(pm(u_color) * fillCov(len - u_body.z, u_px), c);
    } else {
      float ct = cos(u_halo.w);
      float st = sin(u_halo.w);
      float along = ct * q.x + st * q.y;
      if (u_halo.z > 0.005) {
        vec2 l = vec2(along, -st * q.x + ct * q.y) / u_body.z;
        vec4 face = u_color;
        if (u_bands.x > 0.0) {
          // A giant's belts and zones, by its own latitude (its poles tilted by u_bands.y): closer near its poles as
          // the sphere turns away; the belts browner, the zones paler.
          vec2 r = q / u_body.z;
          float lat = asin(clamp(-sin(u_bands.y) * r.x + cos(u_bands.y) * r.y, -1.0, 1.0));
          float n = u_bands.z;
          float b = 0.65 * sin(lat * n + u_bands.w) + 0.35 * sin(lat * n * 2.3 + u_bands.w * 1.7);
          face.rgb = clamp(face.rgb * (1.0 + u_bands.x * b * vec3(0.8, 1.0, 1.35)), 0.0, 1.0);
        }
        c = over(pm(face) * fillCov(litSd(l, u_halo.z) * u_body.z, u_px), c);
      }
      if (u_limb.x > 0.5) {
        vec4 s = glowAt(0.5 + along / (2.0 * u_body.z));
        c = over(vec4(s.rgb, 1.0) * s.a * glowProfile(len / u_body.z), c);
      }
    }
  }
  o = c * u_body.w * unhidden(v_pos);
}`;

const FS_SUN = `${COMMON}
in vec2 v_pos;
uniform int u_kind;
uniform vec4 u_sun;
uniform vec4 u_bloom;
uniform vec4 u_corona;
uniform float u_ratio;
uniform float u_pulse;
uniform vec4 u_disc;
uniform vec4 u_motion;
uniform vec4 u_motion2;
uniform vec4 u_pinch;
uniform float u_pinchWidth;
uniform vec2 u_smear;
uniform vec4 u_core;
uniform vec4 u_limbColor;
uniform vec2 u_reach;
uniform float u_rim;
const float FADE_T[11] = float[11](${FADE_T.map(f).join(', ')});
const float FADE_A[11] = float[11](${FADE_A.map(f).join(', ')});
float fadeAt(float t) {
  for (int i = 1; i < 11; i++) {
    if (t <= FADE_T[i]) return mix(FADE_A[i - 1], FADE_A[i], (max(t, 0.0) - FADE_T[i - 1]) / (FADE_T[i] - FADE_T[i - 1]));
  }
  return FADE_A[10];
}
// The disc's half-width (px) at v (-1 its top, 1 its bottom), and its slice's shift: lib/sunShimmer.ts sunOutline.
float halfAt(float v, out float shift) {
  float r = u_disc.x;
  float hw = r * sqrt(max(0.0, 1.0 - v * v));
  shift = 0.0;
  float shimmer = u_disc.z;
  if (shimmer > 0.0) {
    float time = u_motion.x;
    float fine = u_motion.y;
    float ground = u_motion2.z;
    float phase = u_motion2.w;
    float near = exp(-max(0.0, ground - v) / 1.2);
    float s = shimmer * (0.35 + 0.65 * near);
    shift = u_motion.z * s * (0.6 * sin(8.5 * fine * v + 4.7 * time + phase) + 0.4 * sin(19.0 * fine * v - 7.3 * time + 2.0 * phase));
    hw *= 1.0 + u_motion.w * s * sin(13.0 * fine * v + 6.1 * time + phase);
    for (int k = 0; k < 6; k++) {
      if (float(k) >= u_pinch.x) break;
      float fk = float(k);
      float at = ground - (u_pinch.y + u_pinch.z * fk) - u_pinch.w * sin(0.35 * time + 2.1 * fk + phase);
      float width = u_pinchWidth * (1.0 + 0.3 * sin(0.9 * time + fk + phase)) * max(0.3, 1.0 - 0.2 * fk) * u_motion2.y;
      float depth = shimmer * u_motion2.x * max(0.2, 1.0 - 0.3 * fk) * (0.7 + 0.3 * sin(1.7 * time + 3.0 * fk));
      float d = (v - at) / width;
      hw *= 1.0 - min(0.92, clamp(depth, 0.0, 1.0)) * exp(-d * d);
    }
  }
  return hw;
}
// Its face's light at q (px from its centre): inside its outline, fading at its rim.
float discAt(vec2 q) {
  float r = u_disc.x;
  float v = q.y / (r * u_disc.y);
  if (abs(v) >= 1.0) return 0.0;
  float shift;
  float hw = halfAt(v, shift);
  float cover = clamp((hw - abs(q.x - shift)) / u_px + 0.5, 0.0, 1.0);
  float t = length(vec2(q.x, q.y / u_disc.y)) / r;
  return cover * (t <= u_rim ? 1.0 : max(0.0, 1.0 - (t - u_rim) / (1.0 - u_rim)));
}
const float GH_X[3] = float[3](-1.7320508, 0.0, 1.7320508);
const float GH_W[3] = float[3](0.16666667, 0.66666667, 0.16666667);
void main() {
  vec2 q = v_pos - u_sun.xy;
  vec4 c;
  if (u_kind == 0) {
    float R = u_sun.z;
    c = pm(vec4(u_bloom.rgb, 1.0)) * u_bloom.a * fadeAt(length(q / vec2(u_reach.x * R * u_sun.w, u_reach.x * R)));
    float tc = length(q / vec2(u_reach.y * R, u_reach.y * R * u_ratio));
    float from = 1.0 / u_reach.y;
    c = over(vec4(u_corona.rgb, 1.0) * u_corona.a * fadeAt(tc <= from ? 0.0 : (tc - from) / (1.0 - from)), c);
  } else {
    float a = 0.0;
    if (max(u_smear.x, u_smear.y) < 0.15) a = discAt(q);
    else {
      for (int i = 0; i < 3; i++)
        for (int j = 0; j < 3; j++) a += GH_W[i] * GH_W[j] * discAt(q + vec2(GH_X[i] * u_smear.x, GH_X[j] * u_smear.y));
    }
    // Its limb's colour, most at its edge.
    float rim = length(vec2(q.x, q.y / u_disc.y)) / u_disc.x;
    c = vec4(mix(u_core.rgb, u_limbColor.rgb, u_limbColor.a * clamp(rim * rim * rim, 0.0, 1.0)), 1.0) * a * u_disc.w;
  }
  o = c * u_pulse * unhidden(v_pos);
}`;

const FS_BODY = `${COMMON}
in vec2 v_pos;
uniform int u_kind;
uniform vec4 u_body;
uniform vec2 u_lit;
uniform vec4 u_tint;
uniform vec3 u_air;
uniform vec2 u_mask[9];
uniform int u_maskCount;
float airAt(float y) {
  if (u_maskCount == 0) return 1.0;
  if (y <= u_mask[0].x) return u_mask[0].y;
  for (int i = 1; i < 9; i++) {
    if (i >= u_maskCount) break;
    if (y <= u_mask[i].x) return mix(u_mask[i - 1].y, u_mask[i].y, (y - u_mask[i - 1].x) / max(u_mask[i].x - u_mask[i - 1].x, 1e-4));
  }
  return u_mask[u_maskCount - 1].y;
}
void main() {
  vec2 q = unair(v_pos, u_body.xy, u_air);
  float disc = fillCov(length(q) - u_body.z, u_px);
  vec4 c;
  if (u_kind == 0) {
    // A moon: its night side faintly over the sky, its lit side towards the sun.
    c = vec4(vec3(20.0, 24.0, 36.0) / 255.0 * 0.35, 0.35) * disc;
    float ct = cos(u_lit.y);
    float st = sin(u_lit.y);
    vec2 l = vec2(ct * q.x + st * q.y, -st * q.x + ct * q.y) / u_body.z;
    c = over(pm(u_tint) * fillCov(litSd(l, u_lit.x) * u_body.z, u_px), c);
  } else {
    // The gas giant's dark side, as much as the air between lets through.
    c = vec4(vec3(7.0, 10.0, 18.0) / 255.0, 1.0) * disc * airAt(v_pos.y);
  }
  o = c * u_body.w * unhidden(v_pos);
}`;

const FS_TEX = `${COMMON}
in vec2 v_pos;
uniform sampler2D u_tex;
uniform vec3 u_hole;
uniform vec3 u_air;
uniform float u_pulse;
void main() {
  vec2 q = unair(v_pos, u_hole.xy, u_air);
  vec2 uv = vec2(q.x / (2.0 * u_hole.z) + 0.5, 0.5 - q.y / (2.0 * u_hole.z));
  vec4 c = (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) ? vec4(0.0) : texture(u_tex, uv);
  o = c * u_pulse * unhidden(v_pos);
}`;

const B = BLACK_HOLE;
const FS_HOLE = `${COMMON}
uniform float u_N;
uniform float u_S;
uniform float u_u;
uniform float u_tilt;
uniform int u_face;
uniform float u_opacity;
uniform float u_ringWidth;
uniform vec3 u_hot;
uniform vec3 u_mid;
uniform vec3 u_cool;
uniform vec4 u_dome[9];
uniform vec4 u_under[5];
uniform vec4 u_far[7];
uniform vec4 u_near[7];
uniform vec4 u_arm[9];
uniform float u_filament[9];
uniform int u_armCount;
const float PX[${DOME_PROFILE.length}] = float[${DOME_PROFILE.length}](${DOME_PROFILE.map((p) => f(p[0])).join(', ')});
const float PY[${DOME_PROFILE.length}] = float[${DOME_PROFILE.length}](${DOME_PROFILE.map((p) => f(p[1])).join(', ')});
const float PS[${DOME_PROFILE.length}] = float[${DOME_PROFILE.length}](${DOME_SLOPES.map(f).join(', ')});
const float BAND[4] = float[4](${ARM_BANDS.map(f).join(', ')});
// lib/blackHole.ts domeAt: the dome's height at x (ring radii), a cubic Hermite through the measured outline.
float domeAt(float x, float top, float scale) {
  float ax = abs(x) / scale;
  if (ax >= PX[${DOME_PROFILE.length - 1}]) return 0.0;
  int i = 0;
  for (int k = 0; k < ${DOME_PROFILE.length - 2}; k++) {
    if (ax > PX[k + 1]) i = k + 1;
  }
  float h = PX[i + 1] - PX[i];
  float t = (ax - PX[i]) / h;
  float t2 = t * t;
  float t3 = t2 * t;
  float v = (2.0 * t3 - 3.0 * t2 + 1.0) * PY[i] + (t3 - 2.0 * t2 + t) * h * PS[i] + (-2.0 * t3 + 3.0 * t2) * PY[i + 1] + (t3 - t2) * h * PS[i + 1];
  return top * max(0.0, v);
}
float domeSd(vec2 P, float top, float scale) {
  float y = domeAt(P.x, top, scale);
  float s = (domeAt(P.x + 0.01, top, scale) - domeAt(P.x - 0.01, top, scale)) / 0.02;
  return (P.y - y) / sqrt(1.0 + s * s);
}
vec4 ramp(float t, float off[5], vec4 col[5]) {
  if (t <= off[0]) return col[0];
  for (int i = 1; i < 5; i++) {
    if (t <= off[i]) return mix(col[i - 1], col[i], (t - off[i - 1]) / max(off[i] - off[i - 1], 1e-6));
  }
  return col[4];
}
float wrapPi(float a) { return a - 6.28318531 * floor((a + 3.14159265) / 6.28318531); }
// Edge on (lib/blackHole.ts, features/BlackHole.tsx EdgeOn): P in ring radii, up positive; fw a texel in ring radii.
vec4 edgeOn(vec2 P, float fw) {
  float len = length(P);
  vec4 hot = vec4(u_hot, 1.0);
  vec4 discCol = ramp(length(P / vec2(${f(B.disc)}, ${f(B.discHalf)})), float[5](0.0, 0.25, 0.45, 0.75, 1.0),
    vec4[5](vec4(u_hot, 1.0), vec4(u_hot, 0.95), vec4(u_mid, 0.85), vec4(u_cool, 0.5), vec4(u_cool, 0.0)));
  float discFill = fillCov(ellipseSd(P, vec2(${f(B.disc)}, ${f(B.discHalf)})), fw);
  // Behind: the far half of the disc and its images, none of it in the gap round the ring.
  vec4 back = pm(discCol) * discFill * fillCov(-P.y, fw);
  float inDome = fillCov(max(max(-P.y, domeSd(P, ${f(B.domeTop)}, 1.0)), ${f(B.domeIn)} - len), fw);
  vec4 flank = ramp(length(P / vec2(${f(B.domeReach)}, ${f(B.domeTop)})), float[5](0.25, 0.5, 0.8, 1.0, 1.0),
    vec4[5](vec4(u_mid, 0.85), vec4(u_mid, 0.65), vec4(u_cool, 0.4), vec4(u_cool, 0.15), vec4(u_cool, 0.15)));
  back = over(pm(flank) * inDome, back);
  vec4 dome = ramp(len / ${f(B.domeTop * 1.02)}, float[5](${f(B.domeIn / (B.domeTop * 1.02))}, 0.62, 0.8, 0.95, 1.0),
    vec4[5](vec4(u_hot, 1.0), vec4(u_hot, 0.88), vec4(u_mid, 0.78), vec4(u_cool, 0.55), vec4(u_cool, 0.35)));
  back = over(pm(dome) * inDome, back);
  for (int i = 0; i < 9; i++) {
    vec4 s = u_dome[i];
    float a = lineCov(domeSd(P, s.x, s.y), s.z, fw) * s.w * step(abs(P.x), ${f(B.domeReach)});
    back = over(hot * a * inDome, back);
  }
  float inUnder = min(min(fillCov(${f(B.underIn)} - len, fw), fillCov(ellipseSd(P, vec2(${f(B.underX)}, ${f(B.underY)})), fw)), fillCov(P.y + ${f(B.underCut)}, fw));
  vec4 under = ramp(length(P / vec2(${f(B.underX)}, ${f(B.underY)})), float[5](${f(B.underIn / B.underX)}, 0.75, 0.9, 1.0, 1.0),
    vec4[5](vec4(u_hot, 0.95), vec4(u_mid, 0.85), vec4(u_cool, 0.45), vec4(u_cool, 0.0), vec4(u_cool, 0.0)));
  back = over(pm(under) * inUnder, back);
  for (int i = 0; i < 5; i++) {
    vec4 s = u_under[i];
    back = over(hot * lineCov(ellipseSd(P, s.xy), s.z, fw) * s.w * fillCov(P.y, fw) * inUnder, back);
  }
  for (int i = 0; i < 7; i++) {
    vec4 s = u_far[i];
    back = over(hot * lineCov(ellipseSd(P, s.xy), s.z, fw) * s.w * fillCov(-P.y, fw), back);
  }
  vec4 c = back * fillCov(${f(B.domeIn * 0.97)} - len, fw);
  // The photon ring, then the disc's near half across the shadow.
  c = over(vec4(u_mid, 1.0) * lineCov(len - 1.0, u_ringWidth, fw) * 0.6, c);
  c = over(pm(discCol) * discFill * fillCov(P.y, fw), c);
  for (int i = 0; i < 7; i++) {
    vec4 s = u_near[i];
    c = over(hot * lineCov(ellipseSd(P, s.xy), s.z, fw) * s.w * fillCov(P.y, fw), c);
  }
  // Doppler beaming: the side coming towards us brighter.
  float bt = clamp((P.x + ${f(B.disc)}) / ${f(2 * B.disc)}, 0.0, 1.0);
  return c * (bt < 0.5 ? mix(1.0, 0.847, bt * 2.0) : mix(0.847, 0.565, bt * 2.0 - 1.0));
}
// Face on (FaceOn): c in ring radii, y down, unsquashed.
vec4 faceOn(vec2 c, float fw) {
  float rho = length(c);
  float ang = atan(c.y, c.x);
  float t = rho / ${f(B.swirl)};
  vec4 haze = ramp(t, float[5](${f(1 / B.swirl)}, 0.45, 1.0, 1.0, 1.0), vec4[5](vec4(u_mid, 0.55), vec4(u_mid, 0.22), vec4(u_mid, 0.0), vec4(u_mid, 0.0), vec4(u_mid, 0.0)));
  vec4 acc = pm(haze) * fillCov(rho - ${f(B.swirl)}, fw);
  vec4 swirl = ramp(t, float[5](${f(1 / B.swirl)}, 0.35, 0.7, 1.0, 1.0), vec4[5](vec4(u_hot, 0.9), vec4(u_mid, 0.65), vec4(u_mid, 0.28), vec4(u_mid, 0.0), vec4(u_mid, 0.0)));
  for (int i = 0; i < 9; i++) {
    if (i >= u_armCount) break;
    vec4 a = u_arm[i];
    float k = a.z;
    float th = log(max(rho, 1e-4) / ${f(B.armIn)}) / k;
    float end = log(${f(B.swirl / B.armIn)}) / k;
    float slant = rho / sqrt(1.0 + k * k);
    float m = clamp(4.0 * th / end, 0.0, 1.0);
    float radial = max(rho - ${f(B.swirl)}, ${f(B.armIn)} - rho);
    vec4 arm = vec4(0.0);
    for (int j = 0; j < 4; j++) {
      float w = BAND[j];
      float width = a.y * w * m;
      float mid = a.x + a.y * (1.0 - w) * 0.5 - th + width * 0.5;
      float sd = max((abs(wrapPi(ang - mid)) - width * 0.5) * slant, radial);
      arm = over(pm(swirl) * fillCov(sd, fw) * ${f(ARM_BAND_OPACITY)}, arm);
    }
    if (u_filament[i] > 0.5) {
      float d = wrapPi(ang - (a.x + a.y * 0.5 - th)) * slant;
      arm = over(pm(swirl) * lineCov(d, 0.04, fw) * 0.6 * fillCov(radial, fw), arm);
    }
    acc = over(arm * a.w, acc);
  }
  acc = over(vec4(u_hot, 1.0) * lineCov(rho - 1.2, 0.32, fw) * 0.45, acc);
  acc *= fillCov(1.0 - rho, fw);
  return over(vec4(u_hot, 1.0) * lineCov(rho - 1.03, u_ringWidth, fw) * 0.85, acc);
}
void main() {
  vec2 uv = gl_FragCoord.xy / u_N;
  vec2 d = vec2(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0) * u_S;
  float ct = cos(u_tilt);
  float st = sin(u_tilt);
  vec2 c = vec2(ct * d.x + st * d.y, -st * d.x + ct * d.y) / u_u;
  float fw = 2.0 * u_S / u_N / u_u;
  vec4 col = u_face == 1 ? faceOn(vec2(c.x, c.y / ${f(B.squash)}), fw) : edgeOn(vec2(c.x, -c.y), fw);
  o = col * u_opacity;
}`;

const FS_BLUR = `#version 300 es
precision highp float;
uniform sampler2D u_src;
uniform vec2 u_dir;
uniform float u_sigma;
uniform float u_N;
out vec4 o;
void main() {
  vec2 uv = gl_FragCoord.xy / u_N;
  if (u_sigma < 0.3) {
    o = texture(u_src, uv);
    return;
  }
  int n = int(min(48.0, ceil(3.0 * u_sigma)));
  vec4 sum = vec4(0.0);
  float total = 0.0;
  for (int i = -n; i <= n; i++) {
    float w = exp(-float(i * i) / (2.0 * u_sigma * u_sigma));
    sum += texture(u_src, uv + u_dir * float(i) / u_N) * w;
    total += w;
  }
  o = sum / total;
}`;

type HoleTexture = { key: string; tex: WebGLTexture; spare: WebGLTexture; fbo: WebGLFramebuffer; n: number; s: number };

const reducedMotion = () => typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

/** The sky's renderer on its canvas (`SkyRenderer.create`), drawn by features/GlSky.tsx. */
export class SkyRenderer {
  private surface: Surface;
  private gl: WebGL2RenderingContext;
  private lost = false;
  private quad!: WebGLVertexArrayObject;
  private sky!: Program;
  private stars!: Program;
  private light!: Program;
  private sun!: Program;
  private body!: Program;
  private tex!: Program;
  private holeDraw: Program | null = null;
  private blur: Program | null = null;
  /** Its programs on their way (lib/glProgram.ts): nothing is drawn until they are ready; a black hole's when one shows. */
  private refs!: Record<'sky' | 'stars' | 'light' | 'sun' | 'body' | 'tex', ProgramRef>;
  private compiledAll = false;
  private holeRefs: { draw: ProgramRef; blur: ProgramRef } | null = null;
  private starBuffers = new Map<string, { vao: WebGLVertexArrayObject; buffer: WebGLBuffer; count: number }>();
  private hole: HoleTexture | null = null;
  private frame: SkyFrame | null = null;
  private dpr = 1;
  private setAt = 0;
  private dirty = true;
  private lastKey = '';
  private still = false;
  private passes = -1;

  /** A renderer on the canvas, or null without WebGL2 (or with too many contexts open). */
  static create(target: HTMLCanvasElement | Surface): SkyRenderer | null {
    const surface = surfaceFor(target);
    if (!surface) return null;
    try {
      return new SkyRenderer(surface);
    } catch (e) {
      if (import.meta.env?.DEV) console.error(e);
      return null;
    }
  }

  private constructor(surface: Surface) {
    this.surface = surface;
    this.gl = surface.gl;
    canvasOf(surface)?.addEventListener('webglcontextlost', this.onLost);
    canvasOf(surface)?.addEventListener('webglcontextrestored', this.onRestored);
    this.init();
  }

  private onLost = (e: Event) => {
    e.preventDefault();
    this.lost = true;
    this.hole = null;
    this.holeDraw = null;
    this.blur = null;
    this.holeRefs = null;
    this.starBuffers.clear();
  };

  private onRestored = () => {
    this.lost = false;
    this.init();
    this.dirty = true;
  };

  private init() {
    const gl = this.gl;
    this.compiledAll = false;
    this.refs = {
      sky: requestProgram(gl, VS, FS_SKY),
      stars: requestProgram(gl, VS_STARS, FS_STARS),
      light: requestProgram(gl, VS, FS_LIGHT),
      sun: requestProgram(gl, VS, FS_SUN),
      body: requestProgram(gl, VS, FS_BODY),
      tex: requestProgram(gl, VS, FS_TEX),
    };
    this.quad = gl.createVertexArray()!;
    gl.bindVertexArray(this.quad);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
  }

  /** Whether its programs are ready (asked each frame until they are; none waits where the browser compiles aside). */
  private compiled(): boolean {
    if (this.compiledAll) return true;
    const { programs } = resolveAll(this.refs);
    if (!programs) return false;
    Object.assign(this, programs);
    this.compiledAll = true;
    return true;
  }

  /** One of its programs will never be ready (lib/glProgram.ts said why): the scene goes back to the browser's drawing. */
  get failed(): boolean {
    return Object.values(this.refs).some((r) => r.failed) || (this.holeRefs !== null && (this.holeRefs.draw.failed || this.holeRefs.blur.failed));
  }

  /** The sky to draw from now on (drawn by `draw`). */
  set(frame: SkyFrame, dpr: number) {
    const was = this.frame;
    this.frame = frame;
    this.setAt = performance.now();
    this.still = reducedMotion();
    this.dirty = true;
    if (!was || was.box.w !== frame.box.w || was.box.h !== frame.box.h || was.box.x !== frame.box.x || was.box.y !== frame.box.y || this.dpr !== dpr) {
      this.dpr = dpr;
      const { box } = frame;
      this.surface.place(Math.max(1, Math.round(box.w * dpr)), Math.max(1, Math.round(box.h * dpr)), box);
    }
  }

  /** Draws the sky if anything in it changed since the last time (`force`: in any case). */
  draw(now: number, force = false) {
    const frame = this.frame;
    if (!frame || this.lost) return;
    // Nothing until its programs are ready: it stays to be drawn, asked again each frame.
    if (!this.compiled()) return;
    const seconds = now / 1000;
    const still = this.still;
    // What moves on its own: the stars' turn (a step each quarter of a pixel at their outermost), their twinkle, a pulsar.
    const stars = frame.stars;
    let angle = stars?.angle ?? 0;
    let turnStep = 0;
    if (stars && !stars.still && !still && stars.dayMs > 0) {
      const step = ((0.25 / Math.max(1, stars.reach)) * 180) / Math.PI;
      const exact = stars.angle + (stars.turn * 360 * (now - this.setAt)) / stars.dayMs;
      turnStep = Math.round((exact - stars.angle) / step);
      angle = stars.angle + turnStep * step;
    }
    const twinkle = stars && !still ? twinkleAt(seconds) : 1;
    const pulse = frame.sun?.pulse ? pulseAt(seconds, frame.sun.pulse) : 1;
    // The air's hold on each body now; a sway counts once it moves a body's edge a tenth of a pixel.
    const airs = new Map<Seeing, [number, number, number]>();
    let swayKey = '';
    for (const seeing of [...frame.lights.map((l) => ('seeing' in l ? l.seeing : null)), frame.sun?.hole?.seeing ?? null, frame.giantDark?.seeing ?? null, ...frame.moons.map((m) => m.seeing)]) {
      if (!seeing) continue;
      const air = airNow(seeing, seconds, still);
      airs.set(seeing, air);
      if (seeing.look.sway > 0.05) swayKey += `${Math.round(air[0] * 10)},${Math.round(air[1] * seeing.r * 10)};`;
    }
    const airOf = (seeing: Seeing | null): [number, number, number] => (seeing && airs.get(seeing)) || [0, 0, 1];
    // Under the sea, the rays and the surface move: ten steps a second.
    const waterStep = frame.water && !still ? Math.floor(seconds * 10) : 0;
    const key = `${turnStep}|${twinkle}|${pulse}|${passesChanged}|${swayKey}|${waterStep}`;
    // Moving every beat: a low sun's outline.
    const shimmering = !still && !!frame.sun?.disc && frame.sun.disc.shimmer > 0.005;
    if (!force && !this.dirty && !shimmering && key === this.lastKey) return;
    this.dirty = false;
    this.lastKey = key;

    const gl = this.gl;
    const dpr = this.dpr;
    const px = 1 / dpr;
    const view = frame.box;
    this.surface.bind();
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.enable(gl.BLEND);
    gl.bindVertexArray(this.quad);
    let sunLit = false;
    const normal = () => gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    const screen = () => gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_COLOR);
    const setHoles = (p: Program, holes: Disc[]) => {
      const list = holes.slice(0, 8);
      const flat = new Float32Array(24);
      list.forEach((h, i) => flat.set([h.x, h.y, h.r], i * 3));
      gl.uniform3fv(p.u.u_holes!, flat);
      gl.uniform1i(p.u.u_holeCount!, list.length);
    };
    const use = (p: Program, holes: Disc[]) => {
      gl.useProgram(p.program);
      gl.uniform4f(p.u.u_view!, view.x, view.y, view.w, view.h);
      gl.uniform1f(p.u.u_px!, px);
      setHoles(p, holes);
      return p.u;
    };
    const quadAt = (u: Program['u'], x: number, y: number, rx: number, ry = rx) => {
      gl.uniform4f(u.u_quad!, x - rx, y - ry, 2 * rx, 2 * ry);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    };

    // The sky.
    if (!passesOff.has('sky')) {
      normal();
      const u = use(this.sky, []);
      const stops = new Float32Array(MAX_STOPS * 4);
      const at = new Float32Array(MAX_STOPS);
      const ranges = new Int32Array(10);
      let n = 0;
      const put = (g: number, list: GradStop[]) => {
        const take = list.slice(0, Math.min(list.length, MAX_STOPS - n));
        ranges[g * 2] = n;
        ranges[g * 2 + 1] = take.length;
        for (const s of take) {
          const [r, gg, b, a] = s.color;
          stops.set([r * a, gg * a, b * a, a], n * 4);
          at[n] = s.at;
          n++;
        }
      };
      put(0, frame.painted?.stops ?? []);
      put(1, frame.sky.stops);
      frame.aureoles.slice(0, 2).forEach((a, i) => put(2 + i, a.stops));
      put(4, frame.cave?.stops ?? []);
      gl.uniform4fv(u.u_stop!, stops);
      gl.uniform1fv(u.u_at!, at);
      gl.uniform2iv(u.u_grad!, ranges);
      const p = frame.painted;
      gl.uniform4f(u.u_painted!, p?.x ?? 0, p?.y ?? 0, p?.dx ?? 0, p?.dy ?? 0);
      gl.uniform1f(u.u_skyOpacity!, frame.sky.opacity);
      const aur = new Float32Array(8);
      frame.aureoles.slice(0, 2).forEach((a, i) => aur.set([a.x, a.y, Math.max(1e-3, a.rx), Math.max(1e-3, a.ry)], i * 4));
      gl.uniform4fv(u.u_aur!, aur);
      const o = frame.cave?.opening;
      gl.uniform4f(u.u_opening!, o?.x ?? 0, o?.y ?? 0, o?.rx ?? 0, o?.ry ?? 1);
      const w = frame.water;
      gl.uniform4f(u.u_water!, w ? 1 : 0, still ? 0 : seconds, w?.sunX ?? 0, w?.day ?? 0);
      gl.uniform4f(u.u_waterBox!, 0, w?.floor ?? 1, view.w, 0);
      gl.uniform4f(u.u_quad!, view.x, view.y, view.w, view.h);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }

    // The stars: dim ones, then the bright ones twinkling.
    if (stars && stars.opacity > 0.01 && !passesOff.has('stars')) {
      normal();
      const u = use(this.stars, frame.holes);
      const a = (angle * Math.PI) / 180;
      gl.uniform2f(u.u_pole!, stars.pole.x, stars.pole.y);
      gl.uniform2f(u.u_rot!, Math.cos(a), Math.sin(a));
      gl.uniform1f(u.u_canvasH!, this.surface.height);
      for (const [d, width, color, alpha] of [
        [stars.dim, 1.4, [0xdf / 255, 0xe8 / 255, 1], 0.7],
        [stars.bright, 2.4, [1, 1, 1], twinkle],
      ] as const) {
        const set = this.starBuffer(d);
        if (!set || set.count === 0) continue;
        const radius = (width * stars.k) / 2;
        const k = alpha * stars.opacity;
        gl.uniform1f(u.u_radius!, radius);
        gl.uniform1f(u.u_size!, Math.ceil((2 * radius + 2) * dpr));
        gl.uniform4f(u.u_color!, color[0] * k, color[1] * k, color[2] * k, k);
        gl.bindVertexArray(set.vao);
        gl.drawArrays(gl.POINTS, 0, set.count);
      }
      gl.bindVertexArray(this.quad);
    }

    // The system's other lights, added to the sky.
    if (frame.lights.length && !passesOff.has('lights')) {
      screen();
      const u = use(this.light, frame.holes);
      let covered = false;
      for (const l of frame.lights) {
        // A light hidden by more than the giant and the moons (a close pair's second sun behind the first).
        const cover = l.kind === 'point' && l.cover?.length ? l.cover : null;
        if (cover || covered) setHoles(this.light, cover ? [...frame.holes, ...cover] : frame.holes);
        covered = cover !== null;
        const air = airOf('seeing' in l ? l.seeing : null);
        gl.uniform3f(u.u_air!, air[0], air[1], air[2]);
        gl.uniform4f(u.u_body!, l.x, l.y, l.r, l.opacity);
        if (l.kind === 'ring') {
          gl.uniform1i(u.u_kind!, 1);
          gl.uniform4f(u.u_halo!, l.width, 0, 0, 0);
          gl.uniform4fv(u.u_color!, l.color);
          gl.uniform4f(u.u_limb!, 0, 1, 0, 0);
          quadAt(u, l.x, l.y, l.r + l.width + 2);
        } else if (l.kind === 'point') {
          gl.uniform1i(u.u_kind!, 0);
          gl.uniform4f(u.u_halo!, l.glow, 1, 0, 0);
          gl.uniform4fv(u.u_haloColor!, l.halo);
          gl.uniform4fv(u.u_color!, l.color);
          gl.uniform4f(u.u_limb!, 0, 1, 0, 0);
          quadAt(u, l.x, l.y, Math.max(l.glow, l.r) + 4);
        } else {
          gl.uniform1i(u.u_kind!, 2);
          gl.uniform4f(u.u_halo!, l.halo, l.haloOpacity, l.lit, l.toward);
          const b = l.bands;
          gl.uniform4f(u.u_bands!, b?.strength ?? 0, b?.tilt ?? 0, b?.count ?? 0, b?.phase ?? 0);
          gl.uniform4fv(u.u_haloColor!, l.haloColor);
          gl.uniform4fv(u.u_color!, l.color);
          const g = l.glow;
          gl.uniform4f(u.u_limb!, g ? 1 : 0, g?.height ?? 1, g?.tangent ?? 0, g?.chapman ?? 1);
          if (g) gl.uniform4fv(u.u_limbStop!, new Float32Array(g.stops.flat()));
          const reach = Math.max(l.halo, l.r * (1 + GLOW_OUT * (g?.height ?? 0)));
          quadAt(u, l.x, l.y, reach + 4);
        }
      }
    }

    // The sun: its glare, then its disc or a black hole.
    const sun = frame.sun;
    if (sun && !passesOff.has('sun')) {
      screen();
      const sunHoles = sun.cover?.length ? [...frame.holes, ...sun.cover] : frame.holes;
      const u = use(this.sun, sunHoles);
      gl.uniform4f(u.u_sun!, sun.x, sun.y, sun.radius, sun.spread);
      gl.uniform1f(u.u_ratio!, sun.ratio);
      gl.uniform1f(u.u_pulse!, pulse);
      gl.uniform4fv(u.u_bloom!, sun.bloom);
      gl.uniform4fv(u.u_corona!, sun.corona);
      gl.uniform1i(u.u_kind!, 0);
      gl.uniform2f(u.u_reach!, ...sun.reach);
      const wide = sun.reach[0] * sun.radius;
      gl.uniform4f(u.u_quad!, sun.x - wide * sun.spread - 2, sun.y - wide - 2, 2 * wide * sun.spread + 4, 2 * wide + 4);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      const disc = sun.disc;
      if (disc) {
        const p = SHIMMER;
        const grain = disc.grain;
        const ry = disc.r * disc.ratio;
        gl.uniform1i(u.u_kind!, 1);
        gl.uniform4f(u.u_disc!, disc.r, disc.ratio, still ? 0 : disc.shimmer, disc.opacity);
        gl.uniform4f(
          u.u_motion!,
          seconds * p.speed * Math.min(p.speedMax, Math.max(p.speedMin, grain)),
          p.ripples / Math.sqrt(grain),
          disc.r * p.sway * Math.min(p.grainMax, grain ** p.swayPower),
          p.sides * Math.min(1.4, Math.max(p.sidesMin, Math.sqrt(grain))),
        );
        gl.uniform4f(u.u_motion2!, Math.min(1.4, grain ** p.bitePower) * p.pinchDepth, Math.min(1.3, Math.max(0.55, grain)), (disc.horizon - sun.y) / ry, (disc.seed % 1000) * 0.37);
        gl.uniform4f(u.u_pinch!, p.pinches, p.pinchStart * Math.min(1.3, grain), p.pinchGap * Math.min(1.3, grain), p.pinchDrift);
        gl.uniform1f(u.u_pinchWidth!, p.pinchWidth);
        gl.uniform2f(u.u_smear!, disc.smear[0], disc.smear[1]);
        gl.uniform4fv(u.u_core!, disc.core);
        gl.uniform4fv(u.u_limbColor!, disc.limb);
        gl.uniform1f(u.u_rim!, disc.rim);
        const reach = disc.r * 1.35 + 3 * Math.max(disc.smear[0], disc.smear[1]) + 2;
        // (A wide sun's face in its own colour, over the sky: added to it, a bright sky washed it out to white.)
        if (disc.limb[3] > 0.15) normal();
        quadAt(u, sun.x, sun.y, reach);
        screen();
        // In the scene's one canvas the disc is a light (the bloom, lib/glBloom.ts): drawn again into the sky's lights'
        // texture, far brighter than white, as the sun is.
        const lights = this.surface.lights?.();
        if (lights) {
          lights.bind();
          gl.clearColor(0, 0, 0, 0);
          gl.clear(gl.COLOR_BUFFER_BIT);
          gl.uniform4f(u.u_disc!, disc.r, disc.ratio, still ? 0 : disc.shimmer, disc.opacity * sun.light);
          quadAt(u, sun.x, sun.y, reach);
          lights.lit = sunLit = true;
          this.surface.bind();
        }
      }
      if (sun.hole) {
        const tex = this.holeTexture(sun.hole);
        if (tex) {
          const t = use(this.tex, sunHoles);
          const air = airOf(sun.hole.seeing);
          gl.activeTexture(gl.TEXTURE0);
          gl.bindTexture(gl.TEXTURE_2D, tex.tex);
          gl.uniform1i(t.u_tex!, 0);
          gl.uniform3f(t.u_hole!, sun.x, sun.y, tex.s);
          gl.uniform3f(t.u_air!, air[0], air[1], air[2]);
          gl.uniform1f(t.u_pulse!, pulse);
          gl.viewport(0, 0, this.surface.width, this.surface.height);
          quadAt(t, sun.x + air[0], sun.y, tex.s * 1.05 + Math.abs(air[0]) + 2);
        }
      }
    }

    // No sun shown: no light of it left in the lights' texture.
    const lights = this.surface.lights?.();
    if (lights?.lit && !sunLit) {
      lights.bind();
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      lights.lit = false;
      this.surface.bind();
    }

    // The gas giant's dark side, then the moons.
    normal();
    const giant = frame.giantDark;
    if (giant && !passesOff.has('giant')) {
      const u = use(this.body, giant.holes);
      const air = airOf(giant.seeing);
      gl.uniform1i(u.u_kind!, 1);
      gl.uniform3f(u.u_air!, air[0], air[1], air[2]);
      gl.uniform4f(u.u_body!, giant.x, giant.y, giant.r, giant.opacity);
      const mask = new Float32Array(18);
      (giant.air ?? []).slice(0, 9).forEach((m, i) => mask.set([m.y, m.a], i * 2));
      gl.uniform2fv(u.u_mask!, mask);
      gl.uniform1i(u.u_maskCount!, Math.min(9, giant.air?.length ?? 0));
      quadAt(u, giant.x, giant.y, giant.r + 4);
    }
    if (!passesOff.has('moons')) {
      for (const m of frame.moons) {
        const u = use(this.body, m.holes);
        const air = airOf(m.seeing);
        gl.uniform1i(u.u_kind!, 0);
        gl.uniform3f(u.u_air!, air[0], air[1], air[2]);
        gl.uniform4f(u.u_body!, m.x, m.y, m.r, m.opacity);
        gl.uniform2f(u.u_lit!, m.lit, m.toward);
        gl.uniform4fv(u.u_tint!, m.tint);
        gl.uniform1i(u.u_maskCount!, 0);
        quadAt(u, m.x, m.y, m.r + 4);
      }
    }
    gl.bindVertexArray(null);
  }

  /** The points of a star path, uploaded once. */
  private starBuffer(d: string) {
    let set = this.starBuffers.get(d);
    if (set) return set;
    // Only the stars of the scene now: a planet's two paths (a new one replaces them).
    if (this.starBuffers.size >= 4) {
      for (const old of this.starBuffers.values()) {
        this.gl.deleteBuffer(old.buffer);
        this.gl.deleteVertexArray(old.vao);
      }
      this.starBuffers.clear();
    }
    const gl = this.gl;
    const points = starPoints(d);
    const vao = gl.createVertexArray()!;
    const buffer = gl.createBuffer()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, points, gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
    set = { vao, buffer, count: points.length / 2 };
    this.starBuffers.set(d, set);
    return set;
  }

  /** The black hole sun, drawn into a texture round its centre and blurred there, again only when its look changes. */
  private holeTexture(h: NonNullable<SkySun['hole']>): HoleTexture | null {
    const gl = this.gl;
    const soft = holeBlur(h.r);
    const sx = Math.hypot(soft, h.smear[0]);
    const sy = Math.hypot(soft, h.smear[1]);
    const s = holeExtent(h.r, h.view, Math.max(sx, sy));
    const n = Math.min(1024, Math.max(16, Math.ceil(2 * s * this.dpr)));
    const key = [h.r.toFixed(2), h.view, h.seed, h.tilt.toFixed(2), h.opacity.toFixed(3), Math.round(h.color.r), Math.round(h.color.g), Math.round(h.color.b), sx.toFixed(2), sy.toFixed(2), n].join('|');
    if (this.hole?.key === key) return this.hole;
    // Its programs asked for when a black hole first shows; until they are ready, drawn again each frame without it.
    this.holeRefs ??= { draw: requestProgram(gl, VS, FS_HOLE), blur: requestProgram(gl, VS, FS_BLUR) };
    const holeDraw = this.holeRefs.draw.get();
    const blur = this.holeRefs.blur.get();
    if (!holeDraw || !blur) {
      this.dirty = true;
      return null;
    }
    this.holeDraw = holeDraw;
    this.blur = blur;
    let hole = this.hole;
    if (!hole || hole.n !== n) {
      if (hole) {
        gl.deleteTexture(hole.tex);
        gl.deleteTexture(hole.spare);
        gl.deleteFramebuffer(hole.fbo);
      }
      const make = () => {
        const tex = gl.createTexture()!;
        gl.bindTexture(gl.TEXTURE_2D, tex);
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, n, n, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
        return tex;
      };
      hole = { key: '', tex: make(), spare: make(), fbo: gl.createFramebuffer()!, n, s };
    }
    hole.key = key;
    hole.s = s;
    const u = BLACK_HOLE.ring * h.r;
    gl.disable(gl.BLEND);
    gl.bindFramebuffer(gl.FRAMEBUFFER, hole.fbo);
    gl.viewport(0, 0, n, n);
    // Its shape into the spare texture.
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, hole.spare, 0);
    const p = this.holeDraw.program;
    const U = this.holeDraw.u;
    gl.useProgram(p);
    gl.uniform4f(U.u_view!, 0, 0, 1, 1);
    gl.uniform4f(U.u_quad!, 0, 0, 1, 1);
    gl.uniform1f(U.u_N!, n);
    gl.uniform1f(U.u_S!, s);
    gl.uniform1f(U.u_u!, u);
    gl.uniform1f(U.u_tilt!, (h.tilt * Math.PI) / 180);
    gl.uniform1i(U.u_face!, h.view === 'face' ? 1 : 0);
    gl.uniform1f(U.u_opacity!, h.opacity);
    if (h.view === 'face') {
      const { pale, bright } = faceColors(h.color);
      // The face-on look's two colours ride in the edge-on look's slots: bright as hot, pale as mid.
      gl.uniform3f(U.u_hot!, bright.r / 255, bright.g / 255, bright.b / 255);
      gl.uniform3f(U.u_mid!, pale.r / 255, pale.g / 255, pale.b / 255);
      gl.uniform1f(U.u_ringWidth!, Math.max(0.5, 0.05 * u) / u);
      const arms = faceArms(h.seed).slice(0, 9);
      const list = new Float32Array(36);
      const fil = new Float32Array(9);
      arms.forEach((a, i) => {
        list.set([a.start, a.width, a.k, a.light], i * 4);
        fil[i] = a.filament ? 1 : 0;
      });
      gl.uniform4fv(U.u_arm!, list);
      gl.uniform1fv(U.u_filament!, fil);
      gl.uniform1i(U.u_armCount!, arms.length);
    } else {
      const { hot, mid, cool } = edgeColors(h.color);
      gl.uniform3f(U.u_hot!, hot.r / 255, hot.g / 255, hot.b / 255);
      gl.uniform3f(U.u_mid!, mid.r / 255, mid.g / 255, mid.b / 255);
      gl.uniform3f(U.u_cool!, cool.r / 255, cool.g / 255, cool.b / 255);
      gl.uniform1f(U.u_ringWidth!, Math.max(0.5, 0.02 * u) / u);
      const streaks = edgeStreaks(h.seed);
      const arcs = (list: ArcStreak[]) => new Float32Array(list.flatMap((a) => [a.rx, a.ry, a.width, a.opacity]));
      gl.uniform4fv(U.u_dome!, new Float32Array(streaks.dome.flatMap((a) => [a.top, a.scale, a.width, a.opacity])));
      gl.uniform4fv(U.u_under!, arcs(streaks.under));
      gl.uniform4fv(U.u_far!, arcs(streaks.far));
      gl.uniform4fv(U.u_near!, arcs(streaks.near));
    }
    gl.bindVertexArray(this.quad);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    // Blurred across into the texture, then up and down back into the spare, which becomes the texture.
    const b = this.blur;
    gl.useProgram(b.program);
    gl.uniform4f(b.u.u_view!, 0, 0, 1, 1);
    gl.uniform4f(b.u.u_quad!, 0, 0, 1, 1);
    gl.uniform1f(b.u.u_N!, n);
    gl.uniform1i(b.u.u_src!, 0);
    gl.activeTexture(gl.TEXTURE0);
    const texel = n / (2 * s);
    for (const [from, to, dir, sigma] of [
      [hole.spare, hole.tex, [1, 0], sx * texel],
      [hole.tex, hole.spare, [0, 1], sy * texel],
    ] as const) {
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, to, 0);
      gl.bindTexture(gl.TEXTURE_2D, from);
      gl.uniform2f(b.u.u_dir!, dir[0], dir[1]);
      gl.uniform1f(b.u.u_sigma!, sigma);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }
    [hole.tex, hole.spare] = [hole.spare, hole.tex];
    this.surface.bind();
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_COLOR);
    this.hole = hole;
    return hole;
  }

  /** What it last drew from (src/tuner/glCompare.ts). */
  get drawn(): SkyFrame | null {
    return this.frame;
  }

  dispose() {
    canvasOf(this.surface)?.removeEventListener('webglcontextlost', this.onLost);
    canvasOf(this.surface)?.removeEventListener('webglcontextrestored', this.onRestored);
    releaseSurface(this.surface);
  }
}

