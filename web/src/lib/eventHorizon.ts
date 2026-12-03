// The event horizon's look: a puddle of blue light seen face on, bright in the middle, its surface rippling
// outward in rings and broken into glints (the sky of the other side caught by the little waves), the glints
// stretched along the rings, larger and whiter in the middle, smaller and a little warm at the rim.
// Drawn by a fragment shader (WebGL, the GPU) on a canvas over the art's flat gradient, which stays as the
// fallback and the click target. Pure, so the timing is tested; EventHorizon.tsx runs it.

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

float hash(vec3 p) {
  p = fract(p * vec3(0.1031, 0.1030, 0.0973));
  p += dot(p, p.yxz + 33.33);
  return fract((p.x + p.y) * p.z);
}

// Smooth value noise in 3D.
float noise(vec3 x) {
  vec3 i = floor(x);
  vec3 f = fract(x);
  f = f * f * (3.0 - 2.0 * f);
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

  // The waves: sampled round the rings (x, y on a circle, scaled by its length) and out along the radius
  // (z): changing faster outward than around, so the glints are stretched along the rings; z falls with
  // time, so the rings run outward. A slow warp bends them into squiggles. Finer towards the rim.
  vec2 dir = r > 0.0001 ? p / r : vec2(1.0, 0.0);
  float fine = 1.0 + 0.7 * r;
  float around = r * 8.0 * fine;
  float out1 = r * 19.0 * fine - t * 0.6;
  // Two layers of waves turning slowly against each other: their meeting keeps the glints changing shape.
  float s1 = 0.05 * t;
  float s2 = -0.04 * t;
  vec2 d1 = vec2(dir.x * cos(s1) - dir.y * sin(s1), dir.x * sin(s1) + dir.y * cos(s1));
  vec2 d2 = vec2(dir.x * cos(s2) - dir.y * sin(s2), dir.x * sin(s2) + dir.y * cos(s2));
  vec3 q1 = vec3(d1 * around, out1);
  vec3 warp = vec3(noise(q1 * 0.5 + vec3(3.1, 7.7, t * 0.15)), noise(q1 * 0.5 + vec3(9.2, 1.3, -t * 0.12)), 0.0) - 0.5;
  float n1 = noise(q1 + warp * 1.6);
  float n2 = noise(vec3(d2 * around * 2.1 + 17.0, out1 * 1.8 - t * 0.35 + 5.0) + warp * 1.2);
  float h = n1 * 0.6 + n2 * 0.4;

  // Rings of light running outward over the surface, as the puddle's slow swell.
  float swell = 0.5 + 0.5 * sin(r * 26.0 - t * 1.3);

  // Glints where the waves crest: fewer and smaller towards the rim, a soft halo round each.
  float th = 0.575 + 0.06 * r - 0.04 * swell;
  float glint = smoothstep(th, th + 0.05, h);
  float halo = smoothstep(th - 0.12, th + 0.02, h);

  // The body: deep blue at the rim, brighter blue inward, a pale glow in the middle that breathes a little.
  vec3 deep = vec3(0.12, 0.18, 0.47);
  vec3 mid = vec3(0.24, 0.34, 0.72);
  vec3 core = vec3(0.62, 0.72, 0.95);
  vec3 col = mix(mid, deep, smoothstep(0.0, 1.0, r));
  col += core * exp(-r * r * 6.0) * (0.55 + 0.05 * sin(t * 0.9));
  col *= 0.9 + 0.18 * h + 0.05 * swell;

  vec3 glintCol = mix(vec3(0.86, 0.93, 1.0), vec3(1.0, 0.93, 0.72), smoothstep(0.6, 1.0, r) * 0.5);
  col += glintCol * (glint * (0.78 - 0.25 * r) + halo * 0.14) * (0.8 + 0.3 * swell);
  // Darker towards the rim, in the ring's shadow.
  col *= 1.0 - 0.3 * smoothstep(0.8, 1.0, r);

  float a = u_alpha * edge;
  gl_FragColor = vec4(min(col, vec3(1.0)) * a, a);
}`;
