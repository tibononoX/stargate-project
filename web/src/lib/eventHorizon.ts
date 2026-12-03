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

/** The look's settings: the colours (0-1 per channel), the glow, the glints and their cluster. */
export type HorizonParams = {
  deep: Color;
  body: Color;
  core: Color;
  glintColor: Color;
  glow: number;
  glowSize: number;
  scale: number;
  detail: number;
  glintBright: number;
  sharp: number;
  halo: number;
  density: number;
  size: number;
  focus: number;
  thin: number;
  ripples: number;
  speed: number;
};

/**
 * The look the owner tuned on the tuning page (2026-12-03). The settings it left at nothing (squiggle, edge
 * wander, position, rim shadow) are gone; those it was done fine-tuning are fixed in the shader (crescents,
 * halo width, dimming outward, ripple size, where the cluster starts thinning against its size).
 */
export const HORIZON_DEFAULTS: HorizonParams = {
  deep: [0.08, 0.118, 0.268],
  body: [0.1, 0.19, 0.4],
  core: [0.486, 0.492, 0.528],
  glintColor: [0.771, 0.771, 0.771],
  glow: 0.51,
  glowSize: 5.3,
  scale: 29.5,
  detail: 0.26,
  glintBright: 0.65,
  sharp: 0.172,
  halo: 0.06,
  density: 0.6,
  size: 1.12,
  focus: 2.3,
  thin: 0.45,
  ripples: 0.2,
  speed: 4.7,
};

export const HORIZON_COLORS: { key: 'deep' | 'body' | 'core' | 'glintColor'; label: string }[] = [
  { key: 'body', label: 'Blue, middle' },
  { key: 'deep', label: 'Blue, rim' },
  { key: 'core', label: 'Glow' },
  { key: 'glintColor', label: 'Glints' },
];

type NumberKey = Exclude<keyof HorizonParams, 'deep' | 'body' | 'core' | 'glintColor'>;

/** The groups the tuning page shows the sliders in, in order. */
export const HORIZON_GROUPS = ['Glow', 'Glints', 'Cluster', 'Surface and motion'] as const;

export const HORIZON_SLIDERS: { key: NumberKey; group: (typeof HORIZON_GROUPS)[number]; label: string; min: number; max: number; step: number; hint: string }[] = [
  { key: 'glow', group: 'Glow', label: 'Strength', min: 0, max: 1.5, step: 0.01, hint: 'the pale light in the middle' },
  { key: 'glowSize', group: 'Glow', label: 'Tightness', min: 0.5, max: 30, step: 0.1, hint: 'higher: a smaller glow' },
  { key: 'scale', group: 'Glints', label: 'Scale', min: 4, max: 80, step: 0.5, hint: 'higher: smaller, more numerous glints' },
  { key: 'detail', group: 'Glints', label: 'Small glints', min: 0, max: 1, step: 0.01, hint: 'more tiny glints among the big ones' },
  { key: 'glintBright', group: 'Glints', label: 'Brightness', min: 0, max: 2, step: 0.01, hint: 'how bright the glints are' },
  { key: 'sharp', group: 'Glints', label: 'Softness', min: 0.002, max: 0.3, step: 0.002, hint: 'higher: softer edges' },
  { key: 'halo', group: 'Glints', label: 'Halo', min: 0, max: 1, step: 0.01, hint: 'the haze round the glints' },
  { key: 'density', group: 'Cluster', label: 'Glints in the middle', min: 0.3, max: 0.9, step: 0.005, hint: 'lower: more glints' },
  { key: 'size', group: 'Cluster', label: 'Size', min: 0.2, max: 2, step: 0.01, hint: 'how far out the glints reach (share of the radius)' },
  { key: 'focus', group: 'Cluster', label: 'Centre concentration', min: 0.25, max: 4, step: 0.01, hint: 'higher: packed tighter into the middle' },
  { key: 'thin', group: 'Cluster', label: 'Thinning outward', min: 0, max: 0.6, step: 0.005, hint: 'how fast they fade towards its edge' },
  { key: 'ripples', group: 'Surface and motion', label: 'Ripples on the blue', min: 0, max: 5, step: 0.05, hint: 'the faint texture everywhere' },
  { key: 'speed', group: 'Surface and motion', label: 'Speed', min: 0, max: 8, step: 0.05, hint: 'how fast it all shimmers' },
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
uniform float u_detail;
uniform float u_glintBright;
uniform float u_sharp;
uniform float u_halo;
uniform float u_density;
uniform float u_size;
uniform float u_focus;
uniform float u_thin;
uniform float u_ripples;

// A random gradient for each corner of the noise's lattice.
vec3 hash3(vec3 p) {
  p = fract(p * vec3(0.1031, 0.1030, 0.0973));
  p += dot(p, p.yxz + 33.33);
  return -1.0 + 2.0 * fract((p.xxy + p.yxx) * p.zyx);
}

// Gradient noise in 3D (as Perlin's): smooth round hills and hollows with no flat cells, so shapes cut out of it
// are wobbly and round, not square (value noise, used first, left blocky glints along its grid). Around 0.5,
// spread as the value noise was (its thresholds keep their meaning).
float noise(vec3 x) {
  vec3 i = floor(x);
  vec3 f = fract(x);
  vec3 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  float a = dot(hash3(i), f);
  float b = dot(hash3(i + vec3(1.0, 0.0, 0.0)), f - vec3(1.0, 0.0, 0.0));
  float c = dot(hash3(i + vec3(0.0, 1.0, 0.0)), f - vec3(0.0, 1.0, 0.0));
  float d = dot(hash3(i + vec3(1.0, 1.0, 0.0)), f - vec3(1.0, 1.0, 0.0));
  float e = dot(hash3(i + vec3(0.0, 0.0, 1.0)), f - vec3(0.0, 0.0, 1.0));
  float g = dot(hash3(i + vec3(1.0, 0.0, 1.0)), f - vec3(1.0, 0.0, 1.0));
  float k = dot(hash3(i + vec3(0.0, 1.0, 1.0)), f - vec3(0.0, 1.0, 1.0));
  float l = dot(hash3(i + vec3(1.0, 1.0, 1.0)), f - vec3(1.0, 1.0, 1.0));
  float n = mix(mix(mix(a, b, u.x), mix(c, d, u.x), u.y), mix(mix(e, g, u.x), mix(k, l, u.x), u.y), u.z);
  return 0.5 + 1.05 * n;
}

void main() {
  vec2 p = v_p;
  float r = length(p);
  float edge = 1.0 - smoothstep(1.0 - u_px * 1.5, 1.0, r);
  if (edge <= 0.0) discard;
  float t = u_time;

  // The waves: one field over the whole surface (no rings: the light gathers in the middle without any circular
  // pattern). Nothing flows: the layers stay in place and change through the noise's third axis, each place at
  // its own moment (a slow, fixed phase that varies over the surface), so the surface shimmers where it is, with
  // no drift, and never sharpens and softens all at once (which, with one moment for all, made it breathe).
  // Each layer is turned to its own angle, so the noise's lattices never line up.
  vec2 q = p * u_scale;
  vec2 qa = mat2(0.877, 0.479, -0.479, 0.877) * q;
  vec2 qb = mat2(0.622, -0.783, 0.783, 0.622) * q;
  float phase = noise(vec3(p * 1.9 + 20.0, 0.0)) * 7.0 + noise(vec3(p * 4.3 + 31.0, 2.0)) * 3.0;
  float n1 = noise(vec3(qa, t * 0.3 + phase + 1.0));
  // The finer layer half a step out of phase with the first, so their sharpest moments alternate.
  float n2 = noise(vec3(qb * 2.1 + 17.0, -t * 0.27 + phase * 1.3 + 9.5));
  float h = mix(n1, n2, u_detail);
  // The ripples on the blue: the main wave layer, a little finer.
  float hr = noise(vec3(qa * 1.24, t * 0.3 + phase + 1.0));

  // Glints where the waves crest, gathered in the middle: the crest they need rises outward, so they thin out
  // from 40 % of the cluster's size to its edge; the concentration bends the distance from the middle (higher:
  // the glints pack into the middle). Each glint is a wave top, its very top a little dimmer, with a soft halo.
  float rf = pow(r, 1.0 / u_focus);
  float spread = smoothstep(u_size * 0.4018, u_size, rf);
  float th = u_density + u_thin * spread;
  float glint = smoothstep(th, th + u_sharp, h) * (1.0 - smoothstep(th + u_sharp + 0.185, th + u_sharp + 0.255, h) * 0.1);
  float halo = smoothstep(th - 0.26, th + 0.02, h) * (1.0 - spread);

  // The body: a deep, even blue, darker towards the rim; a soft pale glow behind the glints, steady.
  vec3 col = mix(u_body, u_deep, smoothstep(0.2, 1.0, r));
  col += u_core * exp(-r * r * u_glowSize) * u_glow;
  // The ripples everywhere, faint: a shade lighter on the crests, darker in the troughs.
  col += vec3(0.035, 0.055, 0.1) * u_ripples * (smoothstep(0.35, 0.8, hr) - 0.4);
  // The glints, dimmer towards the cluster's edge.
  col += u_glintColor * (glint * u_glintBright * (1.0 - 0.77 * spread) + halo * u_halo);

  float a = u_alpha * edge;
  gl_FragColor = vec4(clamp(col, 0.0, 1.0) * a, a);
}`;
