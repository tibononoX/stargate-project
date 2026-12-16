// Where every tree of the planet's woods stands, which it is and how big (docs/land-up-close-plan/10-one-ground-at-every-distance.md phase 3, its R3: one
// place a tree, whoever looks and from however far). Before, the woods near one were drawn at random in pieces of 40 m, and those past 225 m in tiles of
// 300 m, an eighth as many, elsewhere: no tree stayed where it was as one came near.
//
// The faces of the planet's cube (globeMap.ts faceWay) are cut into cells of equal angles, CELL m a side at their widest, 4 at their narrowest: each may grow
// one tree, its place in it, its size, its kind and its order drawn from its cell's own numbers, where its woods' pattern has one (land.ts wood), on dry land,
// where its cover is woods: as many and as big as they grow there (land.ts woodedAt). Of those too near one another (their crowns reaching more than half
// into each other, APART) the one whose order comes first stands. Nothing of it goes by the chart or by who looks; only across an edge of the cube are two
// not kept apart.
//
// The graphics card works them out, a block of BLOCK by BLOCK cells at a time (treePlacesGlsl.ts), read back once and kept (glWoods.ts): the trees drawn at
// any distance, their shadows, the trunks one bumps into and what lies round them all read these. Here the processor's way, the same (`treesIn`): for the
// tests, and to measure the two against each other (glWoods.ts compareTrees). A CHANGE TO ONE IS A CHANGE TO THE OTHER. Pure.
import { LAVA_TREES } from './fire.ts';
import { ANCIENT, CROWN_AT, DEAD, HALF, isDead, RELIC, YOUNG } from '../trees/ageing.ts';
import type { KindName } from '../trees/kinds.ts';
import { facePoint, faceWay, wayFace, type V3 } from './globeMap.ts';
import { CLOUD_BY, cloudOf, EVERGREEN_BY, FIRS, gumsBy, THIN, type Cover } from './cover.ts';
export { EVERGREEN_BY } from './cover.ts';
import { ALL_FORMS, has, type FORM_BITS } from './forms.ts';
import { BIOME_ROWS } from './biomeKit.ts';
/** The covers' order (cover.ts COVERS: read here from the table, as cover.ts is too late for this module's own constants). */
const COVERS_ORDER: readonly string[] = BIOME_ROWS.map((r) => r.name);
import { worldForms, worldTrees } from './worldBlock.ts';
export { TAIGA_FIRS } from './cover.ts';
import { bigSlope, clearOfGate, edgeBy, heightAt, limits, points, climates, seaAt, TREE, watersHere, woodBy, woodedAt } from './land.ts';
import { BARRED, barredBy, CLEAR } from './nearWater.ts';
import { isWet, treeStands } from './wetGround.ts';
import { lookAt, lookPoint } from './look.ts';
import { BODY, onWorld } from './planet.ts';
import { SALTS } from './salts.ts';
import { ageAt, APART_ON, BORDER, byteOf, DRAWS, kinAt, LOWER, orderOf, ROOF_ROUND, ROOM, roomOf, stageAt, UNDER_ROUND, WAYS } from './treeStands.ts';

/** A cell's side at its widest, m; a block's, a tile's, a patch's in cells: 1.4 km, 360 m and 90 m. */
export const CELL = 5.6;
export const BLOCK = 256;
export const TILE = 64;
export const PATCH = 16;
/** Blocks a face's side, as the planet is big; cells; tiles and patches a block. */
export let BLOCKS = Math.ceil(((Math.PI / 2) * BODY.radiusKm * 1000) / (CELL * BLOCK));
export let CELLS = BLOCKS * BLOCK;
export const TILES = (BLOCK / TILE) ** 2;
export const PATCHES = (BLOCK / PATCH) ** 2;
/** A cell's angle, radians. */
export let CELL_ANGLE = Math.PI / 2 / CELLS;
// (Made again for another world placed in this one's stead: planet.ts setWorld, docs/ONE_SYSTEM_PLAN.md phase 1.)
onWorld(() => {
  BLOCKS = Math.ceil(((Math.PI / 2) * BODY.radiusKm * 1000) / (CELL * BLOCK));
  CELLS = BLOCKS * BLOCK;
  CELL_ANGLE = Math.PI / 2 / CELLS;
}, () => {
  const was = [BLOCKS, CELLS, CELL_ANGLE] as const;
  return () => void ([BLOCKS, CELLS, CELL_ANGLE] = was);
});

/**
 * The forest's trees, the flora's kinds (trees/kinds.ts), in their pool's order: the woods' spruce, oak, beech and birch; the taiga's and the cold woods'
 * larch and pine; the dwarf pine where the woods end at their cold limit; standing dead trees; small blossoming trees along the woods' edges (the biomes
 * plan's phase 2); the savanna's umbrella thorn, crooked bush tree and baobab, a desert's column cactus (phase 3); the jungle's trees of the roof, its giants,
 * palms, tree ferns, bamboo, and the cloud forest's mossy trees (phase 5); the hot belt's high moors' giant rosettes (phase 6; part 08); the evergreen forest's
 * laurels and gums, the mediterranean's olives, stone pines and cypresses, its holm oaks the laurel, the temperate rainforest's giant firs and mossy maples
 * (phase 7); wet ground's willows, poplars, swamp cypresses and mangroves (phase 8).
 */
export const FOREST_KINDS = [
  'spruce', 'oak', 'beech', 'birch', 'larch', 'pine', 'dwarfPine', 'snag', 'blossom', 'acacia', 'bushTree', 'baobab', 'columnCactus',
  'canopyTree', 'giant', 'palm', 'treeFern', 'mossyTree', 'bamboo',
  'giantRosette',
  'laurel', 'gum', 'olive', 'stonePine', 'cypress', 'giantFir', 'mossMaple',
  'willow', 'poplar', 'swampCypress', 'mangrove',
] as const satisfies readonly KindName[];
export type ForestKind = (typeof FOREST_KINDS)[number];
/** The conifers: tinted by the taiga's own (EVERGREEN), each with its year (the larch's needles turn and fall: treeYear.ts). */
export const CONIFERS: readonly ForestKind[] = ['spruce', 'larch', 'pine', 'dwarfPine', 'cypress', 'giantFir', 'swampCypress'];
/** The conifers whose needles turn and fall, their own colour as it is (treeYear.ts forestLooks, canopy.ts). */
export const TURNING: readonly ForestKind[] = ['larch', 'swampCypress'];
/** Those whose leaves are tinted against their own year's mean, their wood's paint the season's (treeYear.ts): the conifers, the savanna's and the desert's. */
export const OWN_TINT: readonly ForestKind[] = [...CONIFERS, 'acacia', 'bushTree', 'baobab', 'columnCactus', 'canopyTree', 'giant', 'palm', 'treeFern', 'mossyTree', 'bamboo', 'giantRosette', 'laurel', 'gum', 'olive', 'stonePine', 'cypress', 'poplar', 'mangrove'];
/** A tree's ages (trees/ageing.ts): young, half-grown, grown, old, ancient, dead, long dead. */
export const AGED = 7;
/** Every tree there is: each of FOREST_KINDS in its ages, in this order. What fills each kind is its world's own species (worldTrees.ts; docs/seeded-trees-plan/09). */
export const POOL: readonly { name: ForestKind; age: number }[] = FOREST_KINDS.flatMap((name) => Array.from({ length: AGED }, (_, age) => ({ name, age })));
/** Which of the pool a tree is, in so many bits (`RAW`, `Trees`): room for 512. */
export const POOL_BITS = 9;
/** A tree's kind (FOREST_KINDS) and its age, from its number in the pool. */
export const kindIn = (tree: number) => Math.floor(tree / AGED);
export const ageIn = (tree: number) => tree % AGED;
/** Which tree of the pool a number is. */
export const nameOf = (tree: number): ForestKind => POOL[tree]!.name;
/**
 * The covers each kind stands in (kindOf), and the form a world must have for it (forms.ts): a world grows a kind, and paints its pictures, only where it has
 * one of its covers (the biomes plan's B12: a world's pool only its own trees; 39 trees' pictures were some 245 MB).
 */
export const KIND_COVERS: Record<ForestKind, readonly Cover[]> = {
  spruce: ['woods', 'taiga', 'temperate rainforest'], oak: ['woods'], beech: ['woods', 'marsh'], birch: ['woods', 'taiga', 'heath and moor', 'marsh', 'old lava'], larch: ['woods', 'taiga'],
  pine: ['woods', 'taiga', 'beach', 'bog', 'old lava'], dwarfPine: ['woods', 'taiga'], snag: ['woods', 'taiga', 'fresh lava'], blossom: ['woods', 'heath and moor'],
  acacia: ['savanna', 'green ribbon'], bushTree: ['savanna', 'old lava'], baobab: ['savanna'], columnCactus: ['desert'],
  canopyTree: ['jungle', 'swamp forest'], giant: ['jungle'], palm: ['jungle', 'beach', 'swamp forest', 'green ribbon'], treeFern: ['jungle', 'woods', 'evergreen forest'], mossyTree: ['jungle', 'woods'], bamboo: ['jungle'],
  giantRosette: ['tussock moor'],
  laurel: ['evergreen forest', 'mediterranean'], gum: ['evergreen forest'], olive: ['mediterranean'], stonePine: ['mediterranean'], cypress: ['mediterranean', 'heath and moor'],
  giantFir: ['temperate rainforest'], mossMaple: ['temperate rainforest'],
  willow: ['marsh', 'green ribbon'], poplar: ['green ribbon'], swampCypress: ['swamp forest'], mangrove: ['mangrove'],
};
/** How far each tree's crown reaches round its trunk, m (times its size), as they stand apart: 0.78 to 0.96 of the flora's grown age's (trees/kinds.ts;
 * test/forest.test.ts), their crowns interlocking a little as a wood's do. */
const CROWN: Record<ForestKind, number> = { spruce: 4.2, oak: 6.5, beech: 5.5, birch: 3.8, larch: 4.4, pine: 4.6, dwarfPine: 2.2, snag: 3.2, blossom: 2.7, acacia: 6.5, bushTree: 3.2, baobab: 6.4, columnCactus: 0.9,
  // (A giant's room its trunk's and its roots' fins, as a tree of the roof's: its crown, three times as wide, stands over theirs.)
  canopyTree: 6.2, giant: 6.5, palm: 3.1, treeFern: 2.5, mossyTree: 4.6, bamboo: 3.9, giantRosette: 0.7, laurel: 5.1, gum: 6.5, olive: 3.4, stonePine: 6.5, cypress: 1.65,
  // (A giant fir's room its trunk's and its lower boughs', its crown over its hemlocks': as a giant's.)
  giantFir: 6.5, mossMaple: 6.5, willow: 5.5, poplar: 2.2, swampCypress: 5.4, mangrove: 4 };
/** How wide each tree's trunk is at its foot, m (times its size), before its world's are known. */
const TRUNK: Record<ForestKind, number> = { spruce: 0.31, oak: 0.5, beech: 0.4, birch: 0.22, larch: 0.3, pine: 0.32, dwarfPine: 0.15, snag: 0.28, blossom: 0.18, acacia: 0.25, bushTree: 0.2, baobab: 1.2, columnCactus: 0.3,
  canopyTree: 0.6, giant: 1.2, palm: 0.2, treeFern: 0.15, mossyTree: 0.25, bamboo: 0.4, giantRosette: 0.12, laurel: 0.32, gum: 0.6, olive: 0.4, stonePine: 0.36, cypress: 0.2, giantFir: 1.15, mossMaple: 0.42, willow: 0.5, poplar: 0.27, swampCypress: 0.55, mangrove: 0.2 };
/** How far a crown reaches as trees stand, of how far it does: their last shoots interlock. */
export const CROWN_OF = 0.87;
/** The widest a grown crown may stand for, m: no tree looks further than so many cells for its neighbours (treeStands.ts ROOF_ROUND). */
export const WIDE = 11;
/**
 * The world's own trees (worldTrees.ts): how far each kind's grown crown stands for, m (times its size), how thick its trunk is at its foot, and at an age; the numbers above before its planet is made.
 * Its shaders read them from its block (worldGlsl.ts treeOwn_).
 */
export const reachOfKind = (kind: number) => {
  const own = worldTrees()?.reach[kind];
  return Math.min(WIDE, own ? CROWN_OF * own : CROWN[FOREST_KINDS[kind]!]);
};
/** The shade a kind bears, whether it comes first on open ground, how much of it stands in the roof (trees/species.ts Ways); of one, how many are ancient, how many stand dead. */
export const waysOfKind = (kind: number): readonly [number, number, number] => {
  const w = worldTrees()?.species[FOREST_KINDS[kind]!]?.ways;
  return w ? [w.shade, w.first, w.roof] : [0.5, 0.5, 1];
};
export const eldersOfKind = (kind: number): readonly [number, number] => ((t) => (t ? [t.ancient[kind]!, t.dead[kind]!] : NEVER_DEAD.includes(kind) ? [0, 0] : [0.007, 0.04]))(worldTrees());
/** How thick a trunk is at each age, against the grown's. */
const FOOT_AT = [0.31, 0.6, 1, 1.6, 2.8, 1, 2.8] as const;
export const footOfTree = (tree: number) => (worldTrees()?.foot[kindIn(tree)] || TRUNK[nameOf(tree)]) * FOOT_AT[ageIn(tree)]!;
export const reachOfTree = (tree: number) => reachOfKind(kindIn(tree)) * Math.max(1, CROWN_AT[ageIn(tree)]!);
/** A tree's own size: from so much of its model's, to as much more. Where its woods thin out, less (land.ts TREE.size). */
export const SIZES = [0.75, 0.45] as const;
/** How many cells round its own what lies among the trees looks for what is too near it (thingPlaces.ts). */
export const ROUND = 2;
/** Among the trees that are no firs (cover.ts FIRS), so many oaks, then so many beeches, the rest birches. */
export const KINDS_BY = { oaks: 0.3, beeches: 0.775 } as const;
/** The covers that are woods (cover.ts WOODED): whose leaves a tree's are (forest.ts leavesNow), by number, in GROVE_BITS. */
export const GROVES = ['taiga', 'woods', 'savanna', 'jungle', 'evergreen forest', 'mediterranean'] as const satisfies readonly Cover[];
export const GROVE_BITS = 3;
/** The first of FOREST_KINDS that is the hot belt's (canopyTree on), and the first after them (the mild coasts'): these keep the jungle's leaves wherever they stand. */
export const TROPICAL = 13;
export const MILD = 20;
/** The jungle's giants: their place in FOREST_KINDS. */
export const GIANT = 14;
/** The willow, whose leaves are the woods' by their year; wet ground's others keep their own (OWN_TINT). */
export const WILLOW = 27;
/** Trees stand so high over their sea, at least, m. */
export const SHORE = 1;

// ------------------------------------------------------------------------------------------------ a cell's own numbers

/** A cell's number (turf.ts mix_: the same), each of its draws after it (32 bits). */
export function cellHash(face: number, i: number, j: number): number {
  let h = Math.imul(i + face * CELLS, 374761393) ^ Math.imul(j, 668265263) ^ Math.imul(SALTS.trees, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return (h ^ (h >>> 16)) >>> 0;
}
export function drawOf(h: number, k: number): number {
  let v = (h + Math.imul(k, 0x9e3779b9)) | 0;
  v = Math.imul(v ^ (v >>> 16), 0x85ebca6b);
  v = Math.imul(v ^ (v >>> 13), 0xc2b2ae35);
  return (v ^ (v >>> 16)) >>> 0;
}

/** Its draws: 0 its place (a byte each way), its size, its shape; 1 its order; 2 its chances to stand, by its woods' pattern and by its cover; 3 its kind (two
 * bytes), and by the equator which half's seasons it keeps. */
export const placeIn = (h0: number): [number, number] => [((h0 & 255) + 0.5) / 256, (((h0 >>> 8) & 255) + 0.5) / 256];
/** The kinds that never stand dead: no trees (worldTrees.ts HAND_MADE). */
const NEVER_DEAD: readonly number[] = [12, 18];
export const sizeOf = (h0: number) => SIZES[0] + (SIZES[1] * ((h0 >>> 16) & 255)) / 255;
/** Where all stand dead (by hot springs, on fresh lava), so many of them long dead, broken down to their foot. */
export const LONG_DEAD = 0.3;
/**
 * How tall its trees grow by where they stand (part 08: tallest on the valleys' floors, lower on ridges; relief.ts shapeFrom, 0 to 1 each): so much more,
 * so much less.
 */
export const HEIGHTS = { floor: 0.12, ridge: 0.15 } as const;
/** How much taller than its own size a tree grows where it lies (its valley's floor, its ridge) and in a taiga's patch of one age (`burn`, -1: none). */
export const tallOf = (floor: number, ridge: number, burn: number) => (1 + HEIGHTS.floor * floor - HEIGHTS.ridge * ridge) * (burn >= 0 ? BURNS.size[burn as 0 | 1 | 2] : 1);
/**
 * A taiga's patches of one age, its fires' (docs/biomes-plan/10; S231 to S233): by the fire noise there (look.ts `fire`, SALTS.patches, some 700 m), a fire
 * some 100 years apart leaving a quarter of it under 30 years old (young: the noise over `young`) and over a third past 100 (old: under `old`). The young
 * small and dense with birches (`firs` of its trees), nearly all of one age; the middle's grown, of one age; the old taller, of every age. Their edges
 * sharp, tree by tree. `spared`: so many of a young patch's trees a fire left standing, old.
 */
export const BURNS = { spared: 0.05, young: 0.649, old: 0.423, size: [0.5, 1, 1.08], firs: 0.5 } as const;
export const burnOf = (fire: number) => (fire > BURNS.young ? 0 : fire < BURNS.old ? 2 : 1);
/**
 * A savanna's termite mounds (docs/biomes-plan/10; S237 to S239, F36): one in each square of `every` cells (some 55 m), set in it by its own draw no
 * nearer its edges than `edge` 256ths of a cell, over `span` more: evenly spaced, some 3 a hectare, their places whole 256ths of a cell on both sides. On
 * a world with thickets (forms.ts) its trees crowd within `thicket` cells of each, `more` times as many, its thorns with them; on the others its top
 * stays bare of trees within `bare` cells. GLSL treePlacesGlsl.ts moundOf_, moundNear_: the same.
 */
export const MOUNDS = { every: 11, edge: 563, span: 1690, thicket: 2, more: 4, bare: 1.5 } as const;
/** The mound of a square (I, J: whole squares of a face's cells), where it is, in 256ths of a cell. */
export function moundOf(face: number, I: number, J: number): [number, number] {
  const d = drawOf(cellHash(face, I, J), 7);
  return [I * MOUNDS.every * 256 + MOUNDS.edge + (((d & 255) * MOUNDS.span) >> 8), J * MOUNDS.every * 256 + MOUNDS.edge + ((((d >>> 8) & 255) * MOUNDS.span) >> 8)];
}
/** How far the nearest mound is from a place in cell (i, j) so far in it (u, v), in cells. */
export function moundNear(face: number, i: number, j: number, u: number, v: number): number {
  const [I, J] = [Math.floor(i / MOUNDS.every), Math.floor(j / MOUNDS.every)];
  let near = Infinity;
  for (let b = -1; b <= 1; b++)
    for (let a = -1; a <= 1; a++) {
      const [x, y] = moundOf(face, I + a, J + b);
      near = Math.min(near, Math.hypot((x - 256 * i) / 256 - u, (y - 256 * j) / 256 - v));
    }
  return near;
}
/** The mound in cell (i, j), if its square's is there: its place in the cell, in 256ths (thingPlaces.ts: a termite mound stands there). */
export function moundIn(face: number, i: number, j: number): [number, number] | null {
  const [x, y] = moundOf(face, Math.floor(i / MOUNDS.every), Math.floor(j / MOUNDS.every));
  return x >> 8 === i && y >> 8 === j ? [x & 255, y & 255] : null;
}
/** A savanna's trees and shrubs on the same small clumps, 1 to 5 m (S236): so many times as many, by the `earth` noise there (4.3 m), their mean 1. */
export const clumpOf = (earth: number) => 0.3 + 1.4 * smoothOf(0.4, 0.6, earth);
/**
 * Stands of one kind (part 08: over 30 to 150 m one kind rules, the others one in four; part 10): of four trees, three take their stand's kind and one
 * (`mixed`) its own; a place's stand is the groves' noise there (look.ts, 60 m), its spread made even (smoothstep between `even`: measured on the planet,
 * within 0.013), so that each kind keeps its share. A jungle's trees each their own: a lowland rainforest is mixed, its palms and tree ferns among and
 * under its roof. GLSL treePlacesGlsl.ts: the same; canopy.ts crownsHere paints it from afar.
 */
export const ONE_KIND = { mixed: 1 - WAYS[0].kinds[0], even: [0.03, 0.97] } as const;
export const evenOf = (groves: number) => smoothOf(ONE_KIND.even[0], ONE_KIND.even[1], groves);
function smoothOf(a: number, b: number, v: number) {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
}
/** A cell's chance to grow a tree by how thick its wood is: two to one where it thins out, at its edges, all of them within. */
export const standing = (wood: number) => wood * (2 - wood);
/**
 * Which conifer it is (its number in FOREST_KINDS), by `k` (0 to 1, its own), the year's warmth there, °C, its rain over its dry edge and how far its woods
 * are grown (cover.ts grownIn): dwarf pines where the woods thin out at their cold limit, larches where winters are the coldest (Siberia's, its year's
 * mean under -4 to -9 °C), pines on dry ground, spruces else (docs/biomes-plan/08, its woods' and taiga's rows). GLSL treePlacesGlsl.ts coniferOf: the same.
 */
export const CONIFER_BY = { dwarf: [0.1, 0.35], dwarfUnder: 3, larch: [-9, -4], pine: [1.1, 1.8] } as const;
const below = (edge: readonly [number, number], v: number) => {
  const t = Math.min(1, Math.max(0, (v - edge[0]) / (edge[1] - edge[0])));
  return 1 - t * t * (3 - 2 * t);
};
export function coniferOf(k: number, warm: number, wets: number, grown: number, forms = ALL_FORMS): number {
  const dwarf = warm < CONIFER_BY.dwarfUnder ? below(CONIFER_BY.dwarf, grown) : 0;
  // (A world without larches or pines has spruces in their place: forms.ts.)
  const larch = has(forms, 'larch') ? below(CONIFER_BY.larch, warm) : 0;
  const pine = has(forms, 'pine') ? below(CONIFER_BY.pine, wets) : 0;
  if (k < dwarf) return 6;
  if (k < dwarf + (1 - dwarf) * larch) return 4;
  if (k < dwarf + (1 - dwarf) * (larch + (1 - larch) * pine)) return 5;
  return 0;
}
/**
 * Which broadleaf (its number in FOREST_KINDS), by `k` (0 to 1, its own), the year's warmth there, °C, and how whole its wood is there (`wooded`, 0 to 1):
 * oaks, beeches and birches by KINDS_BY where it is warm enough for each (no beech under a year's 4 °C nor oak under 5, birches in their place: a taiga's
 * broadleaves are birches); small blossoming trees among them where the wood thins to its edge (docs/biomes-plan/08). GLSL treePlacesGlsl.ts: the same.
 */
export const BROAD_BY = { oak: [4, 6], beech: [3, 5], blossom: 0.3, edge: [0.35, 0.75], noBeech: 0.55 } as const;
const rise = (edge: readonly [number, number], v: number) => 1 - below(edge, v);
export function broadleafOf(k: number, warm: number, wooded: number, forms = ALL_FORMS): number {
  // (A world without beeches has more oaks and birches: BROAD_BY.noBeech of them oaks; one without blossoming trees, none: forms.ts.)
  const beech = has(forms, 'beech');
  const oaks = (beech ? KINDS_BY.oaks : BROAD_BY.noBeech) * rise(BROAD_BY.oak, warm);
  const beeches = beech ? (KINDS_BY.beeches - KINDS_BY.oaks) * rise(BROAD_BY.beech, warm) : 0;
  const blossom = has(forms, 'blossom') ? BROAD_BY.blossom * below(BROAD_BY.edge, wooded) * rise(BROAD_BY.oak, warm) : 0;
  if (k < blossom) return 8;
  const r = (k - blossom) / (1 - blossom);
  return r < oaks ? 1 : r < oaks + beeches ? 2 : 3;
}
/**
 * Which of a savanna's trees (its number in FOREST_KINDS), by `k` (0 to 1, its own) and its rain over its dry edge: in its dry half 9 umbrella thorns to a
 * crooked bush tree, in its wet half 7 bush trees to 3 thorns (part 08); a baobab among the thorns of its dry half on a world that has them (forms.ts).
 * GLSL treePlacesGlsl.ts savannaOf: the same.
 */
export const SAVANNA_BY = { wet: [0.9, 1.6], dry: 0.9, wetter: 0.3, baobab: 0.03 } as const;
export function savannaOf(k: number, wets: number, forms = ALL_FORMS): number {
  const wet = rise(SAVANNA_BY.wet, wets);
  const baobab = has(forms, 'baobab') ? SAVANNA_BY.baobab * (1 - wet) : 0;
  if (k < baobab) return 11;
  return (k - baobab) / (1 - baobab) < SAVANNA_BY.dry + (SAVANNA_BY.wetter - SAVANNA_BY.dry) * wet ? 9 : 10;
}
/**
 * Which of a jungle's trees (its number in FOREST_KINDS), by `zone` and `k` (0 to 1, its own), the year's warmth there, °C, and its rain over its dry edge
 * (part 08): in its cool highlands, a cloud forest, 8 mossy trees to 2 tree ferns; where a dry season comes (the least rain), a monsoon forest, 7 trees of
 * the roof to a palm and 2 clumps of bamboo; else 6 trees of the roof, 3 palms, a tree fern; over any but the cloud forest a giant now and then (`giant`:
 * its own, 0 to 1; one in 60 or so, one every 60 m). GLSL treePlacesGlsl.ts jungleOf: the same.
 */
export const JUNGLE_BY = { cloud: [16, 21], monsoon: [1.6, 2.6], giants: 0.016 } as const;
/** A cloud forest's climate and its beach's palms: cover.ts CLOUD_BY. */
export { CLOUD_BY, cloudOf } from './cover.ts';
export function jungleOf(u: number, giant: number, warm: number, wets: number): number {
  const cloud = below(JUNGLE_BY.cloud, warm);
  const monsoon = below(JUNGLE_BY.monsoon, wets) * (1 - cloud);
  if (giant < JUNGLE_BY.giants * (1 - cloud)) return 14;
  // (Its zone and its kind in it from one number, each part of it spread over 0 to 1 again: its stand's.)
  if (u < cloud) return u / cloud < 0.8 ? 17 : 16;
  if (u < cloud + monsoon) {
    const k = (u - cloud) / monsoon;
    return k < 0.7 ? 13 : k < 0.8 ? 15 : 18;
  }
  const k = (u - cloud - monsoon) / Math.max(1e-6, 1 - cloud - monsoon);
  return k < 0.6 ? 13 : k < 0.9 ? 15 : 16;
}
/**
 * Which of an evergreen forest's trees (its number in FOREST_KINDS), by `k` (0 to 1, its own), its rain over its dry edge and how much its place is a valley's
 * floor (relief.ts shapeFrom, 0 to 1): cover.ts EVERGREEN_BY. GLSL treePlacesGlsl.ts evergreenOf: the same.
 */
export function evergreenOf(k: number, wets: number, floor: number): number {
  const gums = gumsBy(wets);
  const ferns = EVERGREEN_BY.ferns * rise(EVERGREEN_BY.gully, floor) * (1 - gums);
  if (k < ferns) return 16;
  return (k - ferns) / (1 - ferns) < gums ? 21 : 20;
}
/**
 * Which of a mediterranean's trees (its number in FOREST_KINDS), by `k` (0 to 1, its own), how much its place is a valley's floor and a ridge (relief.ts
 * shapeFrom, 0 to 1) and how high it stands over its sea, m (part 08: 3 stone pines, 3 olives, 3 holm oaks, a cypress): so many cypresses, `cypress`; stone
 * pines, from `pines`' first share to its second by the sea (within `coast` m over it); of the rest, holm oaks (the laurel) in the valleys and on the shaded
 * sides, `holm` on the whole and so much more on a valley's floor, less on a ridge (`lies`), olives on the stony slopes. GLSL treePlacesGlsl.ts: the same.
 */
export const MED_BY = { cypress: 0.1, pines: [0.25, 0.6], coast: [60, 300], holm: 0.4, lies: 0.5 } as const;
export function mediterraneanOf(k: number, floor: number, ridge: number, above: number): number {
  if (k < MED_BY.cypress) return 24;
  const r = (k - MED_BY.cypress) / (1 - MED_BY.cypress);
  const pines = MED_BY.pines[0] + (MED_BY.pines[1] - MED_BY.pines[0]) * below(MED_BY.coast, above);
  if (r < pines) return 23;
  const holm = Math.min(1, Math.max(0, MED_BY.holm + MED_BY.lies * (floor - ridge)));
  return (r - pines) / (1 - pines) < holm ? 20 : 22;
}
/**
 * A heath's few trees (part 08), alone in its gullies (its stand: biomeKit.ts), wind-bent and small: of ten, 4 hawthorns (the small blossoming tree), 3 birches,
 * 3 junipers (the cypress), all young, `size` of their own. GLSL treePlacesGlsl.ts heathOf: the same.
 */
export const HEATH_BY = { hawthorn: 0.4, birch: 0.7, size: 0.6 } as const;
export const heathOf = (k: number) => (k < HEATH_BY.hawthorn ? 8 : k < HEATH_BY.birch ? 3 : 24);
/**
 * A temperate rainforest's trees (part 08): of ten, 4 giant firs, 5 hemlocks under them (the spruce, young), a mossy maple. GLSL treePlacesGlsl.ts: the same.
 */
export const RAINFOREST_BY = { firs: 0.4, hemlocks: 0.9 } as const;
export const rainforestOf = (k: number) => (k < RAINFOREST_BY.firs ? 25 : k < RAINFOREST_BY.hemlocks ? 0 : 26);
/**
 * Wet ground's trees (phase 8; part 08, docs/flora/16), by `k` (0 to 1, its own) and the warmth there: a marsh's, willows (`willows` of them) and, for alders, beeches
 * (birches where it is cold, or on a world without beeches); a swamp's, swamp cypresses, where its winters stay hot (`tropics`) trees of the roof (`roof` of
 * them) and palms; a bog's, sick pines, young and small (`sick`, of their own size); a green ribbon's, poplars (`poplars`) and willows, where its year is hot
 * (`hot`, °C) palms and an acacia now and then (`palms`). GLSL treePlacesGlsl.ts wetTreeOf: the same.
 */
export const WET_BY = { willows: 0.5, alders: 4, tropics: [17, 19], roof: 0.6, sick: 0.42, poplars: 0.65, hot: [17, 20], palms: 0.9 } as const;
export function wetTreeOf(cover: string, k: number, warm: number, summer: number, forms = ALL_FORMS): number {
  if (cover === 'mangrove') return 30;
  if (cover === 'bog') return has(forms, 'pine') ? 5 : 0;
  if (cover === 'marsh') return k < WET_BY.willows ? 27 : warm > WET_BY.alders && has(forms, 'beech') ? 2 : 3;
  if (cover === 'swamp forest') {
    const hot = rise(WET_BY.tropics, 2 * warm - summer);
    return k < hot ? (k / hot < WET_BY.roof ? 13 : 15) : 29;
  }
  const hot = rise(WET_BY.hot, warm);
  if (k < hot) return k / hot < WET_BY.palms ? 15 : 9;
  return (k - hot) / (1 - hot) < WET_BY.poplars ? 28 : 27;
}
/** The trees an old flow's first wood is of, by the warmth there (fire.ts LAVA_TREES; docs/flora/18). GLSL treePlacesGlsl.ts: the same. */
export const lavaTreeOf = (k: number, warm: number, forms = ALL_FORMS) => (warm > LAVA_TREES.hot ? 10 : warm > LAVA_TREES.pines && k < LAVA_TREES.some && has(forms, 'pine') ? 5 : 3);
/**
 * Which tree it is (its number in FOREST_KINDS), by its one number (`u`, 0 to 1: its stand's, the groves' noise there, its mother's or its own: treeStands.ts) and its chance to be a giant: a
 * place's kinds, each as often as its climate has it (worldTrees.ts asks it of a whole world's), by its cover: in the woods, as many firs as there are there (`share`); which conifer, by its climate (`coniferOf`); which broadleaf, by its climate and its wood (`broadleafOf`). Each choice takes its part
 * of that one number, spread over 0 to 1 again for the next.
 */
export function kindAt(u: number, giant: number, cover: Cover | null, share: number, warm: number, wets: number, grown: number, wooded: number, summer: number, above: number, floor: number, ridge: number, forms: number): number {
  if (cover === 'savanna') return savannaOf(u, wets, forms);
  if (cover === 'desert') return 12;
  if (cover === 'jungle') return jungleOf(u, giant, warm, wets);
  if (cover === 'beach') return u < rise(CLOUD_BY.palms, warm) ? 15 : 5;
  if (cover === 'tussock moor') return 19;
  if (cover === 'evergreen forest') return evergreenOf(u, wets, floor);
  if (cover === 'mediterranean') return mediterraneanOf(u, floor, ridge, above);
  if (cover === 'heath and moor') return heathOf(u);
  if (cover === 'temperate rainforest') return rainforestOf(u);
  // (Nothing but dead ones: of the kinds that stood there.)
  if (cover === 'fresh lava') return lavaTreeOf(u, warm, forms);
  if (cover === 'old lava') return lavaTreeOf(u, warm, forms);
  if (isWet(cover)) return wetTreeOf(cover, u, warm, summer, forms);
  const cloud = cover === 'woods' ? cloudOf(warm, summer, above) : 0;
  if (u < cloud) return u / cloud < 0.8 ? 17 : 16;
  const r = (u - cloud) / (1 - cloud);
  return r < share ? coniferOf(r / share, warm, wets, grown, forms) : broadleafOf((r - share) / (1 - share), warm, wooded, forms);
}

// ------------------------------------------------------------------------------------------------ where cells lie

/** How far along its face a place so many cells in is, from -1 to 1 (the cube's own plane). */
export const alongOf = (i: number) => Math.tan((Math.PI / 4) * ((2 * i) / CELLS - 1));
/** The way (unit, the map's frame) to a place of a face's cells, i and j whole or not. */
export const wayOfCell = (face: number, i: number, j: number): V3 => faceWay(face, (alongOf(i) + 1) / 2, (alongOf(j) + 1) / 2);
/** And back. */
export function latticeOf(q: V3): [face: number, i: number, j: number] {
  const [face, s, t] = wayFace(q);
  const at = (s: number) => ((Math.atan(2 * s - 1) * 4) / Math.PI + 1) * (CELLS / 2);
  return [face, at(s), at(t)];
}
/** How far apart two places so near are, from how many cells apart (di, dj): √(E di² + 2F di dj + G dj²) m, round so many cells in. */
export function metricOf(i: number, j: number, radius: number): [E: number, F: number, G: number] {
  const [a, b] = [alongOf(i), alongOf(j)];
  const [p, q] = [1 + a * a, 1 + b * b];
  const k = ((radius * CELL_ANGLE) ** 2 * p * q) / (p + b * b) ** 2;
  return [k * p, -k * a * b, k * q];
}

/**
 * A tile as its maker has it (treePlacesGlsl.ts), worked out in doubles: its middle on the cube and its face's two ways there, in the gate's land's frame;
 * how far along its middle is (`alongOf`); its metric. A place `e` cells from its middle is, on the cube, `stepIn` off it: small numbers alone.
 */
export type TileFrame = { middle: V3; a: V3; b: V3; at: [number, number]; metric: [number, number, number] };
/** (`fine`: the same of cells so many times narrower, thingPlaces.ts's small things'; its metric and its places in the trees' cells all the same.) */
export function tileFrame(face: number, ti: number, tj: number, fine = 1): TileFrame {
  const [i, j] = [((ti + 0.5) * TILE) / fine, ((tj + 0.5) * TILE) / fine];
  const at: [number, number] = [alongOf(i), alongOf(j)];
  const on = (a: number, b: number) => facePoint(face, (a + 1) / 2, (b + 1) / 2);
  const [zero, one, two] = [on(0, 0), on(1, 0), on(0, 1)];
  const less = (p: V3, q: V3): V3 => [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
  return { middle: points.fromMap(on(...at)), a: points.fromMap(less(one, zero)), b: points.fromMap(less(two, zero)), at, metric: metricOf(i, j, points.radius) };
}
export function stepIn(f: TileFrame, ei: number, ej: number): V3 {
  const on = (at: number, e: number) => (CELL_ANGLE * e * (1 + at * at)) / (1 - at * CELL_ANGLE * e);
  const [u, v] = [on(f.at[0], ei), on(f.at[1], ej)];
  return [u * f.a[0] + v * f.b[0], u * f.a[1] + v * f.b[1], u * f.a[2] + v * f.b[2]];
}

// ------------------------------------------------------------------------------------------------ the trees of a tile

/**
 * What the maker writes of a cell that holds a tree (treePlacesGlsl.ts), four whole numbers: its place in its block, its foot's height (a float's bits), its size
 * (7 bits), which it is (POOL: POOL_BITS), whose leaves it has (GROVES: GROVE_BITS) and whether it keeps the south's seasons (one); how its ground lies (its big forms'
 * climb along its face's two ways, `climbOf`: a byte each) and how thick the wood is there (a byte), over a 1.
 */
export const RAW = 4;
/** Where its leaves begin in the third of those: after its size and which it is. */
export const LEAVES_AT = 7 + POOL_BITS;
/** Sizes are kept in steps of so much. */
export const SIZE_STEP = 0.01;
/** A climb (metres a metre) in a byte: so many steps of 1 / 64, level at 128. */
export const CLIMB = { steps: 64, level: 128 } as const;
export const climbOf = (v: number) => Math.min(255, Math.max(0, Math.round(v * CLIMB.steps) + CLIMB.level));
const asFloat = new Float32Array(1);
const asBits = new Uint32Array(asFloat.buffer);

/**
 * A tile's trees by the rule, into its block's cells as its maker writes them (`raw`: BLOCK by BLOCK cells, RAW numbers each), those the gate keeps off among
 * them (`gathered` leaves them out): each cell's one (`grownIn`), then of the roof's those none bigger crowds, then under them the lower storey's (treeStands.ts).
 */
export function treesIn(face: number, ti: number, tj: number, raw: Uint32Array = new Uint32Array(BLOCK * BLOCK * RAW)): Uint32Array {
  const [i0, j0] = [ti * TILE, tj * TILE];
  const [E, F, G] = metricOf(i0 + TILE / 2, j0 + TILE / 2, points.radius);
  const W = TILE + 2 * BORDER;
  const once = <T>(f: (k: number) => T) => {
    const was = new Map<number, T>();
    return (k: number): T => {
      let v = was.get(k);
      if (v === undefined) was.set(k, (v = f(k)));
      return v;
    };
  };
  // (Each cell of it and of those round it: its tree, if one grows there, worked out as it is asked for.)
  const grown = once((k) => {
    const [i, j] = [i0 - BORDER + (k % W), j0 - BORDER + Math.floor(k / W)];
    return i < 0 || j < 0 || i >= CELLS || j >= CELLS ? null : grownIn(face, i, j);
  });
  const off = (a: Grown, b: Grown) => {
    const [di, dj] = [b.i - a.i, b.j - a.j];
    return Math.sqrt(E * di * di + 2 * F * di * dj + G * dj * dj);
  };
  const round = (k: number, far: number, f: (g: Grown) => boolean, of: (k: number) => Grown | null) => {
    for (let y = -far; y <= far; y++)
      for (let x = -far; x <= far; x++) {
        const g = x || y ? of(k + y * W + x) : null;
        if (g && f(g)) return true;
      }
    return false;
  };
  const roof = once((k) => {
    const c = grown(k);
    return c && !c.lower && !round(k, ROOF_ROUND, (g) => !g.lower && g.order < c.order && off(c, g) < roomOf(c.hash, g.hash, c.reach, g.reach), grown) ? c : null;
  });
  for (let b = 0; b < TILE; b++)
    for (let a = 0; a < TILE; a++) {
      const k = (b + BORDER) * W + a + BORDER, c = grown(k);
      if (!c) continue;
      let stands = !!roof(k);
      if (c.lower) {
        let [covered, crowded] = [false, false];
        round(k, UNDER_ROUND, (g) => {
          const d = off(c, g);
          if (d < Math.max(ROOM.trunk, g.age === YOUNG || g.age === HALF ? 1.1 * g.reach : 0)) crowded = true;
          if (d < g.reach && !isDead(g.age)) covered = true;
          return crowded;
        }, roof);
        stands = !crowded && (c.lower & (covered ? LOWER.covered : LOWER.open)) !== 0 && !round(k, ROUND, (g) => !!g.lower && g.order < c.order && off(c, g) < roomOf(c.hash, g.hash, c.reach, g.reach), grown);
      }
      if (stands) raw.set(c.raw, (((j0 + b) & (BLOCK - 1)) * BLOCK + ((i0 + a) & (BLOCK - 1))) * RAW);
    }
  return raw;
}
/**
 * The tree that would grow in a cell, all that is near it aside: where (i, j, with its place in its cell), its cell's number, its place in their order, its age, how far its crown reaches, m;
 * `lower`, one of the lower storey's: where it may grow (treeStands.ts LOWER; 0, one of the roof's); its numbers.
 */
type Grown = { i: number; j: number; hash: number; order: number; age: number; reach: number; lower: number; raw: Uint32Array };
export function grownIn(face: number, i: number, j: number): Grown | null {
  const h = cellHash(face, i, j);
  const [h0, h2, h3, h6, aside] = [drawOf(h, 0), drawOf(h, 2), drawOf(h, 3), drawOf(h, DRAWS.under), drawOf(h, DRAWS.aside)];
  const [u, v] = placeIn(h0);
  const d = points.fromMap(wayOfCell(face, i + u, j + v));
  const p = lookPoint(d, points.radius);
  const { x, z } = points.chart(d);
  const y = heightAt(x, z);
  const water = watersHere(x, z);
  if (barredBy({ ...water, depth: CLEAR })) return null;
  const share = woodedAt(x, z, y, climates.at(x, z, y));
  const { cover } = TREE;
  // (On dry land, but a swamp's and a mangrove's in their water: wetGround.ts treeStands.)
  if (!treeStands(cover, water.tides ? CLEAR : water.depth, y - seaAt(x, z, y), SHORE, BARRED.depth)) return null;
  // (Standing as its covers' trees stand there, where it lies: under one roof and its gaps, or in groves and glades: biomeKit.ts stand.)
  const wood = standing(woodBy(p, TREE.stand));
  // (A savanna's on its clumps, crowding its mounds' thickets or off their bare tops: MOUNDS.)
  let kept = share;
  if (cover === 'savanna') {
    const near = moundNear(face, i, j, u, v);
    const thickets = has(worldForms().bits, 'thickets');
    if (!thickets && near < MOUNDS.bare) return null;
    kept *= clumpOf(lookAt(p, 'earth')) * (thickets && near < MOUNDS.thicket ? MOUNDS.more : 1);
  }
  // Its stand, its mothers (treeStands.ts): how many grow there, how old, of what kind. (A taiga's patch of one age, by its last fire, but a few it spared: BURNS.)
  const w = WAYS[cover && APART_ON.includes(cover) ? 1 : 0]!, hash = (a: number, b: number, draw: number) => drawOf(cellHash(face, a, b), draw);
  const kin = kinAt(w, i + u, j + v, hash);
  const burn = cover === 'taiga' ? burnOf(lookAt(p, 'fire')) : -1;
  const stage = burn >= 0 ? (burn === 0 && byteOf(h6, 16) < BURNS.spared ? 2 : (burn as 0 | 1 | 2)) : stageAt(w, i + u, j + v, aside, hash);
  const all = cover === 'fresh lava' || TREE.spring, grownShare = Math.min(1, Math.max(0, (TREE.size - THIN.smallest) / (1 - THIN.smallest)));
  const firs = burn === 0 ? BURNS.firs : cover === 'woods' ? Math.min(1 - FIRS.few, Math.max(FIRS.few, TREE.firs)) : TREE.firs;
  const kindBy = (n: number) => kindAt(n, (h3 >>> 24) / 256, cover, firs, TREE.warm, TREE.wets, grownShare, TREE.wooded, TREE.summer, y - limits.sea, TREE.lies[0], TREE.lies[1], worldForms().bits);
  // One of the roof's, if it has the chance and its kind stands in it: of two that could be, in a thicket the one that comes first, in an old wood the one that bears shade.
  let [kind, lower] = [-1, 0];
  if ((h2 & 65535) / 65536 < wood && (h2 >>> 16) / 65536 < kept * w.more * (1 - w.near + w.near * kin.thick) * (stage === 0 ? 1.4 : 1)) {
    const [a, b] = cover === 'jungle' ? [0.08, 0.12] : w.kinds, own = byteOf(h3, 0);
    const two = [own < a ? evenOf(lookAt(p, 'groves')) : own < a + b && kin.who >= 0 ? kin.who : byteOf(h3, 8), byteOf(h6, 24)].map(kindBy);
    let most = -1;
    two.forEach((k, n) => {
      const [shade, first, roofs] = waysOfKind(k), worth = byteOf(aside, 4) >= roofs ? -1 : stage === 0 ? first : stage === 2 ? shade : 1 - n;
      if (worth > most) [most, kind] = [worth, k];
    });
  }
  // Else one of the lower storey's: under a crown or in a gap, its own chance for each.
  const chance = (h6 & 65535) / 65536;
  if (kind < 0 && !all) {
    const thick = (1 - w.nearUnder + w.nearUnder * kin.thick) * kept * wood;
    if (chance >= Math.max(w.under, w.gaps) * thick) return null;
    const two = [byteOf(h3, 0) < 0.5 && kin.who >= 0 ? kin.who : byteOf(h3, 8), byteOf(h6, 24)].map(kindBy), worth = two.map((k) => waysOfKind(k)[w === WAYS[1] ? 1 : 0]);
    kind = worth[1]! > worth[0]! ? two[1]! : two[0]!;
    const shade = waysOfKind(kind)[0];
    lower = (chance < w.under * (0.3 + 0.7 * shade) * thick ? LOWER.covered : 0) | (chance < w.gaps * thick ? LOWER.open : 0);
    if (!lower) return null;
    lower |= LOWER.is;
  }
  if (kind < 0) return null;
  // (Its age by where it stands: its stand's, more young at an edge; its height by where it lies: HEIGHTS. A heath's trees, a bog's, a rainforest's hemlocks under its firs, young.)
  const heath = cover === 'heath and moor';
  const sick = cover === 'bog';
  const rainforest = cover === 'temperate rainforest';
  const t0 = (h0 >>> 24) / 256, [ancient, dead] = eldersOfKind(kind);
  const age = lower ? (byteOf(h2, 16) < 0.35 ? HALF : YOUNG) : all && !NEVER_DEAD.includes(kind) ? (t0 < LONG_DEAD ? RELIC : DEAD) : heath || sick || (rainforest && kind === 0) ? (t0 < 0.5 ? YOUNG : HALF) : ageAt(stage, t0, edgeBy(p, TREE.stand), (drawOf(h, DRAWS.fate) >>> 8) / 2 ** 24, ancient, dead);
  const own = lower ? (age === HALF ? 0.62 + 0.2 * byteOf(h2, 24) : 0.7 + 0.4 * byteOf(h2, 24)) : age === ANCIENT || age === RELIC ? 0.9 + 0.25 * (sizeOf(h0) - SIZES[0]) : sizeOf(h0);
  const tall = tallOf(TREE.lies[0], TREE.lies[1], burn);
  // (The hot belt's trees keep the jungle's groves wherever they stand, a cloud forest's in woods, a beach's palms: TROPICAL.)
  // (A heath's hawthorns and birches, a rainforest's maples, the woods'.)
  const groves = kind >= TROPICAL && kind < MILD ? GROVES.indexOf('jungle') : heath || rainforest || (isWet(cover) && kind < TROPICAL) ? GROVES.indexOf('woods') : isWet(cover) ? GROVES.indexOf(kind === WILLOW ? 'woods' : 'jungle') : Math.max(0, GROVES.indexOf(cover as (typeof GROVES)[number]));
  const t = Math.min(1, Math.max(0, (points.north(x, z)[1] + 0.05) / 0.1));
  const south = ((h3 >>> 16) & 255) / 256 >= t * t * (3 - 2 * t) ? 1 : 0;
  const steps = Math.round((own * TREE.size * tall * (heath ? HEATH_BY.size : sick ? WET_BY.sick : 1)) / SIZE_STEP);
  // (How its ground lies: its big forms' slope, on the chart, along each of its face's ways.)
  const slope = bigSlope(x, z);
  const climb = (di: number, dj: number) => {
    const [p, q] = [1, -1].map((k) => points.chart(points.fromMap(wayOfCell(face, i + u + k * di, j + v + k * dj)))) as [{ x: number; z: number }, { x: number; z: number }];
    const [dx, dz] = [p.x - q.x, p.z - q.z];
    return climbOf((slope[0] * dx + slope[1] * dz) / Math.hypot(dx, dz));
  };
  asFloat[0] = y;
  const [ci, cj] = [i & (BLOCK - 1), j & (BLOCK - 1)];
  const raw = new Uint32Array([(ci << 8) | (h0 & 255) | (cj << 24) | ((h0 & 0xff00) << 8), asBits[0]!, Math.min(127, steps) | ((kind * AGED + age) << 7) | (groves << LEAVES_AT) | (south << (LEAVES_AT + GROVE_BITS)), (1 | lower | (climb(1, 0) << 8) | (climb(0, 1) << 16) | (Math.round(255 * Math.min(1, wood * share)) << 24)) >>> 0]);
  return { i: i + u, j: j + v, hash: h, order: lower ? drawOf(h, 1) / 2 ** 32 : orderOf(age, kind === GIANT, drawOf(h, 1) / 2 ** 32), age, reach: reachOfKind(kind) * CROWN_AT[age]! * Math.min(127, steps) * SIZE_STEP, lower, raw };
}

// ------------------------------------------------------------------------------------------------ a block's trees, kept

/**
 * A block's trees as they are kept and handed to the graphics card, WORDS numbers each: its place in its block (16 bits each way: a cell and a 256th of it);
 * its foot's height between the block's lowest and its highest (16 bits), its size (in SIZE_STEPs: 7), which it is (POOL: POOL_BITS); how its ground lies
 * (`lieOn`: 16), how thick its wood is (8), whose leaves it has (GROVES: GROVE_BITS), whether it keeps the south's seasons (1; the rest free). Its turn and how light it
 * is come from its place (`turnOf`). In order: tile by tile, in each its patches, row by row: `ends` is where each patch's trees begin, and the last's end;
 * `tiles` each tile's lowest and highest foot, m.
 */
export type Trees = { words: Uint32Array; ends: Uint32Array; low: number; range: number; tiles: Float32Array };
export const WORDS = 3;
const scratch = new Uint32Array(BLOCK * BLOCK);
/** Where a patch begins in its block, in cells (patches in their order). */
export function patchCorner(p: number): [number, number] {
  const [n, m] = [BLOCK / TILE, TILE / PATCH];
  const [t, q] = [Math.floor(p / (m * m)), p % (m * m)];
  return [(t % n) * TILE + (q % m) * PATCH, Math.floor(t / n) * TILE + Math.floor(q / m) * PATCH];
}
/** A block's trees from what its maker wrote (`raw`); `stands`: none where this says no (the gate's clearing), from a tree's numbers there. */
export const gathered = (raw: Uint32Array, stands: ((at: number, tree: number, size: number) => boolean) | null = null): Trees =>
  gatheredBy(raw, WORDS, stands && ((k) => stands(raw[k]!, (raw[k + 2]! >>> 7) & ((1 << POOL_BITS) - 1), (raw[k + 2]! & 127) * SIZE_STEP)), (words, i, k, foot) => {
    words[i] = raw[k]!;
    words[i + 1] = (foot | ((raw[k + 2]! & 65535) << 16)) >>> 0;
    words[i + 2] = ((raw[k + 3]! >>> 8) | (((raw[k + 2]! >>> LEAVES_AT) & ((2 << GROVE_BITS) - 1)) << 24)) >>> 0;
  });
/**
 * What a block's maker wrote, gathered in its order (`Trees`): `many` numbers each, written by `pack` (into its numbers from `i`, from what was written at `k`; its
 * foot between the block's lowest and highest, 16 bits); those `stands` says no to left out.
 */
export function gatheredBy(raw: Uint32Array, many: number, stands: ((k: number) => boolean) | null, pack: (words: Uint32Array, i: number, k: number, foot: number) => void): Trees {
  const floats = new Float32Array(raw.buffer, raw.byteOffset, raw.length);
  const ends = new Uint32Array(PATCHES + 1);
  const tiles = new Float32Array(TILES * 2);
  let [n, low, high] = [0, Infinity, -Infinity];
  for (let p = 0; p < PATCHES; p++) {
    const [ci, cj] = patchCorner(p);
    const t = Math.floor(p / (PATCHES / TILES));
    if (p % (PATCHES / TILES) === 0) tiles.set([Infinity, -Infinity], 2 * t);
    for (let j = cj; j < cj + PATCH; j++)
      for (let k = (j * BLOCK + ci) * RAW, to = k + PATCH * RAW; k < to; k += RAW) {
        if (!raw[k + 3]) continue;
        if (stands && !stands(k)) continue;
        const y = floats[k + 1]!;
        if (y < tiles[2 * t]!) tiles[2 * t] = y;
        if (y > tiles[2 * t + 1]!) tiles[2 * t + 1] = y;
        scratch[n++] = k;
      }
    ends[p + 1] = n;
  }
  for (let t = 0; t < TILES; t++) [low, high] = [Math.min(low, tiles[2 * t]!), Math.max(high, tiles[2 * t + 1]!)];
  if (!n) [low, high] = [0, 0];
  const range = Math.max(0.01, high - low);
  const words = new Uint32Array(many * n);
  for (let i = 0; i < n; i++) {
    const k = scratch[i]!;
    pack(words, many * i, k, Math.round(((floats[k + 1]! - low) / range) * 65535));
  }
  return { words, ends, low, range, tiles };
}

/**
 * Where a block lies on the chart as it is now: x and z as squares of how far across it a place is (s, t from -1 to 1): 1, s, t, s², st, t². The planet bends so
 * little over it that this is exact to a tenth of a millimetre: a block's trees are kept once, whatever the chart does. (`fine`: as tileFrame's.)
 */
export function chartFit(face: number, bi: number, bj: number, out: Float32Array = new Float32Array(12), fine = 1): Float32Array {
  const at = (s: number, t: number) => points.chart(points.fromMap(wayOfCell(face, ((bi + (s + 1) / 2) * BLOCK) / fine, ((bj + (t + 1) / 2) * BLOCK) / fine)));
  const [c, w, e, n, s] = [at(0, 0), at(-1, 0), at(1, 0), at(0, -1), at(0, 1)];
  const [a, b, d, f] = [at(-1, -1), at(1, -1), at(-1, 1), at(1, 1)];
  for (const [k, of] of (['x', 'z'] as const).entries()) {
    out[k] = c[of];
    out[2 + k] = (e[of] - w[of]) / 2;
    out[4 + k] = (s[of] - n[of]) / 2;
    out[6 + k] = (e[of] + w[of]) / 2 - c[of];
    out[8 + k] = (f[of] - b[of] - d[of] + a[of]) / 4;
    out[10 + k] = (s[of] + n[of]) / 2 - c[of];
  }
  return out;
}
/** A place of a block on the chart (s, t from -1 to 1). */
export function onChart(fit: Float32Array, s: number, t: number, out: { x: number; z: number } = { x: 0, z: 0 }): { x: number; z: number } {
  out.x = fit[0]! + fit[2]! * s + fit[4]! * t + fit[6]! * s * s + fit[8]! * s * t + fit[10]! * t * t;
  out.z = fit[1]! + fit[3]! * s + fit[5]! * t + fit[7]! * s * s + fit[9]! * s * t + fit[11]! * t * t;
  return out;
}
/** How far across its block a tree is, from its first number. */
export const acrossOf = (word: number): [number, number] => [((word & 65535) + 0.5) / 32768 - 1, ((word >>> 16) + 0.5) / 32768 - 1];
/** Its turn, radians, and how light it is, from its first number (GLSL: TREE_OF_GLSL). */
export function turnOf(word: number): [turn: number, light: number] {
  const h = drawOf(word, 1);
  return [((h & 1023) / 1024) * 2 * Math.PI, 0.82 + (0.34 * ((h >>> 10) & 1023)) / 1023];
}
/** A kept tree's foot (over the gate's ground, m), its size, which it is, from its second number. */
export const footOf = (t: Trees, word: number) => t.low + (t.range * (word & 65535)) / 65535;
export const bigOf = (word: number) => ((word >>> 16) & 127) * SIZE_STEP;
export const treeOf = (word: number) => word >>> (32 - POOL_BITS);
/** Which half of the planet's year it has, from its third number: 1 the south's. */
export const southOf = (lies: number) => (lies >>> (24 + GROVE_BITS)) & 1;
/** Whether each kind is a conifer (CONIFERS). */
export const CONIFER_KIND: readonly boolean[] = FOREST_KINDS.map((name) => CONIFERS.includes(name));
/**
 * Whose leaves it has and in which half of the planet (GROVES' number, and as many more in the south), from its second and third numbers; for a fir, which keeps its
 * own all year, EVERGREEN.
 */
export const EVERGREEN = 2 * GROVES.length;
export const leavesOf = (kept: number, lies: number) => (CONIFER_KIND[kindIn(treeOf(kept))] ? EVERGREEN : ((lies >>> 24) & ((1 << GROVE_BITS) - 1)) + southOf(lies) * GROVES.length);

/**
 * How a tree's ground lies on the chart, from its third number and where its block is (`chartFit`): what its big forms climb a metre along x and z (GLSL:
 * TREE_OF_GLSL treeGround).
 */
export function lieOn(fit: Float32Array, word: number): [number, number] {
  const [a, b] = [((word & 255) - CLIMB.level) / CLIMB.steps, (((word >>> 8) & 255) - CLIMB.level) / CLIMB.steps];
  const [s, t] = [Math.hypot(fit[2]!, fit[3]!), Math.hypot(fit[4]!, fit[5]!)];
  const [sx, sz, tx, tz] = [fit[2]! / s, fit[3]! / s, fit[4]! / t, fit[5]! / t];
  const k = 1 / (sx * tz - sz * tx);
  return [(a * tz - b * sz) * k, (b * sx - a * tx) * k];
}

/** Whether the gate keeps a tree off (its ring, its DHD, where the kawoosh comes out and 2 m more): the way to it (the gate's land's frame), which it is, its size. */
export function gateClear(d: V3, tree: number, size: number): boolean {
  if (d[1] <= 0) return true;
  return clearOfGate(d[0] * points.radius, d[2] * points.radius, reachOfTree(tree) * size);
}
