// The planet terrain on the graphics card (docs/PLANET_TERRAIN_PLAN.md phase 2): its height maker, which writes each patch's heights into the atlas,
// and its vertex shader, which lays the patches where the quadtree has them. terrain.ts does the same on the processor (tested): A CHANGE TO ONE IS A
// CHANGE TO THE OTHER. The land's rule itself is land.ts heightAt's, in layers, each faded by the patch's spacing (none at the finest):
//   the map at the patch's level (globeMap.ts, its finer levels lod.ts), read aside; its rolling land (midAt); its hills and ranges (highAt);
//   its finest bumps, evened out round the gate (land.ts fineOf, APRON); the gate's own ground under it, as far as a piece is coarse (GATE_ON).
// A layer added (craters, dunes, ruins) is one more line in landAt, and in land.ts heightAt.
import { RADIUS } from './globe.ts';
import { FACE, TILE, TILE_SIDE } from './globeMap.ts';
import { LAND_GLSL } from './globeGlsl.ts';
import { APRON } from './land.ts';
import { GRID, LEAF } from './quadtree.ts';
import { BORDER, SIDE } from './terrain.ts';
import { TURF_GLSL } from './turf.ts';

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
/**
 * How much of a piece's spacing its noises are faded by (globeGlsl.ts lost: from 0.22 of a noise's size to 0.8): each kept whole down to some two
 * spacings, gone by about a half; a pixel's own fading (1) began at four and a half.
 */
export const GEOMETRY = 0.44;
/** Round the gate, so many of a piece's spacings at the gate's own ground, then back to its land (landAt). */
export const GATE_ON = [1.5, 3] as const;
/** The atlas: so many patches a row and a column (each SIDE by SIDE heights). */
export const COLS = 32;
export const PATCHES = COLS * COLS;
export const ATLAS = COLS * SIDE;

export const MAKER_VS = `#version 300 es
// One triangle over the patch's square of the atlas.
void main() {
  vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}`;

export const MAKER_FS = `#version 300 es
precision highp float;
precision highp int;
precision highp usampler2DArray;
precision highp sampler2DArray;
precision highp samplerCube;
${TURF_GLSL}
${LAND_GLSL}
// The map (globeMap.ts) and its finer levels' tiles (lod.ts), the way from the gate's land's frame to its.
uniform samplerCube u_map;
uniform sampler2DArray u_tiles;
uniform usampler2DArray u_where;
uniform mat3 u_toMap;
// The patch (terrain.ts PatchFrame): its middle on the cube and a quad's steps along and across, in the gate's land's frame; its square in the atlas.
uniform vec3 u_middle;
uniform vec3 u_along;
uniform vec3 u_across;
uniform ivec2 u_origin;
// Its depth; its spacing and its parent's (m, what its noises are faded by), the map's levels they read.
uniform ivec4 u_depth;
uniform vec2 u_spacing;
// The gate's finest bumps' height there (land.ts FINE_AT_GATE).
uniform float u_fine;
layout(location = 0) out uvec4 o;
// The map's numbers the way q (in its frame, read aside already) at a level (lod.ts Lod.at with that level whole): the tile, between its cells, read
// exactly (as the processor does, not by the card's filtering); the coarser where it has none (never, once the patch is made: glTerrain.ts).
vec4 mapOf(vec3 q, int level) {
  if (level <= 0) return textureLod(u_map, q, 0.0);
  vec3 a = abs(q);
  int face;
  vec2 st;
  if (a.x >= a.y && a.x >= a.z) {
    face = q.x > 0.0 ? 0 : 1;
    st = vec2(q.x > 0.0 ? -q.z : q.z, -q.y) / a.x;
  } else if (a.y >= a.z) {
    face = q.y > 0.0 ? 2 : 3;
    st = vec2(q.x, q.y > 0.0 ? q.z : -q.z) / a.y;
  } else {
    face = q.z > 0.0 ? 4 : 5;
    st = vec2(q.z > 0.0 ? q.x : -q.x, -q.y) / a.z;
  }
  st = st * 0.5 + 0.5;
  // (The finest level that has its tile there: found first, read once after. Read inside the loop and returned from it, the card's compiler
  // gave a wrong cell at lines of single points, some hundreds of metres off: the owner's spikes, 2026-12-10.)
  int found = 0;
  ivec2 tile = ivec2(0);
  uint slot = 0u;
  vec2 x = vec2(0.0);
  for (int l = level; l >= 1; l--) {
    float size = ${f(FACE)} * exp2(2.0 * float(l));
    x = st * size - 0.5;
    tile = clamp(ivec2(floor(x / ${f(TILE)})), ivec2(0), ivec2(int(size) / ${TILE} - 1));
    slot = texelFetch(u_where, ivec3(tile, (l - 1) * 6 + face), 0).r;
    if (slot != 0u) {
      found = l;
      break;
    }
  }
  if (found == 0) return textureLod(u_map, q, 0.0);
  vec2 at = x - vec2(tile) * ${f(TILE)} + 1.0;
  ivec2 i = min(ivec2(${TILE}), ivec2(floor(at)));
  vec2 w = at - vec2(i);
  int z = int(slot) - 1;
  vec4 c = mix(texelFetch(u_tiles, ivec3(i, z), 0), texelFetch(u_tiles, ivec3(i + ivec2(1, 0), z), 0), w.x);
  vec4 e = mix(texelFetch(u_tiles, ivec3(i + ivec2(0, 1), z), 0), texelFetch(u_tiles, ivec3(i + ivec2(1, 1), z), 0), w.x);
  return mix(c, e, w.y);
}
// Its finest bumps (land.ts fineOf).
float fineAt(vec2 p, float px) {
  return 26.0 * (lod(p, 130.0, 1, px) - 0.42) + 9.0 * (lod(p, 47.0, 2, px) - 0.5) + 1.3 * (lod(p, 13.0, 3, px) - 0.5) + 0.12 * (lod(p, 3.0, 4, px) - 0.5);
}
// The land the way d (the gate's land's frame), m over the gate's ground, faded by a spacing px, its map read at a level: land.ts heightAt, its sea's
// surface where it is under it (globe.ts globeHeight).
float landAt(vec3 d, float px, int level) {
  vec2 p = flatAt(d);
  vec4 m = mapOf(asideOf(u_toMap * d), level);
  vec2 up = vec2(m.w * u_land.y, ruggedAt(d, m));
  // (Each noise kept whole down to some two of the piece's spacings, gone by about a half: GEOMETRY. Faded as a pixel is, from four and a half and
  // its hills from fourteen, the far land lost much of its height and grew back as one came near: the owner's "pumping", 2026-12-10.)
  float g = ${f(GEOMETRY)} * px;
  float h = m.x + u_land.x + midAt(d, g, m.x) + highOf(p, up, g, g);
  // (Its finest bumps evened out round the gate.)
  h += u_fine + (fineAt(p, g) - u_fine) * smoothstep(${f(APRON[0])}, ${f(APRON[1])}, length(p));
  // (The gate on its own ground from any distance: round it, as far as the piece is coarse, its land at the gate's height, so that the triangles
  // under the gate lie there; some 1 degree across from wherever such a piece is drawn, a few tens of metres high. None at the finest: the land
  // walked on. docs/PLANET_TERRAIN_PLAN.md phase 3: 89 m over it from 100 km before.)
  if (px > 0.0) h *= smoothstep(${f(GATE_ON[0])} * px, ${f(GATE_ON[1])} * px, length(p));
  return max(h, u_land.x);
}
vec3 stepOf(vec2 ab) { return (ab.x - ${f(GRID / 2)}) * u_along + (ab.y - ${f(GRID / 2)}) * u_across; }
// The sine and cosine of the angle between the ways to two of the patch's points, from their steps (terrain.ts sineBetween).
vec2 between(vec3 x, vec3 y) {
  float s = length(cross(u_middle, y - x) + cross(x, y)) / (length(u_middle + x) * length(u_middle + y));
  return vec2(s, sqrt(max(0.0, 1.0 - s * s)));
}
// Where the straight line between two of the parent's points crosses this one's way (terrain.ts chordHeight).
float chordHeight(vec3 x, vec3 x1, float h1, vec3 x2, float h2) {
  vec2 a = between(x1, x);
  vec2 b = between(x, x2);
  float sine = a.x * b.y + a.y * b.x;
  float a1 = a.x / sine;
  float a2 = b.x / sine;
  float rest = -(a.x * (b.x * b.x / (1.0 + b.y)) + b.x * (a.x * a.x / (1.0 + a.y))) / sine;
  float u1 = h1 / R_;
  float u2 = h2 / R_;
  return (R_ * rest + a2 * h1 / (1.0 + u1) + a1 * h2 / (1.0 + u2)) / (a2 / (1.0 + u1) + a1 / (1.0 + u2));
}
void main() {
  ivec2 t = ivec2(gl_FragCoord.xy) - u_origin - ${BORDER};
  vec2 ab = vec2(t);
  vec3 x = stepOf(ab);
  vec3 d = normalize(u_middle + x);
  float own = landAt(d, u_spacing.x, u_depth.y);
  float target = own;
  if (u_depth.x > 0) {
    // (Its parent's vertex, or the two of them it lies between: along an edge or the main diagonal.)
    ivec2 odd = t & 1;
    if (odd == ivec2(0)) target = landAt(d, u_spacing.y, u_depth.z);
    else {
      vec2 e = vec2(odd);
      vec3 x1 = stepOf(ab - e);
      vec3 x2 = stepOf(ab + e);
      target = chordHeight(x, x1, landAt(normalize(u_middle + x1), u_spacing.y, u_depth.z), x2, landAt(normalize(u_middle + x2), u_spacing.y, u_depth.z));
    }
  }
  o = uvec4(floatBitsToUint(own), floatBitsToUint(target), 0u, 0u);
}`;

/**
 * The terrain's vertex shader (glTrial.ts: the far land's fragment shader with it): a quarter of a patch, its vertex placed from the way to its
 * patch's middle (terrain.ts placedOf), so far turned into its parent as the quadtree has it (quadtree.ts morphOf), its slope from its neighbours.
 */
export const TERRAIN_VS = (head: string) => `${head}
precision highp usampler2D;
layout(location = 0) in vec2 a_grid;
// Its patch: its middle on the cube (the gate's land's frame) and its depth; a quad's step along and which quarter; across and how far faded in;
// from the eye to its middle on the planet's sphere (m) and its square of the atlas.
layout(location = 1) in vec4 a_middle;
layout(location = 2) in vec4 a_along;
layout(location = 3) in vec4 a_across;
layout(location = 4) in vec4 a_from;
uniform usampler2D u_atlas;
// The gate's land's frame to the eye's (its right, up and back as the land lies under it).
uniform mat3 u_eyeFrame;
// Each depth's range and where its morph starts in it (quadtree.ts rangesOf).
uniform float u_range[${LEAF + 1}];
uniform float u_start[${LEAF + 1}];
// The eye's ground (m over the gate's), the sea, how far round the near land's middle it is sunk under that land; that middle (flat m).
uniform vec3 u_terrain;
uniform vec2 u_round;
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
out vec3 v_rel;
// Its depth, less how far turned into its parent: the debug view's tint.
out float v_depth;
const float R_ = ${f(RADIUS)};
vec3 carried(vec3 v, vec3 a, vec3 b) { return v - (a + b) * dot(a + b, v) / max(1e-5, 1.0 + dot(a, b)) + 2.0 * b * dot(a, v); }
// Its way, and how far that is from its middle's (terrain.ts wayOf).
vec3 offOf(vec2 ab, out vec3 d) {
  vec3 m = a_middle.xyz;
  vec3 x = (ab.x - ${f(GRID / 2)}) * a_along.xyz + (ab.y - ${f(GRID / 2)}) * a_across.xyz;
  float L = length(m);
  float Lq = length(m + x);
  vec3 off = x / Lq - m * (2.0 * dot(m, x) + dot(x, x)) / ((L + Lq) * L * Lq);
  d = m / L + off;
  return off;
}
float heightOf(ivec2 at, float k) {
  uvec2 v = texelFetch(u_atlas, at, 0).rg;
  return mix(uintBitsToFloat(v.r), uintBitsToFloat(v.g), k);
}
// A point of the patch from its middle on the sphere, m.
vec3 pointOf(vec2 ab, ivec2 at, float k) {
  vec3 d;
  vec3 off = offOf(ab, d);
  return R_ * off + heightOf(at, k) * d;
}
void main() {
  int quarter = int(a_along.w);
  vec2 ab = a_grid + vec2(float(quarter & 1), float(quarter >> 1)) * ${f(GRID / 2)};
  int slot = int(a_from.w);
  ivec2 at = ivec2(slot % ${COLS}, slot / ${COLS}) * ${SIDE} + ${BORDER} + ivec2(ab);
  vec3 d;
  vec3 off = offOf(ab, d);
  // (How far it has turned into its parent, by its distance at the eye's ground; a patch new fades in from its parent's.)
  int depth = int(a_middle.w);
  float k = 0.0;
  if (depth > 0) {
    float r = u_range[depth];
    float from = u_start[depth] * r;
    k = clamp((length(a_from.xyz + R_ * off + u_terrain.x * d) - from) / (r - from), 0.0, 1.0);
  }
  k = max(k, 1.0 - a_across.w);
  v_depth = float(depth) - k;
  float h = heightOf(at, k);
  float r_ = length(d.xz);
  vec2 p = r_ < 1e-9 ? vec2(0.0) : d.xz / r_ * atan(r_, d.y) * R_;
  // (Under the near land, which has its own ground, a little lower: far.ts UNDER.)
  if (length(p - u_round) < u_terrain.z && h > u_terrain.y + 0.01) h -= 2.2;
  vec3 rel = a_from.xyz + R_ * off + h * d;
  // Its slope from its neighbours, as turned.
  vec3 along = pointOf(ab + vec2(1.0, 0.0), at + ivec2(1, 0), k) - pointOf(ab - vec2(1.0, 0.0), at - ivec2(1, 0), k);
  vec3 across = pointOf(ab + vec2(0.0, 1.0), at + ivec2(0, 1), k) - pointOf(ab - vec2(0.0, 1.0), at - ivec2(0, 1), k);
  vec3 n = normalize(cross(across, along));
  n *= sign(dot(n, d));
  // (As the flat land has it there: the far land's.)
  v_out = carried(n, d, vec3(0.0, 1.0, 0.0));
  v_at = vec3(p.x, h, p.y);
  v_color = vec3(0.0);
  v_rel = rel * u_eyeFrame;
  gl_Position = u_see * vec4(v_rel, 1.0);
}`;
