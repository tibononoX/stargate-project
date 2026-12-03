// The event horizon's look: a puddle of deep navy light seen face on, its surface rippling, broken in the
// middle into a loose cluster of white glints (the light of the other side caught by the little waves), crescents
// and squiggles with no circular order, thinning out towards the rim, where only the faint ripples show.
// Drawn by a fragment shader (WebGL, the GPU) on a canvas over the art's flat gradient, which stays as the
// fallback and the click target. Every number of the look is a setting (`HORIZON_DEFAULTS`), tuned with the
// sliders of the dev page web/horizon.html. Pure, so the timing is tested; EventHorizon.tsx runs it.

/** Where the art's wormhole disc is, in its 800 × 800 view box. */
export const HORIZON = { cx: 400, cy: 398.305, r: 293.427 } as const;

/** Fade in when the gate opens, out over the last half second of closing. */
export const FADE_IN_MS = 400;
export const FADE_OUT_MS = 500;

/**
 * How visible the surface is, eased: `sinceShown` ms since it appeared; `untilDark` ms until the gate goes
 * dark while it closes (null while open).
 */
export function horizonAlpha(sinceShown: number, untilDark: number | null): number {
  const fadeIn = Math.min(1, Math.max(0, sinceShown / FADE_IN_MS));
  const fadeOut = untilDark === null ? 1 : Math.min(1, Math.max(0, untilDark / FADE_OUT_MS));
  const k = Math.min(fadeIn, fadeOut);
  return k * k * (3 - 2 * k);
}

/** Frames are drawn at most this often (the surface moves slowly: more would only spend power). */
export const FRAME_MS = 1000 / 60;

export const VERTEX_SHADER = `
attribute vec2 a_pos;
varying vec2 v_p;
void main() {
  v_p = a_pos;
  gl_Position = vec4(a_pos, 0.0, 1.0);
}`;

export type Color = [number, number, number];

/** The look's settings: the colours (0-1 per channel) and the shape of the glints. */
export type HorizonParams = {
  deep: Color;
  body: Color;
  core: Color;
  glintColor: Color;
  glow: number;
  glowSize: number;
  scale: number;
  warp: number;
  density: number;
  thin: number;
  from: number;
  to: number;
  wander: number;
  sharp: number;
  hollow: number;
  halo: number;
  ripples: number;
  rimShadow: number;
  speed: number;
};

export const HORIZON_DEFAULTS: HorizonParams = {
  deep: [0.055, 0.105, 0.25],
  body: [0.1, 0.19, 0.4],
  core: [0.55, 0.66, 0.9],
  glintColor: [0.93, 0.96, 1],
  glow: 0.34,
  glowSize: 6,
  scale: 21,
  warp: 2.2,
  density: 0.55,
  thin: 0.3,
  from: 0.12,
  to: 0.7,
  wander: 0.2,
  sharp: 0.04,
  hollow: 0.85,
  halo: 0.24,
  ripples: 1,
  rimShadow: 0.35,
  speed: 1,
};

export const HORIZON_COLORS: { key: 'deep' | 'body' | 'core' | 'glintColor'; label: string }[] = [
  { key: 'body', label: 'Blue, middle' },
  { key: 'deep', label: 'Blue, rim' },
  { key: 'core', label: 'Glow' },
  { key: 'glintColor', label: 'Glints' },
];

type NumberKey = Exclude<keyof HorizonParams, 'deep' | 'body' | 'core' | 'glintColor'>;

export const HORIZON_SLIDERS: { key: NumberKey; label: string; min: number; max: number; step: number; hint: string }[] = [
  { key: 'glow', label: 'Glow strength', min: 0, max: 1.5, step: 0.01, hint: 'the pale light in the middle' },
  { key: 'glowSize', label: 'Glow tightness', min: 0.5, max: 30, step: 0.1, hint: 'higher: a smaller glow' },
  { key: 'scale', label: 'Wave scale', min: 4, max: 60, step: 0.5, hint: 'higher: smaller, more numerous glints' },
  { key: 'warp', label: 'Squiggle', min: 0, max: 6, step: 0.05, hint: 'how much the waves are bent' },
  { key: 'density', label: 'Glints in the middle', min: 0.3, max: 0.9, step: 0.005, hint: 'lower: more glints' },
  { key: 'thin', label: 'Thinning outward', min: 0, max: 0.6, step: 0.005, hint: 'how fast they fade towards the rim' },
  { key: 'from', label: 'Cluster starts thinning at', min: 0, max: 1, step: 0.01, hint: 'share of the radius' },
  { key: 'to', label: 'Cluster gone by', min: 0.05, max: 1.5, step: 0.01, hint: 'share of the radius' },
  { key: 'wander', label: 'Cluster edge wander', min: 0, max: 0.8, step: 0.01, hint: 'how far from round the cluster is' },
  { key: 'sharp', label: 'Glint softness', min: 0.002, max: 0.2, step: 0.002, hint: 'higher: softer edges' },
  { key: 'hollow', label: 'Crescents', min: 0, max: 1, step: 0.01, hint: '0: filled blobs, 1: hollow crescents' },
  { key: 'halo', label: 'Halo round glints', min: 0, max: 1, step: 0.01, hint: 'the haze of the cluster' },
  { key: 'ripples', label: 'Ripples on the blue', min: 0, max: 5, step: 0.05, hint: 'the faint texture everywhere' },
  { key: 'rimShadow', label: 'Rim shadow', min: 0, max: 1, step: 0.01, hint: 'darker under the ring' },
  { key: 'speed', label: 'Speed', min: 0, max: 5, step: 0.05, hint: 'how fast it all moves' },
];

/** The uniforms of the shader, one per setting (but the speed, which scales the time given to it). */
export const HORIZON_UNIFORMS = [...HORIZON_COLORS.map((c) => c.key), ...HORIZON_SLIDERS.map((s) => s.key).filter((k) => k !== 'speed')];

export const FRAGMENT_SHADER = `
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 v_p;
uniform float u_time;
uniform float u_alpha;
uniform float u_px;
uniform vec3 u_deep;
uniform vec3 u_body;
uniform vec3 u_core;
uniform vec3 u_glintColor;
uniform float u_glow;
uniform float u_glowSize;
uniform float u_scale;
uniform float u_warp;
uniform float u_density;
uniform float u_thin;
uniform float u_from;
uniform float u_to;
uniform float u_wander;
uniform float u_sharp;
uniform float u_hollow;
uniform float u_halo;
uniform float u_ripples;
uniform float u_rimShadow;

float hash(vec3 p) {
  p = fract(p * vec3(0.1031, 0.1030, 0.0973));
  p += dot(p, p.yxz + 33.33);
  return fract((p.x + p.y) * p.z);
}

// Smooth value noise in 3D. The quintic blend keeps the cells' edges from showing as a grid.
float noise(vec3 x) {
  vec3 i = floor(x);
  vec3 f = fract(x);
  f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  return mix(
    mix(mix(hash(i), hash(i + vec3(1.0, 0.0, 0.0)), f.x), mix(hash(i + vec3(0.0, 1.0, 0.0)), hash(i + vec3(1.0, 1.0, 0.0)), f.x), f.y),
    mix(mix(hash(i + vec3(0.0, 0.0, 1.0)), hash(i + vec3(1.0, 0.0, 1.0)), f.x), mix(hash(i + vec3(0.0, 1.0, 1.0)), hash(i + vec3(1.0, 1.0, 1.0)), f.x), f.y),
    f.z);
}

void main() {
  vec2 p = v_p;
  float r = length(p);
  float edge = 1.0 - smoothstep(1.0 - u_px * 1.5, 1.0, r);
  if (edge <= 0.0) discard;
  float t = u_time;

  // The waves: one field over the whole surface, bent by a warp into squiggles and crescents (no rings: the
  // light gathers in the middle without any circular pattern). Nothing flows: the layers stay in place and
  // change through the noise's third axis, each place at its own moment (a slow, fixed phase that varies over
  // the surface), so the surface shimmers where it is, with no drift, and never sharpens and softens all at
  // once (which, with one moment for all, made it breathe).
  vec2 q = p * u_scale;
  // Each layer is turned to its own angle, so the noise's cells never line up into a grid.
  vec2 qa = mat2(0.877, 0.479, -0.479, 0.877) * q;
  vec2 qb = mat2(0.622, -0.783, 0.783, 0.622) * q;
  vec2 qc = mat2(0.267, 0.964, -0.964, 0.267) * q;
  float phase = noise(vec3(p * 1.9 + 20.0, 0.0)) * 7.0 + noise(vec3(p * 4.3 + 31.0, 2.0)) * 3.0;
  vec2 warp = vec2(noise(vec3(qc * 0.42 + vec2(3.1, 7.7), t * 0.13 + phase)), noise(vec3(qb * 0.42 + vec2(9.2, 1.3), -t * 0.11 + phase + 5.0))) - 0.5;
  float n1 = noise(vec3(qa + warp * u_warp, t * 0.3 + phase + 1.0));
  // The second layer half a step out of phase with the first, so their sharpest moments alternate.
  float n2 = noise(vec3(qb * 2.1 + warp * u_warp * 0.68 + 17.0, -t * 0.27 + phase * 1.3 + 9.5));
  float h = n1 * 0.6 + n2 * 0.4;

  // Glints where the waves crest, gathered in the middle: the crest they need rises outward, so they thin out;
  // the cluster's edge wanders, so it is not a circle. Each glint is the rim of a wave top (a crescent or a
  // squiggle with dark between, as much as u_hollow says), with a soft halo.
  float wander = (noise(vec3(p * 2.6 + 40.0, t * 0.03 + 3.0)) - 0.5) * u_wander;
  float spread = smoothstep(u_from, max(u_to, u_from + 0.01), r + wander);
  float th = u_density + u_thin * spread;
  float glint = smoothstep(th, th + u_sharp, h) * (1.0 - smoothstep(th + u_sharp + 0.06, th + u_sharp + 0.13, h) * u_hollow);
  float halo = smoothstep(th - 0.12, th + 0.02, h) * (1.0 - spread);

  // The body: a deep, even blue, darker towards the rim; a soft pale glow behind the glints, steady.
  vec3 col = mix(u_body, u_deep, smoothstep(0.2, 1.0, r));
  col += u_core * exp(-r * r * u_glowSize) * u_glow;
  // The ripples everywhere, faint: a shade lighter on the crests, darker in the troughs.
  col += vec3(0.035, 0.055, 0.1) * u_ripples * (smoothstep(0.35, 0.8, h) - 0.4);

  col += u_glintColor * (glint * (1.0 - 0.55 * spread) + halo * u_halo);
  // In the ring's shadow at the very rim.
  col *= 1.0 - u_rimShadow * smoothstep(0.86, 1.0, r);

  float a = u_alpha * edge;
  gl_FragColor = vec4(clamp(col, 0.0, 1.0) * a, a);
}`;
