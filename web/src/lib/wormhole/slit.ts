// The stars that close in to a slit, half way through the wormhole, as in the 1994 movie and in season 1's first episode (the owner's request, 2026-12-13, with both clips:
// "the all star shrinking horizontally effect"; docs/WORMHOLE_PLAN.md, section 5): a black hole ringed with stars closes in from the corners of the view, then is squeezed flat,
// its width kept, its height gone: a lens, a slit, its two ends white with stars.
// Both clips hold the same 4.5 seconds, measured on a hundred of their pictures. **Each star is lit on the hole's edge as it closes**; it flies on inward a little, stops (a dot, in a
// ring of dots), and falls back outward past the eye, faster and faster, drawn out into a streak. Nothing else makes the ring, the dots, the streaks and the white ends.
// Pure, the hole and a star's way told once: the shader's text is made of the same numbers. Lengths in half heights of the view, times in s from the first star, at the show's pace.

/** The last star is lit; none is left; the bands begin to come, above and below; the world there may be seen no sooner. */
export const SLIT = { lit: 3.5, gone: 4.9, bands: 2.8, ends: 5.7 } as const;
/** As many a second until then, fewer and fewer after. */
const THINS = 2.2;
/**
 * The hole's half width and half height, each the exponential of a smooth curve: its width is least at `waist` s, then its two ends run out of the view as it flattens; its
 * height only falls. (At first outside any window.)
 */
const HOLE = { waist: 1.85, least: -0.11, closes: 0.39, opens: 0.58, high: 0.62, falls: 0.5, faster: 0.115, first: 0.5, soon: 0.35 } as const;
/** How far inside its edge a few of its stars are lit, of its size: at first, at the end, when it fills up with them. */
const INSIDE = [0.2, 0.95] as const;
/** A star's way from where it was lit, how deep it is there 1: how fast it flies on away (a second), how hard it falls back (a second, a second); how long it shows in one picture, s. */
export const STAR = { away: 0.5, back: 1.5, shows: 0.19 } as const;
/** As the hole flattens, what its stars do by themselves: spread aside, close up, a second, once it is so (from, to, s). */
const SQUEEZE = { aside: 0.55, up: 0.35, from: 1, to: 2.3 } as const;
export const STARS_LIT = 10_000;

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

/** The hole so long after the first star: its half width, its half height; how pointed its two ends are (0: an oval, 1: a lens made of two bows). */
export function holeAt(t: number): { wide: number; high: number; pointed: number } {
  const d = t - HOLE.waist;
  return {
    wide: Math.exp(HOLE.least + (d < 0 ? HOLE.closes : HOLE.opens) * d * d),
    high: Math.exp(HOLE.high - HOLE.falls * t - HOLE.faster * t * t + HOLE.first * Math.exp(-t / HOLE.soon)),
    pointed: 0.9 * smooth(0.9, 2.6, t),
  };
}
/** The share of them lit while they come as many a second. */
const EVEN = THINS / (THINS + (SLIT.lit - THINS) / 2);
/** When each of them is lit, s after the first: `share`, how many of them all before it, 0 to 1. */
export function litAt(share: number): number {
  return share < EVEN ? (share / EVEN) * THINS : THINS + (SLIT.lit - THINS) * (1 - Math.sqrt(Math.max(0, 1 - (share - EVEN) / (1 - EVEN))));
}
/** Where a star is, so long after the first: lit at `lit` s, `turn` radians round the hole (null: not lit yet, or past the eye). */
export function starAt(lit: number, turn: number, t: number): { x: number; y: number; deep: number } | null {
  const age = t - lit;
  const deep = 1 + STAR.away * age - 0.5 * STAR.back * age * age;
  if (age < 0 || deep <= 0) return null;
  const { wide, high, pointed } = holeAt(lit);
  const flat = smooth(SQUEEZE.from, SQUEEZE.to, lit) * age;
  const up = Math.sin(turn);
  return { x: (wide * Math.cos(turn) * Math.exp(SQUEEZE.aside * flat)) / deep, y: (high * up * Math.abs(up) ** pointed * Math.exp(-SQUEEZE.up * flat)) / deep, deep };
}

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));

/** Each star a round-ended dash from where it was to where it is; `u_px`: half the picture, in its pixels; `u_own`: which stars they are, others for another number. */
export const SLIT_VS = `
uniform float u_since;
uniform vec2 u_px;
uniform float u_wide;
uniform float u_much;
uniform highp uint u_own;
out vec2 v_at;
out float v_long;
flat out vec3 v_light;
// (Three numbers of a star's own, 0 to 1, none near another's: a hash of whole numbers, "pcg3d" of Jarzynski and Olano, 2020. One made of sines left gaps in the ring.)
vec3 own(uint n, uint which) {
  uvec3 v = uvec3(n, n ^ 0x9e3779b9u, which) * 1664525u + 1013904223u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  v ^= v >> 16u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  return vec3(v >> 8u) / 16777216.0;
}
vec2 holeAt(float t) {
  float d = t - ${f(HOLE.waist)};
  return vec2(exp(${f(HOLE.least)} + (d < 0.0 ? ${f(HOLE.closes)} : ${f(HOLE.opens)}) * d * d), exp(${f(HOLE.high)} - ${f(HOLE.falls)} * t - ${f(HOLE.faster)} * t * t + ${f(HOLE.first)} * exp(-t / ${f(HOLE.soon)})));
}
float litAt(float share) { return share < ${f(EVEN)} ? share * ${f(THINS / EVEN)} : ${f(THINS)} + ${f(SLIT.lit - THINS)} * (1.0 - sqrt(max(0.0, 1.0 - (share - ${f(EVEN)}) / ${f(1 - EVEN)}))); }
float deepAt(float age) { return 1.0 + ${f(STAR.away)} * age - ${f(0.5 * STAR.back)} * age * age; }
void main() {
  float id = float(gl_InstanceID);
  vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1);
  vec3 h = own(uint(gl_InstanceID), u_own);
  vec3 h2 = own(uint(gl_InstanceID), u_own + 1u);
  v_at = vec2(0.0);
  v_long = 0.0;
  v_light = vec3(0.0);
  gl_Position = vec4(0.0, 0.0, 0.0, -1.0);
  float lit = litAt((id + h.x) / ${f(STARS_LIT)});
  float age = u_since - lit;
  float deep = deepAt(age);
  if (age < 0.0 || deep < 0.12) return;
  float turn = 6.28318530718 * h.y;
  float up = sin(turn);
  float pointed = 0.9 * smoothstep(0.9, 2.6, lit);
  // (A few of them inside its edge, more at the end, none far outside it.)
  vec2 from = holeAt(lit) * vec2(cos(turn), up * pow(abs(up) + 1e-4, pointed)) * (1.06 - mix(${f(INSIDE[0])}, ${f(INSIDE[1])}, smoothstep(2.2, 3.4, lit)) * h.z * h.z * h.z);
  vec2 flat_ = smoothstep(${f(SQUEEZE.from)}, ${f(SQUEEZE.to)}, lit) * vec2(${f(SQUEEZE.aside)}, ${f(-SQUEEZE.up)});
  // (As long as any from the first: it was on its way already, dark.)
  float was = age - ${f(STAR.shows)};
  vec2 head = from * exp(flat_ * age) / deep * u_px.y;
  vec2 tail = from * exp(flat_ * was) / deepAt(was) * u_px.y;
  vec2 d = head - tail;
  float long_ = length(d);
  vec2 way = long_ > 1e-3 ? d / long_ : vec2(1.0, 0.0);
  float wide = u_wide * (0.75 + 0.5 * h2.x) * mix(1.0, 1.5, smoothstep(0.9, 0.3, deep));
  vec2 at = mix(tail - way * wide, head + way * wide, c.x) + vec2(-way.y, way.x) * wide * (2.0 * c.y - 1.0);
  v_at = vec2(mix(-wide, long_ + wide, c.x), wide * (2.0 * c.y - 1.0)) / wide;
  v_long = long_ / wide;
  // A few bright and white, most fainter, blue or lilac, the bluer the more they are drawn out past one: where they lie over one another their lines still show.
  float fast = smoothstep(0.10, 0.45, long_ / u_px.y);
  float bright = h2.z * h2.z;
  vec3 hue = mix(mix(vec3(0.62, 0.74, 1.0), vec3(0.80, 0.70, 1.0), h2.y), vec3(0.94, 0.96, 1.0), bright * (1.0 - 0.5 * fast));
  // (Fainter at its two ends, where so many lie over one another: they would be one white patch.)
  v_light = hue * u_much * (0.26 + 0.94 * bright) * (1.0 - 0.5 * smoothstep(0.75, 1.0, abs(cos(turn))) * smoothstep(1.2, 2.4, lit)) * mix(1.0, 0.8, fast) * smoothstep(0.0, 0.08, age) * smoothstep(0.12, 0.34, deep) * smoothstep(${f(SLIT.gone)}, ${f(SLIT.lit)}, u_since);
  gl_Position = vec4(at / u_px, 0.0, 1.0);
}`;
export const SLIT_FS = `
in vec2 v_at;
in float v_long;
flat in vec3 v_light;
out vec4 o;
void main() {
  float past = max(0.0, max(-v_at.x, v_at.x - v_long));
  float e = smoothstep(1.0, 0.45, length(vec2(past, v_at.y)));
  // (Its head bright, nothing left where it was first: but a dot is whole.)
  o = vec4(v_light * e * mix(1.0, smoothstep(0.0, 0.5, v_at.x / max(v_long, 1.0)), smoothstep(1.0, 5.0, v_long)), 0.0);
}`;
