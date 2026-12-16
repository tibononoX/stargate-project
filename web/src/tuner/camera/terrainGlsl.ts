// The planet terrain on the graphics card (docs/PLANET_TERRAIN_PLAN.md phase 2): its height maker, which writes each patch's heights into the atlas,
// and its vertex shader, which lays the patches where the quadtree has them. terrain.ts does the same on the processor (tested): A CHANGE TO ONE IS A
// CHANGE TO THE OTHER. The land's rule itself is land.ts heightAt's, in layers, each faded by the patch's spacing (none at the finest):
//   the map at the patch's level (globeMap.ts, its finer levels lod.ts), read aside; its rolling land (midAt); its hills and ranges (highAt);
//   its finest bumps, evened out round the gate (land.ts fineOf, APRON); the gate's own ground under it, as far as a piece is coarse (GATE_ON).
// A layer added (craters, dunes, ruins) is one more line in landAt, and in land.ts heightAt.
import { FIRE_GLSL, SMOOTHED } from './fire.ts';
import { CRATERS_FOR_COVERS, FROST, SHAPE_GLSL } from './relief.ts';
import { FACE, LEVELS, TILE, WARP } from './globeMap.ts';
import { MAP_READ_GLSL, ANGLE_GLSL, ASIDE_GLSL, LAND_GLSL, WIDE_GLSL } from './globeGlsl.ts';
import { APRON } from './land.ts';
import { GRID, LEAF } from './quadtree.ts';
import { BIG_FORMS, BORDER, CRATERS_KEPT_GLSL, EXACT_AT, GEOMETRY, KEPT_PACK_GLSL, KEPT_READ_GLSL, OVERLAP, SIDE, SLOPE_PACK_GLSL, SLOPES, WARPS, WATER_KEPT_GLSL } from './terrain.ts';
import { RIVER_KEPT_GLSL } from './riverPixels.ts';
import { KNOWN, NEAR_WATER_GLSL, RIVER, RIVER_TOLD, RIVERS_MET, RIVERS_NEAR, UNKNOWN_OFF } from './nearWater.ts';
import { BED_FROM, RIVERS_KEPT } from './valleys.ts';
import { RIVER_BENDS_GLSL } from './riverBends.ts';
import type { Node } from './quadtree.ts';
import { SLOTS } from './lod.ts';
import { TURF_GLSL } from './turf.ts';
import { CHOICE_GLSL } from './cover.ts';
import { LOOK_GLSL } from './look.ts';
import { WORLD_GLSL } from './worldGlsl.ts';

/** What is summed of each river near a place (waterThere), and where each of the eight stands in its two vectors. */
const SUMS = ['known', 'off', 'wide', 'bed', 'full', 'thread'];
const EIGHT = Array.from({ length: RIVERS_MET }, (_, n) => [n >> 2, 'xyzw'[n & 3]!] as const);
const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
/**
 * GLSL: the way there, in the gate's land's frame (after u_toMap), and how far north a place is by it (its sine; `lat`: the two ways' dot): what the covers
 * have of a slope in the sun and of which half's season it is (globe.ts `points.north`, the same). The land's (TERRAIN_VS), the trees' (treePlacesGlsl.ts).
 * Its latitudes are counted from its pole; on a world with one face for ever to its sun (`locked_`), from the place under that (globe.ts).
 */
export const NORTH_GLSL = `${WORLD_GLSL}
vec3 poleOf() { return locked_ > 0.5 ? transpose(u_toMap) * sunward_ : vec3(u_toMap[0][1], u_toMap[1][1], u_toMap[2][1]); }
float northBy(float lat) { return locked_ > 0.5 ? -sqrt(max(0.0, 1.0 - lat * lat)) * smoothstep(-0.1, 0.05, lat) : lat; }`;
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

/** How far under its sea's surface a piece's point may lie where its ground does, of its spacing over so many m (landAt): its shores run between its points, not from one to the next. */
export const DIPS = { by: 0.01, from: 20 } as const;
/**
 * The land over the gate's ground at a place near a middle (`landAt`), as land.ts heightAt has it: what the patches' heights are made of (MAKER_FS) and where the
 * woods' trees stand (treePlacesGlsl.ts), once a shader; its precisions before it, its uniforms' values glSky360.ts setLand's and glTerrain.ts landFrom's.
 */
export const LAND_AT_GLSL = `
${TURF_GLSL}
${LAND_GLSL}
${WIDE_GLSL}
${FIRE_GLSL}
// The map (globeMap.ts) and its finer levels' tiles (lod.ts), the way from the gate's land's frame to its.
uniform samplerCube u_map;
uniform sampler2DArray u_tiles;
uniform usampler2DArray u_where;
uniform mat3 u_toMap;
// Its climate (globeMap.ts GlobeMap.climate): half its year's swing first, by which its summer is told from its year's mean (landAt's frost).
uniform samplerCube u_climate;
// The middle it works from, on the cube, in the gate's land's frame: a patch's (terrain.ts PatchFrame), a tile of the woods' (treePlaces.ts tileFrame).
uniform vec3 u_middle;
// The gate's finest bumps' height there (land.ts FINE_AT_GATE); a whole number of metres near its map's own height over its sea, what its heights are
// worked out from (landAt).
uniform float u_fine;
uniform float u_high;
// Where the map is read round the middle, never by a place's way out from the planet's middle (half a metre a step and more in 32 bits, where
// steep land trembled by metres from one piece to the next): by the axis of the map's cube nearest a way (x, y, z), the face there and a whole cell of
// its finest level, the middle's place in that cell (terrain.ts mapSteps).
uniform ivec3 u_base[3];
uniform vec2 u_inBase[3];
// Whether the processor worked out its points' places (terrain.ts exactRead): 1, and its face's axis; nine of its points' cells from the whole one; from
// each of its corners' to the six places round it. Else 0, in steps from its middle: the way there read aside, the three noises of that.
uniform ivec2 u_exact;
uniform vec2 u_local[9];
uniform vec4 u_ring[12];
uniform vec3 u_aside;
uniform ivec3 u_warpCell[3];
uniform vec3 u_warpIn[3];
uniform vec3 u_warpAt;
// The place being read: its face's axis and its finest level's cells from the whole one there; its way, only to read the first map by.
int axis_;
vec2 local_;
vec3 way_;
// The map's place at a point round the middle (a, b: a patch's grid steps), between the nine (terrain.ts exactAt): its finest level's cells from the whole one.
vec2 localAt(vec2 ab) {
  vec2 t = (ab - ${f(EXACT_AT[1])}) / ${f(EXACT_AT[2] - EXACT_AT[1])};
  vec3 wa = vec3(0.5 * t.x * (t.x - 1.0), 1.0 - t.x * t.x, 0.5 * t.x * (t.x + 1.0));
  vec3 wb = vec3(0.5 * t.y * (t.y - 1.0), 1.0 - t.y * t.y, 0.5 * t.y * (t.y + 1.0));
  vec2 r = vec2(0.0);
  for (int j = 0; j < 3; j++)
    for (int i = 0; i < 3; i++) r += wa[i] * wb[j] * u_local[j * 3 + i];
  return r;
}
// From there to its k-th place round it, between the four corners' (terrain.ts ringFrom).
vec2 ringAt(int k, vec2 ab) {
  vec2 t = ab / ${f(GRID)};
  vec4 r = mix(u_ring[2 * k], u_ring[2 * k + 1], t.y);
  return mix(r.xy, r.zw, t.x);
}
// A vector's parts along the face's s, its t and out of it (terrain.ts onFace), the face way_ is on.
vec3 onFace(vec3 v) {
  float s = way_[axis_] < 0.0 ? -1.0 : 1.0;
  return axis_ == 0 ? vec3(-s * v.z, -v.y, s * v.x) : axis_ == 1 ? vec3(v.x, s * v.z, s * v.y) : vec3(s * v.x, -v.y, s * v.z);
}
// The map's place at a step x from the middle on the sphere (m, the gate's land's frame), in small numbers alone (terrain.ts steppedTo).
void placeBy(vec3 x) {
  vec3 step_ = u_toMap * (x / R_);
  vec3 v = vec3(0.0);
  for (int j = 0; j < 3 + u_zero; j++) v[j] = same3In(u_warpCell[j], u_warpIn[j] + step_ * warpK_, ${WARPS[0][1]} + j);
  vec3 by = step_ + ${f(WARP.by)} * (v - u_warpAt);
  way_ = u_aside + by;
  vec3 a = abs(way_);
  axis_ = a.x >= a.y && a.x >= a.z ? 0 : a.y >= a.z ? 1 : 2;
  vec3 was = onFace(u_aside);
  by = onFace(by);
  local_ = u_inBase[axis_] + ${f((FACE * 4 ** LEVELS) / 2)} * (by.xy * was.z - was.xy * by.z) / (was.z * (was.z + by.z));
}
// Where mapThere read last: its tile's layer (-1: none, the first map), its cell there, how far between its cells.
int read_ = -1;
ivec2 readAt_;
vec2 readIn_;
// How wide its cells are, m.
float readCell_;
${NEAR_WATER_GLSL}${RIVER_KEPT_GLSL}
${RIVER_BENDS_GLSL(FACE * 4 ** LEVELS)}
// None: its sea's level alone where no finer tile is, and on a world without water: its land never drawn under that.
Water_ noWater() {
  Water_ w;
  w.whose = vec4(0.0);
  w.a = vec4(0.0);
  w.calm = 1.0;
  for (int k = 0; k < ${RIVERS_NEAR}; k++) {
    w.r[k] = vec4(0.0);
    w.threads[k] = 0.0;
    w.mate[k] = 0.0;
  }
  return w;
}
// Whether any river is near where its water was read last (waterThere).
bool met_;
// Its water there (lod.ts waterWhole, the same; globeMap.ts WET and NEAR): its surface, its salt and its gravel between the four cells round it; its rivers (none asked for: whether
// there are any) smoothed over nine (a quadratic B-spline: a straight line kept, no kink at a cell's edge), each by its number (nearWater.ts KNOWN).
Water_ waterThere(bool rivers) {
  Water_ w = noWater();
  met_ = false;
  if (read_ < 0 || kit_.x > 0.5) return w;
  int z = read_ + ${SLOTS};
  w.a = mix(mix(texelFetch(u_tiles, ivec3(readAt_, z), 0), texelFetch(u_tiles, ivec3(readAt_ + ivec2(1, 0), z), 0), readIn_.x), mix(texelFetch(u_tiles, ivec3(readAt_ + ivec2(0, 1), z), 0), texelFetch(u_tiles, ivec3(readAt_ + ivec2(1, 1), z), 0), readIn_.x), readIn_.y);
  ivec2 mid = clamp(readAt_ + ivec2(step(0.5, readIn_)), ivec2(1), ivec2(${TILE}));
  vec2 t = vec2(readAt_ - mid) + readIn_;
  vec3 wx = vec3(0.5 * (0.5 - t.x) * (0.5 - t.x), 0.75 - t.x * t.x, 0.5 * (0.5 + t.x) * (0.5 + t.x));
  vec3 wy = vec3(0.5 * (0.5 - t.y) * (0.5 - t.y), 0.75 - t.y * t.y, 0.5 * (0.5 + t.y) * (0.5 + t.y));
  // (Those near, each once, up to eight, four to a vector: no array written by a number worked out as it runs, which Windows' compiler takes minutes over, 2026-12-16. Each's number; by its
  // mouth, the one it runs into there, under 0 by its right; its sums over the cells that know of it: how many, its off, its width, its bed, how much of a river, its threads.)
  float calm = 0.0;
  ivec4 stem0 = ivec4(0);
  ivec4 stem1 = ivec4(0);
  vec4 into0 = vec4(0.0);
  vec4 into1 = vec4(0.0);
${SUMS.map((v) => `  vec4 ${v}0 = vec4(0.0);\n  vec4 ${v}1 = vec4(0.0);`).join('\n')}
  for (int k = 0; k < ${9 * RIVERS_KEPT} + u_zero; k++) {
    int b = k % ${RIVERS_KEPT};
    ivec2 o = ivec2((k / ${RIVERS_KEPT}) % 3, k / ${3 * RIVERS_KEPT});
    vec4 v = texelFetch(u_tiles, ivec3(mid + o - 1, z + (b + 1) * ${SLOTS}), 0);
    float by = wx[o.x] * wy[o.y];
    if (b == 0) calm += by * (v.z - 64.0 * floor(v.z / 64.0)) / 63.0;
    int told = int(v.w);
    int stem = told & 2047;
    if (stem == 0) continue;
    met_ = true;
    if (!rivers) continue;
    vec4 m0 = vec4(equal(stem0, ivec4(stem)));
    vec4 m1 = vec4(equal(stem1, ivec4(stem)));
    if (dot(m0 + m1, vec4(1.0)) < 0.5) {
${EIGHT.map(([q, e], n) => `      ${n ? 'else ' : ''}if (stem${q}.${e} == 0) {\n        stem${q}.${e} = stem;\n        m${q}.${e} = 1.0;\n      }`).join('\n')}
    }
    float into = float((told >> 11) & 1023) * (((told >> 21) & 1) == 0 ? -1.0 : 1.0);
    if (into != 0.0) {
      into0 = mix(into0, vec4(into), m0);
      into1 = mix(into1, vec4(into), m1);
    }
    float wide = floor(v.y / 128.0);
    m0 *= by;
    m1 *= by;
    known0 += m0;
    known1 += m1;
${[['off', 'v.x'], ['wide', '0.1 * wide'], ['bed', `(floor(v.z / 64.0) / 8.0 + ${f(BED_FROM)})`], ['full', '((v.y - 128.0 * wide) / 127.0)'], ['thread', 'float((told >> 22) - 1)']].map(([n, v]) => `    ${n}0 += m0 * ${v};\n    ${n}1 += m1 * ${v};`).join('\n')}
  }
  w.calm = calm;
  if (stem0.x == 0) return w;
${[0, 1].map((q) => `  known${q} = max(known${q}, vec4(1e-9));
${SUMS.slice(1).map((v) => `  ${v}${q} /= known${q};`).join('\n')}
  vec4 there${q} = min(vec4(1.0), known${q} / ${f(KNOWN)});
  full${q} *= there${q} * there${q} * (3.0 - 2.0 * there${q});
  vec4 ends${q} = vec4(1.0);
  vec4 short${q} = vec4(stem${q} & ivec4(1023));`).join('\n')}
  // (Each that runs into another here: past it, its valley no more; its water: keepOf.)
${EIGHT.map(([q, e]) => `  if (into${q}.${e} != 0.0) {
    vec4 a = vec4(equal(short0, vec4(abs(into${q}.${e})))) * vec4(greaterThan(stem0, ivec4(0)));
    vec4 b = vec4(equal(short1, vec4(abs(into${q}.${e})))) * vec4(greaterThan(stem1, ivec4(0)));
    ends${q}.${e} = 1.0 - (dot(a, full0) + dot(b, full1)) * smoothstep(0.0, ${f(RIVER.plain[0])}, -sign(into${q}.${e}) * (dot(a, off0) + dot(b, off1)));
  }`).join('\n')}
  full0 *= ends0;
  full1 *= ends1;
  // (The nearest alone, in their order; its width as much of it as it is yet. Never blended with 1e9 by mix: its 32 bits left their distances in steps of 64 m, and two as near came out as one.)
  vec4 has0 = vec4(greaterThan(stem0, ivec4(0)));
  vec4 far0 = has0 * (abs(off0) - wide0 + (1.0 - full0) * ${f(UNKNOWN_OFF)}) + (1.0 - has0) * 1e9;
  vec4 has1 = vec4(greaterThan(stem1, ivec4(0)));
  vec4 far1 = has1 * (abs(off1) - wide1 + (1.0 - full1) * ${f(UNKNOWN_OFF)}) + (1.0 - has1) * 1e9;
  vec4 whose = vec4(-1.0);
  vec4 runs = vec4(0.0);
${Array.from({ length: RIVERS_NEAR }, (_, k) => `  {
    float least = min(min(min(far0.x, far0.y), min(far0.z, far0.w)), min(min(far1.x, far1.y), min(far1.z, far1.w)));
    if (least < 1e8) {
      vec4 a = vec4(equal(far0, vec4(least)));
      vec4 b = vec4(equal(far1, vec4(least)));
      float one = dot(a + b, vec4(1.0));
      a /= one;
      b /= one;
      far0 += 1e9 * vec4(greaterThan(a, vec4(0.0)));
      far1 += 1e9 * vec4(greaterThan(b, vec4(0.0)));
      float full = dot(a, full0) + dot(b, full1);
      w.r[${k}] = vec4(dot(a, off0) + dot(b, off1), (dot(a, wide0) + dot(b, wide1)) * full, dot(a, bed0) + dot(b, bed1), full);
      w.threads[${k}] = dot(a, thread0) + dot(b, thread1);
      whose[${k}] = dot(a, short0) + dot(b, short1);
      runs[${k}] = dot(a, into0) + dot(b, into1);
    }
  }`).join('\n')}
  // (Which of these each runs into, by which side.)
${Array.from({ length: RIVERS_NEAR }, (_, k) => `  if (runs[${k}] != 0.0) w.mate[${k}] = sign(runs[${k}]) * dot(vec4(equal(whose, vec4(abs(runs[${k}])))), vec4(1.0, 2.0, 3.0, 4.0));`).join('\n')}
  w.whose = max(whose, vec4(0.0));
  return w;
}
// The map's numbers there at a level (lod.ts whole, the same): the finest that has its tile there (never a coarser, once the patch is made: glTerrain.ts),
// whole, between its cells, read exactly (as the processor does, not by the card's filtering); its height from u_high.
vec4 mapThere(int level) {
  vec4 from = vec4(u_high, 0.0, 0.0, 0.0);
  read_ = -1;
  if (level <= 0) return textureLod(u_map, way_, 0.0) - from;
  ivec3 base = u_base[axis_];
  // (The finest level that has its tile there: found first, read once after. Read inside the loop and returned from it, the card's compiler
  // gave a wrong cell at lines of single points, some hundreds of metres off: the owner's spikes, 2026-12-10.)
  int found = 0;
  ivec2 tile = ivec2(0);
  ivec2 ix = ivec2(0);
  vec2 fx = vec2(0.0);
  uint slot = 0u;
  for (int l = level; l >= 1; l--) {
    // (A level's whole cells apart, as integers: its places small numbers.)
    int k = 2 * (${LEVELS} - l);
    ivec2 whole = base.yz >> k;
    vec2 at = (vec2(base.yz - (whole << k)) + 0.5 + local_) / exp2(float(k)) - 0.5;
    vec2 low = floor(at);
    ix = whole + ivec2(low);
    fx = at - low;
    int tiles = (${FACE} << (2 * l)) / ${TILE};
    tile = clamp(ix / ${TILE}, ivec2(0), ivec2(tiles - 1));
    slot = texelFetch(u_where, ivec3(tile, (l - 1) * 6 + base.x), 0).r;
    if (slot != 0u) {
      found = l;
      break;
    }
  }
  if (found == 0) return textureLod(u_map, way_, 0.0) - from;
  ivec2 at = ix - tile * ${TILE} + 1;
  ivec2 i = min(ivec2(${TILE}), at);
  vec2 w = vec2(at - i) + fx;
  int z = int(slot) - 1;
  read_ = z;
  readAt_ = i;
  readIn_ = w;
  readCell_ = ${f(Math.PI / 2)} * R_ / float(${FACE} << (2 * found));
  vec4 c = mix(texelFetch(u_tiles, ivec3(i, z), 0) - from, texelFetch(u_tiles, ivec3(i + ivec2(1, 0), z), 0) - from, w.x);
  vec4 e = mix(texelFetch(u_tiles, ivec3(i + ivec2(0, 1), z), 0) - from, texelFetch(u_tiles, ivec3(i + ivec2(1, 1), z), 0) - from, w.x);
  return mix(c, e, w.y);
}
// From the middle to a point x from it on the cube (the gate's land's frame), on the planet's sphere, m: in small numbers, exactly
// (TERRAIN_VS offOf). Where its own relief is read, from its middle's point (relief.ts: u_cell and u_in its cells).
vec3 stepTo(vec3 x) {
  float L = length(u_middle);
  float Lq = length(u_middle + x);
  return R_ * (x / Lq - u_middle * (2.0 * dot(u_middle, x) + dot(x, x)) / ((L + Lq) * L * Lq));
}
// The land the way d, x from the middle on the cube (the gate's land's frame; ab: the point it is, a patch's grid steps), m over the gate's ground less level_(), faded by a
// spacing px, its map read at a level: land.ts heightAt (groundAt's at the finest), its sea's surface where it is under it (globe.ts globeHeight).
${SHAPE_GLSL}
// The map read last (landAt): its climate is kept for the vertex (pass 0); and where it lies (shapeFrom).
vec4 lastMap;
vec3 lastShape;
// Its water there: how deep (m; under 0, how high the ground stands over it), what a river covers that the piece can't hold, its salt, its gravel (nearWater.ts).
vec4 lastWater;
// Its gravel but for its rivers' beds, and those rivers (riverPixels.ts): what each pixel draws them by.
float mapGravel_;
uvec3 lastRivers;
// Whether its sea reaches there: not in a hollow lower than it (globeMap.ts SEA_OVER).
bool seaHere_;
// What its heights are counted from, m over the gate's ground: near its own there (u_high), so that 32 bits keep them to a fraction of a millimetre, not
// half of one as they do some km up.
float level_() { return u_high + u_land.x; }
float landAt(vec3 d, vec3 x, vec2 ab, float px, int level, float gatePx) {
  vec3 own = stepTo(x);
  // (How far from the gate, on the planet.)
  float gate = R_ * angleOf(length(d.xz), d.y);
  // Its map there, then at the six places round it, by which it lies in a valley or on a ridge: each read in one loop, compiled once.
  mat3 ring = ringFrame(d);
  vec4 m = vec4(0.0);
  float sum = 0.0;
  float low = 1e9;
  Water_ water = noWater();
  bool bends_ = false;
  // (Its own place on the map, read aside as the map is: its climate's, for its frost.)
  vec3 mapWay = vec3(0.0);
  for (int i = 0; i < 8 + u_zero; i++) {
    // (Last, its rivers read a little aside, their bends, where one is near: riverBends.ts; globe.ts waterBent, the same.)
    if (i == 7 && !bends_) break;
    bool here_ = i == 0 || i == 7;
    int k = clamp(i - 1, 0, 5);
    vec3 at = here_ ? own : own + ringStep(ring, k);
    if (u_exact.x == 1) {
      axis_ = u_exact.y;
      local_ = localAt(ab) + (here_ ? vec2(0.0) : ringAt(k, ab));
      way_ = u_aside + u_toMap * (at / R_);
    } else placeBy(at);
    if (i == 7) local_ += bendsAt(own);
    vec4 r = mapThere(level);
    if (here_) {
      Water_ read = waterThere(i == 7);
      if (i == 0) {
        m = r;
        mapWay = way_;
        water = read;
        bends_ = met_;
      } else if (read_ >= 0) {
        water.r = read.r;
        water.threads = read.threads;
        water.mate = read.mate;
        water.whose = read.whose;
      }
    } else {
      sum += r.x - m.x;
      low = min(low, r.x - m.x);
    }
  }
  lastShape = shapeFrom(sum / 6.0, low);
  lastMap = m + vec4(u_high, 0.0, 0.0, 0.0);
  vec2 up = vec2(m.w * u_land.y, ruggedHere(own, lastMap));
  // (Each noise kept whole down to some two of the piece's spacings, gone by about a half: GEOMETRY. Faded as a pixel is, from four and a half and
  // its hills from fourteen, the far land lost much of its height and grew back as one came near: the owner's "pumping", 2026-12-10.)
  float g = ${f(GEOMETRY)} * px;
  // (Its lava over it, its springs' ground smooth, none round the gate: fire.ts, land.ts landOf.)
  float off_ = smoothstep(${f(APRON[0])}, ${f(APRON[1])}, gate);
  fireAt(own, px);
  float even_ = 1.0 - (1.0 - levelled()) * off_;
  float held_ = g + ${f(SMOOTHED)} * (1.0 - even_);
  // (Its relief kept to its mean on a valley's floor: docs/LAND_UP_CLOSE_PLAN.md phase 2, relief.ts floored.)
  // (Both less near its sea: relief.ts shored.)
  // (Its hills by its climate, its map's there: relief.ts FORMED.)
  vec4 year = textureLod(u_climate, mapWay, 0.0);
  formBy(lastMap.y, lastMap.z, year.y);
  float relief = footed(reliefOf(own, up, held_, held_), mean_);
  // (Less of it by its own water, its rivers' plains and its salt flats none: nearWater.ts, land.ts shoredOver.)
  vec4 banks = banksAt(water, m.x, u_high);
  float over = overWater(banks.x + u_high, water.a.x, water.calm);
  vec2 hills = hilly(floored(relief, lastShape.x), mean_, lowOf(mean_, up.y), banks);
  float h = banks.x + shored(over, midHere(own, g) * banks.y, hills.x, hills.y);
  // (Its finest bumps evened out round the gate; none at its sea's level: relief.ts BY_SEA.)
  float fine = fineOf(own, g);
  h += (fireThick_ + pooled(px)) * off_;
  h += bumped(over) * banks.w * even_ * (u_fine + (fine - u_fine) * smoothstep(${f(APRON[0])}, ${f(APRON[1])}, gate));
  // (Its frost's cracks where its year is cold, its peat's gullies where it is wet and cool, none round the gate: relief.ts frostOf, peatOf, its map's
  // year, summer and rain, globe.ts yearOf; its relief's slopes as reliefOf left them.)
  float wets = lastMap.z / max(0.02, 0.02 * lastMap.y + year.y);
  h += (frostOf(own, g, lastMap.y, lastMap.y + year.x) + peatOf(own, g, lastMap.y, lastMap.y + year.x, wets, slopes_)) * clamp(over / ${f(FROST.shore)}, 0.0, 1.0) * banks.w * smoothstep(${f(APRON[0])}, ${f(APRON[1])}, gate);
  // (Its craters, as a piece so coarse sees them, none round the gate: relief.ts cratersOf, by its ground's age there, its map's height over its sea.)
  h += cratersOf(own, d, lastMap.x, g) * smoothstep(${f(APRON[0])}, ${f(APRON[1])}, gate);
  // (Its rivers' beds cut into it, its water: nearWater.ts.)
  vec2 lies = threadsOf(own, water);
  vec4 wet = waterOn(water, h, lies, px, u_high);
  // (A river's, told from a lake's by the least of its share: RIVER_TOLD.)
  lastWater = vec4(wet.z, ${f(RIVER_TOLD)} * wet.w, water.a.z, max(water.a.w, bedGravel(water)));
  mapGravel_ = water.a.w;
  lastRivers = riversKept(water, lies, px);
  seaHere_ = water.a.x > -0.5;
  h = wet.x;
  // (The gate on its own ground from any distance: round it, as far as the piece is coarse, its land at the gate's height, so that the triangles
  // under the gate lie there; some 1 degree across from wherever such a piece is drawn, a few tens of metres high. None at the finest: the land
  // walked on. docs/PLANET_TERRAIN_PLAN.md phase 3: 89 m over it from 100 km before.)
  if (gatePx > 0.0) h = mix(-level_(), h, smoothstep(${f(GATE_ON[0])} * gatePx, ${f(GATE_ON[1])} * gatePx, gate));
  // (Its sea's surface, but for a point of a coarse piece whose ground is under it: so much under it as that ground is, no more than DIPS of its spacing,
  // a tenth of a pixel from where such a piece is drawn. Level, its shore was drawn from one of its points to the next, in steps.)
  // (Its lake's and its river's surface the same: whichever is there, nearWater.ts. None in a dry hollow lower than the sea.)
  return max(h, wet.y - ${f(DIPS.by)} * max(0.0, px - ${f(DIPS.from)}));
}`;

export const MAKER_FS = `#version 300 es
precision highp float;
precision highp int;
precision highp usampler2DArray;
precision highp usampler2D;
precision highp sampler2DArray;
precision highp samplerCube;
${LAND_AT_GLSL}
// The patch (terrain.ts PatchFrame, its middle u_middle): a quad's steps along and across, in the gate's land's frame; its square in the atlas.
uniform vec3 u_along;
uniform vec3 u_across;
uniform ivec2 u_origin;
// Its depth; its spacing and its parent's (m, what its noises are faded by), the map's levels they read.
uniform ivec4 u_depth;
uniform vec2 u_spacing;
// 0: its heights; 1: its heights at twice its resolution, a border of one round; 2: its slopes from them (terrain.ts patchSlopes), packed in 16 bits
// each (any card renders to whole numbers; not all to floats).
uniform int u_pass;
uniform usampler2D u_fineHeights;
layout(location = 0) out uvec4 o;
// (Pass 1's rivers, a point's two: riverPixels.ts. Pass 2 lays them beside its slopes.)
layout(location = 1) out uvec4 rivers_;
uniform usampler2D u_fineRivers;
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
// A point of its heights at twice its resolution, from its middle on the sphere as high as level_() (m; t: its slope point, -1 to SLOPES): as finely as can
// be (big false) or its big forms alone (true: as a mesh BIG_FORMS m apart holds them, pass 1's second height).
vec3 finePoint(ivec2 t, bool big) {
  vec3 x = stepOf(vec2(t) * 0.5);
  uvec2 h = texelFetch(u_fineHeights, t + 1, 0).rg;
  return stepTo(x) * (1.0 + level_() / R_) + uintBitsToFloat(big ? h.y : h.x) * normalize(u_middle + x);
}
// Its slopes there along the slope frame's axes (terrain.ts slopeFrame), packed in 16 bits each (SLOPE_PACK_GLSL).
${SLOPE_PACK_GLSL}
${CRATERS_KEPT_GLSL}
${WATER_KEPT_GLSL}
uint slopeAt(ivec2 t, bool big) {
  vec3 n = cross(finePoint(t + ivec2(0, 1), big) - finePoint(t - ivec2(0, 1), big), finePoint(t + ivec2(1, 0), big) - finePoint(t - ivec2(1, 0), big));
  vec3 d = normalize(u_middle + stepOf(vec2(t) * 0.5));
  n = normalize(n) * sign(dot(n, d));
  vec3 e1 = normalize(u_along - d * dot(d, u_along));
  return slopeKept(vec2(dot(n, e1), dot(n, cross(d, e1))));
}
${KEPT_PACK_GLSL}
void main() {
  if (u_pass == 2) {
    // (Its slopes, and its big forms' slopes: the land's light in bands by those, R2.)
    ivec2 t = ivec2(gl_FragCoord.xy) - u_origin;
    // (And its craters', pass 1's: terrain.ts CRATERS_KEPT_GLSL.)
    vec2 craters = uintBitsToFloat(texelFetch(u_fineHeights, t + 1, 0).ba);
    // (Or its water, pass 1's as it is: WATER_KEPT_GLSL.)
    // (Its rivers, at its mesh's own points alone, the second where secondAt has it.)
    uint river = 0u;
    if (waterKept()) {
      ivec2 p = t / 2;
      ivec2 e = t & 1;
      if (e == ivec2(0)) river = texelFetch(u_fineRivers, t + 1, 0).r;
      else if (e.y == 0) river = texelFetch(u_fineRivers, 2 * p + 1, 0).g;
      else if (e.x == 1 && p.y < 2 && (p.y == 0 || p.x == 0)) river = texelFetch(u_fineRivers, ivec2(${2 * GRID}, 2 * (p.x + ${GRID} * p.y)) + 1, 0).g;
    }
    o = uvec4(slopeAt(t, false), slopeAt(t, true), waterKept() ? texelFetch(u_fineHeights, t + 1, 0).b : cratersKept() ? cratersPacked(craters.x, craters.y) : 0u, river);
    return;
  }
  // Pass 1: its point as finely as half its spacing has it (the next depth's), then, where that is under BIG_FORMS, as a mesh so far apart holds
  // it (its big forms, R2; the gate's own ground as fine as the first). Pass 0: its point, then its parent's: the same point, or the two it lies
  // between, along an edge or the main diagonal. (Every height at one call of landAt, in a loop the compiler can't unroll: its relief compiled
  // once, ZERO_ONCE. Five calls had been five copies of it, some 11 s of Windows' compiler; with the big forms' a sixth, 26 s, 2026-12-11.)
  bool fine = u_pass == 1;
  ivec2 t = ivec2(gl_FragCoord.xy) - u_origin - (fine ? 1 : ${BORDER});
  vec2 ab = fine ? vec2(t) * 0.5 : vec2(t);
  rivers_ = uvec4(0u);
  ivec2 odd = t & 1;
  vec2 e = vec2(odd);
  float spacing = fine ? 0.5 * u_spacing.x : u_spacing.x;
  int count = fine ? (spacing < ${f(BIG_FORMS)} ? 2 : 1) : u_depth.x > 0 ? (odd == ivec2(0) ? 2 : 3) : 1;
  float hs[3];
  vec4 map0 = vec4(0.0);
  vec3 shape0 = vec3(0.0);
  vec4 water0 = vec4(0.0);
  uvec3 rivers0 = uvec3(0u);
  for (int i = 0; i < 3 + u_zero; i++) {
    if (i >= count) break;
    vec2 at = fine || i == 0 || odd == ivec2(0) ? ab : i == 1 ? ab - e : ab + e;
    float px = i == 0 ? spacing : fine ? ${f(BIG_FORMS)} : u_spacing.y;
    vec3 x = stepOf(at);
    hs[i] = landAt(normalize(u_middle + x), x, at, px, i == 0 || fine ? u_depth.y : u_depth.z, i == 0 || fine ? spacing : px);
    if (i == 0) {
      map0 = lastMap;
      shape0 = lastShape;
      water0 = vec4(lastWater.xyz, seaHere_ ? mapGravel_ : -1.0 - mapGravel_);
      rivers0 = lastRivers;
    }
  }
  if (fine && waterKept()) {
    o = uvec4(floatBitsToUint(hs[0]), floatBitsToUint(count > 1 ? hs[1] : hs[0]), waterPacked(water0.x, water0.y, water0.z, water0.w) | rivers0.z, 0u);
    rivers_ = uvec4(rivers0.xy, 0u, 0u);
    return;
  }
  if (fine) {
    // (A dry world's craters there, none round the gate: how high its widest lie, cover.ts craterUnder_; on an airless one how fresh they are, relief.ts
    // craterFresh. terrain.ts CRATERS_KEPT_GLSL.)
    vec2 craters = vec2(0.0);
    if (cratersKept()) {
      vec3 x = stepOf(ab);
      vec3 d = normalize(u_middle + x);
      craters.x = cratersOf2(stepTo(x), d, map0.x, spacing, spacing, ${CRATERS_FOR_COVERS}, false).x;
      if (craterRule_.y < 1e-3) craters.y = craterFresh(stepTo(x), d, map0.x, spacing);
      craters *= smoothstep(${f(APRON[0])}, ${f(APRON[1])}, R_ * angleOf(length(d.xz), d.y));
    }
    o = uvec4(floatBitsToUint(hs[0]), floatBitsToUint(count > 1 ? hs[1] : hs[0]), floatBitsToUint(craters));
    return;
  }
  for (int i = 0; i < 3; i++) hs[i] += level_();
  float own = hs[0];
  float target = count == 1 ? own : count == 2 ? hs[1] : chordHeight(stepOf(ab), stepOf(ab - e), hs[1], stepOf(ab + e), hs[2]);
  // (Its climate, docs/LAND_UP_CLOSE_PLAN.md phase 1: its warmth brought to the sea's level, its rain; each pixel takes its own warmth by its height. And
  // where it lies.)
  o = uvec4(floatBitsToUint(own), floatBitsToUint(target), keptOf(map0.y + u_land.z * map0.x, map0.z, shape0));
}`;

/**
 * The terrain's vertex shader (glTrial.ts: the far land's fragment shader with it): a quarter of a patch, its vertex placed from the way to its
 * patch's middle (terrain.ts placedOf), so far turned into its parent as the quadtree has it (quadtree.ts morphOf).
 * `field`: the covers' choosing field worked out at its vertices, as its piece's spacing fades it, not in each pixel (the cost cut tried side by
 * side, Play in 3D's ?landtrials: docs/LAND_UP_CLOSE_PLAN.md phase 3; as the atlas would keep it, made once a piece, but for its parent's).
 * `lie`: how its map has it there, for the relief each pixel adds from high up (glLandOnce.ts FS_PACK): read at every pixel it took 6 of the land's 23 ms.
 */
export const TERRAIN_VS = (head: string, climate = false, field = false, lie = false) => `${head}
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
// Which of its volcanoes lie on its piece (fire.ts), a bit each.
flat out int v_fires;
out vec3 v_abk;
flat out vec3 v_along;
// Its climate (pass 0): its warmth at the sea's level, °C, its rain, m a year; where it lies (relief.ts shapeFrom): a valley's floor, a ridge, a
// closed hollow's depth, m (to 64).
out vec2 v_climate;
out vec3 v_shape;
${KEPT_READ_GLSL}
${lie ? `${TURF_GLSL}
uniform mat3 u_toMap;
${MAP_READ_GLSL}` : `${WORLD_GLSL}${ANGLE_GLSL}`}
${climate ? `// Its climate's year (globeMap.ts climate: half its year's swing, °C, what its rain's season adds to its dry edge, m, its driest moment's rain over
// its year's), read aside as its map is (globe.ts climateAt); the way north on the chart at its origin and its latitude's sine (land.ts points.north):
// at its vertices, slow enough (cover.ts, docs/LAND_UP_CLOSE_PLAN.md phases 3 and 4).
${lie ? '' : 'uniform mat3 u_toMap;\n'}uniform samplerCube u_climate;
out vec3 v_k;
out vec3 v_north;
${lie ? '' : ASIDE_GLSL}${NORTH_GLSL}` : ''}
${field ? `// The covers' choosing field at this vertex (cover.ts choiceAt), as its piece's spacing fades it.
${LOOK_GLSL}
${CHOICE_GLSL}
out float v_choice;` : ''}
${lie ? `// How mountainous, how cut into hills and valleys, how high over its sea its map has it.
out vec3 v_lie;` : ''}
${lie ? '' : 'vec3 carried(vec3 v, vec3 a, vec3 b) { return v - (a + b) * dot(a + b, v) / max(1e-5, 1.0 + dot(a, b)) + 2.0 * b * dot(a, v); }'}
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
  int depth = int(a_middle.w) & 63;
  v_fires = int(a_middle.w) >> 6;
  float k = 0.0;
  if (depth > 0) {
    float r = u_range[depth];
    float from = u_start[depth] * r;
    k = clamp((length(a_from.xyz + R_ * off + u_terrain.x * d) - from) / (r - from), 0.0, 1.0);
  }
  k = max(k, 1.0 - a_across.w);
  v_depth = float(depth) - k;
  float h = heightOf(at, k);
  vec4 near = vec4(heightOf(at + ivec2(1, 0), k), heightOf(at - ivec2(1, 0), k), heightOf(at + ivec2(0, 1), k), heightOf(at - ivec2(0, 1), k));
  // (Its quarter's outermost points a hair past its edges, on the land beside it: terrain.ts overlapAt; its grid's step as at its face's middle. So near that
  // its way there is a straight step.)
  vec2 past = step(${f(GRID / 2 - 0.5)}, a_grid) - step(a_grid, vec2(0.5));
  vec2 bend = abs(vec2(near.x + near.y, near.z + near.w) - 2.0 * h);
  past *= min(${f(OVERLAP.most)}, bentBy_ * exp2(-float(depth)) / max(bend.x + bend.y, 1e-6));
  h += abs(past.x) * ((past.x > 0.0 ? near.x : near.y) - h) + abs(past.y) * ((past.y > 0.0 ? near.z : near.w) - h);
  ab += past;
  vec3 by = (past.x * a_along.xyz + past.y * a_across.xyz) / length(a_middle.xyz);
  by -= d * dot(d, by);
  off += by;
  d += by;
  v_abk = vec3(ab, k);
  uvec4 kept_ = texelFetch(u_atlas, at, 0);
  v_climate = climateKept(kept_.ba);
  v_shape = shapeKept(kept_.ba);
${climate ? `  v_k = textureLod(u_climate, asideOf(u_toMap * d), 0.0).xyz;
  vec3 pole_ = poleOf();
  float lat_ = dot(pole_, d);
  vec3 north_ = transpose(u_origin) * carried(pole_ - d * lat_, d, u_origin[1]);
  v_north = vec3(north_.xz / max(length(north_.xz), 1e-6), northBy(lat_));` : ''}
${lie ? `  vec4 wet_;
  vec4 map_ = mapAt(d, wet_);
  v_lie = vec3(map_.w * u_land.y, ruggedAt(d, map_), map_.x);
` : ''}  v_q = a_from.xyz + R_ * off + u_lift;
${field ? `  // (Faded as its piece's maker fades the land, GEOMETRY of its spacing, its parent's as it turns into it.)
  v_choice = choiceAt(v_q, ${f(GEOMETRY)} * R_ * length(a_along.xyz) / length(a_middle.xyz) * (1.0 + k));
` : ''}  // (Where it is on the chart: near the eye from the eye, in small numbers, as exact as the land under it; far off, as the chart has its way.)
  vec3 o_ = transpose(u_origin) * d;
  float r_ = length(o_.xz);
  vec2 chart_ = r_ < 1e-9 ? vec2(0.0) : o_.xz / r_ * angleOf(r_, o_.y) * R_;
  vec2 p = mix(u_eyeAt.xz + (v_q * u_eyeFrame).xz, chart_, smoothstep(2000.0, 4000.0, length(v_q)));
  // (Where it is drawn, its sea's surface: how far under it a coarse piece's points lie (DIPS) is for where its shores run alone, v_at's height. Drawn down
  // there, the deep sea had more air before it than its coasts, from space: paler, 2026-12-12.)
  // (A hollow lower than the sea, further under it than that, as it lies.)
  float dips = ${f(DIPS.by)} * max(0.0, 2.0 * R_ * length(a_along.xyz) / length(a_middle.xyz) - ${f(DIPS.from)});
  vec3 rel = a_from.xyz + R_ * off + (h < u_terrain.y - dips - 0.01 ? h : max(h, u_terrain.y)) * d;
  // (No slope of its own: each pixel has its patch's, at twice its grid's resolution, glLandOnce.ts SLOPES_NORMAL_GLSL.)
  v_out = vec3(0.0, 1.0, 0.0);
  v_at = vec3(p.x, h, p.y);
  v_way = d;
  v_color = vec3(0.0);
  v_rel = rel * u_eyeFrame;
  gl_Position = u_see * vec4(v_rel, 1.0);
}`;
