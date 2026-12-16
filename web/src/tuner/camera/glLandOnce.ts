// The land coloured once a pixel from high up (docs/land-up-close-plan/08-each-pixel-once.md, the owner's request, 2026-12-11): from 3 km up the
// whole frame is the land, and each of its pixels was coloured some 2.7 times, once for each of its triangles and of the card's four samples, and
// the card colours in squares of four, those off a thin triangle for nothing. Here:
//  - step 1: the land drawn by its own program at one sample a pixel into a picture of its own (A), then laid into the view by its pieces again with
//    a program of a few lines (C): the card's four samples still decide what covers what, each taking the colour of the nearest pixel of its own land;
//  - step 2: its pieces drawn first into a buffer (G: what its colour needs, packed), its colour then worked out once a pixel over the window (B), the
//    squares of four that cross an edge of it (classify) coloured as in step 1, on their own triangles (E);
//  - or its edges smoothed by a filter (`edges` 1): the sky drawn into A behind it, then the whole laid into the view at once.
// Programs and buffers here; glTrial.ts draws them. From 3 km up at first, where nothing near is drawn; since 2026-12-16 from 700 m (glTrial.ts ONCE_FROM), a world
// without water still from 3 km; what lies near enough for the ground's own detail marked with the edges and drawn as before. Nothing changes lower.
import { GRID } from './quadtree.ts';
import { COLS, DIPS } from './terrainGlsl.ts';
import { CRATERS_KEPT_GLSL, RIVERS_BY_BIT, SLOPE_READ_GLSL, SLOPES, WATER_KEPT_GLSL } from './terrain.ts';
import { RIVER_PIXEL_GLSL, WHOSE_BIT } from './riverPixels.ts';
import { WORLD_GLSL } from './worldGlsl.ts';

/** The texture units of A's colour and depth, G's layers and its 1/w: none other uses them (glTrial.ts's land on 15 to 19, the sky's on 20 and 21). */
export const ONCE_UNITS = { color: 22, depth: 23, g: 24, w: 25, n: 2 } as const;
/** G's layers, RGBA32UI each, and its 1/w (R32UI): what each holds, in step with FS_PACK and B's `fromG`. */
export const G_LAYERS = 4;
/** Bytes a pixel: A's colour and depth, G's layers and its 1/w, its normal with its relief. */
export const ONCE_BYTES = { one: 8, once: 8 + 16 * G_LAYERS + 4 + 4 } as const;
/** The buffers are made a little larger than the window, rounded up to so many pixels, and kept as it shrinks: not made again at each pixel of a window dragged. */
export const ONCE_ROUND = 64;

/** How the land is drawn this beat: 0 as always, 1 at one sample a pixel, 2 once a pixel; its edges smoothed by a filter or by the card's samples. */
export type OnceWay = { once: 0 | 1 | 2; smooth: boolean };
/**
 * Which way it can be drawn: only from high enough (`bare`: glTrial.ts ONCE_FROM), flying (two halves of the depth), with neither the kawoosh's tool's plain
 * backdrop nor ?holes; step 2 not with the grid shown (its lines are its triangles'), nor a trial program (?landtrials), nor without its programs.
 */
export function onceWay(o: { once: number; edges: number; bare: boolean; close: boolean; plain: boolean; holes: boolean; grid: boolean; trial: number; has1: boolean; has2: boolean; hasSmooth: boolean }): OnceWay {
  const asked = Math.round(Math.min(2, Math.max(0, o.once)));
  if (!asked || !o.bare || o.close || o.plain || o.holes || !o.has1) return { once: 0, smooth: false };
  const once = asked === 2 && o.has2 && !o.grid && !o.trial ? 2 : 1;
  return { once, smooth: o.edges >= 1 && o.hasSmooth };
}

/** Its pieces' size, rounded up (ONCE_ROUND), never smaller than what it had. */
export function onceSize(w: number, h: number, had: readonly [number, number]): [number, number] {
  const up = (v: number) => Math.max(ONCE_ROUND, Math.ceil(v / ONCE_ROUND) * ONCE_ROUND);
  return [Math.max(up(w), had[0]), Math.max(up(h), had[1])];
}

/** A normal packed in 32 bits (two 16-bit signed numbers, octahedral), as FS_PACK packs it and B unpacks it: its TypeScript twin, for the tests. */
export function octOf(n: readonly [number, number, number]): [number, number] {
  const s = Math.abs(n[0]) + Math.abs(n[1]) + Math.abs(n[2]);
  const [x, y, z] = [n[0] / s, n[1] / s, n[2] / s];
  const sgn = (v: number) => (v >= 0 ? 1 : -1);
  const e = z >= 0 ? [x, y] : [(1 - Math.abs(y)) * sgn(x), (1 - Math.abs(x)) * sgn(y)];
  // (packSnorm2x16: round(clamp(v, -1, 1) * 32767).)
  return [Math.round(Math.min(1, Math.max(-1, e[0]!)) * 32767), Math.round(Math.min(1, Math.max(-1, e[1]!)) * 32767)];
}
export function octTo(p: readonly [number, number]): [number, number, number] {
  const [ex, ey] = [Math.max(-1, p[0] / 32767), Math.max(-1, p[1] / 32767)];
  let [x, y] = [ex, ey];
  const z = 1 - Math.abs(ex) - Math.abs(ey);
  const sgn = (v: number) => (v >= 0 ? 1 : -1);
  if (z < 0) [x, y] = [(1 - Math.abs(ey)) * sgn(ex), (1 - Math.abs(ex)) * sgn(ey)];
  const L = Math.hypot(x, y, z);
  return [x / L, y / L, z / L];
}
const OCT_GLSL = `uint octOf(vec3 n) {
  n /= abs(n.x) + abs(n.y) + abs(n.z);
  vec2 e = n.z >= 0.0 ? n.xy : (1.0 - abs(n.yx)) * vec2(n.x >= 0.0 ? 1.0 : -1.0, n.y >= 0.0 ? 1.0 : -1.0);
  return packSnorm2x16(e);
}
vec3 octTo(uint u) {
  vec2 e = unpackSnorm2x16(u);
  vec3 n = vec3(e, 1.0 - abs(e.x) - abs(e.y));
  if (n.z < 0.0) n.xy = (1.0 - abs(e.yx)) * vec2(e.x >= 0.0 ? 1.0 : -1.0, e.y >= 0.0 ? 1.0 : -1.0);
  return normalize(n);
}`;

/** Its patch's slopes, kept at twice its mesh's resolution (terrain.ts patchSlopes), and its big forms' (terrain.ts BIG_FORMS): read by the far land's shader and by FS_PACK alike. */
export const SLOPES_AT_GLSL = `uniform highp usampler2D u_slopes;
${WORLD_GLSL}
${SLOPE_READ_GLSL}
${CRATERS_KEPT_GLSL}
${WATER_KEPT_GLSL}
// Its water where its slopes were read last (terrain.ts WATER_KEPT_GLSL): how deep it is, m (under 0: how high the ground stands over it), what a river covers of it, its salt, its gravel.
vec4 pieceWater_ = vec4(-60.0, 0.0, 0.0, 0.0);
// A dry world's craters where its slopes were read last (terrain.ts CRATERS_KEPT_GLSL): how high they lie, m, how fresh they are; 0 elsewhere.
vec2 pieceCraters_ = vec2(0.0);
// Whether a river is near enough there for each pixel to draw it (riverPixels.ts).
bool riversBy_ = false;
vec4 slopesAt(int slot, vec2 t) {
  ivec2 base = ivec2(slot % ${COLS}, slot / ${COLS}) * ${SLOPES};
  vec2 f = clamp(t, 0.0, ${(SLOPES - 1).toFixed(1)});
  ivec2 i = min(ivec2(f), ivec2(${SLOPES - 2}));
  vec2 w = f - vec2(i);
  uvec4 a_ = texelFetch(u_slopes, base + i, 0);
  uvec4 b_ = texelFetch(u_slopes, base + i + ivec2(1, 0), 0);
  uvec4 c_ = texelFetch(u_slopes, base + i + ivec2(0, 1), 0);
  uvec4 e_ = texelFetch(u_slopes, base + i + ivec2(1, 1), 0);
  if (waterKept()) {
    uvec4 by_ = uvec4(a_.b, b_.b, c_.b, e_.b);
    if ((by_ & ${2 ** RIVERS_BY_BIT}u) != uvec4(0u)) riversBy_ = true;
    by_ &= ~${2 ** (RIVERS_BY_BIT + 1) - 2 ** WHOSE_BIT}u;
    pieceWater_ = mix(mix(waterFrom(by_.x), waterFrom(by_.y), w.x), mix(waterFrom(by_.z), waterFrom(by_.w), w.x), w.y);
  } else if (cratersKept()) pieceCraters_ = mix(mix(cratersFrom(a_.b), cratersFrom(b_.b), w.x), mix(cratersFrom(c_.b), cratersFrom(e_.b), w.x), w.y);
  uvec2 a = a_.rg, b = b_.rg, c = c_.rg, e = e_.rg;
  return slopesFrom(mix(mix(slopesRaw(a), slopesRaw(b), w.x), mix(slopesRaw(c), slopesRaw(e), w.x), w.y));
}
// A point's two rivers, the first at its place, the second beside it (riverPixels.ts secondAt), and its water's number, which has the rest of which they are.
uvec3 riversAt(int slot, ivec2 p) {
  ivec2 base = ivec2(slot % ${COLS}, slot / ${COLS}) * ${SLOPES};
  uvec2 one = texelFetch(u_slopes, base + 2 * p, 0).ab;
  return uvec3(one.x, texelFetch(u_slopes, base + (p.x < ${GRID} ? 2 * p + ivec2(1, 0) : ivec2(2 * (p.y % ${GRID}) + 1, p.y < ${GRID} ? 1 : 3)), 0).a, one.y);
}
${RIVER_PIXEL_GLSL('riversAt')}`;
/**
 * The land's normal by its patch's slopes, `n` its mesh's before (the far land's shader's first step, glTrial.ts finerGlsl, and FS_PACK's); and
 * `mesh`, its big forms' (terrain.ts BIG_FORMS: what it is lit in bands by, its rock and snow by how steep: docs/land-up-close-plan/10 R1, R2).
 */
export const SLOPES_NORMAL_GLSL = `  // (Its patch's slopes, kept at twice its mesh's resolution, as far as it has turned into its parent its parent's: docs/PLANET_TERRAIN_PLAN.md
  // phase 7, terrain.ts patchSlopes and slopeOf.)
  // (How far along its piece a pixel goes: its rivers' width in it. Taken before any branch.)
  vec4 ab_ = vec4(dFdx(v_abk.xy), dFdy(v_abk.xy));
  if (v_slots.x >= 0) {
    vec4 s = slopesAt(v_slots.x, 2.0 * v_abk.xy);
    if (v_slots.y >= 0 && v_abk.z > 0.0) {
      vec2 craters = pieceCraters_;
      vec4 water = pieceWater_;
      s = mix(s, slopesAt(v_slots.y, vec2(v_slots.zw) * ${GRID.toFixed(1)} + v_abk.xy), v_abk.z);
      pieceCraters_ = mix(craters, pieceCraters_, v_abk.z);
      pieceWater_ = mix(water, pieceWater_, v_abk.z);
    }
    if (riversBy_) riversOver(v_slots.x, v_abk.xy, v_abk.z > 0.0 ? v_slots.y : -1, 0.5 * (vec2(v_slots.zw) * ${GRID.toFixed(1)} + v_abk.xy), v_abk.z, ab_.xy, ab_.zw, spacing_ / exp2(v_depth));
    vec3 d = normalize(v_way);
    vec3 e1 = normalize(v_along - d * dot(d, v_along));
    vec3 e2 = cross(d, e1);
    mat3 back_ = transpose(u_origin);
    n = normalize(back_ * carried(s.x * e1 + s.y * e2 + sqrt(max(0.0, 1.0 - dot(s.xy, s.xy))) * d, d, u_origin[1]));
    mesh = normalize(back_ * carried(s.z * e1 + s.w * e2 + sqrt(max(0.0, 1.0 - dot(s.zw, s.zw))) * d, d, u_origin[1]));
  }`;

const TOP = `#version 300 es
precision highp float;
precision highp int;`;
/** One triangle over the whole window. */
export const FULL_VS = `${TOP}
void main() {
  vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}`;

/**
 * C: the land's pieces laid into the view, its colour A's. A's pixel's own where A holds land there, its depth on this triangle's plane (its depth's
 * change across a pixel, from its derivatives taken before any branch), else that of the one round it, land, whose depth is nearest its plane; none in
 * the 3 by 3 round it, in the 5 by 5. (Its neighbours from fixed lists, in loops of fixed length with no `continue`: nested loops that skipped
 * with it hung the card through Windows' compiler, 2026-12-11.)
 */
export const FS_COPY = `${TOP}
uniform highp sampler2D u_onceColor;
uniform highp sampler2D u_onceDepth;
out vec4 o;
const ivec2 RING1[8] = ivec2[8](ivec2(-1, -1), ivec2(0, -1), ivec2(1, -1), ivec2(-1, 0), ivec2(1, 0), ivec2(-1, 1), ivec2(0, 1), ivec2(1, 1));
const ivec2 RING2[16] = ivec2[16](ivec2(-2, -2), ivec2(-1, -2), ivec2(0, -2), ivec2(1, -2), ivec2(2, -2), ivec2(-2, -1), ivec2(2, -1), ivec2(-2, 0), ivec2(2, 0), ivec2(-2, 1), ivec2(2, 1), ivec2(-2, 2), ivec2(-1, 2), ivec2(0, 2), ivec2(1, 2), ivec2(2, 2));
ivec2 top_;
ivec2 p_;
float z_;
vec2 dz_;
float best_;
ivec2 at_;
void tryAt(ivec2 o) {
  ivec2 q = clamp(p_ + o, ivec2(0), top_);
  float d = texelFetch(u_onceDepth, q, 0).r;
  float e = d < 1.0 ? abs(d - (z_ + float(o.x) * dz_.x + float(o.y) * dz_.y)) : 1e9;
  if (e < best_) {
    best_ = e;
    at_ = q;
  }
}
void main() {
  p_ = ivec2(gl_FragCoord.xy);
  top_ = textureSize(u_onceDepth, 0) - 1;
  z_ = gl_FragCoord.z;
  dz_ = vec2(dFdx(z_), dFdy(z_));
  float tol = 0.5 * (abs(dz_.x) + abs(dz_.y)) + ${(4 / 2 ** 24).toExponential(4)};
  at_ = p_;
  // (Land only: at the horizon its depth changes so much from one pixel to the next that the empty depth, 1, is on its plane too.)
  float own_ = texelFetch(u_onceDepth, p_, 0).r;
  best_ = own_ < 1.0 && abs(own_ - z_) <= tol ? 0.0 : 1e9;
  if (best_ > 0.0) for (int k = 0; k < 8; k++) tryAt(RING1[k]);
  if (best_ > 1e8) for (int k = 0; k < 16; k++) tryAt(RING2[k]);
  o = vec4(texelFetch(u_onceColor, at_, 0).rgb, 1.0);
}`;

/**
 * G: what the far land's colour needs at each pixel, packed in four layers and its 1/w (the land: not 0). Its slopes' normal worked out here, on
 * its triangle; the pixel's footprint (fwidth of its place) too: both as the far land's own shader has them.
 *  0: its point v_q (3), its footprint L;  1: its height v_at.y, its water (terrain.ts WATER_KEPT_GLSL), its climate (2);  2: its climate's year v_k (3) and how its map has it v_lie (3), halves, its mesh's normal;
 *  3: its slopes' normal, the way north (x, y), its z and how deep a hollow (v_shape.z), v_shape.x less its y (never both) and v_depth. Normals octahedral, the rest 16-bit halves.
 */
export const FS_PACK = `${TOP}
in vec3 v_at;
in vec3 v_out;
in vec3 v_way;
in vec3 v_q;
in float v_depth;
flat in ivec4 v_slots;
in vec3 v_abk;
flat in vec3 v_along;
in vec2 v_climate;
in vec3 v_shape;
in vec3 v_k;
in vec3 v_lie;
in vec3 v_north;
uniform mat3 u_origin;
${SLOPES_AT_GLSL}
vec3 carried(vec3 v, vec3 a, vec3 b) { return v - (a + b) * dot(a + b, v) / max(1e-5, 1.0 + dot(a, b)) + 2.0 * b * dot(a, v); }
${OCT_GLSL}
layout(location = 0) out uvec4 g0;
layout(location = 1) out uvec4 g1;
layout(location = 2) out uvec4 g2;
layout(location = 3) out uvec4 g3;
layout(location = 4) out uint gw;
void main() {
  vec3 n = normalize(v_out);
  vec3 mesh = n;
${SLOPES_NORMAL_GLSL}
  g0 = uvec4(floatBitsToUint(v_q), floatBitsToUint(max(length(fwidth(v_at.xz)), 1e-30)));
  g1 = uvec4(floatBitsToUint(v_at.y), waterKept() ? waterPacked(pieceWater_.x, pieceWater_.y, pieceWater_.z, pieceWater_.w) : 0u, floatBitsToUint(v_climate));
  g2 = uvec4(packHalf2x16(v_k.xy), packHalf2x16(vec2(v_k.z, v_lie.z)), packHalf2x16(v_lie.xy), octOf(mesh));
  g3 = uvec4(octOf(n), packHalf2x16(v_north.xy), packHalf2x16(vec2(v_north.z, v_shape.z)), packHalf2x16(vec2(v_shape.x - v_shape.y, v_depth)));
  gw = floatBitsToUint(gl_FragCoord.w);
}`;

/**
 * B's first lines: the far land's inputs, from G (glTrial.ts fs, `once`). Its way and its place on the chart, and its place from the eye, worked out
 * as its vertex shader works them out (terrainGlsl.ts TERRAIN_VS: v_q = R (d - up), v_rel = (v_q - lift + h d) in the eye's frame): its point and
 * its height are G's own.
 */
export const G_INPUTS_GLSL = `uniform highp usampler2DArray u_g;
uniform highp usampler2D u_onceN;
uniform mat3 u_eyeFrame;
uniform vec3 u_lift;
uniform vec3 u_up;
${OCT_GLSL}
vec3 v_at;
vec3 v_out;
vec3 v_color;
vec3 v_rel;
float v_depth;
vec3 v_q;
vec3 v_way;
vec2 v_climate;
vec3 v_shape;
vec3 v_k;
vec3 v_north;
// (Its footprint and its slopes' normal, G's.)
float g_L;
vec3 g_n;
// (How its map has it: how mountainous, how cut, how high over its sea.)
vec3 g_lie;
vec4 pieceWater_ = vec4(-60.0, 0.0, 0.0, 0.0);`;
/** B's own: its inputs filled from G at its pixel (after the shader's helpers: angleOf, u_eyeAt, u_origin). */
export const FROM_G_GLSL = `${WORLD_GLSL}${WATER_KEPT_GLSL}
void fromG() {
  ivec2 p = ivec2(gl_FragCoord.xy);
  uvec4 a = texelFetch(u_g, ivec3(p, 0), 0);
  uvec4 b = texelFetch(u_g, ivec3(p, 1), 0);
  uvec4 c = texelFetch(u_g, ivec3(p, 2), 0);
  uvec4 d = texelFetch(u_g, ivec3(p, 3), 0);
  v_q = uintBitsToFloat(a.xyz);
  g_L = uintBitsToFloat(a.w);
  float h = uintBitsToFloat(b.x);
  if (waterKept()) pieceWater_ = waterFrom(b.y);
  v_climate = uintBitsToFloat(b.zw);
  vec2 kz_ = unpackHalf2x16(c.y);
  v_k = vec3(unpackHalf2x16(c.x), kz_.x);
  g_lie = vec3(unpackHalf2x16(c.z), kz_.y);
  v_out = octTo(c.w);
  g_n = octTo(texelFetch(u_onceN, p, 0).r);
  vec2 zs = unpackHalf2x16(d.z);
  v_north = vec3(unpackHalf2x16(d.y), zs.x);
  vec2 ld = unpackHalf2x16(d.w);
  v_depth = ld.y;
  v_shape = vec3(max(ld.x, 0.0), max(-ld.x, 0.0), zs.y);
  v_way = u_up + v_q / R_;
  vec3 o_ = transpose(u_origin) * v_way;
  float r_ = length(o_.xz);
  vec2 chart_ = r_ < 1e-9 ? vec2(0.0) : o_.xz / r_ * angleOf(r_, o_.y) * R_;
  vec2 p_ = mix(u_eyeAt.xz + (v_q * u_eyeFrame).xz, chart_, smoothstep(2000.0, 4000.0, length(v_q)));
  v_at = vec3(p_.x, h, p_.y);
  // (From the eye to the ground itself: its sea's surface, not how far under it a coarse piece's points lie (terrainGlsl.ts DIPS); and on the sphere, not on
  // its triangle, which sags under it between its points, by some hundreds of metres from space: their grid showed in the air before the sea.)
  float bent = (2.0 * dot(u_up, v_q) + dot(v_q, v_q) / R_) / R_;
  float long_ = sqrt(1.0 + bent);
  float dips_ = ${DIPS.by} * max(0.0, 2.0 * spacing_ / exp2(v_depth) - ${DIPS.from.toFixed(1)});
  v_rel = (v_q - u_lift + ((h < u_land.x - dips_ - 0.01 ? h : max(h, u_land.x)) - R_ * bent / (long_ * (1.0 + long_))) * v_way) * u_eyeFrame;
  v_color = vec3(0.0);
}`;

/**
 * R: G's slopes' normal with the relief finer than its slopes, a step of its own before B, whose source is cut at its main() (the same inputs, the same
 * relief). In one program with B's colours, its seas and its light, the card had so much to hold at once that all of it ran slower: 22 ms at 37 km over
 * World 3000, whatever was taken out of it (2026-12-16). `finer`: that relief (glTrial.ts finerGlsl), over `n`.
 */
export function reliefPass(source: string, finer: string): string {
  const main = source.lastIndexOf('\nvoid main() {');
  const put = (t: string, a: string, b: string) => {
    if (!t.includes(a)) throw new Error(`glLandOnce.ts: no ${a}`);
    return t.replace(a, b);
  };
  const head = put(put(source.slice(0, main), 'out vec4 o;', 'layout(location = 0) out uint o;'), 'octTo(texelFetch(u_onceN, p, 0).r)', 'octTo(d.x)');
  return `${head}
void main() {
  fromG();
  vec3 n = normalize(v_out);
  ownClimate();
  float px = max(g_L * 0.7, 0.0005);
${finer}
  o = octOf(n);
}`;
}

/**
 * classify: over the window, in the card's own squares of four: a square whose 1/w (affine across a plane on the screen) jumps between its two
 * pixels along a row or a column, against the steps beside it, or that is not all land, marks its four pixels (stencil 2): coloured on their own
 * triangles (E), B's derivatives there across two surfaces. So is one near enough for the ground's fine detail and the sun's near maps (glTrial.ts ground_),
 * which B has none of: never from 3 km up.
 */
export const FS_CLASSIFY = `${TOP}
uniform highp usampler2D u_w;
uniform vec2 u_nearGround;
ivec2 top_;
float wAt(ivec2 p) {
  if (any(lessThan(p, ivec2(0))) || any(greaterThan(p, top_))) return 0.0;
  return uintBitsToFloat(texelFetch(u_w, p, 0).r);
}
// (A line of four: whether its middle step, inside the square, is a jump.)
bool jump(float a, float b, float c, float d) {
  if (b <= 0.0 || c <= 0.0) return true;
  float side = max(a > 0.0 ? abs(b - a) : 0.0, d > 0.0 ? abs(d - c) : 0.0);
  return abs(c - b) > 4.0 * side + 1e-4 * max(b, c);
}
void main() {
  top_ = textureSize(u_w, 0) - 1;
  ivec2 s = ivec2(gl_FragCoord.xy) & ivec2(~1);
  float w00 = wAt(s);
  float w10 = wAt(s + ivec2(1, 0));
  float w01 = wAt(s + ivec2(0, 1));
  float w11 = wAt(s + ivec2(1, 1));
  bool edge = jump(wAt(s + ivec2(-1, 0)), w00, w10, wAt(s + ivec2(2, 0)))
    || jump(wAt(s + ivec2(-1, 1)), w01, w11, wAt(s + ivec2(2, 1)))
    || jump(wAt(s + ivec2(0, -1)), w00, w01, wAt(s + ivec2(0, 2)))
    || jump(wAt(s + ivec2(1, -1)), w10, w11, wAt(s + ivec2(1, 2)))
    || max(max(w00, w10), max(w01, w11)) * u_nearGround.y * 1.25 > 1.0;
  if (!edge) discard;
}`;

/**
 * The land and the sky behind it (A, `edges` 1) laid into the view with a smoothing filter over its edges (FXAA's way: along the edge, by how
 * much its brightness changes), its depth A's. Where neither it nor any pixel round it is land, as it is: the stars never smoothed away.
 */
export const FS_SMOOTH = `${TOP}
uniform highp sampler2D u_onceColor;
uniform highp sampler2D u_onceDepth;
// (Its texel, and how far the window reaches in it.)
uniform vec4 u_texel;
out vec4 o;
const ivec2 RING1[8] = ivec2[8](ivec2(-1, -1), ivec2(0, -1), ivec2(1, -1), ivec2(-1, 0), ivec2(1, 0), ivec2(-1, 1), ivec2(0, 1), ivec2(1, 1));
vec3 at(vec2 uv) { return textureLod(u_onceColor, clamp(uv, 0.5 * u_texel.xy, u_texel.zw - 0.5 * u_texel.xy), 0.0).rgb; }
float lumaOf(vec3 c) { return dot(c, vec3(0.299, 0.587, 0.114)); }
float luma(vec2 uv) { return lumaOf(at(uv)); }
void main() {
  ivec2 p = ivec2(gl_FragCoord.xy);
  float depth = texelFetch(u_onceDepth, p, 0).r;
  gl_FragDepth = depth;
  vec2 t = u_texel.xy;
  vec2 uv = gl_FragCoord.xy * t;
  vec3 cM = at(uv);
  bool land = depth < 0.9999;
  ivec2 top = textureSize(u_onceDepth, 0) - 1;
  for (int k = 0; k < 8; k++) land = land || texelFetch(u_onceDepth, clamp(p + RING1[k], ivec2(0), top), 0).r < 0.9999;
  if (!land) {
    o = vec4(cM, 1.0);
    return;
  }
  float lM = lumaOf(cM);
  float lN = luma(uv + vec2(0.0, t.y));
  float lS = luma(uv - vec2(0.0, t.y));
  float lE = luma(uv + vec2(t.x, 0.0));
  float lW = luma(uv - vec2(t.x, 0.0));
  float lMin = min(lM, min(min(lN, lS), min(lE, lW)));
  float lMax = max(lM, max(max(lN, lS), max(lE, lW)));
  float range = lMax - lMin;
  if (range < max(0.0312, lMax * 0.125)) {
    o = vec4(cM, 1.0);
    return;
  }
  float lNW = luma(uv + vec2(-t.x, t.y));
  float lNE = luma(uv + t);
  float lSW = luma(uv - t);
  float lSE = luma(uv + vec2(t.x, -t.y));
  float edgeH = abs(-2.0 * lW + lNW + lSW) + 2.0 * abs(-2.0 * lM + lN + lS) + abs(-2.0 * lE + lNE + lSE);
  float edgeV = abs(-2.0 * lS + lSW + lSE) + 2.0 * abs(-2.0 * lM + lW + lE) + abs(-2.0 * lN + lNW + lNE);
  bool horz = edgeH >= edgeV;
  float l1 = horz ? lS : lW;
  float l2 = horz ? lN : lE;
  float g1 = abs(l1 - lM);
  float g2 = abs(l2 - lM);
  float stepLen = horz ? t.y : t.x;
  float lAvg;
  if (g1 >= g2) {
    stepLen = -stepLen;
    lAvg = 0.5 * (l1 + lM);
  } else lAvg = 0.5 * (l2 + lM);
  float gScaled = 0.25 * max(g1, g2);
  vec2 c = uv;
  if (horz) c.y += 0.5 * stepLen;
  else c.x += 0.5 * stepLen;
  vec2 off = horz ? vec2(t.x, 0.0) : vec2(0.0, t.y);
  vec2 uv1 = c - off;
  vec2 uv2 = c + off;
  float e1 = luma(uv1) - lAvg;
  float e2 = luma(uv2) - lAvg;
  bool r1 = abs(e1) >= gScaled;
  bool r2 = abs(e2) >= gScaled;
  for (int i = 0; i < 10; i++) {
    float q = i < 2 ? 1.0 : i < 5 ? 1.5 : i < 8 ? 2.0 : 4.0;
    if (!r1) {
      uv1 -= off * q;
      e1 = luma(uv1) - lAvg;
      r1 = abs(e1) >= gScaled;
    }
    if (!r2) {
      uv2 += off * q;
      e2 = luma(uv2) - lAvg;
      r2 = abs(e2) >= gScaled;
    }
  }
  float d1 = horz ? uv.x - uv1.x : uv.y - uv1.y;
  float d2 = horz ? uv2.x - uv.x : uv2.y - uv.y;
  bool first = d1 < d2;
  float shift = 0.5 - min(d1, d2) / (d1 + d2);
  bool ok = ((first ? e1 : e2) < 0.0) != (lM < lAvg);
  float fine = clamp(abs((2.0 * (lN + lS + lE + lW) + lNW + lNE + lSW + lSE) / 12.0 - lM) / range, 0.0, 1.0);
  fine = (-2.0 * fine + 3.0) * fine * fine;
  float by = max(ok ? shift : 0.0, fine * fine * 0.75);
  vec2 f = uv;
  if (horz) f.y += by * stepLen;
  else f.x += by * stepLen;
  o = vec4(at(f), 1.0);
}`;

type Target = { fbo: WebGLFramebuffer; size: [number, number] };
/** A's and G's framebuffers and textures, made as the window needs them (ONCE_ROUND) and kept. */
export class OnceBuffers {
  private size: [number, number] = [0, 0];
  private color: WebGLTexture | null = null;
  private depth: WebGLTexture | null = null;
  private g: WebGLTexture | null = null;
  private w: WebGLTexture | null = null;
  private n: WebGLTexture | null = null;
  private a: Target | null = null;
  private gTarget: Target | null = null;
  private nTarget: Target | null = null;
  /** Each step's buffers found incomplete, or out of memory: that step not drawn again (said once). */
  failed = { one: false, once: false };

  constructor(private readonly gl: WebGL2RenderingContext) {}

  private texture(unit: number, set: (gl: WebGL2RenderingContext) => void, filter: number): WebGLTexture {
    const gl = this.gl;
    const t = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0 + unit);
    gl.bindTexture(unit === ONCE_UNITS.g ? gl.TEXTURE_2D_ARRAY : gl.TEXTURE_2D, t);
    set(gl);
    const target = unit === ONCE_UNITS.g ? gl.TEXTURE_2D_ARRAY : gl.TEXTURE_2D;
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, filter], [gl.TEXTURE_MAG_FILTER, filter], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(target, k, v);
    gl.activeTexture(gl.TEXTURE0);
    return t;
  }

  /** Its buffers for a window so large, `g` G's too: whether they are whole. */
  fit(w: number, h: number, g: boolean): boolean {
    const gl = this.gl;
    const [W, H] = onceSize(w, h, this.size);
    if (W !== this.size[0] || H !== this.size[1]) {
      this.free();
      this.size = [W, H];
    }
    if (this.failed.one) return false;
    if (!this.a) {
      this.color = this.texture(ONCE_UNITS.color, (gl) => gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, W, H), gl.LINEAR);
      this.depth = this.texture(ONCE_UNITS.depth, (gl) => gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH24_STENCIL8, W, H), gl.NEAREST);
      const fbo = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, this.color, 0);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_STENCIL_ATTACHMENT, gl.TEXTURE_2D, this.depth, 0);
      const whole = gl.checkFramebufferStatus(gl.FRAMEBUFFER) === gl.FRAMEBUFFER_COMPLETE;
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      this.a = { fbo, size: [W, H] };
      if (!whole) {
        console.warn('The land coloured once: its picture could not be made; drawn as always.');
        this.failed.one = true;
        return false;
      }
    }
    if (!g || this.gTarget || this.failed.once) return !g || !this.failed.once;
    this.g = this.texture(ONCE_UNITS.g, (gl) => gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 1, gl.RGBA32UI, W, H, G_LAYERS), gl.NEAREST);
    this.w = this.texture(ONCE_UNITS.w, (gl) => gl.texStorage2D(gl.TEXTURE_2D, 1, gl.R32UI, W, H), gl.NEAREST);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    for (let i = 0; i < G_LAYERS; i++) gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, this.g, 0, i);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + G_LAYERS, gl.TEXTURE_2D, this.w, 0);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_STENCIL_ATTACHMENT, gl.TEXTURE_2D, this.depth, 0);
    this.n = this.texture(ONCE_UNITS.n, (gl) => gl.texStorage2D(gl.TEXTURE_2D, 1, gl.R32UI, W, H), gl.NEAREST);
    const relief = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, relief);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, this.n, 0);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_STENCIL_ATTACHMENT, gl.TEXTURE_2D, this.depth, 0);
    this.nTarget = { fbo: relief, size: [W, H] };
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    const whole = gl.getParameter(gl.MAX_DRAW_BUFFERS) > G_LAYERS && gl.checkFramebufferStatus(gl.FRAMEBUFFER) === gl.FRAMEBUFFER_COMPLETE;
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    this.gTarget = { fbo, size: [W, H] };
    if (!whole) {
      console.warn('The land coloured once a pixel: its buffer could not be made; drawn at one sample a pixel.');
      this.failed.once = true;
      return false;
    }
    return true;
  }

  /** A bound, its colour drawn into. */
  bindA() {
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.a!.fbo);
    gl.drawBuffers([gl.COLOR_ATTACHMENT0]);
  }
  /** Its normal with its relief bound, drawn into; on its unit, for B to read. */
  bindN() {
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0 + ONCE_UNITS.n);
    gl.bindTexture(gl.TEXTURE_2D, this.n);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.nTarget!.fbo);
    gl.drawBuffers([gl.COLOR_ATTACHMENT0]);
  }
  /** G bound, its layers and its 1/w drawn into. */
  bindG() {
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.gTarget!.fbo);
    gl.drawBuffers(Array.from({ length: G_LAYERS + 1 }, (_, i) => gl.COLOR_ATTACHMENT0 + i));
  }
  /** A's and G's textures on their units, to be read. */
  bindTextures() {
    const gl = this.gl;
    for (const [unit, tex, target] of [[ONCE_UNITS.color, this.color, gl.TEXTURE_2D], [ONCE_UNITS.depth, this.depth, gl.TEXTURE_2D], [ONCE_UNITS.g, this.g, gl.TEXTURE_2D_ARRAY], [ONCE_UNITS.w, this.w, gl.TEXTURE_2D]] as const) {
      if (!tex) continue;
      gl.activeTexture(gl.TEXTURE0 + unit);
      gl.bindTexture(target, tex);
    }
    gl.activeTexture(gl.TEXTURE0);
  }
  /** Its texel and how far the window reaches in it (FS_SMOOTH's u_texel). */
  texel(w: number, h: number): [number, number, number, number] {
    return [1 / this.size[0], 1 / this.size[1], w / this.size[0], h / this.size[1]];
  }
  /** What G holds at a pixel (its layers' words as floats, its 1/w), and A's colour: for the checks (landShot.once). */
  probe(x: number, y: number): { g: number[][]; w: number; a: number[] } | null {
    const gl = this.gl;
    if (!this.gTarget || !this.a) return null;
    const words = new Uint32Array(4);
    const g: number[][] = [];
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, this.gTarget.fbo);
    for (let i = 0; i <= G_LAYERS; i++) {
      gl.readBuffer(gl.COLOR_ATTACHMENT0 + i);
      gl.readPixels(x, y, 1, 1, gl.RGBA_INTEGER, gl.UNSIGNED_INT, words);
      g.push([...new Float32Array(words.buffer)].map((v, k) => (i === 2 && k === 3) || (i === 3) ? words[k]! : v));
    }
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, this.a.fbo);
    gl.readBuffer(gl.COLOR_ATTACHMENT0);
    const a = new Uint8Array(4);
    gl.readPixels(x, y, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, a);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
    return { g: g.slice(0, G_LAYERS), w: g[G_LAYERS]![0]!, a: [...a] };
  }
  /** Its memory, bytes. */
  get bytes(): number {
    return this.size[0] * this.size[1] * (this.gTarget ? ONCE_BYTES.once : this.a ? ONCE_BYTES.one : 0);
  }

  free() {
    const gl = this.gl;
    for (const t of [this.color, this.depth, this.g, this.w, this.n]) if (t) gl.deleteTexture(t);
    for (const f of [this.a, this.gTarget, this.nTarget]) if (f) gl.deleteFramebuffer(f.fbo);
    [this.color, this.depth, this.g, this.w, this.n, this.a, this.gTarget, this.nTarget] = [null, null, null, null, null, null, null, null];
    this.size = [0, 0];
  }
}
