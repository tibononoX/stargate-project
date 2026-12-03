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
  detail: number;
  warp: number;
  density: number;
  thin: number;
  from: number;
  to: number;
  wander: number;
  sharp: number;
  hollow: number;
  crescent: number;
  glintBright: number;
  glintFade: number;
  halo: number;
  haloWidth: number;
  focus: number;
  offsetX: number;
  offsetY: number;
  ripples: number;
  rippleScale: number;
  rimShadow: number;
  speed: number;
};

/** The look the owner tuned on the tuning page (2026-12-03). */
export const HORIZON_DEFAULTS: HorizonParams = {
  deep: [0.08, 0.118, 0.268],
  body: [0.1, 0.19, 0.4],
  core: [0.486, 0.492, 0.528],
  glintColor: [0.771, 0.771, 0.771],
  glow: 0.51,
  glowSize: 5.3,
  scale: 29.5,
  detail: 0.26,
  warp: 0,
  density: 0.6,
  thin: 0.45,
  from: 0.45,
  to: 1.12,
  wander: 0,
  sharp: 0.172,
  hollow: 0.1,
  crescent: 0.185,
  glintBright: 0.65,
  glintFade: 0.77,
  halo: 0.06,
  haloWidth: 0.26,
  focus: 2.3,
  offsetX: 0,
  offsetY: 0,
  ripples: 0.2,
  rippleScale: 1.24,
  rimShadow: 0,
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
export const HORIZON_GROUPS = ['Glow', 'Glints', 'Cluster', 'Surface', 'Motion'] as const;

export const HORIZON_SLIDERS: { key: NumberKey; group: (typeof HORIZON_GROUPS)[number]; label: string; min: number; max: number; step: number; hint: string }[] = [
  { key: 'glow', group: 'Glow', label: 'Glow strength', min: 0, max: 1.5, step: 0.01, hint: 'the pale light in the middle' },
  { key: 'glowSize', group: 'Glow', label: 'Glow tightness', min: 0.5, max: 30, step: 0.1, hint: 'higher: a smaller glow' },
  { key: 'scale', group: 'Glints', label: 'Glint scale', min: 4, max: 80, step: 0.5, hint: 'higher: smaller, more numerous glints' },
  { key: 'detail', group: 'Glints', label: 'Small glints', min: 0, max: 1, step: 0.01, hint: 'the share of the fine wave layer: more tiny glints among the big ones' },
  { key: 'warp', group: 'Glints', label: 'Squiggle', min: 0, max: 6, step: 0.05, hint: 'how much the waves are bent' },
  { key: 'glintBright', group: 'Glints', label: 'Glint brightness', min: 0, max: 2, step: 0.01, hint: 'how bright the glints are' },
  { key: 'glintFade', group: 'Glints', label: 'Glints dim outward', min: 0, max: 1, step: 0.01, hint: 'how much dimmer they are towards the edge of the cluster' },
  { key: 'sharp', group: 'Glints', label: 'Glint softness', min: 0.002, max: 0.2, step: 0.002, hint: 'higher: softer edges' },
  { key: 'hollow', group: 'Glints', label: 'Crescents', min: 0, max: 1, step: 0.01, hint: '0: filled blobs, 1: hollow crescents' },
  { key: 'crescent', group: 'Glints', label: 'Crescent width', min: 0.005, max: 0.3, step: 0.005, hint: 'how thick the bright rim of a crescent is' },
  { key: 'halo', group: 'Glints', label: 'Halo strength', min: 0, max: 1, step: 0.01, hint: 'the haze round the glints of the cluster' },
  { key: 'haloWidth', group: 'Glints', label: 'Halo width', min: 0.01, max: 0.4, step: 0.005, hint: 'how far the haze reaches round each glint' },
  { key: 'density', group: 'Cluster', label: 'Glints in the middle', min: 0.3, max: 0.9, step: 0.005, hint: 'lower: more glints' },
  { key: 'thin', group: 'Cluster', label: 'Thinning outward', min: 0, max: 0.6, step: 0.005, hint: 'how fast they fade towards the rim' },
  { key: 'focus', group: 'Cluster', label: 'Centre concentration', min: 0.25, max: 4, step: 0.01, hint: 'higher: the glints pack tighter into the middle; lower: they spread out' },
  { key: 'from', group: 'Cluster', label: 'Starts thinning at', min: 0, max: 1, step: 0.01, hint: 'share of the radius' },
  { key: 'to', group: 'Cluster', label: 'Gone by', min: 0.05, max: 1.5, step: 0.01, hint: 'share of the radius' },
  { key: 'wander', group: 'Cluster', label: 'Edge wander', min: 0, max: 0.8, step: 0.01, hint: 'how far from round the cluster is' },
  { key: 'offsetX', group: 'Cluster', label: 'Position, left / right', min: -0.5, max: 0.5, step: 0.005, hint: 'moves the cluster and the glow (share of the radius)' },
  { key: 'offsetY', group: 'Cluster', label: 'Position, down / up', min: -0.5, max: 0.5, step: 0.005, hint: 'moves the cluster and the glow (share of the radius)' },
  { key: 'ripples', group: 'Surface', label: 'Ripples on the blue', min: 0, max: 5, step: 0.05, hint: 'the faint texture everywhere' },
  { key: 'rippleScale', group: 'Surface', label: 'Ripple size', min: 0.2, max: 4, step: 0.01, hint: 'against the glints: higher, finer ripples' },
  { key: 'rimShadow', group: 'Surface', label: 'Rim shadow', min: 0, max: 1, step: 0.01, hint: 'darker under the ring' },
  { key: 'speed', group: 'Motion', label: 'Speed', min: 0, max: 5, step: 0.05, hint: 'how fast it all shimmers' },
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
uniform float u_warp;
uniform float u_density;
uniform float u_thin;
uniform float u_from;
uniform float u_to;
uniform float u_wander;
uniform float u_sharp;
uniform float u_hollow;
uniform float u_crescent;
uniform float u_glintBright;
uniform float u_glintFade;
uniform float u_halo;
uniform float u_haloWidth;
uniform float u_focus;
uniform float u_offsetX;
uniform float u_offsetY;
uniform float u_ripples;
uniform float u_rippleScale;
uniform float u_rimShadow;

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
  float h = mix(n1, n2, u_detail);
  // The ripples on the blue: the main wave layer, at their own size.
  float hr = noise(vec3(qa * u_rippleScale + warp * u_warp, t * 0.3 + phase + 1.0));

  // Glints where the waves crest, gathered in the middle: the crest they need rises outward, so they thin out;
  // the cluster's edge wanders, so it is not a circle. Each glint is the rim of a wave top (a crescent or a
  // squiggle with dark between, as much as u_hollow says), with a soft halo.
  // The cluster can sit off the middle; the concentration bends the distance from its centre (higher: the
  // glints pack into the middle, lower: they spread out).
  vec2 pc = p - vec2(u_offsetX, u_offsetY);
  float rc = length(pc);
  float rf = pow(rc, 1.0 / u_focus);
  float wander = (noise(vec3(p * 2.6 + 40.0, t * 0.03 + 3.0)) - 0.5) * u_wander;
  float spread = smoothstep(u_from, max(u_to, u_from + 0.01), rf + wander);
  float th = u_density + u_thin * spread;
  float glint = smoothstep(th, th + u_sharp, h) * (1.0 - smoothstep(th + u_sharp + u_crescent, th + u_sharp + u_crescent + 0.07, h) * u_hollow);
  float halo = smoothstep(th - u_haloWidth, th + 0.02, h) * (1.0 - spread);

  // The body: a deep, even blue, darker towards the rim; a soft pale glow behind the glints, steady.
  vec3 col = mix(u_body, u_deep, smoothstep(0.2, 1.0, r));
  col += u_core * exp(-rc * rc * u_glowSize) * u_glow;
  // The ripples everywhere, faint: a shade lighter on the crests, darker in the troughs.
  col += vec3(0.035, 0.055, 0.1) * u_ripples * (smoothstep(0.35, 0.8, hr) - 0.4);

  col += u_glintColor * (glint * u_glintBright * (1.0 - u_glintFade * spread) + halo * u_halo);
  // In the ring's shadow at the very rim.
  col *= 1.0 - u_rimShadow * smoothstep(0.86, 1.0, r);

  float a = u_alpha * edge;
  gl_FragColor = vec4(clamp(col, 0.0, 1.0) * a, a);
}`;
