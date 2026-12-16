// Where every tree of the planet's woods stands, on the graphics card (treePlaces.ts, where the rule is told and worked out the same, tested: A CHANGE TO ONE IS
// A CHANGE TO THE OTHER; glWoods.ts compareTrees measures the two against each other). A block of the woods' cells in two goes, each writing four whole numbers
// a cell (treePlaces.ts RAW): which cells grow a tree, as their woods' pattern, the land and their cover there have it, and how big (GROWN_FS), a tile at a
// time, its border round it too; then, of those too near one another, the first in their order alone (STANDS_FS).
// What lies and grows among them too (thingPlaces.ts, the same: glThings.ts compareThings): GROWN_FS's other two ways, `u_what` (one program: the land's rule in it
// is most of what it takes to compile), then LIES_FS for the big ones, clear of the trees and of one another.
import { LAVA_TREES, SPRING_TREES } from './fire.ts';
import { ANCIENT, DEAD, HALF, RELIC, YOUNG } from '../trees/ageing.ts';
import { APART_ON, BORDER, CROWN_AT_GLSL, DRAWS, KINDS_IN_JUNGLE, LOW_ROUND, LOWER, ORDER_GLSL, ROOF_ROUND, ROOM, STANDS_GLSL, UNDER_ROUND, WAYS } from './treeStands.ts';
import { FORM_BITS } from './forms.ts';
import { ASH_SNAGS, CACTI, COVER_GLSL, FIRED_GLSL, COVERS, FIRE, FIRS, GRASSY, MOOR, ROSETTES, THIN, WOODED, type Cover } from './cover.ts';
import { BARE_UNDER } from './biomes.ts';
import { ofCoverGlsl } from './cover.ts';
import { HERE_GLSL } from './globeGlsl.ts';
import { LOOK_GLSL, look } from './look.ts';
import { SALTS } from './salts.ts';
import { WOODS } from './land.ts';
import { drawnGlsl } from './drawnLand.ts';
import { across, GRID, LEAF } from './quadtree.ts';
import { WORN } from '../rocks/make.ts';
import { BREAKS, CUSHIONS, DRY, FIELDS, FINE, IN_PLACE, LICHEN, LIES, OFTEN, ON_STONE, PATCHES_OF, ROCKY, ROOMS, SHADED, SHOWS, SHRUBS, SIZE_STEPS, SIZED, SLOPES, SOIL, TREE_ROOM, WARMTH } from './thingPlaces.ts';
import { isPlant, KINDS, type Kind } from './things.ts';
import { BIG_FORMS, EXACT_AT } from './terrain.ts';
import { COLS, LAND_AT_GLSL, NORTH_GLSL } from './terrainGlsl.ts';
import { BLOCK, GIANT, BURNS, HEIGHTS, MOUNDS, ONE_KIND, BROAD_BY, CLIMB, CONIFER_BY, CONIFER_KIND, AGED, LONG_DEAD, EVERGREEN_BY, HEATH_BY, MED_BY, RAINFOREST_BY, CLOUD_BY, FOREST_KINDS, GROVE_BITS, GROVES, JUNGLE_BY, MILD, TROPICAL, KINDS_BY, LEAVES_AT, POOL_BITS, ROUND, SAVANNA_BY, SHORE, SIZE_STEP, SIZES, TAIGA_FIRS, TILE, wayOfCell, WET_BY, WILLOW } from './treePlaces.ts';
import type { V3 } from './globeMap.ts';
import { WORLD_GLSL } from './worldGlsl.ts';

import { BARRED, CLEAR, RIM, RIVER_TOLD } from './nearWater.ts';
import { NO_WATER_BY, SALTED, TIDE, WET_COVERS, WET_STANDS_GLSL } from './wetGround.ts';
const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
/** A grown block's side in cells, its border round it: what lies there; its trees, theirs (treeStands.ts BORDER); its roof's, what the lower storey looks at round it. */
export const GROWN_SIDE = BLOCK + 2 * ROUND;
export const TREES_SIDE = BLOCK + 2 * BORDER;
export const ROOF_SIDE = BLOCK + 2 * UNDER_ROUND;
/** A tile's land is read exactly from nine places, so many cells round its middle (terrain.ts exactOf): its border within them. */
export const READ_AT = TILE / 2 + BORDER + 2;
/** The ways to those nine (unit, the map's frame), three rows of three, its middle the fifth (`fine`: a tile of cells so many times narrower, read as far round it). */
export const readAt = (face: number, ti: number, tj: number, fine = 1): V3[] =>
  [-1, 0, 1].flatMap((v) => [-1, 0, 1].map((u) => wayOfCell(face, ((ti + 0.5) * TILE) / fine + u * READ_AT, ((tj + 0.5) * TILE) / fine + v * READ_AT)));
/** How many squares of the finest land a face's side has (land.ts groundAt): what lies on it stands on their triangles. */
export const LEAF_WHOLE = GRID * across(LEAF);
/** Where a tile's middle is among them, along its face's two ways: how far into its square (treePlaces.ts TileFrame `at`). */
export const inLeaf = (at: readonly [number, number]): [number, number] => at.map((a) => (((a + 1) / 2) * LEAF_WHOLE) % 1) as [number, number];

/** A cell's own numbers (treePlaces.ts cellHash, drawOf), its face `u_face`. */
const CELL_GLSL = `${WORLD_GLSL}
uniform int u_face;
uint cellHash(ivec2 c) {
  uint h = (uint(c.x + u_face * cells_) * 374761393u) ^ (uint(c.y) * 668265263u) ^ (${SALTS.trees}u * 1274126177u);
  h = (h ^ (h >> 13)) * 1103515245u;
  return h ^ (h >> 16);
}
uint drawOf(uint h, uint k) {
  h += k * 2654435769u;
  h = (h ^ (h >> 16)) * 2246822507u;
  h = (h ^ (h >> 13)) * 3266489909u;
  return h ^ (h >> 16);
}`;

/** Which kinds are which, by their numbers (things.ts KINDS). */
const is = (...kinds: Kind[]) => kinds.map((k) => `kind == ${KINDS.indexOf(k)}`).join(' || ');
const kn = (k: Kind) => KINDS.indexOf(k);
/**
 * GLSL: what lies and grows among the trees (thingPlaces.ts mayBe, keptAt, sizeIn: the same, its numbers from there), for GROWN_FS. A cell's own number there; a
 * kind's, -1 none.
 */
const THINGS_GLSL = `${WORLD_GLSL}
uint thingHash(ivec2 c) {
  uint h = (uint(c.x + u_face * fineCells_) * 374761393u) ^ (uint(c.y) * 668265263u) ^ ((u_what == 1 ? ${SALTS.things}u : ${SALTS.smalls}u) * 1274126177u);
  h = (h ^ (h >> 13)) * 1103515245u;
  return h ^ (h >> 16);
}
${ofCoverGlsl('rockyOf', ROCKY)}
${ofCoverGlsl('soilOf_', SOIL)}
${ofCoverGlsl('grassOf_', GRASSY)}
${ofCoverGlsl('woodedOf_', WOODED)}
${ofCoverGlsl('shrubsOf_', SHRUBS)}
${ofCoverGlsl('lichenOf_', LICHEN)}
${ofCoverGlsl('stoneOf_', Object.fromEntries(COVERS.map((c) => [c, ON_STONE[c] ?? 0])) as Record<Cover, number>)}
// Taken off a chance as often as a kind may lie there: whether it is that one's.
bool takes(inout float u, float often) { u -= often * u_area; return u < 0.0; }
float drift_(float a, float b) { return 0.04 + smoothstep(0.52, 0.74, 0.7 * a + 0.3 * b); }
// Its way out of the planet where a thing may be (its relief's point q's): its fresh craters' blocks there (relief.ts craterBlocks).
vec3 thingUp_ = vec3(0.0, 1.0, 0.0);
int mayBe(vec3 q, float wood, float u, float shape) {
  // (Stony as its pattern says, or as strewn with the blocks a fresh crater threw: thingPlaces.ts mayBe.)
  float stony = craterRule_.x > 0.0 ? max(${look('stony', 'q')}, craterBlocks(q, thingUp_)) : ${look('stony', 'q')};
  if (u_what == 1) {
    float field = ${f(FIELDS.few)} + ${f(FIELDS.many)} * smoothstep(${f(FIELDS.from)}, ${f(FIELDS.to)}, 0.5 * ${look('rough', 'q')} + 0.5 * ${look('rough2', 'q')});
    float s = max(0.0, stony);
    if (takes(u, ${f(OFTEN.rock * SLOPES.steep)} * min(1.0, s * s / 0.9) * field)) return ${kn('rock')};
    if (takes(u, ${f(OFTEN.stump)} * wood)) return ${kn('stump')};
    if (takes(u, ${f(OFTEN.tipMound)} * wood)) return ${kn('tipMound')};
    return takes(u, ${f(OFTEN.bush)}) ? ${kn('bush')} : -1;
  }
  if (takes(u, ${f(OFTEN.stone)} * (0.16 + 0.8 * smoothstep(0.5, 0.75, stony)))) return ${kn('stone')};
  if (takes(u, ${f(OFTEN.berry)} * smoothstep(0.7, 0.3, ${look('tufts', 'q')}))) return ${kn('berry')};
  if (takes(u, ${f(OFTEN.lichen)} * smoothstep(0.45, 0.65, ${look('dry', 'q')}))) return ${kn('lichen')};
  if (takes(u, ${f(OFTEN.cushion)} * (0.2 + 0.8 * smoothstep(0.5, 0.75, stony)))) return ${kn('cushion')};
  if (takes(u, ${f(OFTEN.fern)} * wood * smoothstep(0.42, 0.62, ${look('ferns', 'q')}))) return ${kn('fern')};
  if (takes(u, ${f(OFTEN.mushroom)} * (0.12 + 0.6 * wood * smoothstep(0.5, 0.7, ${look('floor', 'q')})))) return ${kn('mushroom')};
  if (takes(u, ${f(OFTEN.yellow)} * drift_(${look('drift', 'q')}, ${look('ragged2', 'q')}))) return ${kn('yellow')};
  if (takes(u, ${f(OFTEN.orange)} * drift_(${look('drift2', 'q')}, ${look('ragged3', 'q')}))) return ${kn('orange')};
  if (takes(u, ${f(OFTEN.white)} * drift_(${look('drift3', 'q')}, ${look('ragged4', 'q')}))) return ${kn('white')};
  if (takes(u, ${f(OFTEN.spike)} * drift_(${look('drift2', 'q')}, ${look('ragged4', 'q')}))) return ${kn('spike')};
  return takes(u, ${f(OFTEN.tuft)} * smoothstep(0.42, 0.66, ${look('tufts', 'q')})) ? ${kn('tuft')} : -1;
}
// How many of an evergreen forest's trees are gums, by its rain over its dry edge (cover.ts gumsBy): its dry side's bracken and tussocks too.
float gumsBy(float wets) { return 1.0 - smoothstep(${EVERGREEN_BY.dry.map(f).join(', ')}, wets); }
// A cover's own in a bush's or a tuft's place (thingPlaces.ts ofCover: the same).
int ofCover(int kind, int cover, float k) {
  if (kind == ${kn('tuft')} && (cover == ${COVERS.indexOf('tundra')} || cover == ${COVERS.indexOf('tussock moor')}) && k >= ${f(1 - IN_PLACE.hummock)}) return ${kn('hummock')};
  if (kind == ${kn('bush')} && cover == ${COVERS.indexOf('savanna')}) return k < ${f(IN_PLACE.thorn)} ? ${kn('thorn')} : kind;
  if (kind == ${kn('bush')} && cover == ${COVERS.indexOf('desert')}) return ${kn('greyShrub')};
  if (kind == ${kn('bush')} && cover == ${COVERS.indexOf('jungle')}) return k < 0.5 ? ${kn('paddle')} : ${kn('heart')};
  if (kind == ${kn('bush')} && cover == ${COVERS.indexOf('beach')}) return ${kn('drift')};
  if (kind == ${kn('tuft')} && (cover == ${COVERS.indexOf('desert')} || cover == ${COVERS.indexOf('beach')} || cover == ${COVERS.indexOf('cold desert')} || cover == ${COVERS.indexOf('tussock moor')} || (cover == ${COVERS.indexOf('savanna')} && k < ${f(IN_PLACE.tussock)}))) return ${kn('tussock')};
  if (kind == ${kn('tuft')} && cover == ${COVERS.indexOf('tundra')}) return k < ${f(IN_PLACE.cotton)} ? ${kn('cotton')} : ${kn('tussock')};
  if (kind == ${kn('tuft')} && cover == ${COVERS.indexOf('steppe')} && k < ${f(IN_PLACE.feather)}) return ${kn('feather')};
  if (kind == ${kn('bush')} && cover == ${COVERS.indexOf('cold desert')}) return ${kn('greyShrub')};
  if (cover == ${COVERS.indexOf('evergreen forest')}) return kind == ${kn('bush')} && k < ${f(IN_PLACE.bracken)} ? ${kn('bracken')} : kind == ${kn('tuft')} && k < ${f(IN_PLACE.tussock)} ? ${kn('tussock')} : kind;
  if (cover == ${COVERS.indexOf('temperate rainforest')} && kind == ${kn('tuft')} && k < ${f(IN_PLACE.ferns)}) return ${kn('fern')};
  if (cover == ${COVERS.indexOf('heath and moor')}) return kind == ${kn('tuft')} && k < ${f(IN_PLACE.heather)} ? ${kn('heather')} : kind == ${kn('bush')} ? (k < ${f(IN_PLACE.gorse)} ? ${kn('gorse')} : k < ${f(2 * IN_PLACE.gorse)} ? ${kn('bracken')} : kind) : kind;
  if (cover == ${COVERS.indexOf('old lava')}) return kind == ${kn('tuft')} ? (k < ${f(IN_PLACE.lavaFerns)} ? ${kn('fern')} : ${kn('tussock')}) : kind;
  if (cover == ${COVERS.indexOf('mediterranean')}) return kind == ${kn('bush')} && k < ${f(IN_PLACE.cistus)} ? ${kn('greyShrub')} : kind == ${kn('tuft')} ? (k < ${f(IN_PLACE.lavender)} ? ${kn('heather')} : k < ${f(2 * IN_PLACE.lavender)} ? ${kn('tussock')} : kind) : kind;
  return kind;
}
float keptAt(int kind, vec3 q, float wooded, float trees, float grows, float steep, float big, int cover, float summer, float rock, float wets, float near, float clump) {
  if (kit_.y > 0.5 && (${is(...KINDS.filter(isPlant))})) return 0.0;
  if (${is('rock', 'stone')}) {
    float held = rockyOf(cover) * (1.0 - smoothstep(${f(SLOPES.none[0])}, ${f(SLOPES.none[1])}, steep));
    return ${is('stone')} ? min(1.0, held) : min(1.0, held * mix(${f(SLOPES.flat)}, ${f(SLOPES.steep)}, smoothstep(${f(SLOPES.from)}, ${f(SLOPES.to)}, big)) / ${f(SLOPES.steep)});
  }
  bool evergreen_ = cover == ${COVERS.indexOf('evergreen forest')};
  if (${is('fern')}) return woodedOf_(cover) > 0.0 ? trees * (evergreen_ ? 1.0 - gumsBy(wets) : 1.0) : 0.0;
  if (${is('stump', 'mushroom')}) return woodedOf_(cover) > 0.0 ? trees : 0.0;
  if (${is('tipMound')}) return cover == ${COVERS.indexOf('woods')} || cover == ${COVERS.indexOf('taiga')} || cover == ${COVERS.indexOf('jungle')} || evergreen_ || cover == ${COVERS.indexOf('temperate rainforest')} ? trees : 0.0;
  if (${is('hummock')}) return cover == ${COVERS.indexOf('tundra')} || cover == ${COVERS.indexOf('tussock moor')} ? 1.0 - rock : 0.0;
  if (${is('berry')}) return shrubsOf_(cover) * grows;
  float stone_ = stoneOf_(cover);
  if (${is('lichen')}) return lichenOf_(cover) * (stone_ > 0.0 ? 1.0 - kit_.y : 1.0 - rock) * (1.0 - wooded) * (1.0 - wooded);
  if (${is('cushion')}) return (stone_ > 0.0 ? stone_ * (1.0 - kit_.y) : grassOf_(cover) * (1.0 - rock)) * smoothstep(${f(CUSHIONS[0])}, ${f(CUSHIONS[1])}, summer);
  bool savanna_ = cover == ${COVERS.indexOf('savanna')}, desert_ = cover == ${COVERS.indexOf('desert')};
  if (${is('thorn')}) return savanna_ ? 0.4 * (1.0 - 0.6 * smoothstep(${SAVANNA_BY.wet.map(f).join(', ')}, wets)) * (1.0 - rock) * clump * (near < ${f(MOUNDS.thicket)} && (forms_ & ${FORM_BITS.thickets}) != 0 ? ${f(MOUNDS.more)} : 1.0) : 0.0;
  if (${is('mound')}) return savanna_ ? 1.0 - rock : 0.0;
  if (${is('paddle', 'heart')}) return cover == ${COVERS.indexOf('jungle')} ? (1.0 - wooded) * (1.0 - wooded) * (1.0 - rock) : 0.0;
  bool med_ = cover == ${COVERS.indexOf('mediterranean')};
  if (${is('greyShrub')}) return (desert_ ? 0.4 * (0.3 + 0.7 * smoothstep(0.02, 0.3, wets)) : cover == ${COVERS.indexOf('cold desert')} ? 0.8 : med_ ? 0.6 : 0.0) * (1.0 - rock);
  bool heath_ = cover == ${COVERS.indexOf('heath and moor')};
  if (${is('heather')}) return med_ || heath_ ? (1.0 - rock) * (1.0 - wooded) : 0.0;
  if (${is('tussock')}) return (savanna_ || cover == ${COVERS.indexOf('tussock moor')} ? 1.0 : evergreen_ ? gumsBy(wets) : med_ ? 0.7 : cover == ${COVERS.indexOf('old lava')} ? 0.6 : cover == ${COVERS.indexOf('beach')} ? 0.5 * (1.0 - kit_.y) : cover == ${COVERS.indexOf('tundra')} ? 0.6 : cover == ${COVERS.indexOf('cold desert')} ? 0.7 : desert_ && (forms_ & ${FORM_BITS.cactus}) == 0 ? 0.6 : 0.0) * (1.0 - rock);
  if (${is('glasswort')}) return 1.0 - rock;
  if (${is('drift')}) return cover == ${COVERS.indexOf('beach')} ? 0.15 * (1.0 - kit_.y) : 0.0;
  float soil = grows * soilOf_(cover);
  float patches_ = mix(${f(PATCHES_OF.few)}, ${f(PATCHES_OF.many)}, smoothstep(${f(PATCHES_OF.from)}, ${f(PATCHES_OF.to)}, ${look('groves', 'q')}));
  if (${is('gorse')}) return heath_ ? soil * patches_ : 0.0;
  if (${is('bracken')} && heath_) return soil * patches_;
  if (${is('bracken')}) return evergreen_ ? gumsBy(wets) * soil * mix(${f(PATCHES_OF.few)}, ${f(PATCHES_OF.many)}, smoothstep(${f(PATCHES_OF.from)}, ${f(PATCHES_OF.to)}, ${look('groves', 'q')})) : 0.0;
  if (${is('bush')}) return soil * mix(${f(PATCHES_OF.few)}, ${f(PATCHES_OF.many)}, smoothstep(${f(PATCHES_OF.from)}, ${f(PATCHES_OF.to)}, ${look('groves', 'q')})) * (${f(PATCHES_OF.open)} + ${f(PATCHES_OF.wooded)} * wooded) * (med_ ? ${f(IN_PLACE.maquis)} : 1.0);
  return grassOf_(cover) * soil * (1.0 - (${is('tuft', 'cotton', 'feather')} ? ${f(SHADED.tuft)} : ${f(SHADED.flower)}) * wooded);
}
float sizeIn(int kind, float r, float grows) {
  if (${is('rock')}) return (1.9 * r * r * r + 2.2 * pow(r, 16.0)) / ${f(SIZED.rock[1])};
  return ${is('bush')} ? (0.5 + 0.8 * r) * (0.6 + 0.4 * grows) - ${f(SIZED.bush[0])} : r;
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
${FIRED_GLSL}
${CELL_GLSL}
// The first cell of what is written (its border's); the middle cell of the tile being worked out, its face's two ways there and how far along it is
// (treePlaces.ts tileFrame, the gate's land's frame; its middle u_middle); the map's finest level there is.
uniform ivec2 u_first;
uniform ivec2 u_tile;
uniform vec3 u_a;
uniform vec3 u_b;
uniform vec2 u_at;
uniform int u_level;
// What is worked out: 0 the trees; 1 what lies big among them, in their own cells; 2 what is small, in cells ${FINE} times narrower (thingPlaces.ts). A cell's side in
// the trees' cells; how many a face's side has; its area there, m²; where the tile's middle is in its square of the finest land (inLeaf).
uniform int u_what;
uniform float u_side;
uniform int u_cells;
uniform float u_area;
uniform vec2 u_inLeaf;
layout(location = 0) out uvec4 o;
// A place e cells from the tile's middle, on the cube's plane, off its middle (treePlaces.ts stepIn); and back.
vec2 onPlane(vec2 e) {
  vec2 t = cellAngle_ * e;
  return t * (1.0 + u_at * u_at) / (1.0 - u_at * t);
}
vec2 offPlane(vec2 on) { return on / (1.0 + u_at * u_at + u_at * on) * perAngle_; }
vec3 stepIn(vec2 e) {
  vec2 on = onPlane(e);
  return on.x * u_a + on.y * u_b;
}
${THINGS_GLSL}
${STANDS_GLSL}
${ofCoverGlsl('apartOf_', Object.fromEntries(COVERS.map((c) => [c, APART_ON.includes(c) ? 1 : 0])) as Record<Cover, number>)}
${WET_STANDS_GLSL((c) => COVERS.indexOf(c), (k) => kn(k))}
// Which of wet ground's trees (treePlaces.ts wetTreeOf: the same).
uint wetTreeOf(int cover, float k, float warm, float winter) {
  if (cover == ${COVERS.indexOf('mangrove')}) return 30u;
  if (cover == ${COVERS.indexOf('bog')}) return (forms_ & ${FORM_BITS.pine}) != 0 ? 5u : 0u;
  if (cover == ${COVERS.indexOf('marsh')}) return k < ${f(WET_BY.willows)} ? 27u : warm > ${f(WET_BY.alders)} && (forms_ & ${FORM_BITS.beech}) != 0 ? 2u : 3u;
  bool swamp = cover == ${COVERS.indexOf('swamp forest')};
  float hot = swamp ? smoothstep(${WET_BY.tropics.map(f).join(', ')}, winter) : smoothstep(${WET_BY.hot.map(f).join(', ')}, warm);
  if (k < hot) return k / hot < (swamp ? ${f(WET_BY.roof)} : ${f(WET_BY.palms)}) ? (swamp ? 13u : 15u) : (swamp ? 15u : 9u);
  return swamp ? 29u : (k - hot) / (1.0 - hot) < ${f(WET_BY.poplars)} ? 28u : 27u;
}
// A savanna's termite mounds (treePlaces.ts moundOf, moundNear: the same): a square's, in 256ths of a cell; how far the nearest is from a place so far (f)
// in cell c, in cells.
ivec2 moundOf_(ivec2 m) {
  uint d = drawOf(cellHash(m), 7u);
  return m * ${MOUNDS.every * 256} + ${MOUNDS.edge} + ivec2((int(d & 255u) * ${MOUNDS.span}) >> 8, (int((d >> 8) & 255u) * ${MOUNDS.span}) >> 8);
}
float moundNear_(ivec2 c, vec2 f) {
  ivec2 m = c / ${MOUNDS.every};
  float near = 1e9;
  for (int k = 0; k < 9 + u_zero; k++) near = min(near, length(vec2(moundOf_(m + ivec2(k % 3 - 1, k / 3 - 1)) - c * 256) / 256.0 - f));
  return near;
}
// A savanna's trees and shrubs on the same small clumps (treePlaces.ts clumpOf).
float clumpOf_(vec3 q) { return 0.3 + 1.4 * smoothstep(0.4, 0.6, ${look('earth', 'q')}); }
// Which conifer it is (treePlaces.ts coniferOf: the same): dwarf pines where the woods thin out in the cold, larches where winters are coldest, pines
// on dry ground, spruces else.
float below_(vec2 e, float v) { return 1.0 - smoothstep(e.x, e.y, v); }
uint coniferOf(float k, float warm, float wets, float grown) {
  float dwarf = warm < ${f(CONIFER_BY.dwarfUnder)} ? below_(vec2(${CONIFER_BY.dwarf.map(f).join(', ')}), grown) : 0.0;
  float larch = (forms_ & ${FORM_BITS.larch}) != 0 ? below_(vec2(${CONIFER_BY.larch.map(f).join(', ')}), warm) : 0.0;
  float pine = (forms_ & ${FORM_BITS.pine}) != 0 ? below_(vec2(${CONIFER_BY.pine.map(f).join(', ')}), wets) : 0.0;
  if (k < dwarf) return 6u;
  if (k < dwarf + (1.0 - dwarf) * larch) return 4u;
  if (k < dwarf + (1.0 - dwarf) * (larch + (1.0 - larch) * pine)) return 5u;
  return 0u;
}
// Which of a savanna's trees (treePlaces.ts savannaOf: the same): thorns in its dry half, bush trees in its wet, a baobab where its world has them.
uint savannaOf(float k, float wets) {
  float wet = smoothstep(${SAVANNA_BY.wet.map(f).join(', ')}, wets);
  float baobab = (forms_ & ${FORM_BITS.baobab}) != 0 ? ${f(SAVANNA_BY.baobab)} * (1.0 - wet) : 0.0;
  if (k < baobab) return 11u;
  return (k - baobab) / (1.0 - baobab) < ${f(SAVANNA_BY.dry)} + ${f(SAVANNA_BY.wetter - SAVANNA_BY.dry)} * wet ? 9u : 10u;
}
// Which of a jungle's trees (treePlaces.ts jungleOf: the same): a cloud forest's, a monsoon forest's, the lowland's; a giant now and then.
uint jungleOf(float u, float giant, float warm, float wets) {
  float cloud = below_(vec2(${JUNGLE_BY.cloud.map(f).join(', ')}), warm);
  float monsoon = below_(vec2(${JUNGLE_BY.monsoon.map(f).join(', ')}), wets) * (1.0 - cloud);
  if (giant < ${f(JUNGLE_BY.giants)} * (1.0 - cloud)) return 14u;
  if (u < cloud) return u / cloud < 0.8 ? 17u : 16u;
  if (u < cloud + monsoon) {
    float k = (u - cloud) / monsoon;
    return k < 0.7 ? 13u : k < 0.8 ? 15u : 18u;
  }
  float k = (u - cloud - monsoon) / max(1e-6, 1.0 - cloud - monsoon);
  return k < 0.6 ? 13u : k < 0.9 ? 15u : 16u;
}
// Which of an evergreen forest's trees (treePlaces.ts evergreenOf: the same), by how much its place is a valley's floor.
uint evergreenOf(float k, float wets, float floor_) {
  float gums = gumsBy(wets);
  float ferns = ${f(EVERGREEN_BY.ferns)} * smoothstep(${EVERGREEN_BY.gully.map(f).join(', ')}, floor_) * (1.0 - gums);
  if (k < ferns) return 16u;
  return (k - ferns) / (1.0 - ferns) < gums ? 21u : 20u;
}
// Which of a mediterranean's trees (treePlaces.ts mediterraneanOf: the same), by how much its place is a valley's floor and a ridge, how high over its sea.
uint mediterraneanOf(float k, float floor_, float ridge, float above) {
  if (k < ${f(MED_BY.cypress)}) return 24u;
  float r = (k - ${f(MED_BY.cypress)}) / ${f(1 - MED_BY.cypress)};
  float pines = ${f(MED_BY.pines[0])} + ${f(MED_BY.pines[1] - MED_BY.pines[0])} * below_(vec2(${MED_BY.coast.map(f).join(', ')}), above);
  if (r < pines) return 23u;
  float holm = clamp(${f(MED_BY.holm)} + ${f(MED_BY.lies)} * (floor_ - ridge), 0.0, 1.0);
  return (r - pines) / (1.0 - pines) < holm ? 20u : 22u;
}
// A taiga's patch of one age by its last fire (treePlaces.ts burnOf): 0 young, 1 grown, 2 old.
int burnOf_(float fire) { return fire > ${f(BURNS.young)} ? 0 : fire < ${f(BURNS.old)} ? 2 : 1; }
// How many of a savanna's trees stand by its fires' pattern (cover.ts unburnt: the same).
float unburnt_(float fire) { return ${f(FIRE.fewest)} + ${f(1 - FIRE.fewest)} * smoothstep(${f(FIRE.open)}, ${f(FIRE.shut)}, fire); }
// Which broadleaf (treePlaces.ts broadleafOf: the same): oaks, beeches and birches where it is warm enough for each, small blossoming trees where the wood
// thins to its edge.
uint broadleafOf(float k, float warm, float wooded) {
  bool beech = (forms_ & ${FORM_BITS.beech}) != 0;
  float oaks = (beech ? ${f(KINDS_BY.oaks)} : ${f(BROAD_BY.noBeech)}) * smoothstep(${BROAD_BY.oak.map(f).join(', ')}, warm);
  float beeches = beech ? ${f(KINDS_BY.beeches - KINDS_BY.oaks)} * smoothstep(${BROAD_BY.beech.map(f).join(', ')}, warm) : 0.0;
  float blossom = (forms_ & ${FORM_BITS.blossom}) != 0 ? ${f(BROAD_BY.blossom)} * below_(vec2(${BROAD_BY.edge.map(f).join(', ')}), wooded) * smoothstep(${BROAD_BY.oak.map(f).join(', ')}, warm) : 0.0;
  if (k < blossom) return 8u;
  float r = (k - blossom) / (1.0 - blossom);
  return r < oaks ? 1u : r < oaks + beeches ? 2u : 3u;
}
// How much the ground climbs a metre from one place to another (step_: over its way up, d), in a byte (treePlaces.ts climbOf).
uint climbOf(vec3 step_, vec3 d) {
  float up = dot(step_, d);
  return uint(clamp(floor(up / length(step_ - up * d) * ${f(CLIMB.steps)} + 0.5) + ${f(CLIMB.level)}, 0.0, 255.0));
}
void main() {
  o = uvec4(0u);
  ivec2 c = u_first + ivec2(gl_FragCoord.xy);
  if (min(c.x, c.y) < 0 || max(c.x, c.y) >= u_cells) return;
  uint h = u_what == 0 ? cellHash(c) : thingHash(c);
  uint h0 = drawOf(h, 0u);
  uint h2 = drawOf(h, 2u);
  uint h3 = drawOf(h, 3u);
  uvec2 in_ = uvec2(h0, h0 >> 8) & 255u;
  // (A savanna's termite mound where its square's is, in that place in its cell: treePlaces.ts MOUNDS, thingPlaces.ts lainIn.)
  bool site_ = false;
  if (u_what == 1) {
    ivec2 s = moundOf_(c / ${MOUNDS.every});
    if (all(equal(s >> 8, c))) {
      in_ = uvec2(s & 255);
      site_ = true;
    }
  }
  vec2 e = (vec2(c - u_tile) + (vec2(in_) + 0.5) / 256.0) * u_side;
  vec3 q = stepTo(stepIn(e));
  thingUp_ = normalize(u_middle + stepIn(e));
  int kind_ = -1;
  // (What lies there: none where none would be in full woods, before its land is read; which, once it is known how its trees stand: thingPlaces.ts.)
  if (u_what > 0 && !site_ && mayBe(q, 1.0, float(h2 & 65535u) / 65536.0, float(h3 & 255u) / 256.0) < 0) return;
  // (What lies there, on the finest land's triangle under it, the one walked on: its three corners, how much of each. A tree: its own place alone.)
  vec2 in3[3];
  in3[0] = in3[1] = in3[2] = e;
  vec3 share3 = vec3(1.0, 0.0, 0.0);
  if (u_what > 0) {
    vec2 g = u_inLeaf + onPlane(e) * ${f(LEAF_WHOLE / 2)};
    vec2 low = floor(g);
    vec2 w = g - low;
    bool under = w.x >= w.y;
    share3 = under ? vec3(1.0 - w.x, w.x - w.y, w.y) : vec3(1.0 - w.y, w.y - w.x, w.x);
    in3[0] = offPlane((low - u_inLeaf) * ${f(2 / LEAF_WHOLE)});
    in3[1] = offPlane((low + (under ? vec2(1.0, 0.0) : vec2(0.0, 1.0)) - u_inLeaf) * ${f(2 / LEAF_WHOLE)});
    in3[2] = offPlane((low + 1.0 - u_inLeaf) * ${f(2 / LEAF_WHOLE)});
  }
  // Its foot's height (land.ts heightAt), then its big forms' a cell either way along each of its face's ways (land.ts bigHeight): how the land lies there.
  // (At one call of landAt, in a loop the compiler keeps: terrainGlsl.ts MAKER_FS.)
  float y = 0.0;
  vec3 d = normalize(u_middle + stepIn(e));
  vec3 own3[3];
  own3[0] = own3[1] = own3[2] = vec3(0.0);
  vec4 map0 = vec4(0.0);
  vec3 shape0 = vec3(0.0);
  float salt0 = 0.0;
  vec4 water0 = vec4(0.0);
  float surface0 = 0.0;
  bool tides_ = false;
  float deep3 = 0.0;
  bool sea0 = true;
  vec3 da = vec3(0.0);
  vec3 db = vec3(0.0);
  // (Its heights from its middle's own, level_(), as a piece's are: small numbers.)
  for (int i = 0; i < (u_what > 0 ? 7 : 5) + u_zero; i++) {
    // (The first, and for what lies there the last two, on its own ground; the other four its big forms'.)
    int at3 = i == 0 ? 0 : i - 4;
    bool own_ = i == 0 || i > 4;
    vec2 by = own_ ? in3[at3] : e + (i < 3 ? vec2(i == 1 ? 1.0 : -1.0, 0.0) : vec2(0.0, i == 3 ? 1.0 : -1.0));
    vec3 x = stepIn(by);
    vec3 d_ = normalize(u_middle + x);
    float y_ = landAt(d_, x, ${f(EXACT_AT[1])} + by * ${f((EXACT_AT[2] - EXACT_AT[1]) / READ_AT)}, own_ ? 0.0 : ${f(BIG_FORMS)}, u_level, 0.0);
    // (Under its water, its bed, what stands there stands on: landAt has its water's top.)
    if (own_) y_ -= max(0.0, lastWater.x);
    vec3 p = stepTo(x) * (1.0 + level_() / R_) + y_ * d_;
    if (own_) {
      y += share3[at3] * y_;
      deep3 += share3[at3] * lastWater.x;
      own3[at3] = p;
      if (i == 0) {
        map0 = lastMap;
        shape0 = lastShape;
        salt0 = lastWater.z;
        sea0 = seaHere_;
        // (None on their salt and their gravel: nearWater.ts barredBy; nor in its lakes and its rivers, but a wet cover's, below.)
        water0 = lastWater;
        surface0 = y_ + lastWater.x;
        tides_ = seasOwn(-lastWater.x, y_ + level_() - u_land.x);
        if (lastWater.z > ${f(BARRED.salt)} || lastWater.w > ${f(BARRED.gravel)}) return;
      }
    } else if (i < 3) da += i == 1 ? p : -p;
    else db += i == 3 ? p : -p;
  }
  y += level_();
  // (How high over its own water, its sea's apart; over its sea: land.ts sharesAt, wetGround.ts.)
  water0.x = deep3;
  float sunk_ = tides_ ? ${f(CLEAR)} : water0.x;
  float seaOver_ = sea0 ? y - u_land.x : 1e6;
  vec3 n = normalize(cross(da, db));
  n *= sign(dot(n, d));
  // Its cover there (land.ts sharesAt, glTrial.ts coversHere): its climate so high, moved by where it lies and how its slope faces.
  vec3 pole = poleOf();
  float lat = dot(pole, d);
  float north = northBy(lat);
  float sunny = -sign(north) * smoothstep(0.05, 0.3, abs(north)) * dot(n, normalize(pole - d * lat));
  vec3 k = textureLod(u_climate, asideOf(u_toMap * d), 0.0).xyz;
  float lapse = u_land.z;
  float summer_ = map0.y + lapse * (map0.x + u_land.x) + k.x - lapse * y;
  vec2 sr = shiftedBy(summer_, map0.z, shape0.x, shape0.y, shape0.z, sunny);
  float warm = sr.x - k.x;
  float wets = sr.y / max(0.02, 0.02 * warm + k.y);
  float growing = growingWarmth(warm, k.x);
  float field = choiceAt(q, 0.0);
  wetLow_ = tides_ || water0.x <= ${f(CLEAR)} || water0.z > ${f(SALTED)} ? ${f(NO_WATER_BY)} : -water0.x;
  // (A river's water, no lake's: land.ts still, terrainGlsl.ts lastWater.)
  wetRun_ = step(${f(RIVER_TOLD / 2)}, water0.y);
  float upBig_ = dot(n, d);
  wetTan_ = sqrt(max(0.0, 1.0 - upBig_ * upBig_)) / max(upBig_, 1e-3);
  wetFloor_ = shape0.x;
  wetTide_ = abs(overSea(y - u_land.x, sea0 ? 0.0 : 1.0)) < ${f(2 * TIDE.top)} && wetTan_ < ${f(TIDE.flat[1])} ? tideOf(${look('country', 'q')}, wetLow_) : 0.0;
  coverWeights(sr.x, warm, warm - k.x, wets, growing, dryOf(sr.y, k.z), k.y, 0.0, field, 0.0, overSea(y - u_land.x, sea0 ? 0.0 : 1.0));
  // (Its lava, its ash over them; nothing that lies in a hot springs' field nor on molten rock: fire.ts.)
  fireAt(stepTo(stepIn(e)), 0.0);
  fired(warm, wets, field, overSea(y - u_land.x, sea0 ? 0.0 : 1.0));
  if (u_what > 0 && (fireField_ > 0.0 || fireMolten_ > 0.0)) return;
  // Its woods' pattern there, as its covers' trees stand where it lies (land.ts woodBy, cover.ts standHere; treePlaces.ts standing).
  vec3 stood_ = standHere(shape0.x, shape0.y, sunny);
  float wood = woodsBy(q, 0.0, ${WOODS.soft}, stood_);
  if (u_what == 0) wood *= 2.0 - wood;
  else {
    kind_ = site_ ? ${kn('mound')} : mayBe(q, wood, float(h2 & 65535u) / 65536.0, float(h3 & 255u) / 256.0);
    if (kind_ < 0) return;
  }
  // How many of its trees grow there, how big (land.ts woodedAt): none on rock too steep for soil.
  float grown = grownIn(growing, 0.0, wets, field);
  wets = wateredBy(wets, watered());
  float over = steepOver(dot(n, d), y);
  // (A savanna's trees off its fires' patches; a desert's cacti where its world has them: cover.ts CACTI, FIRE, forms.ts. land.ts woodedAt: the same.)
  float burntTrees = ${f(WOODED['old lava'])} * cw${COVERS.indexOf('old lava')}_;
  float share = (${cw((c) => WOODED[c])} - cw${COVERS.indexOf('savanna')}_ * ${f(WOODED.savanna)} * (1.0 - unburnt_(${look('fire', 'q')}))
    + ((forms_ & ${FORM_BITS.cactus}) != 0 ? ${f(CACTI)} * cw${COVERS.indexOf('desert')}_ : 0.0) - cw${COVERS.indexOf('beach')}_ * ${f(WOODED.beach)} * kit_.y
    + cw${COVERS.indexOf('tussock moor')}_ * ${f(ROSETTES)} * smoothstep(${MOOR.hot.map(f).join(', ')}, warm)
    - cw${COVERS.indexOf('marsh')}_ * ${f(WOODED.marsh)} * (1.0 - wetTrees(${COVERS.indexOf('marsh')}, wetLow_)) - cw${COVERS.indexOf('swamp forest')}_ * ${f(WOODED['swamp forest'])} * (1.0 - wetTrees(${COVERS.indexOf('swamp forest')}, wetLow_))
    - cw${COVERS.indexOf('evergreen forest')}_ * ${f(EVERGREEN_BY.sparse)} * gumsBy(wets)) * (1.0 - smoothstep(-0.01, 0.01, over)) * mix(${f(THIN.fewest)}, 1.0, grown);
  // (On lava and ash none where no wood would stand, nor where nothing grows; by hot springs dead ones alone: land.ts woodedAt.)
  share += (burntAsh_ * ${f(ASH_SNAGS)} * min(1.0 - kit_.y, grown) - burntTrees * max(kit_.y, 1.0 - grown)) * (1.0 - smoothstep(-0.01, 0.01, over)) * mix(${f(THIN.fewest)}, 1.0, grown);
  bool spring_ = fireField_ > ${f(SPRING_TREES.from)};
  if (spring_) share = firePool_ > ${f(SPRING_TREES.pool)} || fireField_ > ${f(SPRING_TREES.to)} ? 0.0 : share * ${f(SPRING_TREES.dead)};
  int top = 0;
  float most = cw0_;
${COVERS.slice(1).map((_, j) => `  if (cw${j + 1}_ > most) { most = cw${j + 1}_; top = ${j + 1}; }`).join('\n')}
  // (On dry land, but what stands in a wet cover's water: treePlaces.ts grownIn, thingPlaces.ts lainIn.)
  bool wet_ = top >= ${COVERS.indexOf(WET_COVERS[0])} && top <= ${COVERS.indexOf(WET_COVERS[WET_COVERS.length - 1]!)};
  int low_ = -1;
  if (u_what == 0) {
    if (!treeStands(top, sunk_, seaOver_, ${f(SHORE)}, ${f(BARRED.depth)})) return;
  } else {
    bool tide_ = top == ${COVERS.indexOf('mangrove')} || top == ${COVERS.indexOf('salt marsh')};
    bool grownLow_ = wet_ && u_what == 2 && kind_ != ${kn('stone')};
    if (!(grownLow_ ? tide_ || seaOver_ >= ${f(DRY)} || sunk_ > ${f(CLEAR)} : seaOver_ >= ${f(DRY)} && sunk_ <= (top == ${COVERS.indexOf('swamp forest')} && kind_ == ${kn('stump')} ? 0.5 : ${f(BARRED.depth)}))) return;
    if (grownLow_) {
      low_ = wetKind(top, tide_ ? seaOver_ : wetLow_, float((h3 >> 8) & 255u) / 256.0, water0.y <= 0.0, warm - k.x > ${f(TIDE.winter)}, top == ${COVERS.indexOf('bog')} ? poolOf(${look('groves', 'q')}, ${look('tops', 'q')}, wetTan_) : 0.0);
      if (low_ < 0) return;
    }
  }
  // (A savanna's on its clumps, crowding its mounds' thickets or off their bare tops: treePlaces.ts MOUNDS; its thorns the same, keptAt.)
  bool savanna_ = top == ${COVERS.indexOf('savanna')} && u_what < 2;
  float near_ = savanna_ ? moundNear_(c, (vec2(in_) + 0.5) / 256.0) : 1e9;
  float clump_ = savanna_ ? clumpOf_(q) : 1.0;
  float kept = share;
  if (u_what == 0 && savanna_) {
    if ((forms_ & ${FORM_BITS.thickets}) == 0 && near_ < ${f(MOUNDS.bare)}) return;
    kept *= clump_ * ((forms_ & ${FORM_BITS.thickets}) != 0 && near_ < ${f(MOUNDS.thicket)} ? ${f(MOUNDS.more)} : 1.0);
  }
  uvec2 at = (uvec2(c & ${BLOCK - 1}) << 8) | in_;
  uint south = float((h3 >> 16) & 255u) / 256.0 >= smoothstep(-0.05, 0.05, north) ? 1u : 0u;
  if (u_what > 0) {
    // What lies there (thingPlaces.ts lainIn): none on the bare rock over the trees, ragged as the land is painted (glTrial.ts linesAt), but stones.
    float rough = 260.0 * (${look('rough', 'q')} - 0.5) + 120.0 * (${look('rough2', 'q')} - 0.5);
    float rock = over > 0.0 ? 1.0 : smoothstep(-12.0 * lapse, 12.0 * lapse, ${f(BARE_UNDER)} - summer_ + lapse * rough);
    float grows = smoothstep(0.35, 1.3, wets) * smoothstep(3.0, 7.0, sr.x) * (1.0 - rock);
    float wooded = wood * share;
    vec3 n3 = normalize(cross(own3[1] - own3[0], own3[2] - own3[0]));
    n3 *= sign(dot(n3, d));
    vec2 up = vec2(dot(n3, d), dot(n, d));
    vec2 steep = sqrt(max(vec2(0.0), 1.0 - up * up)) / up;
    // (A salt flat's rim, its glasswort's alone among what is small: nearWater.ts RIM.)
    kind_ = low_ >= 0 ? low_ : u_what > 1 && salt0 > ${f(RIM)} && kind_ != ${kn('stone')} ? ${kn('glasswort')} : ofCover(kind_, top, float((h3 >> 8) & 255u) / 256.0);
    if (float(h2 >> 16) / 65536.0 >= (low_ >= 0 ? 1.0 - rock : keptAt(kind_, q, wooded, share, grows, steep.x, steep.y, top, sr.x, rock, wets, near_, clump_))) return;
    if (low_ == ${kn('lily')}) y = max(y, surface0 + level_());
    float size_ = clamp(sizeIn(kind_, float((h0 >> 16) & 255u) / 255.0, grows), 0.0, 1.0);
    // (Which of its world's rocks or stones it is: as it broke, or worn round; thingPlaces.ts brokenAt, formOf.)
    if (kind_ == ${kn('rock')} || kind_ == ${kn('stone')}) {
      float broken = min(${f(BREAKS.most)}, ${f(BREAKS.some)} + ${f(BREAKS.frost)} * (1.0 - smoothstep(0.0, ${f(BREAKS.warm)}, warm)) + ${f(BREAKS.dry)} * (1.0 - smoothstep(${f(BREAKS.wets[0])}, ${f(BREAKS.wets[1])}, wets)) + ${f(BREAKS.bare)} * rock + ${f(BREAKS.steep)} * smoothstep(${f(BREAKS.slopes[0])}, ${f(BREAKS.slopes[1])}, steep.y));
      bool fresh = float((h3 >> 8) & 255u) / 256.0 < broken;
      if (kind_ == ${kn('stone')}) kind_ = fresh ? ${kn('stone2')} : kind_;
      else {
        kind_ += (fresh ? ${WORN.length} : 0) + int((h3 & 255u) >> 6);
        if (kind_ == ${kn('rock8')} && size_ < ${f(SHOWS)}) kind_ = ${kn('rock5')};
      }
    }
    uint mean = uint(clamp(floor((warm + 1.5 * field - ${f(WARMTH.from)}) * ${f(WARMTH.of)} + 0.5), 0.0, 1023.0));
    uint half_ = uint(clamp(floor(k.x * ${f(WARMTH.of)} + 0.5), 0.0, 255.0));
    uint lies = -1.0 - summer_ + lapse * (0.7 * rough - 900.0 * max(0.0, 0.78 - up.y)) > 0.0 ? ${LIES.always}u : rock > 0.5 ? ${LIES.never}u : ${LIES.season}u;
    o = uvec4(at.x | (at.y << 16), floatBitsToUint(y), uint(floor(${f(SIZE_STEPS)} * size_ + 0.5)) | (uint(kind_) << 7) | (uint(top) << 13) | (south << 18) | (mean << 19) | ((half_ & 7u) << 29),
      1u | ((half_ >> 3) << 1) | (lies << 6) | (climbOf(da - d * (dot(da, n3) / up.x), d) << 8) | (climbOf(db - d * (dot(db, n3) / up.x), d) << 16) | (uint(255.0 * min(1.0, wooded) + 0.5) << 24));
    return;
  }
  // Its stand, its mothers (treeStands.ts): how many grow there, how old, of what kind; a taiga's patch of one age, by its last fire, but a few it spared (treePlaces.ts grownIn: the same).
  uint h6 = drawOf(h, ${DRAWS.under}u), aside = drawOf(h, ${DRAWS.aside}u);
  bool apart = apartOf_(top) > 0.5, taiga_ = ${indexes('taiga')}, jungle_ = ${indexes('jungle')}, all_ = spring_ || ${indexes('fresh lava')};
  vec2 off_ = (vec2(in_) + 0.5) / 256.0, kin = kinAt(apart, c, off_);
  int burn = taiga_ ? burnOf_(${look('fire', 'q')}) : -1;
  int stage = burn >= 0 ? (burn == 0 && byteOf(h6, 16) < ${f(BURNS.spared)} ? 2 : burn) : stageAt(apart, c, off_, aside);
  float firs = taiga_ ? (burn == 0 ? ${f(BURNS.firs)} : ${f(TAIGA_FIRS)}) : ${indexes('woods')} ? clamp(firShare(warm, field), ${FIRS.few}, ${1 - FIRS.few}) : 0.0;
  float cloud = ${indexes('woods')} ? below_(vec2(${CLOUD_BY.swing.map(f).join(', ')}), sr.x - warm) * smoothstep(${CLOUD_BY.warm.map(f).join(', ')}, warm)
    * smoothstep(${CLOUD_BY.high.map(f).join(', ')}, y - u_land.x) : 0.0;
  bool roof_ = float(h2 & 65535u) / 65536.0 < wood && float(h2 >> 16) / 65536.0 < kept * (apart ? ${f(WAYS[1].more)} : ${f(WAYS[0].more)}) * mix(1.0, kin.x, apart ? ${f(WAYS[1].near)} : ${f(WAYS[0].near)}) * (stage == 0 ? 1.4 : 1.0);
  float thick_ = mix(1.0, kin.x, apart ? ${f(WAYS[1].nearUnder)} : ${f(WAYS[0].nearUnder)}) * kept * wood, under_ = apart ? ${f(WAYS[1].under)} : ${f(WAYS[0].under)}, gaps_ = apart ? ${f(WAYS[1].gaps)} : ${f(WAYS[0].gaps)}, chance_ = float(h6 & 65535u) / 65536.0;
  bool low_may = !all_ && chance_ < max(under_, gaps_) * thick_;
  if (!roof_ && !low_may) return;
  // Four kinds it could be, each by one number (its stand's, its mother's, its own): two for the roof, the one that does best in its stand's age; two under it.
  vec2 share_ = jungle_ ? vec2(${KINDS_IN_JUNGLE.map(f).join(', ')}) : apart ? vec2(${WAYS[1].kinds.map(f).join(', ')}) : vec2(${WAYS[0].kinds.map(f).join(', ')});
  float own_ = byteOf(h3, 0), most_ = -1.0, mostUnder_ = -1.0;
  int roofKind = -1, underKind = -1;
  for (int n = 0; n < 4 + u_zero; n++) {
    if (n < 2 ? !roof_ : !low_may) continue;
    float u = n == 0 ? (own_ < share_.x ? smoothstep(${ONE_KIND.even.map(f).join(', ')}, ${look('groves', 'q')}) : own_ < share_.x + share_.y && kin.y >= 0.0 ? kin.y : byteOf(h3, 8))
      : n == 2 ? (own_ < 0.5 && kin.y >= 0.0 ? kin.y : byteOf(h3, 8)) : byteOf(h6, 24);
    float r = (u - cloud) / (1.0 - cloud);
    int k = int(${indexes('savanna')} ? savannaOf(u, wets) : ${indexes('desert')} ? 12u
      : jungle_ ? jungleOf(u, float(h3 >> 24) / 256.0, warm, wets)
      : ${indexes('beach')} ? (u < smoothstep(${CLOUD_BY.palms.map(f).join(', ')}, warm) ? 15u : 5u)
      : ${indexes('tussock moor')} ? 19u
      : ${indexes('evergreen forest')} ? evergreenOf(u, wets, shape0.x)
      : ${indexes('mediterranean')} ? mediterraneanOf(u, shape0.x, shape0.y, y - u_land.x)
      : ${indexes('heath and moor')} ? (u < ${f(HEATH_BY.hawthorn)} ? 8u : u < ${f(HEATH_BY.birch)} ? 3u : 24u)
      : ${indexes('temperate rainforest')} ? (u < ${f(RAINFOREST_BY.firs)} ? 25u : u < ${f(RAINFOREST_BY.hemlocks)} ? 0u : 26u)
      : ${indexes('fresh lava', 'old lava')} ? (warm > ${f(LAVA_TREES.hot)} ? 10u : warm > ${f(LAVA_TREES.pines)} && u < ${f(LAVA_TREES.some)} && (forms_ & ${FORM_BITS.pine}) != 0 ? 5u : 3u)
      : wet_ ? wetTreeOf(top, u, warm, warm - k.x)
      : u < cloud ? (u / cloud < 0.8 ? 17u : 16u)
      : r < firs ? coniferOf(r / firs, warm, wets, grown) : broadleafOf((r - firs) / (1.0 - firs), warm, share));
    vec4 does = treeOwn_[k];
    if (n < 2) {
      float worth = byteOf(aside, 4) >= does.w ? -1.0 : stage == 0 ? does.z : stage == 2 ? does.y : float(1 - n);
      if (worth > most_) { most_ = worth; roofKind = k; }
    } else {
      float worth = apart ? does.z : does.y;
      if (worth > mostUnder_) { mostUnder_ = worth; underKind = k; }
    }
  }
  uint lower = 0u;
  if (underKind >= 0) lower = (chance_ < under_ * (0.3 + 0.7 * treeOwn_[underKind].y) * thick_ ? ${LOWER.covered}u : 0u) | (chance_ < gaps_ * thick_ ? ${LOWER.open}u : 0u);
  if (roofKind < 0 && lower == 0u) return;
  int kind = roofKind >= 0 ? roofKind : underKind;
  // (Its age by its stand's, more young at an edge; its height by where it lies: treePlaces.ts HEIGHTS. A heath's trees, a bog's, a rainforest's hemlocks, young.)
  bool heath_ = ${indexes('heath and moor')};
  bool rainforest_ = ${indexes('temperate rainforest')};
  bool sick_ = ${indexes('bog')};
  float t0 = float(h0 >> 24) / 256.0;
  vec2 elders = (kind & 1) == 0 ? treeElders_[kind >> 1].xy : treeElders_[kind >> 1].zw;
  uint young_ = lowAge(h2), age = roofKind < 0 ? young_ : all_ && kind != 12 && kind != 18 ? (t0 < ${f(LONG_DEAD)} ? ${RELIC}u : ${DEAD}u)
    : heath_ || sick_ || (rainforest_ && kind == 0) ? (t0 < 0.5 ? ${YOUNG}u : ${HALF}u) : ageAt(stage, t0, edgesBy(q, stood_), float(drawOf(h, ${DRAWS.fate}u) >> 8) / 16777216.0, elders.x, elders.y);
  float grows_ = ${f(SIZES[0])} + ${f(SIZES[1])} * float((h0 >> 16) & 255u) / 255.0;
  if (roofKind < 0) grows_ = lowSize(h2, young_);
  else if (age == ${ANCIENT}u || age == ${RELIC}u) grows_ = 0.9 + 0.25 * (grows_ - ${f(SIZES[0])});
  float tall = (1.0 + ${f(HEIGHTS.floor)} * shape0.x - ${f(HEIGHTS.ridge)} * shape0.y) * (burn == 0 ? ${f(BURNS.size[0])} : burn == 2 ? ${f(BURNS.size[2])} : 1.0);
  float its_ = mix(${f(THIN.smallest)}, 1.0, grown) * tall * (heath_ ? ${f(HEATH_BY.size)} : sick_ ? ${f(WET_BY.sick)} : 1.0), size = grows_ * its_;
  // (One of the roof's: what grows there in its place, if it finds no room: treeStands.ts LOWER.)
  uint else_ = roofKind >= 0 && lower != 0u ? (uint(underKind) << ${LOWER.kind}u) | (min(127u, uint(floor(lowSize(h2, young_) * its_ / ${SIZE_STEP} + 0.5))) << ${LOWER.size}u) : 0u;
  if (roofKind < 0) lower |= ${LOWER.is}u;
  // (Whose groups it is drawn in, far off; by the equator, either half's seasons by its own chance.)
  uint groves = kind >= ${TROPICAL} && kind < ${MILD} ? ${GROVES.indexOf('jungle')}u : heath_ || rainforest_ || (wet_ && (kind < ${TROPICAL} || kind == ${WILLOW})) ? ${GROVES.indexOf('woods')}u : wet_ ? ${GROVES.indexOf('jungle')}u : ${GROVES.slice(1).map((c, i) => `top == ${COVERS.indexOf(c)} ? ${i + 1}u : `).join('')}0u;
  o = uvec4(at.x | (at.y << 16), floatBitsToUint(y), min(127u, uint(floor(size / ${SIZE_STEP} + 0.5))) | ((uint(kind) * ${AGED}u + age) << 7) | (groves << ${LEAVES_AT}u) | (south << ${LEAVES_AT + GROVE_BITS}u) | else_, 1u | lower | (climbOf(da, d) << 8) | (climbOf(db, d) << 16) | (uint(255.0 * min(1.0, wood * share) + 0.5) << 24));
}`;

/** What both the passes after it read of a grown cell's numbers: its kind and its age, how far its crown reaches, m, its place in its cell. */
const CROWNS_GLSL = `
precision highp float;
precision highp int;
precision highp usampler2D;
${CELL_GLSL}
// What grows there, its border round it; its first cell; how far apart two places so many cells apart are, round the tile (treePlaces.ts metricOf).
uniform usampler2D u_grown;
uniform ivec2 u_first;
uniform vec3 u_metric;
uniform highp int u_zero;
layout(location = 0) out uvec4 o;
${CROWN_AT_GLSL}
${ORDER_GLSL}
int kindIn(uint t) { return int(((t >> 7) & ${(1 << POOL_BITS) - 1}u) / ${AGED}u); }
int ageIn(uint t) { return int(((t >> 7) & ${(1 << POOL_BITS) - 1}u) % ${AGED}u); }
float reachOf(uint t) { return treeOwn_[kindIn(t)].x * CROWN_AT[ageIn(t)] * float(t & 127u) * ${SIZE_STEP}; }
vec2 placeIn(uint t) { return vec2(t & 255u, (t >> 16) & 255u) / 256.0; }
float offBy(vec2 e) { return sqrt(dot(e * e, u_metric.xz) + 2.0 * u_metric.y * e.x * e.y); }
float chanceOf(uint h) { return float(drawOf(h, 1u)) / 4294967296.0; }`;
/** Of the roof's trees, those none that comes before it crowds (treePlaces.ts treesIn, its `roof`); the lower storey's left as they are. `u_first`: the first cell written. */
export const ROOF_FS = `#version 300 es
${CROWNS_GLSL}
void main() {
  ivec2 t = ivec2(gl_FragCoord.xy) + ${ROOF_ROUND}, at0 = u_first + ivec2(gl_FragCoord.xy);
  uvec4 c = texelFetch(u_grown, t, 0);
  o = c;
  if (c.w == 0u || (c.w & ${LOWER.is}u) != 0u) return;
  uint h = cellHash(at0);
  float order = orderOf(ageIn(c.z), kindIn(c.z) == ${GIANT}, chanceOf(h)), reach = reachOf(c.z);
  vec2 at = placeIn(c.x);
  for (int k = 0; k < ${(2 * ROOF_ROUND + 1) ** 2} + u_zero; k++) {
    ivec2 by = ivec2(k % ${2 * ROOF_ROUND + 1}, k / ${2 * ROOF_ROUND + 1}) - ${ROOF_ROUND};
    uvec4 n = texelFetch(u_grown, t + by, 0);
    if (n.w == 0u || (n.w & ${LOWER.is}u) != 0u) continue;
    uint hn = cellHash(at0 + by);
    // (Only those that come before it: never itself.)
    if (orderOf(ageIn(n.z), kindIn(n.z) == ${GIANT}, chanceOf(hn)) < order && offBy(vec2(by) + placeIn(n.x) - at) < roomOf(h, hn, reach, reachOf(n.z))) {
      // (What grows there in its place, below: LOWER.)
      uint kind = (c.z >> ${LOWER.kind}u) & 31u;
      o = (c.w & ${LOWER.covered | LOWER.open}u) == 0u ? uvec4(0u) : uvec4(c.xy, (c.z >> ${LOWER.size}u) | ((kind * ${AGED}u + lowAge(drawOf(h, 2u))) << 7) | (c.z & ${(((2 << GROVE_BITS) - 1) << LEAVES_AT) >>> 0}u), c.w | ${LOWER.is}u);
      return;
    }
  }
}`;
/** Then the lower storey's, where no trunk crowds them: those that may grow under a crown where one is over them, in a gap where none is; none too near another that comes before it. */
export const UNDER_FS = `#version 300 es
${CROWNS_GLSL}
void main() {
  ivec2 t = ivec2(gl_FragCoord.xy) + ${UNDER_ROUND}, at0 = u_first + ivec2(gl_FragCoord.xy);
  uvec4 c = texelFetch(u_grown, t, 0);
  // (One of the roof's: what might have grown there in its place left out.)
  o = uvec4(c.xy, (c.w & ${LOWER.is}u) == 0u ? c.z & ${(1 << LOWER.kind) - 1}u : c.z, c.w);
  if (c.w == 0u || (c.w & ${LOWER.is}u) == 0u) return;
  uint h = cellHash(at0);
  float order = chanceOf(h), reach = reachOf(c.z);
  vec2 at = placeIn(c.x);
  bool covered = false, out_ = false;
  for (int k = 0; k < ${(2 * UNDER_ROUND + 1) ** 2} + u_zero; k++) {
    ivec2 by = ivec2(k % ${2 * UNDER_ROUND + 1}, k / ${2 * UNDER_ROUND + 1}) - ${UNDER_ROUND};
    uvec4 n = texelFetch(u_grown, t + by, 0);
    if (n.w == 0u || (by.x == 0 && by.y == 0)) continue;
    float off = offBy(vec2(by) + placeIn(n.x) - at), its = reachOf(n.z);
    if ((n.w & ${LOWER.is}u) == 0u) {
      int age = ageIn(n.z);
      if (off < max(${f(ROOM.trunk)}, age == ${YOUNG} || age == ${HALF} ? 1.1 * its : 0.0)) out_ = true;
      if (off < its && age != ${DEAD} && age != ${RELIC}) covered = true;
    } else if (max(abs(by.x), abs(by.y)) <= ${LOW_ROUND}) {
      uint hn = cellHash(at0 + by);
      if (chanceOf(hn) < order && off < roomOf(h, hn, reach, its)) out_ = true;
    }
    if (out_) break;
  }
  if (out_ || (c.w & (covered ? ${LOWER.covered}u : ${LOWER.open}u)) == 0u) o = uvec4(0u);
}`;

/**
 * Which of what may lie big in a block's cells does (thingPlaces.ts thingsIn): clear of every place a tree may grow at, and of its like that come before it, each
 * by how much room it takes round it.
 */
export const LIES_FS = `#version 300 es
precision highp float;
precision highp int;
precision highp usampler2D;
// What may lie there, and the trees that may grow there (GROWN_FS), their border round them; its first cell; how far apart two places so many cells apart are.
uniform usampler2D u_grown;
uniform usampler2D u_trees;
uniform ivec2 u_first;
uniform vec3 u_metric;
uniform highp int u_zero;
uniform int u_face;
uniform int u_what;
layout(location = 0) out uvec4 o;
// (By a thing's number in KINDS, as it is packed: none but the big ones take room.)
const float ROOMS[${KINDS.length}] = float[${KINDS.length}](${KINDS.map((k) => f((ROOMS as Partial<Record<string, number>>)[k] ?? 0)).join(', ')});
const vec2 SIZED[${KINDS.length}] = vec2[${KINDS.length}](${KINDS.map((k) => `vec2(${f(SIZED[k][0])}, ${f(SIZED[k][1])})`).join(', ')});
${WORLD_GLSL}
uint orderAt(ivec2 c) {
  uint h = (uint(c.x + u_face * fineCells_) * 374761393u) ^ (uint(c.y) * 668265263u) ^ (${SALTS.things}u * 1274126177u);
  h = (h ^ (h >> 13)) * 1103515245u;
  h = (h ^ (h >> 16)) + 2654435769u;
  h = (h ^ (h >> 16)) * 2246822507u;
  h = (h ^ (h >> 13)) * 3266489909u;
  return h ^ (h >> 16);
}
float roomOf(uint t) { int kind = int((t >> 7) & 63u); vec2 s = SIZED[kind]; return ROOMS[kind] * (s.x + s.y * float(t & ${SIZE_STEPS}u) / ${f(SIZE_STEPS)}); }
vec2 placeIn(uint t) { return vec2(t & 255u, (t >> 16) & 255u) / 256.0; }
void main() {
  ivec2 t = ivec2(gl_FragCoord.xy) + ${ROUND};
  uvec4 c = texelFetch(u_grown, t, 0);
  o = c;
  if (c.w == 0u) return;
  uint order = orderAt(u_first + t);
  float room = roomOf(c.z);
  vec2 at = placeIn(c.x);
  for (int k = 0; k < ${(2 * ROUND + 1) ** 2} + u_zero; k++) {
    ivec2 by = ivec2(k % ${2 * ROUND + 1}, k / ${2 * ROUND + 1}) - ${ROUND};
    uvec4 tree = texelFetch(u_trees, t + by, 0);
    uvec4 n = texelFetch(u_grown, t + by, 0);
    vec2 e = vec2(by) + placeIn(tree.x) - at;
    vec2 a = vec2(by) + placeIn(n.x) - at;
    float least = room + ${f(TREE_ROOM)};
    float apart = room + (n.w == 0u ? 0.0 : roomOf(n.z));
    if ((tree.w != 0u && dot(e * e, u_metric.xz) + 2.0 * u_metric.y * e.x * e.y < least * least)
      || (n.w != 0u && orderAt(u_first + t + by) < order && dot(a * a, u_metric.xz) + 2.0 * u_metric.y * a.x * a.y < apart * apart)) {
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
export const TREE_SEEN_GLSL = `${WORLD_GLSL}
${drawnGlsl(COLS)}
uniform float u_level;
vec3 treeSeen(uvec3 t) {
  vec3 at = treeAt(t);
  vec2 by = at.xz - u_eyeAt.xz;
  float off2 = dot(by, by);
  float from = u_range[u_windowDepth];
  if (off2 < 0.25 * from * from) return at;
  float fall = off2 / twiceR_;
  float own = at.y + fall;
  float off = length(vec3(by, u_level - fall - u_eyeAt.y));
  at.y = mix(own, drawnAt(treeAcross(t), off, own), smoothstep(0.5 * from, from, sqrt(off2))) - fall;
  return at;
}`;
/**
 * A kept tree where it stands on the chart, and what is its own (treePlaces.ts Trees): `a_tree`'s three numbers, its block's `u_block` (chartFit's twelve numbers,
 * then its lowest foot, its feet's range, how much of it is there yet). After u_eyeAt.
 */
export const TREE_OF_GLSL = `${WORLD_GLSL}
uniform vec4 u_block[4];
vec2 treeAcross(uvec3 t) { return (vec2(t.x & 65535u, t.x >> 16) + 0.5) / 32768.0 - 1.0; }
vec3 treeAt(uvec3 t) {
  vec2 p = treeAcross(t);
  vec2 at = u_block[0].xy + u_block[0].zw * p.x + u_block[1].xy * p.y + u_block[1].zw * p.x * p.x + u_block[2].xy * p.x * p.y + u_block[2].zw * p.y * p.y;
  // (It falls away under the level as the planet rounds: 8 m at 10 km on one like the Earth.)
  vec2 off = at - u_eyeAt.xz;
  return vec3(at.x, u_block[3].x + u_block[3].y * float(t.y & 65535u) / 65535.0 - dot(off, off) / twiceR_, at.y);
}
// (How high it is for its world, its species says: worldTrees.ts.)
float treeSize(uvec3 t) { return float((t.y >> 16) & 127u) * ${SIZE_STEP}; }
// Which of the pool it is: its kind and its age (treePlaces.ts POOL).
int treeKind(uvec3 t) { return int(t.y >> ${32 - POOL_BITS}u); }
// Which half of the planet's year it has: 1 the south's (treePlaces.ts southOf).
int treeSouth(uvec3 t) { return int((t.z >> ${24 + GROVE_BITS}u) & 1u); }
const bool CONIFER_OF[${FOREST_KINDS.length}] = bool[${FOREST_KINDS.length}](${CONIFER_KIND.join(', ')});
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
