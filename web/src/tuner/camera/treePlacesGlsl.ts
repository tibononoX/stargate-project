// Where every tree of the planet's woods stands, on the graphics card (treePlaces.ts, where the rule is told and worked out the same, tested: A CHANGE TO ONE IS
// A CHANGE TO THE OTHER; glWoods.ts compareTrees measures the two against each other). A block of the woods' cells in two goes, each writing four whole numbers
// a cell (treePlaces.ts RAW): which cells grow a tree, as their woods' pattern, the land and their cover there have it, and how big (GROWN_FS), a tile at a
// time, its border round it too; then, of those too near one another, the first in their order alone (STANDS_FS).
import { TREE_NAMES, VARIANTS } from '../trees/make.ts';
import { COVER_GLSL, COVERS, FIRS, THIN, WOODED } from './cover.ts';
import { RADIUS } from './globe.ts';
import { HERE_GLSL } from './globeGlsl.ts';
import { LOOK_GLSL, look } from './look.ts';
import { SALTS } from './salts.ts';
import { WOODS } from './land.ts';
import { drawnGlsl } from './drawnLand.ts';
import { BIG_FORMS, EXACT_AT } from './terrain.ts';
import { COLS, LAND_AT_GLSL, NORTH_GLSL } from './terrainGlsl.ts';
import { APART, BLOCK, CELL_ANGLE, CELLS, CLIMB, CROWN, EVERGREEN, GROVES, KINDS_BY, ROUND, SHORE, SIZE_STEP, SIZES, TILE, wayOfCell } from './treePlaces.ts';
import type { V3 } from './globeMap.ts';

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
/** A grown block's side in cells, its border round it. */
export const GROWN_SIDE = BLOCK + 2 * ROUND;
/** A tile's land is read exactly from nine places, so many cells round its middle (terrain.ts exactOf): its border within them. */
export const READ_AT = TILE / 2 + ROUND + 2;
/** The ways to those nine (unit, the map's frame), three rows of three, its middle the fifth. */
export const readAt = (face: number, ti: number, tj: number): V3[] =>
  [-1, 0, 1].flatMap((v) => [-1, 0, 1].map((u) => wayOfCell(face, (ti + 0.5) * TILE + u * READ_AT, (tj + 0.5) * TILE + v * READ_AT)));

/** A cell's own numbers (treePlaces.ts cellHash, drawOf), its face `u_face`. */
const CELL_GLSL = `
uniform int u_face;
uint cellHash(ivec2 c) {
  uint h = (uint(c.x + u_face * ${CELLS}) * 374761393u) ^ (uint(c.y) * 668265263u) ^ (${SALTS.trees}u * 1274126177u);
  h = (h ^ (h >> 13)) * 1103515245u;
  return h ^ (h >> 16);
}
uint drawOf(uint h, uint k) {
  h += k * 2654435769u;
  h = (h ^ (h >> 16)) * 2246822507u;
  h = (h ^ (h >> 13)) * 3266489909u;
  return h ^ (h >> 16);
}`;

const cw = (of: (c: (typeof COVERS)[number]) => number) => COVERS.map((c, i) => (of(c) ? `${f(of(c))} * cw${i}_` : '')).filter(Boolean).join(' + ');
const indexes = (...names: (typeof COVERS)[number][]) => names.map((n) => `top == ${COVERS.indexOf(n)}`).join(' || ');

export const GROWN_FS = `#version 300 es
precision highp float;
precision highp int;
precision highp usampler2DArray;
precision highp sampler2DArray;
precision highp samplerCube;
${HERE_GLSL}
${LAND_AT_GLSL}
${NORTH_GLSL}
${LOOK_GLSL}
${COVER_GLSL}
${CELL_GLSL}
// The first cell of what is written (its border's); the middle cell of the tile being worked out, its face's two ways there and how far along it is
// (treePlaces.ts tileFrame, the gate's land's frame; its middle u_middle); the map's finest level there is.
uniform ivec2 u_first;
uniform ivec2 u_tile;
uniform vec3 u_a;
uniform vec3 u_b;
uniform vec2 u_at;
uniform int u_level;
uniform samplerCube u_climate;
layout(location = 0) out uvec4 o;
// A place e cells from the tile's middle, on the cube, off its middle (treePlaces.ts stepIn).
vec3 stepIn(vec2 e) {
  vec2 t = ${CELL_ANGLE.toPrecision(12)} * e;
  vec2 on = t * (1.0 + u_at * u_at) / (1.0 - u_at * t);
  return on.x * u_a + on.y * u_b;
}
// How much the ground climbs a metre from one place to another (step_: over its way up, d), in a byte (treePlaces.ts climbOf).
uint climbOf(vec3 step_, vec3 d) {
  float up = dot(step_, d);
  return uint(clamp(floor(up / length(step_ - up * d) * ${f(CLIMB.steps)} + 0.5) + ${f(CLIMB.level)}, 0.0, 255.0));
}
void main() {
  o = uvec4(0u);
  ivec2 c = u_first + ivec2(gl_FragCoord.xy);
  if (min(c.x, c.y) < 0 || max(c.x, c.y) >= ${CELLS}) return;
  uint h = cellHash(c);
  uint h0 = drawOf(h, 0u);
  uint h2 = drawOf(h, 2u);
  uint h3 = drawOf(h, 3u);
  uvec2 in_ = uvec2(h0, h0 >> 8) & 255u;
  vec2 e = vec2(c - u_tile) + (vec2(in_) + 0.5) / 256.0;
  // Its woods' pattern there (land.ts woodIn; treePlaces.ts standing).
  vec3 q = stepTo(stepIn(e));
  float wood = woodsAt(q, 0.0, ${WOODS.soft});
  wood *= 2.0 - wood;
  if (float(h2 & 65535u) / 65536.0 >= wood) return;
  // Its foot's height (land.ts heightAt), then its big forms' a cell either way along each of its face's ways (land.ts bigHeight): how the land lies there.
  // (At one call of landAt, in a loop the compiler keeps: terrainGlsl.ts MAKER_FS.)
  float y = 0.0;
  vec3 d = vec3(0.0);
  vec4 map0 = vec4(0.0);
  vec3 shape0 = vec3(0.0);
  vec3 da = vec3(0.0);
  vec3 db = vec3(0.0);
  // (Its heights from its middle's own, level_(), as a piece's are: small numbers.)
  for (int i = 0; i < 5 + u_zero; i++) {
    vec2 by = i == 0 ? vec2(0.0) : i < 3 ? vec2(i == 1 ? 1.0 : -1.0, 0.0) : vec2(0.0, i == 3 ? 1.0 : -1.0);
    vec3 x = stepIn(e + by);
    vec3 d_ = normalize(u_middle + x);
    float y_ = landAt(d_, x, ${f(EXACT_AT[1])} + (e + by) * ${f((EXACT_AT[2] - EXACT_AT[1]) / READ_AT)}, i == 0 ? 0.0 : ${f(BIG_FORMS)}, u_level, 0.0);
    if (i == 0) {
      y = y_ + level_();
      d = d_;
      map0 = lastMap;
      shape0 = lastShape;
    } else {
      vec3 p = (i == 1 || i == 3 ? 1.0 : -1.0) * (stepTo(x) * (1.0 + level_() / R_) + y_ * d_);
      if (i < 3) da += p;
      else db += p;
    }
  }
  if (y < u_land.x + ${f(SHORE)}) return;
  vec3 n = normalize(cross(da, db));
  n *= sign(dot(n, d));
  // Its cover there (land.ts sharesAt, glTrial.ts coversHere): its climate so high, moved by where it lies and how its slope faces.
  vec3 pole = poleOf();
  float lat = dot(pole, d);
  float north = northBy(lat);
  float sunny = -sign(north) * smoothstep(0.05, 0.3, abs(north)) * dot(n, normalize(pole - d * lat));
  vec3 k = textureLod(u_climate, asideOf(u_toMap * d), 0.0).xyz;
  float lapse = u_land.z;
  vec2 sr = shiftedBy(map0.y + lapse * (map0.x + u_land.x) + k.x - lapse * y, map0.z, shape0.x, shape0.y, shape0.z, sunny);
  float warm = sr.x - k.x;
  float wets = sr.y / max(0.02, 0.02 * warm + k.y);
  float growing = growingWarmth(warm, k.x);
  float field = choiceAt(q, 0.0);
  coverWeights(sr.x, warm, warm - k.x, wets, growing, dryOf(sr.y, k.z), 0.0, field, 0.0);
  // How many of its trees grow there, how big (land.ts woodedAt): none on rock too steep for soil.
  float grown = grownIn(growing, 0.0, wets, field);
  float share = (${cw((c) => WOODED[c])}) * (1.0 - smoothstep(-0.01, 0.01, steepOver(dot(n, d), y))) * mix(${f(THIN.fewest)}, 1.0, grown);
  if (float(h2 >> 16) / 65536.0 >= share) return;
  int top = 0;
  float most = cw0_;
${COVERS.slice(1).map((_, j) => `  if (cw${j + 1}_ > most) { most = cw${j + 1}_; top = ${j + 1}; }`).join('\n')}
  float some = ${indexes('taiga')} ? 1.0 : ${indexes('jungle', 'savanna')} ? 0.0 : clamp(firShare(warm, field) + ${f(FIRS.grove)} * (0.5 - ${look('groves', 'q')}), ${FIRS.few}, ${1 - FIRS.few});
  bool firs = float(h3 & 255u) / 256.0 < some;
  float other = float((h3 >> 8) & 255u) / 256.0;
  uint kind = firs ? 0u : other < ${KINDS_BY.oaks} ? 1u : other < ${KINDS_BY.beeches} ? 2u : 3u;
  float size = (${SIZES[0]} + ${SIZES[1]} * float((h0 >> 16) & 255u) / 255.0) * mix(${f(THIN.smallest)}, 1.0, grown);
  uvec2 at = (uvec2(c & ${BLOCK - 1}) << 8) | in_;
  // (Whose leaves it has; by the equator, either half's seasons by its own chance.)
  uint groves = ${GROVES.slice(1).map((c, i) => `top == ${COVERS.indexOf(c)} ? ${i + 1}u : `).join('')}0u;
  uint south = float((h3 >> 16) & 255u) / 256.0 >= smoothstep(-0.05, 0.05, north) ? 1u : 0u;
  o = uvec4(at.x | (at.y << 16), floatBitsToUint(y), uint(floor(size / ${SIZE_STEP} + 0.5)) | ((kind * ${VARIANTS}u + (((h0 >> 24) * ${VARIANTS}u) >> 8)) << 8) | (groves << 12) | (south << 14), 1u | (climbOf(da, d) << 8) | (climbOf(db, d) << 16) | (uint(255.0 * wood * share + 0.5) << 24));
}`;

export const STANDS_FS = `#version 300 es
precision highp float;
precision highp int;
precision highp usampler2D;
${CELL_GLSL}
// What grows there (GROWN_FS), its border round it; its first cell; how far apart two places so many cells apart are, round the tile (treePlaces.ts metricOf).
uniform usampler2D u_grown;
uniform ivec2 u_first;
uniform vec3 u_metric;
uniform highp int u_zero;
layout(location = 0) out uvec4 o;
const float CROWNS[${TREE_NAMES.length}] = float[${TREE_NAMES.length}](${TREE_NAMES.map((n) => f(CROWN[n])).join(', ')});
float reachOf(uint t) { return CROWNS[int(((t >> 8) & 15u) / ${VARIANTS}u)] * float(t & 255u) * ${SIZE_STEP}; }
vec2 placeIn(uint t) { return vec2(t & 255u, (t >> 16) & 255u) / 256.0; }
void main() {
  ivec2 t = ivec2(gl_FragCoord.xy) + ${ROUND};
  uvec4 c = texelFetch(u_grown, t, 0);
  o = c;
  if (c.w == 0u) return;
  uint order = drawOf(cellHash(u_first + t), 1u);
  float reach = reachOf(c.z);
  vec2 at = placeIn(c.x);
  for (int k = 0; k < ${(2 * ROUND + 1) ** 2} + u_zero; k++) {
    ivec2 by = ivec2(k % ${2 * ROUND + 1}, k / ${2 * ROUND + 1}) - ${ROUND};
    uvec4 n = texelFetch(u_grown, t + by, 0);
    // (Only those that come before it: never itself.)
    if (n.w == 0u || drawOf(cellHash(u_first + t + by), 1u) >= order) continue;
    vec2 e = vec2(by) + placeIn(n.x) - at;
    float least = ${APART} * (reach + reachOf(n.z));
    if (dot(e * e, u_metric.xz) + 2.0 * u_metric.y * e.x * e.y < least * least) {
      o = uvec4(0u);
      break;
    }
  }
}`;

/**
 * The same as it is seen: far off on the land as it is drawn there (drawnLand.ts), whose crests are lower than they are and whose valleys are higher: wholly
 * from where the pieces looked up begin (1.2 km as it comes, nearer where the land is drawn in detail less far: glTerrain.ts `share`, the presets' K), from half
 * as far on. After TREE_OF_GLSL; u_level: the eye's own ground, m over the gate's.
 */
export const TREE_SEEN_GLSL = `
${drawnGlsl(COLS)}
uniform float u_level;
vec3 treeSeen(uvec3 t) {
  vec3 at = treeAt(t);
  vec2 by = at.xz - u_eyeAt.xz;
  float off2 = dot(by, by);
  float from = u_range[u_windowDepth];
  if (off2 < 0.25 * from * from) return at;
  float fall = off2 / ${f(2 * RADIUS)};
  float own = at.y + fall;
  float off = length(vec3(by, u_level - fall - u_eyeAt.y));
  at.y = mix(own, drawnAt(treeAcross(t), off, own), smoothstep(0.5 * from, from, sqrt(off2))) - fall;
  return at;
}`;
/**
 * A kept tree where it stands on the chart, and what is its own (treePlaces.ts Trees): `a_tree`'s three numbers, its block's `u_block` (chartFit's twelve numbers,
 * then its lowest foot, its feet's range, how much of it is there yet). After u_eyeAt.
 */
export const TREE_OF_GLSL = `
uniform vec4 u_block[4];
vec2 treeAcross(uvec3 t) { return (vec2(t.x & 65535u, t.x >> 16) + 0.5) / 32768.0 - 1.0; }
vec3 treeAt(uvec3 t) {
  vec2 p = treeAcross(t);
  vec2 at = u_block[0].xy + u_block[0].zw * p.x + u_block[1].xy * p.y + u_block[1].zw * p.x * p.x + u_block[2].xy * p.x * p.y + u_block[2].zw * p.y * p.y;
  // (It falls away under the level as the planet rounds: 8 m at 10 km on one like the Earth.)
  vec2 off = at - u_eyeAt.xz;
  return vec3(at.x, u_block[3].x + u_block[3].y * float(t.y & 65535u) / 65535.0 - dot(off, off) / ${f(2 * RADIUS)}, at.y);
}
float treeSize(uvec3 t) { return float((t.y >> 16) & 255u) * ${SIZE_STEP}; }
int treeKind(uvec3 t) { return int((t.y >> 24) & 15u); }
// Whose leaves it has now (forest.ts leavesNow): a fir its own all year (treePlaces.ts leavesOf).
uniform vec3 u_leaves[${EVERGREEN + 1}];
vec3 treeLeaves(uvec3 t) { return u_leaves[treeKind(t) < ${VARIANTS} ? ${EVERGREEN} : int((t.y >> 28) & 7u)]; }
// How thick its wood is round it, 0 to 1.
float treeThick(uvec3 t) { return float((t.z >> 16) & 255u) / 255.0; }
// Its ground's way up there, its big forms' (treePlaces.ts lieOn).
vec3 treeGround(uvec3 t) {
  vec2 c = (vec2(t.z & 255u, (t.z >> 8) & 255u) - ${f(CLIMB.level)}) / ${f(CLIMB.steps)};
  vec2 s = normalize(u_block[0].zw);
  vec2 w = normalize(u_block[1].xy);
  float k = s.x * w.y - s.y * w.x;
  return normalize(vec3(c.y * s.y - c.x * w.y, k, c.x * w.x - c.y * s.x) * sign(k));
}
// Its turn, radians, how light it is, and a chance of its own (treePlaces.ts turnOf).
vec3 treeTurn(uvec3 t) {
  uint h = t.x + 2654435769u;
  h = (h ^ (h >> 16)) * 2246822507u;
  h = (h ^ (h >> 13)) * 3266489909u;
  h = h ^ (h >> 16);
  return vec3(float(h & 1023u) / 1024.0 * 6.2831853, 0.82 + 0.34 * float((h >> 10) & 1023u) / 1023.0, float(h >> 20) / 4096.0);
}`;
