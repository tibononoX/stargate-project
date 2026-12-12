// The planet terrain on the graphics card (docs/PLANET_TERRAIN_PLAN.md phase 2): its height maker, which writes each patch's heights into the atlas,
// and its vertex shader, which lays the patches where the quadtree has them. terrain.ts does the same on the processor (tested): A CHANGE TO ONE IS A
// CHANGE TO THE OTHER. The land's rule itself is land.ts heightAt's, in layers, each faded by the patch's spacing (none at the finest):
//   the map at the patch's level (globeMap.ts, its finer levels lod.ts), read aside; its rolling land (midAt); its hills and ranges (highAt);
//   its finest bumps, evened out round the gate (land.ts fineOf, APRON); the gate's own ground under it, as far as a piece is coarse (GATE_ON).
// A layer added (craters, dunes, ruins) is one more line in landAt, and in land.ts heightAt.
import { SHAPE_GLSL } from './relief.ts';
import { RADIUS } from './globe.ts';
import { FACE, LEVELS, TILE, TILE_SIDE } from './globeMap.ts';
import { ANGLE_GLSL, ASIDE_GLSL, LAND_GLSL } from './globeGlsl.ts';
import { APRON } from './land.ts';
import { GRID, LEAF } from './quadtree.ts';
import { BIG_FORMS, BORDER, EXACT_AT, SIDE, SLOPES } from './terrain.ts';
import type { Node } from './quadtree.ts';
import { TURF_GLSL } from './turf.ts';
import { CHOICE_GLSL } from './cover.ts';
import { LOOK_GLSL } from './look.ts';
import { sunwardOf } from './climate.ts';
import { SEED, SEEDED } from './planet.ts';

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
/**
 * How much of a piece's spacing its noises are faded by (globeGlsl.ts lost: from 0.22 of a noise's size to 0.8): each kept whole down to some two
 * spacings, gone by about a half; a pixel's own fading (1) began at four and a half.
 */
export const GEOMETRY = 0.44;
/** Where its latitudes are counted from, as the map has it: its pole; on a world with one face for ever to its sun, the place under that (globe.ts). */
const SUNWARD = SEEDED.day.locked === undefined ? null : sunwardOf(SEED);
/** Round the gate, so many of a piece's spacings at the gate's own ground, then back to its land (landAt). */
export const GATE_ON = [1.5, 3] as const;
/** The atlas: so many patches a row and a column (each SIDE by SIDE heights). */
export const COLS = 32;
export const PATCHES = COLS * COLS;
export const ATLAS = COLS * SIDE;
/** The slopes' atlas (terrain.ts SLOPES: each patch's at twice its resolution, in its slot as in the heights' atlas). */
export const SLOPE_ATLAS = COLS * SLOPES;
/**
 * What a quarter tells its vertex shader beyond its patch (glTerrain.ts): which quarter, and where its node lies in its parent; its slot, and its
 * parent's (-1: none). Whole numbers in floats, exact (under 2^24); TERRAIN_VS takes them apart.
 */
export const quarterCode = (quarter: number, n: Node) => quarter + 4 * ((n.i & 1) + 2 * (n.j & 1));
export const slotCode = (slot: number, parent: number) => slot + PATCHES * (parent + 1);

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
precision highp usampler2D;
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
// Where the map's finest level reads the land at nine of the patch's points, exactly (terrain.ts exactRead): whether it does (1), its face and the
// whole cell of its middle's, and each one's cells from it; else (0) each point's own way, read aside.
uniform int u_exact;
// 0: its heights; 1: its heights at twice its resolution, a border of one round; 2: its slopes from them (terrain.ts patchSlopes), packed in two
// half floats (any card renders to whole numbers; not all to floats).
uniform int u_pass;
uniform usampler2D u_fineHeights;
uniform ivec3 u_base;
uniform vec2 u_local[9];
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
// The map's place at a point of the patch (a, b grid steps), between the nine (terrain.ts exactAt): its finest level's cells from the base.
vec2 localAt(vec2 ab) {
  vec2 t = (ab - ${f(EXACT_AT[1])}) / ${f(EXACT_AT[2] - EXACT_AT[1])};
  vec3 wa = vec3(0.5 * t.x * (t.x - 1.0), 1.0 - t.x * t.x, 0.5 * t.x * (t.x + 1.0));
  vec3 wb = vec3(0.5 * t.y * (t.y - 1.0), 1.0 - t.y * t.y, 0.5 * t.y * (t.y + 1.0));
  vec2 r = vec2(0.0);
  for (int j = 0; j < 3; j++)
    for (int i = 0; i < 3; i++) r += wa[i] * wb[j] * u_local[j * 3 + i];
  return r;
}
// The map's numbers at a point of the patch, its place exact (lod.ts whole, the same): as mapOf, the finest level that has its tile there, whole,
// between its cells; every place kept to small numbers (a level's whole cells apart, as integers); q's, the first map's, where none has.
vec4 mapExact(vec2 ab, vec3 q, int level) {
  if (level <= 0) return textureLod(u_map, q, 0.0);
  vec2 local = localAt(ab);
  int found = 0;
  ivec2 tile = ivec2(0);
  ivec2 ix = ivec2(0);
  vec2 fx = vec2(0.0);
  uint slot = 0u;
  for (int l = level; l >= 1; l--) {
    int k = 2 * (${LEVELS} - l);
    ivec2 whole = u_base.yz >> k;
    vec2 at = (vec2(u_base.yz - (whole << k)) + 0.5 + local) / exp2(float(k)) - 0.5;
    vec2 low = floor(at);
    ix = whole + ivec2(low);
    fx = at - low;
    int tiles = (${FACE} << (2 * l)) / ${TILE};
    tile = clamp(ix / ${TILE}, ivec2(0), ivec2(tiles - 1));
    slot = texelFetch(u_where, ivec3(tile, (l - 1) * 6 + u_base.x), 0).r;
    if (slot != 0u) {
      found = l;
      break;
    }
  }
  if (found == 0) return textureLod(u_map, q, 0.0);
  ivec2 at = ix - tile * ${TILE} + 1;
  ivec2 i = min(ivec2(${TILE}), at);
  vec2 w = vec2(at - i) + fx;
  int z = int(slot) - 1;
  vec4 c = mix(texelFetch(u_tiles, ivec3(i, z), 0), texelFetch(u_tiles, ivec3(i + ivec2(1, 0), z), 0), w.x);
  vec4 e = mix(texelFetch(u_tiles, ivec3(i + ivec2(0, 1), z), 0), texelFetch(u_tiles, ivec3(i + ivec2(1, 1), z), 0), w.x);
  return mix(c, e, w.y);
}
// From the patch's middle to its point x steps along and across (the gate's land's frame), on the planet's sphere, m: in small numbers, exactly
// (TERRAIN_VS offOf). Where its own relief is read, from its middle's point (relief.ts: u_cell and u_in its cells).
vec3 stepTo(vec3 x) {
  float L = length(u_middle);
  float Lq = length(u_middle + x);
  return R_ * (x / Lq - u_middle * (2.0 * dot(u_middle, x) + dot(x, x)) / ((L + Lq) * L * Lq));
}
// The land the way d, x from the patch's middle (the gate's land's frame; ab: the patch's point it is), m over the gate's ground, faded by a spacing
// px, its map read at a level: land.ts heightAt (groundAt's at the finest), its sea's surface where it is under it (globe.ts globeHeight).
${SHAPE_GLSL}
// The map read last (landAt): its climate is kept for the vertex (pass 0); and where it lies (shapeOf).
vec4 lastMap;
vec3 lastShape;
float landAt(vec3 d, vec3 x, vec2 ab, float px, int level, float gatePx) {
  vec3 own = stepTo(x);
  // (How far from the gate, on the planet.)
  float gate = R_ * angleOf(length(d.xz), d.y);
  vec3 q = asideOf(u_toMap * d);
  vec4 m = u_exact == 1 ? mapExact(ab, q, level) : mapOf(q, level);
  lastMap = m;
  vec2 up = vec2(m.w * u_land.y, ruggedAt(d, m));
  // (Its relief kept to its mean on a valley's floor: docs/LAND_UP_CLOSE_PLAN.md phase 2, relief.ts floored.)
  lastShape = shapeOf(d, level);
  // (Each noise kept whole down to some two of the piece's spacings, gone by about a half: GEOMETRY. Faded as a pixel is, from four and a half and
  // its hills from fourteen, the far land lost much of its height and grew back as one came near: the owner's "pumping", 2026-12-10.)
  float g = ${f(GEOMETRY)} * px;
  float h = m.x + u_land.x + midAt(d, g, m.x) + floored(reliefOf(own, up, g, g), lastShape.x);
  // (Its finest bumps evened out round the gate.)
  h += u_fine + (fineOf(own, g) - u_fine) * smoothstep(${f(APRON[0])}, ${f(APRON[1])}, gate);
  // (The gate on its own ground from any distance: round it, as far as the piece is coarse, its land at the gate's height, so that the triangles
  // under the gate lie there; some 1 degree across from wherever such a piece is drawn, a few tens of metres high. None at the finest: the land
  // walked on. docs/PLANET_TERRAIN_PLAN.md phase 3: 89 m over it from 100 km before.)
  if (gatePx > 0.0) h *= smoothstep(${f(GATE_ON[0])} * gatePx, ${f(GATE_ON[1])} * gatePx, gate);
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
// A point of its heights at twice its resolution, from its middle on the sphere (m; t: its slope point, -1 to SLOPES): as finely as can be (big
// false) or its big forms alone (true: as a mesh BIG_FORMS m apart holds them, pass 1's second height).
vec3 finePoint(ivec2 t, bool big) {
  vec3 x = stepOf(vec2(t) * 0.5);
  uvec2 h = texelFetch(u_fineHeights, t + 1, 0).rg;
  return stepTo(x) + uintBitsToFloat(big ? h.y : h.x) * normalize(u_middle + x);
}
// Its slopes there along the slope frame's axes (terrain.ts slopeFrame), packed in halves.
uint slopeAt(ivec2 t, bool big) {
  vec3 n = cross(finePoint(t + ivec2(0, 1), big) - finePoint(t - ivec2(0, 1), big), finePoint(t + ivec2(1, 0), big) - finePoint(t - ivec2(1, 0), big));
  vec3 d = normalize(u_middle + stepOf(vec2(t) * 0.5));
  n = normalize(n) * sign(dot(n, d));
  vec3 e1 = normalize(u_along - d * dot(d, u_along));
  return packHalf2x16(vec2(dot(n, e1), dot(n, cross(d, e1))));
}
void main() {
  if (u_pass == 2) {
    // (Its slopes, and its big forms' slopes: the land's light in bands by those, R2.)
    ivec2 t = ivec2(gl_FragCoord.xy) - u_origin;
    o = uvec4(slopeAt(t, false), slopeAt(t, true), 0u, 0u);
    return;
  }
  // Pass 1: its point as finely as half its spacing has it (the next depth's), then, where that is under BIG_FORMS, as a mesh so far apart holds
  // it (its big forms, R2; the gate's own ground as fine as the first). Pass 0: its point, then its parent's: the same point, or the two it lies
  // between, along an edge or the main diagonal. (Every height at one call of landAt, in a loop the compiler can't unroll: its relief compiled
  // once, ZERO_ONCE. Five calls had been five copies of it, some 11 s of Windows' compiler; with the big forms' a sixth, 26 s, 2026-12-11.)
  bool fine = u_pass == 1;
  ivec2 t = ivec2(gl_FragCoord.xy) - u_origin - (fine ? 1 : ${BORDER});
  vec2 ab = fine ? vec2(t) * 0.5 : vec2(t);
  ivec2 odd = t & 1;
  vec2 e = vec2(odd);
  float spacing = fine ? 0.5 * u_spacing.x : u_spacing.x;
  int count = fine ? (spacing < ${f(BIG_FORMS)} ? 2 : 1) : u_depth.x > 0 ? (odd == ivec2(0) ? 2 : 3) : 1;
  float hs[3];
  vec4 map0 = vec4(0.0);
  vec3 shape0 = vec3(0.0);
  for (int i = 0; i < 3 + u_zero; i++) {
    if (i >= count) break;
    vec2 at = fine || i == 0 || odd == ivec2(0) ? ab : i == 1 ? ab - e : ab + e;
    float px = i == 0 ? spacing : fine ? ${f(BIG_FORMS)} : u_spacing.y;
    vec3 x = stepOf(at);
    hs[i] = landAt(normalize(u_middle + x), x, at, px, i == 0 || fine ? u_depth.y : u_depth.z, i == 0 || fine ? spacing : px);
    if (i == 0) {
      map0 = lastMap;
      shape0 = lastShape;
    }
  }
  if (fine) {
    o = uvec4(floatBitsToUint(hs[0]), floatBitsToUint(count > 1 ? hs[1] : hs[0]), 0u, 0u);
    return;
  }
  float own = hs[0];
  // (Its climate, docs/LAND_UP_CLOSE_PLAN.md phase 1: its warmth brought to the sea's level, its rain; each pixel takes its own warmth by its height.)
  uint climate = packHalf2x16(vec2(map0.y + u_land.z * map0.x, map0.z));
  // (Where it lies: a valley's floor, a ridge, a closed hollow's depth in metres up to 255.)
  // (A byte each: GLSL ES 3.0 has no packUnorm4x8.)
  uvec3 b_ = uvec3(round(clamp(vec3(shape0.xy * 255.0, shape0.z), 0.0, 255.0)));
  uint shape = b_.x | (b_.y << 8) | (b_.z << 16);
  float target = count == 1 ? own : count == 2 ? hs[1] : chordHeight(stepOf(ab), stepOf(ab - e), hs[1], stepOf(ab + e), hs[2]);
  o = uvec4(floatBitsToUint(own), floatBitsToUint(target), climate, shape);
}`;

/**
 * The terrain's vertex shader (glTrial.ts: the far land's fragment shader with it): a quarter of a patch, its vertex placed from the way to its
 * patch's middle (terrain.ts placedOf), so far turned into its parent as the quadtree has it (quadtree.ts morphOf), its slope from its neighbours.
 * `field`: the covers' choosing field worked out at its vertices, as its piece's spacing fades it, not in each pixel (the cost cut tried side by
 * side, Play in 3D's ?landtrials: docs/LAND_UP_CLOSE_PLAN.md phase 3; as the atlas would keep it, made once a piece, but for its parent's).
 */
export const TERRAIN_VS = (head: string, climate = false, field = false) => `${head}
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
// The eye's ground (m over the gate's), the sea; how high the eye is over the planet's sphere, the way to it (the gate's land's frame).
uniform vec2 u_terrain;
uniform vec3 u_lift;
// The chart's axes at its origin (globe.ts origin: by columns, the gate's land's frame); the eye on it.
uniform mat3 u_origin;
uniform vec3 u_eyeAt;
out vec3 v_at;
// Its way from the planet's middle (the gate's land's frame): what its map and the gate's country are read by.
out vec3 v_way;
// From the eye's point to this one's, where the land's own relief is read (relief.ts; u_cell and u_in the eye's).
out vec3 v_q;
out vec3 v_out;
out vec3 v_color;
out vec3 v_rel;
// Its depth, less how far turned into its parent: the debug view's tint.
out float v_depth;
// Its slopes' places (terrain.ts SLOPES): its slot, its parent's (-1: none), where it lies in its parent; its grid point and how far it has turned
// into its parent; its grid's way along (the gate's land's frame: its slopes' frame, terrain.ts slopeFrame).
flat out ivec4 v_slots;
out vec3 v_abk;
flat out vec3 v_along;
// Its climate (pass 0): its warmth at the sea's level, °C, its rain, m a year; where it lies (relief.ts shapeFrom): a valley's floor, a ridge, a
// closed hollow's depth, m (to 255).
out vec2 v_climate;
out vec3 v_shape;
const float R_ = ${f(RADIUS)};
${ANGLE_GLSL}
${climate ? `// Its climate's year (globeMap.ts climate: half its year's swing, °C, what its rain's season adds to its dry edge, m, its driest moment's rain over
// its year's), read aside as its map is (globe.ts climateAt); the way north on the chart at its origin and its latitude's sine (land.ts points.north):
// at its vertices, slow enough (cover.ts, docs/LAND_UP_CLOSE_PLAN.md phases 3 and 4).
uniform mat3 u_toMap;
uniform samplerCube u_climate;
out vec3 v_k;
out vec3 v_north;
${ASIDE_GLSL}` : ''}
${field ? `// The covers' choosing field at this vertex (cover.ts choiceAt), as its piece's spacing fades it.
${LOOK_GLSL}
${CHOICE_GLSL}
out float v_choice;` : ''}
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
  // (terrainGlsl.ts quarterCode and slotCode.)
  int code = int(a_along.w);
  int quarter = code & 3;
  vec2 ab = a_grid + vec2(float(quarter & 1), float(quarter >> 1)) * ${f(GRID / 2)};
  int slots = int(a_from.w);
  int slot = slots % ${PATCHES};
  v_slots = ivec4(slot, slots / ${PATCHES} - 1, (code >> 2) & 1, (code >> 3) & 1);
  v_along = a_along.xyz;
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
  v_abk = vec3(ab, k);
  float h = heightOf(at, k);
  uvec4 kept_ = texelFetch(u_atlas, at, 0);
  v_climate = unpackHalf2x16(kept_.b);
  v_shape = vec3(uvec3(kept_.a, kept_.a >> 8, kept_.a >> 16) & 255u) * vec3(1.0 / 255.0, 1.0 / 255.0, 1.0);
${climate ? `  v_k = textureLod(u_climate, asideOf(u_toMap * d), 0.0).xyz;
  vec3 pole_ = ${SUNWARD ? `transpose(u_toMap) * vec3(${SUNWARD.map((v) => v.toFixed(9)).join(', ')})` : 'vec3(u_toMap[0][1], u_toMap[1][1], u_toMap[2][1])'};
  float lat_ = dot(pole_, d);
  vec3 north_ = transpose(u_origin) * carried(pole_ - d * lat_, d, u_origin[1]);
  v_north = vec3(north_.xz / max(length(north_.xz), 1e-6), ${SUNWARD ? '-sqrt(max(0.0, 1.0 - lat_ * lat_)) * smoothstep(-0.1, 0.05, lat_)' : 'lat_'});` : ''}
  v_q = a_from.xyz + R_ * off + u_lift;
${field ? `  // (Faded as its piece's maker fades the land, GEOMETRY of its spacing, its parent's as it turns into it.)
  v_choice = choiceAt(v_q, ${f(GEOMETRY)} * R_ * length(a_along.xyz) / length(a_middle.xyz) * (1.0 + k));
` : ''}  // (Where it is on the chart: near the eye from the eye, in small numbers, as exact as the land under it; far off, as the chart has its way.)
  vec3 o_ = transpose(u_origin) * d;
  float r_ = length(o_.xz);
  vec2 chart_ = r_ < 1e-9 ? vec2(0.0) : o_.xz / r_ * angleOf(r_, o_.y) * R_;
  vec2 p = mix(u_eyeAt.xz + (v_q * u_eyeFrame).xz, chart_, smoothstep(2000.0, 4000.0, length(v_q)));
  vec3 rel = a_from.xyz + R_ * off + h * d;
  // Its slope from its neighbours, as turned.
  vec3 along = pointOf(ab + vec2(1.0, 0.0), at + ivec2(1, 0), k) - pointOf(ab - vec2(1.0, 0.0), at - ivec2(1, 0), k);
  vec3 across = pointOf(ab + vec2(0.0, 1.0), at + ivec2(0, 1), k) - pointOf(ab - vec2(0.0, 1.0), at - ivec2(0, 1), k);
  vec3 n = normalize(cross(across, along));
  n *= sign(dot(n, d));
  // (As the chart has it at its origin: the far land's.)
  v_out = transpose(u_origin) * carried(n, d, u_origin[1]);
  v_at = vec3(p.x, h, p.y);
  v_way = d;
  v_color = vec3(0.0);
  v_rel = rel * u_eyeFrame;
  gl_Position = u_see * vec4(v_rel, 1.0);
}`;
