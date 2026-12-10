// The event horizon's look, after the show (the owner's request, 2026-12-07): water seen face on, a pale light behind its middle,
// caught wherever a wave tilts just so: white glints, solid, scattered over it, loosely round the middle, merging into a bright heart
// there, small, close and faint along the ring, where it curves away. Calm, it has no rings: those come from what touches it (a
// click, someone stepping through, the vortex sinking back in). Its blues are measured from the owner's clips.
// Drawn by a fragment shader (WebGL, the GPU) on a canvas over the art's flat gradient, which stays as the
// fallback and the click target. Every number of the look is a setting (`HORIZON_DEFAULTS`), tuned with the
// sliders of the dev page web/horizon.html. Pure, so the timing is tested; EventHorizon.tsx runs it.
// As the wormhole opens and closes, foam lies over it or instead of it (FOAM_SHADER), as lib/vortex.ts says for the moment.
import kept from '../defaults/horizon.ts';
import { ZERO_GLSL } from './glProgram.ts';
import { saved } from './saved.ts';

/** Where the art's wormhole disc is, in its 800 × 800 view box. */
export const HORIZON = { cx: 400, cy: 398.305, r: 293.427 } as const;

/**
 * How long it fades in where it is found open (a player arriving), and, for those who asked for less motion, as the gate
 * opens, and out as it closes.
 */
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

/** Click ripples drawn at once (the oldest gives way), and how long one lasts. */
export const MAX_WAVES = 4;
export const WAVE_SECONDS = 3;

// What touches the surface besides a click: the experimental character walking through it (features/CharacterLayer.tsx),
// another player stepping through (features/useSounds.ts, from the server's cue).
const touched = new Set<(x: number, y: number) => void>();
/** Sends a ripple out from a point of the disc (its own coordinates: y up, 1 at its edge). */
export function touchHorizon(x: number, y: number) {
  for (const listen of touched) listen(x, y);
}
export function onHorizonTouch(listen: (x: number, y: number) => void): () => void {
  touched.add(listen);
  return () => touched.delete(listen);
}

/** Something touched the surface: where (disc coordinates, y up), when (ms), how hard (a click, a step: 1). */
export type Wave = { x: number; y: number; at: number; strong?: number };

/**
 * The u_waves values for the ripples alive at `now` (ms): where each is (disc coordinates, y up), its age in
 * seconds, its strength; unused slots are zero. Pure, so it is tested.
 */
export function waveUniforms(waves: readonly Wave[], now: number): Float32Array {
  const out = new Float32Array(MAX_WAVES * 4);
  waves
    .filter((w) => now - w.at < WAVE_SECONDS * 1000 && now >= w.at)
    .slice(-MAX_WAVES)
    .forEach((w, i) => out.set([w.x, w.y, (now - w.at) / 1000, w.strong ?? 1], i * 4));
  return out;
}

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
  tint: Color;
  glow: number;
  glowSize: number;
  glints: number;
  middle: number;
  reach: number;
  stretch: number;
  soft: number;
  halo: number;
  water: number;
  curve: number;
  small: number;
  rings: number;
  ringCount: number;
  drift: number;
  ripples: number;
  speed: number;
  /** How see-through it is from behind, in 3D. */
  seeThrough: number;
  /** In 3D, how high its calm waves stand: 1 as steep as their glints. */
  relief: number;
  waveStrength: number;
  waveSpeed: number;
  waveLength: number;
  waveTurb: number;
};

/** The look, set against the owner's clips of the show, calm (never just after something went through: those rings are its own). */
export const HORIZON_DEFAULTS: HorizonParams = saved<HorizonParams>({
  deep: [0.11, 0.185, 0.345],
  body: [0.215, 0.345, 0.605],
  core: [0.88, 0.97, 1],
  glintColor: [0.97, 0.99, 1],
  tint: [0.6, 0.78, 0.98],
  glow: 0.3,
  glowSize: 3.6,
  glints: 0.16,
  middle: 1.6,
  reach: 1.95,
  stretch: 0.55,
  soft: 0.12,
  halo: 0.1,
  water: 12.5,
  curve: 0.8,
  small: 0.04,
  rings: 0.15,
  ringCount: 9,
  drift: 0.6,
  ripples: 0.6,
  speed: 8.35,
  seeThrough: 0.35,
  relief: 0.45,
  waveStrength: 0.59,
  waveSpeed: 0.56,
  waveLength: 0.145,
  waveTurb: 0.41,
}, kept.surface);

export const HORIZON_COLORS: { key: 'deep' | 'body' | 'core' | 'glintColor' | 'tint'; label: string }[] = [
  { key: 'body', label: 'Blue, middle' },
  { key: 'deep', label: 'Blue, rim' },
  { key: 'core', label: 'Glow' },
  { key: 'glintColor', label: 'Glints' },
  { key: 'tint', label: 'Glints, rim' },
];

type NumberKey = Exclude<keyof HorizonParams, 'deep' | 'body' | 'core' | 'glintColor' | 'tint'>;

/** The groups the tuning page shows the sliders in, in order. */
export const HORIZON_GROUPS = ['Glow', 'Glints', 'Water', 'Click ripples'] as const;

export const HORIZON_SLIDERS: { key: NumberKey; group: (typeof HORIZON_GROUPS)[number]; label: string; min: number; max: number; step: number; hint: string }[] = [
  { key: 'glow', group: 'Glow', label: 'Strength', min: 0, max: 1.5, step: 0.01, hint: 'the pale light in the middle' },
  { key: 'glowSize', group: 'Glow', label: 'Tightness', min: 0.5, max: 30, step: 0.1, hint: 'higher: a smaller glow' },
  { key: 'glints', group: 'Glints', label: 'Size', min: 0.05, max: 1.2, step: 0.01, hint: 'left: few and thin, right: many and big' },
  { key: 'middle', group: 'Glints', label: 'Bigger in the middle', min: 0, max: 4, step: 0.05, hint: 'how much they grow and merge there' },
  { key: 'reach', group: 'Glints', label: 'Reach', min: 0.3, max: 3, step: 0.01, hint: 'how far out from the middle they are' },
  { key: 'stretch', group: 'Glints', label: 'Stretched', min: 0, max: 0.9, step: 0.01, hint: 'left: round, right: long arcs round the middle' },
  { key: 'soft', group: 'Glints', label: 'Softness', min: 0.01, max: 1, step: 0.01, hint: 'higher: softer edges' },
  { key: 'halo', group: 'Glints', label: 'Halo', min: 0, max: 1, step: 0.01, hint: 'the light round them' },
  { key: 'water', group: 'Water', label: 'Waves', min: 2, max: 25, step: 0.1, hint: 'higher: smaller waves, more and smaller glints' },
  { key: 'curve', group: 'Water', label: 'Curves in', min: 0, max: 2, step: 0.05, hint: 'near the ring, as if it bent away: its glints thin, close together, along the edge' },
  { key: 'small', group: 'Water', label: 'Small waves', min: 0, max: 1.5, step: 0.01, hint: 'the finest ones, which break the glints up' },
  { key: 'rings', group: 'Water', label: 'Rings', min: 0, max: 2.5, step: 0.01, hint: 'how much its waves circle the middle by themselves (what touches it makes its own)' },
  { key: 'ringCount', group: 'Water', label: 'How many rings', min: 2, max: 25, step: 0.1, hint: 'from the middle to the rim' },
  { key: 'drift', group: 'Water', label: 'Drift', min: -3, max: 3, step: 0.05, hint: 'how fast the rings run outward (left: inward)' },
  { key: 'ripples', group: 'Water', label: 'Ripples on the blue', min: 0, max: 5, step: 0.05, hint: 'how much its waves show between the glints' },
  { key: 'seeThrough', group: 'Water', label: 'See-through from behind', min: 0, max: 0.9, step: 0.01, hint: 'in 3D, open and calm, seen from behind the gate: left solid, right what is in front of the gate shows through it' },
  { key: 'relief', group: 'Water', label: 'Waves in 3D', min: 0, max: 3, step: 0.05, hint: 'in 3D, how high its waves really stand: 1 as steep as their glints show them, 0 flat' },
  { key: 'speed', group: 'Water', label: 'Speed', min: 0, max: 12, step: 0.05, hint: 'how fast it all moves' },
  { key: 'waveStrength', group: 'Click ripples', label: 'Strength', min: 0, max: 3, step: 0.01, hint: 'how much a click ripples the surface (click the gate to try)' },
  { key: 'waveSpeed', group: 'Click ripples', label: 'Speed', min: 0.1, max: 2, step: 0.01, hint: 'how fast the ripple spreads (radii a second)' },
  { key: 'waveLength', group: 'Click ripples', label: 'Wavelength', min: 0.04, max: 0.5, step: 0.005, hint: 'the distance between its rings (share of the radius)' },
  { key: 'waveTurb', group: 'Click ripples', label: 'Turbulence', min: 0, max: 2, step: 0.01, hint: 'how irregular it is: a wobbly front, eddies, stronger and weaker arcs' },
];

/** The uniforms of the shader, one per setting (but the speed, which scales the time given to it; the click ripples' timing comes in u_waves). */
export const HORIZON_UNIFORMS = [...HORIZON_COLORS.map((c) => c.key), ...HORIZON_SLIDERS.map((s) => s.key).filter((k) => k !== 'speed' && k !== 'seeThrough' && k !== 'relief')];

const PRECISION = `#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
`;

/** The noise its shaders use (and lib/glVortex.ts). */
export const NOISE = `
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
`;

/** GLSL (after NOISE and ZERO_GLSL, version 300): the water of the event horizon and of the vortex. */
export const SLOPED = `// The same noise and how it slopes (xyz; the noise itself, about -0.9 to 0.9, in w).
vec4 sloped(vec3 x) {
  vec3 i = floor(x);
  vec3 f = fract(x);
  vec3 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  vec3 du = 30.0 * f * f * (f * (f - 2.0) + 1.0);
  vec4 sum = vec4(0.0);
  for (int c = 0; c < 8 + u_zero; c++) {
    vec3 at = vec3(c & 1, (c >> 1) & 1, c >> 2);
    vec3 g = hash3(i + at);
    float v = dot(g, f - at);
    vec3 w = mix(1.0 - u, u, at);
    vec3 dw = du * (2.0 * at - 1.0);
    sum += vec4(g * w.x * w.y * w.z + v * dw * w.yxx * w.zzy, v * w.x * w.y * w.z);
  }
  return sum;
}
`;

/** How far out of its plane it is bent, at `r` from its middle (lib/vortex.ts bendAt; all in its radius): nothing at the ring, which holds it. */
export const BENT = `float bentAt(float r, vec3 bent) {
  return bent.x * pow(max(0.0, 1.0 - r * r) / (1.0 - bent.y * bent.y), bent.z);
}
`;

/**
 * The event horizon behind the vortex, after the owner's clip of the show (2026-12-09): churning water, torn patches of foam, fine specks and small pits,
 * deep blue between them; never rays. One pattern in space: the disc is a slice of it, the vortex's foot goes on with it (lib/glVortex.ts), at its real size.
 * (Needs the noise, SLOPED and `u_zero`.)
 */
export const DEEP_WATER = `// at: from the disc's middle, in its radius, z out of it; px: how much of that a pixel is; base, mist, spread: as u_behind's.
// over: how far the white it begins under has broken up, from the ring (0: all white) to the middle (1: none left); how white its middle is as the vortex goes back in. bright: that white.
vec3 deepWater(vec3 at, float px, float clock, float seed, float base, float mist, float spread, vec2 over, vec3 bright) {
  float r = length(at.xy);
  float white = max(1.0 - smoothstep(0.0, 1.0, 2.0 * over.x - max(0.0, 1.0 - r)), over.y * (1.0 - smoothstep(0.0, 1.15, r)));
  // (All white there: nothing more to work out.)
  if (white >= 1.0) return bright;
  vec3 q = at * 2.7 + vec3(0.0, 0.0, 0.55 * clock) + seed * 33.0;
  // (Its small water never goes through that turmoil: it was drawn out into hairs.)
  vec3 s = q * 3.3 + vec3(0.0, 0.0, 0.5 * clock);
  q += 0.22 * (vec3(noise(q * 1.9 + 3.1), noise(q * 1.9 + 11.7), noise(q * 1.9 + 23.3)) - 0.5);
  float big = 0.6 * noise(q) + 0.4 * noise(q * 2.2 + 5.3);
  vec3 slope = vec3(0.0);
  float small = 0.0;
  float a = 0.5;
  float cell = px * 2.7 * 3.3;
  for (int i = 0; i < 4 + u_zero; i++) {
    // (Smaller than a pixel: none.)
    float shown = 1.0 - smoothstep(0.35, 0.8, cell);
    if (shown <= 0.0) break;
    vec4 w = sloped(s);
    slope += a * shown * w.xyz;
    small += a * shown * w.w;
    s = vec3(0.8 * s.x + 0.6 * s.y, 0.8 * s.y - 0.6 * s.x, s.z + 0.25 * clock) * 2.05 + 7.1;
    cell *= 2.05;
    a *= 0.72;
  }
  float near = 1.0 - smoothstep(base - 0.06, base + max(0.04, spread), r - 0.25 * (big - 0.5));
  // How much foam there is: patches of it, more by the vortex, torn by the small water.
  float foam = big + 0.5 * small + 0.16 * mist * near + 0.05 * smoothstep(0.6, 1.0, r);
  float lit = dot(slope, vec3(-0.3, 0.8, 0.25));
  vec3 c = mix(vec3(0.09, 0.14, 0.31), vec3(0.18, 0.27, 0.49), smoothstep(0.2, 0.46, foam));
  c = mix(c, vec3(0.34, 0.46, 0.7), smoothstep(0.42, 0.62, foam));
  c = mix(c, vec3(0.58, 0.69, 0.86), smoothstep(0.57, 0.78, foam));
  c = mix(c, vec3(0.85, 0.91, 0.975), smoothstep(0.76, 0.98, foam));
  c *= 1.0 + clamp(0.34 * lit, -0.35, 0.4);
  // Fine specks of foam over it, small dark pits in it.
  float speck = small + 0.22 * lit;
  c = mix(c, vec3(0.86, 0.92, 1.0), 0.75 * smoothstep(0.5, 0.66, speck) * smoothstep(0.3, 0.55, foam));
  c = mix(c, vec3(0.1, 0.17, 0.38), 0.5 * smoothstep(0.42, 0.62, -small) * smoothstep(0.35, 0.6, big));
  c = mix(c, c * 0.55 + vec3(0.3, 0.38, 0.45), 0.55 * mist * near);
  // (The white goes as foam does: torn by the same water, its thickest patches last.)
  return mix(c, bright, smoothstep(0.0, 0.5, 2.0 * white - 1.0 + 1.7 * (foam - 0.45) * (1.0 - white * white)));
}
`;

/**
 * GLSL (after NOISE and ZERO_GLSL; needs u_waves, u_waveSpeed, u_waveTurb, u_waveLength, u_waveStrength): the ripples of what touched it at p,
 * in its radius: how they bend its water (xy), their crest (z), how much they stir it (w); `high`, how high they stand, in its radius (the
 * height whose slope is the tilt they give it, the surface's 70 times their bend). The surface's picture and its sheet in 3D alike.
 */
export const TOUCHED = `// Ripples from clicks: a ring of small waves runs out from each click, longer behind its front than ahead, and
// dies away in about two seconds. It is not drawn on its own: it moves the surface's own waves. It lifts and
// lowers them where it passes (so glints flare up where it meets a crest and go out in its troughs, and the
// ripples on the blue swell with it), and bends them a little, as light through moving water.
vec4 touchedAt(vec2 p, out float high) {
  high = 0.0;
  vec2 bend = vec2(0.0);
  float crest = 0.0;
  float swell = 0.0;
  for (int i = 0; i < 4 + u_zero; i++) {
    vec4 w = u_waves[i];
    if (w.w <= 0.0) continue;
    vec2 d = p - w.xy;
    float dist = length(d);
    vec2 dir = dist > 0.0001 ? d / dist : vec2(1.0, 0.0);
    // Its own turbulence (each click another, from where it landed), growing as it spreads: the front wobbles
    // round the ring, small eddies wrinkle it, and some arcs run stronger than others.
    float seed = w.x * 13.1 + w.y * 7.7;
    // (One noise written out, not four: each takes the compiler 30 to 60 ms.)
    vec4 turb = vec4(0.0);
    for (int j = 0; j < 4 + u_zero; j++) {
      vec3 at = j == 0 ? vec3(dir * 1.2 + seed, w.z * 0.8) : j == 1 ? vec3(dir * 2.6 + seed + 4.0, w.z * 1.2) : j == 2 ? vec3(p * 9.0 + seed, w.z * 1.5) : vec3(dir * 2.2 + seed + 9.0, w.z * 0.6);
      turb += noise(at) * vec4(j == 0, j == 1, j == 2, j == 3);
    }
    float wobble = turb.x - 0.5 + (turb.y - 0.5) * 0.25;
    float eddy = turb.z - 0.5;
    float x = dist - w.z * u_waveSpeed + (wobble * (0.06 + 0.75 * dist) + eddy * 0.09) * u_waveTurb;
    float band = exp(-x * x / (x < 0.0 ? 0.03 : 0.004));
    float arcs = mix(1.0, clamp(0.2 + 1.6 * turb.w, 0.0, 1.6), min(u_waveTurb, 1.0));
    float fade = w.w * u_waveStrength * exp(-w.z * 1.4) * smoothstep(0.0, 0.08, w.z) * arcs;
    float wave = sin(x * 6.2832 / u_waveLength) * band * fade;
    // Bent outward, and a little sideways where it wobbles.
    bend += (dir + vec2(-dir.y, dir.x) * wobble * u_waveTurb) * wave * 0.05;
    crest += wave;
    swell += band * fade;
    high -= 3.5 * cos(x * 6.2832 / u_waveLength) * u_waveLength / 6.2832 * band * fade;
  }
  return vec4(bend, crest, swell);
}
`;

/**
 * GLSL (after NOISE, ZERO_GLSL and SLOPED; needs u_water, u_curve, u_small, u_rings, u_ringCount, u_drift): the calm water at ps, in its radius
 * (r, outward: how far from the middle and which way, as the surface takes them), at its clock t and the place's own moment (phaseAt). How it tilts
 * (xy: its glints are drawn from that), its broad waves' noise (z), and how high it stands (w, in its radius): the height whose slope is that tilt,
 * so that its sheet in 3D (tuner/camera/gateWorld.ts) has the very waves its picture shows (the owner's request, 2026-12-10).
 */
export const CALM_WATER = `vec4 calmWater(vec2 ps, float r, vec2 outward, float t, float phase) {
  // (Near the ring it curves away: its waves closer and closer there, seen from the side.)
  float by = min(length(ps), 0.985);
  vec2 bent = ps * mix(1.0, asin(by) / max(by, 0.001) + 0.35 * max(0.0, u_curve - 1.0) * by * by * by * by, min(1.0, u_curve));
  vec2 g = vec2(0.0);
  float broad = 0.0;
  float high = 0.0;
  for (int i = 0; i < 3 + u_zero; i++) {
    float n = float(i);
    float a = 0.6 + 2.2 * n;
    mat2 m = mat2(cos(a), sin(a), -sin(a), cos(a));
    float size = u_water * (i == 0 ? 1.0 : i == 1 ? 2.3 : 5.1);
    float much = i == 0 ? 0.55 : i == 1 ? 0.6 : 0.6 * u_small;
    vec4 s = sloped(vec3(m * bent * size + 9.0 * n, t * (0.07 + 0.05 * n) + 0.35 * phase + 3.0 * n));
    g += (s.xy * m) * much;
    // (The noise's slope is size times its own: its height, that much smaller.)
    high += much * s.w / size;
    if (i == 0) broad = s.w;
  }
  // Rings round the middle, uneven, drifting.
  float ringed = u_rings * (0.75 + 0.5 * broad) * smoothstep(0.02, 0.22, r);
  float wave = r * 6.2832 * u_ringCount + 5.0 * broad - t * u_drift;
  g += outward * ringed * cos(wave);
  high += ringed * sin(wave) / (6.2832 * u_ringCount);
  return vec4(g, broad, high);
}
`;

/** GLSL (after NOISE): each place's own moment in the shimmer, which never changes. */
export const PHASE_AT = `float phaseAt(vec2 p) {
  return noise(vec3(p * 1.9 + 20.0, 0.0)) * 7.0 + noise(vec3(p * 4.3 + 31.0, 2.0)) * 3.0;
}
`;

/** The phase's range, for packing it into two bytes (the noise is about 0.5 ± 0.91, so 7× + 3× lies in -4.1…14.1). */
const PHASE = `
#define PHASE_LOW 5.0
#define PHASE_SPAN 20.0
`;

/**
 * Drawn once, when the canvas is made: each place's phase (when it shimmers), which never changes. The main
 * shader reads it instead of working it out every frame (two of its five noise samples a pixel), the same value
 * to 1/3000 of a step.
 */
export const PHASE_SHADER = `${PRECISION}${PHASE}varying vec2 v_p;
${NOISE}${PHASE_AT}void main() {
  vec2 p = v_p;
  float phase = phaseAt(p);
  float v = clamp((phase + PHASE_LOW) / PHASE_SPAN, 0.0, 1.0) * 255.0;
  float hi = floor(v);
  gl_FragColor = vec4(hi / 255.0, v - hi, 0.0, 1.0);
}`;

/** GLSL: the opening's white at its bluest (lib/vortex.ts VORTEX_DEFAULTS.white 0). */
export const BLUEST = 'vec3(0.60, 0.79, 0.98)';

export const FOAM_VERTEX = `#version 300 es
layout(location = 0) in vec2 a_pos;
out vec2 v_p;
void main() {
  v_p = a_pos;
  gl_Position = vec4(a_pos, 0.0, 1.0);
}`;

/**
 * The foam on the disc (lib/vortex.ts DiscLook), after the owner's clips of the show: a white mass cut out of a broken noise,
 * its edges torn, a fringe of light round it; small flecks in clusters, ahead of it as it forms and left behind as it goes.
 * Never lines. Nothing where there is none: what lies behind the gate, or the surface, shows.
 */
export const FOAM_SHADER = `#version 300 es
precision highp float;
in vec2 v_p;
uniform float u_time;
uniform float u_px;
uniform float u_alpha;
uniform float u_patch;
uniform float u_seed;
// The side that goes first, as a direction; the middle it closes in on, or tears from; how long that hole is (less: longer).
uniform vec2 u_side;
uniform vec2 u_middle;
uniform float u_long;
uniform vec4 u_mask;
uniform vec2 u_white;
// The light round it and its last flecks, by how deep a blue: 0 pale as it forms, 1 azure as it goes.
uniform float u_azure;
uniform float u_flecks;
// The glow ahead of it as it forms, or round it as it goes; how soft its edge is, how white it is.
uniform vec3 u_form;
// How fast its pieces change as it goes.
uniform float u_churn;
// Its flecks: how small, how wide their front is (as it goes, how far behind the white they are left), how fast they come and go, and how far it has come from the ring to the
// middle (0 to 1); how long the hole is that it closes in on (as u_long).
uniform vec4 u_fleck;
uniform float u_fleckLong;
uniform vec4 u_veil;
${ZERO_GLSL}
out vec4 o;
${NOISE}
// Broken at every size, its small pieces as strong as its big ones: about -0.7 to 0.7.
float torn(vec3 p, float gain) {
  float s = 0.0;
  float a = 0.62;
  for (int i = 0; i < 5 + u_zero; i++) {
    s += a * (noise(p) - 0.5);
    p = vec3(mat2(1.48, 1.35, -1.35, 1.48) * p.xy, p.z * 1.4) + 7.3;
    a *= gain;
  }
  return s;
}
void main() {
  vec2 p = v_p;
  float r = length(p);
  float edge = 1.0 - smoothstep(1.0 - u_px * 1.5, 1.0, r);
  if (edge <= 0.0) discard;
  vec2 q = p * u_patch + u_seed * 40.0;
  vec3 whitest = mix(${BLUEST}, vec3(0.97, 0.99, 1.0), u_form.z);
  vec3 fringe = mix(mix(${BLUEST}, vec3(0.82, 0.92, 1.0), u_form.z), vec3(0.10, 0.42, 0.96), u_azure);
  float there = 1.0;
  float halo = 0.0;
  vec4 fleck = vec4(0.0);
  if (u_mask.x < 3.0) {
    float rag = torn(vec3(q, u_time * 0.5 * u_churn), 0.72);
    vec2 m = p - u_middle;
    vec2 sided = vec2(dot(m, u_side), u_long * dot(m, vec2(-u_side.y, u_side.x)));
    float d = u_mask.x + u_mask.y * length(sided) + u_mask.z * dot(p, u_side) + u_mask.w * 2.0 * rag;
    // (None of it yet while its flecks come.)
    there = smoothstep(-u_form.y, u_form.y, d - 0.5 * (1.0 - u_fleck.w));
    // (As it forms, a soft white glow ahead of it, going over into it.)
    halo = smoothstep(-max(0.05, u_form.x) * mix(0.62, 0.34, u_azure), 0.0, d) * min(1.0, u_form.x);
    halo *= mix(0.35 + 0.65 * halo, 0.8 * halo, u_azure);
    // The flecks, in clusters. As it forms they close in from the ring to the middle, as the white does after them (the owner's rule);
    // as it goes, many near it, fewer further off.
    float front = mix(1.12, -0.1 - 0.5 * u_fleck.y, u_fleck.w);
    float come = u_azure > 0.0 ? 1.0 : smoothstep(front, front + u_fleck.y, u_fleck.w <= 0.0 ? 0.0 : length(vec2(sided.x, sided.y * u_fleckLong / u_long)) + 0.35 * rag);
    float near = u_flecks * (u_azure > 0.0 ? smoothstep(-0.1 - 1.25 * u_fleck.y, -0.1, d) : 0.65) * smoothstep(0.4, 0.62, noise(vec3(q * 1.25 + 3.0, u_time * 0.4 * u_fleck.z)));
    if (near * come > 0.0) {
      float f = noise(vec3(q * 7.0 * u_fleck.x, u_time * 1.6 * u_fleck.z)) + 0.4 * (noise(vec3(q * 15.0 * u_fleck.x, 5.0)) - 0.5);
      // (None at first, then the brightest; the power, so that their number grows evenly.)
      float cut = mix(1.35, mix(0.95, 0.56, near), pow(come, 0.22));
      float a = smoothstep(cut - 0.03, cut + 0.03, f);
      fleck = vec4(mix(mix(vec3(0.82, 0.92, 1.0), vec3(0.34, 0.36, 0.96), u_azure), vec3(0.97, 0.99, 1.0), smoothstep(cut + 0.05, cut + 0.14, f)), a);
    }
    if (there + halo + fleck.a <= 0.0) discard;
  }
  // (Where it glows over the surface, blue before it is white.)
  float white = smoothstep(-0.6, 0.6, u_white.x + u_white.y * r);
  vec3 c = mix(vec3(0.36, 0.56, 0.96), whitest, smoothstep(0.35, 0.95, white));
  float a = white * there;
  // Over what light there is round it, its flecks.
  vec4 round = vec4(mix(fringe, fleck.rgb, fleck.a), max(halo, fleck.a));
  c = mix(round.rgb, c, there);
  a = mix(a + round.a * (1.0 - there), max(a, round.a * (1.0 - there)), u_azure);
  if (u_veil.a > 0.0) c = mix(c, u_veil.rgb + vec3(0.2, 0.28, 0.4), u_veil.a);
  a *= edge * u_alpha;
  o = vec4(c * a, a);
}`;

export const FRAGMENT_SHADER = `#version 300 es
precision highp float;
${PHASE}in vec2 v_p;
out vec4 o;
uniform float u_time;
uniform float u_alpha;
uniform float u_px;
// A lightning flash caught by the surface: x its brightness (0: none), y the bolt's side (-1 left, 1 right).
uniform vec2 u_sheen;
// The air in front (fog, dust, ash haze): rgb its colour, a how much of the surface it hides.
uniform vec4 u_veil;
uniform sampler2D u_phaseMap;
uniform vec3 u_deep;
uniform vec3 u_body;
uniform vec3 u_core;
uniform vec3 u_glintColor;
uniform float u_glow;
uniform float u_glowSize;
uniform vec3 u_tint;
uniform float u_glints;
uniform float u_middle;
uniform float u_reach;
uniform float u_stretch;
uniform float u_soft;
uniform float u_halo;
uniform float u_water;
uniform float u_curve;
uniform float u_small;
uniform float u_rings;
uniform float u_ringCount;
uniform float u_drift;
uniform float u_ripples;
uniform float u_waveStrength;
uniform float u_waveSpeed;
uniform float u_waveLength;
uniform float u_waveTurb;
// Ripples from clicks, at most MAX_WAVES: xy where (as v_p), z its age in seconds, w its strength (0: none).
uniform vec4 u_waves[4];
// As the wormhole opens: how deep in froth it is, in the middle and at the rim (0: none, as it is at rest; 1: all white); its own number; how far out the middle's reaches before it thins.
uniform vec4 u_froth;
// How white its flakes are; how small, how soft their edges, how milky it is between them, how fast they boil.
uniform float u_white;
uniform vec4 u_flakes;
// The wave the vortex sends over it as it sinks back in: how far its front has run, how high it is (0: none); how far the whole
// surface is drawn to its middle, the vortex stretched out of it, and how fast that falls towards the ring.
uniform vec4 u_swell;
// Its rings: how narrow, how fast they die away behind the first, how uneven, how much comes back from the rim.
uniform vec4 u_ring;
// Behind the vortex (lib/vortex.ts stirAt): how far its flakes have churned, how far its fabric trembles, its clock.
uniform vec3 u_stir;
// Its flecks there: how many, how much of the room between their clusters has some too, how many more towards the ring, how far in
// they have come (0: none, 1: to the middle); how small, their clock, how much they melt into its waves.
uniform vec4 u_specks;
uniform vec3 u_speck;
// Behind the vortex, after the show (lib/vortex.ts behindAt): how much it is deep water there; the radius of the vortex's base, the mist round it, how far that spreads; its clock.
uniform vec4 u_behind;
uniform float u_behindClock;
uniform vec2 u_over;
// How it is bent, where it is seen so.
uniform vec3 u_bent;
// As it closes (lib/vortex.ts whitenAt): how far its glints have gathered in the middle, how much they follow rings round it, the
// rings' clock; how far the white has run out from there, how soft its edge is; how pale the blue is, how crinkled.
uniform vec3 u_gather;
uniform vec4 u_whiten;
// How far its light spills ahead of it; how uneven its edge is.
uniform vec2 u_spill;
${ZERO_GLSL}
${NOISE}
${SLOPED}${DEEP_WATER}${BENT}${TOUCHED}${CALM_WATER}// The wave s behind its front: a few broad crests, each lower than the one before it.
float rings(float s) {
  return sin(s * 17.0 * u_ring.x) * exp(-2.6 * s * u_ring.y) * smoothstep(0.0, 0.16, s * u_ring.x);
}
void main() {
  vec2 p = v_p;
  float r = length(p);
  float edge = 1.0 - smoothstep(1.0 - u_px * 1.5, 1.0, r);
  if (edge <= 0.0) discard;
  // Behind the vortex: deep water, churning. (Where it is, not drawn to the middle as the rest of the disc: that stretched it.)
  vec3 sea = vec3(0.0);
  if (u_behind.x > 0.0) sea = deepWater(vec3(v_p, u_bent.x == 0.0 ? 0.0 : bentAt(r, u_bent)), u_px, u_behindClock, u_froth.z, u_behind.y, u_behind.z, u_behind.w, u_over, mix(${BLUEST}, vec3(0.97, 0.99, 1.0), u_white));
  // (All of it so: the calm surface under it, the dearest part, is not worked out.)
  if (u_behind.x >= 1.0 && u_sheen.x <= 0.0 && u_veil.a <= 0.0) {
    o = vec4(clamp(sea, 0.0, 1.0) * u_alpha * edge, u_alpha * edge);
    return;
  }
  float t = u_time;

  // Nothing flows: its waves stay in place and change through the noise's third axis, each place at its own moment (a slow, fixed
  // phase that varies over the surface), so it never sharpens and softens all at once (which made it breathe). Each layer is turned
  // to its own angle, so the noise's lattices never line up.
  float raised;
  vec4 touch = touchedAt(p, raised);
  vec2 bend = touch.xy;
  float crest = touch.z;
  float swell = touch.w;
  // How it tilts the water, its glints in rings with it.
  vec2 touched = bend * 70.0;
  // Each place's own moment in the shimmer (fixed: drawn once into u_phaseMap by PHASE_SHADER, as two bytes).
  vec4 ph = textureLod(u_phaseMap, p * 0.5 + 0.5, 0.0);
  float phase = (ph.r * 255.0 + ph.g) / 255.0 * PHASE_SPAN - PHASE_LOW;
  vec2 outward = p / max(r, 0.04);
  // Broad rings from the middle to the rim, and back from it, weaker; their fronts uneven. The slope: how they tilt, for their light.
  float lift = 0.0;
  float slope = 0.0;
  if (u_swell.y > 0.0) {
    float uneven = 0.013 * u_ring.z * (phase - 5.0);
    float s = u_swell.x - r - uneven;
    float back = u_swell.x - 2.0 + r - uneven;
    lift = (rings(s) + u_ring.w * rings(back)) * u_swell.y * 1.5;
    slope = (rings(s + 0.03) - rings(s - 0.03) - u_ring.w * (rings(back + 0.03) - rings(back - 0.03))) * u_swell.y * 1.5;
    crest += lift;
    swell += 0.4 * abs(lift);
    bend += outward * slope * 0.06;
    touched += outward * slope * 1.4;
  }
  // Drawn to the middle as a cloth held by the ring: hardly at all at the rim, more and more towards the middle, stretched on its way.
  // It trembles, in broad waves running over it, held by the ring (before it is drawn in: after, its stretched flakes were smeared).
  if (u_stir.y > 0.0) {
    bend += 0.02 * u_stir.y * smoothstep(1.0, 0.75, r) * vec2(sin(dot(p, vec2(7.0, 4.0)) + 24.0 * u_stir.z), sin(dot(p, vec2(-5.0, 6.0)) - 19.0 * u_stir.z));
    vec2 moved = p + bend;
    r = length(moved);
    outward = moved / max(r, 0.04);
  }
  bend += outward * u_swell.z * pow(max(0.0, 1.0 - r), max(1.0, u_swell.w));
  vec2 ps = p + bend;

  vec2 q = ps * 31.0;
  vec2 qa = mat2(0.877, 0.479, -0.479, 0.877) * q;
  // (Only its froth and its white as it closes are made of these: not worked out while it is calm.)
  float n1 = 0.5;
  if (u_froth.x + u_froth.y > 0.0 || u_whiten.x > -3.0) n1 = noise(vec3(qa, t * 0.3 + phase + 1.0));
  float h = 0.5 + 0.9 * (n1 - 0.5) + crest * 0.18 + lift * 0.2;

  // The water, after the show (the owner's request, 2026-12-07): how it tilts here, from waves of three sizes and rings round the
  // middle, uneven, drifting; whatever touches it tilts it too.
  vec2 g = touched + calmWater(ps, r, outward, t, phase).xy;
  // The light is behind its middle: it glints where the water is tilted just so, more and more from there. Flat in the middle, so big
  // there; further out only a wave's steep side does, a thin arc. Closing, it takes less.
  vec2 off = g - ps * 2.6 / (u_reach * (1.0 + u_gather.x) * (1.0 + 0.3 * u_curve * smoothstep(0.6, 1.0, r)));
  // (Steeper than it need be, it still glints: only its outline did, and the show's are solid.)
  float steep = dot(off, outward);
  if (steep > 0.0) steep *= mix(1.0, 0.3, smoothstep(0.12, 0.45, r));
  float d = length(vec2(steep, (1.0 - u_stretch) * dot(off, vec2(-outward.y, outward.x)))) / (u_glints * (1.0 + u_middle * exp(-20.0 * r * r)) * (1.0 + 0.8 * u_gather.x));
  float fine = min(0.6, fwidth(d));
  // How its waves show between the glints: lit from above.
  float hr = 0.5 + 0.3 * dot(g, vec2(-0.35, 0.93));

  // The body: a deep, even blue, darker towards the rim; a soft pale glow behind the glints, steady.
  vec3 col = mix(u_body, u_deep, smoothstep(0.2, 1.0, r));
  col += u_core * exp(-r * r * u_glowSize) * u_glow;
  // The ripples everywhere, faint: a shade lighter on the crests, darker in the troughs.
  // A click's ripple stirs them up as it passes: the same ripples, stronger where it is.
  col += vec3(0.035, 0.055, 0.1) * u_ripples * (1.0 + swell * 8.0) * (smoothstep(0.35, 0.8, hr) - 0.4);
  // (The wave: lit on the side that faces up, dark on the other, the blue it lifts a little lighter.)
  float tilt = slope * (0.5 + dot(outward, vec2(-0.4, 0.9)));
  col += vec3(0.06, 0.11, 0.2) * max(lift, 0.35 * lift) + vec3(0.1, 0.17, 0.3) * max(tilt, 0.4 * tilt);
  // (Its hollows dark blue, however high it is: never black.)
  if (u_swell.y > 0.0) col = max(col, u_deep * 0.6);
  // (Closing, the blue pales, more and more, and crinkles finely.)
  if (u_whiten.z > 0.0) {
    col = mix(col, mix(vec3(0.36, 0.52, 0.84), vec3(0.72, 0.84, 0.97), smoothstep(0.35, 1.0, u_whiten.z)), min(1.0, 1.15 * u_whiten.z) * (1.0 - 0.25 * r * r));
    col += u_whiten.w * vec3(0.26, 0.21, 0.1) * (smoothstep(0.15, 0.85, hr) - 0.5) * smoothstep(0.1, 0.6, r);
  }
  // The glints: white, a rim of pale blue, all of it bluer and fainter towards the ring.
  float away = smoothstep(0.3, 1.0, r);
  col += u_core * u_halo * exp(-0.6 * d * d) * (1.0 - 0.7 * away);
  // (And near the ring, many more that are hardly there.)
  col = mix(col, u_tint, 0.16 * min(1.0, u_curve) * smoothstep(0.45, 0.85, r) * (1.0 - smoothstep(1.7, 2.3 + fine, d)));
  col = mix(col, u_tint, (0.75 - 0.35 * away) * (1.0 - smoothstep(1.0, 1.35 + fine, d)));
  col = mix(col, mix(u_glintColor, u_tint, away), (1.0 - 0.45 * away) * (1.0 - smoothstep(1.0 - u_soft - 0.5 * fine, 1.0 + 0.5 * fine, d)));

  // Closing: the white bursts out of the middle and runs to the ring, light ahead of it.
  if (u_whiten.x > -3.0) {
    // (Uneven: broad lobes, another shape each time, growing as it runs out; ragged by its own waves.)
    vec2 lobe = p * mat2(3.1, 1.7, -2.3, 4.4) + u_froth.z * vec2(40.0, 70.0);
    float uneven = (0.5 * sin(lobe.x + 0.9 * sin(lobe.y)) + 0.3 * sin(1.7 * lobe.y + 1.1 * sin(lobe.x)) + 0.05 * (phase - 5.0)) * min(1.0, 0.35 + r);
    float past = r - u_whiten.x + 0.25 * u_spill.y * uneven - (0.35 * u_whiten.y + 0.12 * u_spill.y) * (h - 0.5);
    vec3 whitest = mix(${BLUEST}, vec3(0.97, 0.99, 1.0), u_white);
    // Its light, first white, then blue, further off.
    float spill = exp(-max(0.0, past) * 4.5 / max(0.2, u_spill.x));
    col += vec3(0.34, 0.42, 0.5) * min(1.0, u_spill.x) * sqrt(spill);
    // (Never brighter than the white itself: its middle looked grey.)
    col = min(mix(col, whitest, 0.65 * min(1.0, u_spill.x) * spill), mix(vec3(1.0), whitest, sqrt(spill)));
    col = mix(whitest, col, smoothstep(-u_whiten.y, u_whiten.y, past));
  }

  // Its froth: the same waves, so high that their crests fill it with white flakes, milky between them; as it thins out, the
  // last flakes are its glints.
  if (u_froth.x + u_froth.y > 0.0) {
    float k = mix(u_froth.x, u_froth.y, smoothstep(u_froth.w, max(1.0, u_froth.w + 0.45), r));
    // Its patches, and its own broad waves (as it is drawn to the middle, whole: no shimmer of its own).
    vec4 wide = vec4(0.0);
    vec2 at = ps * 22.0 * u_speck.x + u_froth.z * 90.0;
    for (int j = 0; j < (u_specks.w > 0.0 ? 4 : 2) + u_zero; j++) wide += noise(j == 0 ? vec3(p * 3.4 * u_flakes.x + u_froth.z * 40.0, t * 0.07 * u_flakes.w + 0.4 * u_stir.x) : j == 2 ? vec3(at, u_speck.y) : j == 3 ? vec3(at * 2.14, 5.0) : vec3(qa * 0.42 * u_flakes.x + u_froth.z * 40.0, t * 0.1 * u_flakes.w + u_stir.x)) * vec4(j == 0, j == 1, j == 2, j == 3);
    k += 0.55 * min(k, 0.6) * (wide.x - 0.5);
    float f = mix(0.93 + 0.4 * (1.0 - d), 0.7 * wide.y + 0.3 * n1 + crest * 0.3, smoothstep(0.1, 0.5, k));
    float cut = mix(0.93, 0.13, k);
    // (A wave through it shows in its milk too.)
    col += vec3(0.16, 0.2, 0.22) * clamp(crest, -1.0, 1.0) * min(k, 1.0);
    col = mix(col, vec3(0.47, 0.64, 0.87), min(1.0, 0.9 * u_flakes.z) * smoothstep(0.12, 0.75, k));
    col = mix(col, vec3(0.72, 0.84, 0.97), min(1.0, 0.8 * u_flakes.z) * smoothstep(cut - 0.13, cut - 0.13 + 1.2 * u_flakes.y, f) * smoothstep(0.05, 0.3, k));
    col = mix(col, mix(${BLUEST}, vec3(0.97, 0.99, 1.0), u_white), smoothstep(cut, cut + u_flakes.y, f) * smoothstep(0.0, 0.1, k));
    if (u_specks.w > 0.0) {
      // The flecks it began with, back behind the vortex (the owner's idea), from the ring inward: the tops of its own waves, drawn
      // in with it, quick; they only lighten it, each in its milk.
      float s = wide.z + 0.4 * (wide.w - 0.5) + 0.6 * u_speck.z * (h - 0.5);
      float near = u_specks.x * mix(smoothstep(0.4, 0.62, wide.x), 1.0, u_specks.y) * (1.0 + u_specks.z * smoothstep(0.35, 1.0, r));
      float front = mix(1.1, -0.5, u_specks.w);
      float top = mix(1.35, 0.95 - 0.39 * near, pow(smoothstep(front, front + 0.7, r), 0.22));
      float soft = mix(0.03, 0.26, u_speck.z);
      col = max(col, mix(col, vec3(0.47, 0.64, 0.87), 0.85 * u_speck.z * smoothstep(top - 0.34, top, s)));
      col = max(col, mix(col, vec3(0.72, 0.84, 0.97), smoothstep(top - soft, top, s)));
      col = max(col, mix(col, vec3(0.97, 0.99, 1.0), smoothstep(top + 0.4 * soft - 0.012, top + 1.2 * soft, s)));
    }
  }

  // The deep water, from the ring inward, as its white goes.
  if (u_behind.x > 0.0) col = mix(col, sea, smoothstep(0.0, 1.0, 1.7 * u_behind.x - 0.7 * (1.0 - length(v_p))));

  // Lightning: the surface catches the flash as water does. Its ripples light up, the ones facing the sky (the top)
  // and the bolt's side the most, with a faint sheen over the whole of it.
  if (u_sheen.x > 0.0) {
    float facing = clamp(0.55 + 0.35 * p.y + 0.25 * p.x * u_sheen.y, 0.0, 1.0);
    col += vec3(0.84, 0.88, 1.0) * u_sheen.x * facing * (0.08 + 0.38 * smoothstep(0.5, 0.9, hr));
  }
  // The air in front softens it, lit by the surface's own light (its body and glow), so it glows through the fog
  // rather than going grey.
  if (u_veil.a > 0.0) col = mix(col, u_veil.rgb + (u_body + u_core * u_glow * 0.5) * 0.8, u_veil.a);

  float a = u_alpha * edge;
  o = vec4(clamp(col, 0.0, 1.0) * a, a);
}`;
