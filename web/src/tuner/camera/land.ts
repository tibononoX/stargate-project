// The rising camera's trial land: rough, only to walk about in (the real one is docs/GROUND_PLAN.md's, not started). Its planet's land with hills of its
// own, the pattern of its woods, what its climate lets grow there, the room its gate keeps; what stands on it is treePlaces.ts's and thingPlaces.ts's. In
// metres, the gate at its middle. Pure.
import { LAG } from '@stargate/shared';
import { roomiest, VORTEX_DEFAULTS } from '../../lib/vortex.ts';
import { faceWay, type V3 } from './globeMap.ts';
import { across, GRID, LEAF, nodeAt } from './quadtree.ts';
import { BIG_FORMS, GEOMETRY } from './terrain.ts';
import { lookAt } from './look.ts';
import { ASH, ASH_SNAGS, CACTI, CRATER_NEAR, MED_THIN, choiceAt, coverClimate, coverWeights, EVERGREEN_BY, firShare, gumsBy, inland, fired, forestMargin, MOOR, N_COVERS, ROSETTES, shiftedBy, standOf, TAIGA_FIRS, SNOW, season, THIN, unburnt, WOODED, COVERS, worldKit, type Cover, wateredShare } from './cover.ts';
import { has } from './forms.ts';
import { worldForms } from './worldBlock.ts';
import { fireAt, firesNear, SPRING_TREES, levelled, noFire, SMOOTHED, pooled, type Fire, type FireHere } from './fire.ts';
import { NO_CRATERS, type CraterWorld } from './craters.ts';
import { bumped, cratersAt, CRATERS_FOR_COVERS, fineOf, flatPoint, floored, formedBy, frostAt, frostShore, footed, heldFine, lowOf, peatAt, UNFORMED, type Formed, heldRelief, OWN_AT, reliefAbout, shored, STEEP_ROCK } from './relief.ts';
import { onWorld } from './planet.ts';
import { threadsAt } from './riverBends.ts';
import { DRY_HERE, SALTED, isWet, NO_WATER_BY, seasOwn, TIDE, tideOf, wateredBy, wetTrees, type WetHere } from './wetGround.ts';
import { BANKS, banksAt, BARRED, barredBy, bedGravel, CALM, CLEAR, hilly, GRAVEL, NO_WATER_HERE, overWater, riverWithin, SALT, SURFACE, waterOn, WETNESS, type WaterHere } from './nearWater.ts';

export const PIECE = 40;
const CELLS = 20;
/** A square of the land on the chart (drawnLand.ts, the tests): its corner, its heights. */
export type Piece = { x: number; z: number; heights: Float32Array };

const hash = (x: number, y: number, n: number) => {
  let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(n, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
/** Soft noise, 0 to 1. */
export function noise(x: number, y: number, n: number): number {
  const [ix, iy] = [Math.floor(x), Math.floor(y)];
  const [fx, fy] = [x - ix, y - iy];
  const [u, v] = [fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)];
  const a = hash(ix, iy, n) + (hash(ix + 1, iy, n) - hash(ix, iy, n)) * u;
  const b = hash(ix, iy + 1, n) + (hash(ix + 1, iy + 1, n) - hash(ix, iy + 1, n)) * u;
  return a + (b - a) * v;
}
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
// The trial's own relief over its planet's (relief.ts; its GLSL the same), m: its hills, as much as its ranges give it (`reliefOf`); its uplands cut
// by their valleys, as much as its land is cut (`rugged`); its massifs, as mountainous as its map has it (`belts`); and its finest, only near
// (`fineOf`). Its heights over the gate's ground: nothing of it made to suit the gate (docs/TERRAIN_PLAN.md phase 6, the owner's decision of
// 2026-12-09). Read in space on the planet's sphere since 2026-12-10 (docs/PLANET_TERRAIN_PLAN.md phase 6), of its point there (relief.ts `pointOf`).
/**
 * The gate's own ground (the owner's request, 2026-12-09: "make sure the area around the gate is flat +/- 3 or 4 degrees"): its finest bumps evened out to
 * their height at the gate within so far of it, in full from so far, m; its larger relief as it is, the gate standing only where that is `FLAT` (place.ts).
 */
export const APRON = [20, 50] as const;
/** The steepest the gate's own ground may be, within `APRON[0]` of it, degrees (the owner's: within 1°, 2026-12-10; 3.5° before). */
export const FLAT = 1;
/** By how far from the gate it is (m, on the planet: its own, not the chart's). */
const apronAt = (gate: number) => smooth(APRON[0], APRON[1], gate);
/** Its finest bumps' height at the gate, m: what its own ground stays at. */
export const FINE_AT_GATE = fineOf(OWN_AT);
/** The trial's own relief at its point q (relief.ts `pointOf`), as mountainous and as cut as that (`belts`, `rugged`); its finest too, or not (the far land's), m. */
/** Its relief's slope where it was last read (relief.ts heldRelief), and its parts' slopes²: what holds its finest bumps (`ownFine`). */
const SLOPE = [0, 0, 0, 0, 0, 0];
export function ownAt(q: V3, belts: number, rugged: number, fine = true, form: Formed = UNFORMED): number {
  // (Each size held by the slope of the larger ones: docs/LAND_UP_CLOSE_PLAN.md phase 2. Its crests as its climate rounds them: relief.ts FORMED.)
  const h = heldRelief(q, belts, rugged, 0, 0, SLOPE, form);
  return fine ? h + heldFine(q, 0, SLOPE) : h;
}
/** Its finest bumps where `ownAt` was last read, held by the slope of its relief there. */
export const ownFine = (q: V3) => heldFine(q, 0, SLOPE);
/** Its sizes under a kilometre's rise where `ownAt` was last read: what a valley's floor smooths (relief.ts floored). */
export const ownRise = () => SLOPE[4]!;
/** And what that relief rises about, as mountainous as that (relief.ts `shored`). */
export const ownAbout = (belts: number) => reliefAbout(belts, SLOPE);

/** How far round the gate its region is, where its slope is judged, m; and its own ground, within its apron. */
export const REGION = [100, 300] as const;
export const OWN = [5, 10, APRON[0]] as const;
// (Round the gate's point as its land lies there: flat, its planet's curve no more than millimetres so near. Not its finest bumps: none on its own
// ground, its apron; local, not its region's slope. Its relief held by its own slopes is no sum of its parts by how mountainous and cut it is:
// worked out for each, kept: docs/LAND_UP_CLOSE_PLAN.md phase 2.)
const ringsOf = (radii: readonly number[]) => radii.map((r) => ({ r, at: Array.from({ length: 16 }, (_, k) => [OWN_AT[0] + r * Math.cos((k / 16) * 2 * Math.PI), OWN_AT[1], OWN_AT[2] + r * Math.sin((k / 16) * 2 * Math.PI)] as V3) }));
const rings = ringsOf(REGION);
const own = ringsOf(OWN);
/** Its steepest rise over run round the gate (its rings), worked out on a grid of how mountainous and cut its land is (so far apart), each once. */
const STEPS = 0.05;
let grids = new Map<string, number>();
const mostAt = (of: typeof rings, i: number, j: number) => {
  const key = `${of === own ? 0 : 1} ${i} ${j}`;
  let most = grids.get(key);
  if (most === undefined) {
    const [belts, rugged] = [i * STEPS, j * STEPS];
    most = 0;
    const middle = ownAt(OWN_AT, belts, rugged, false);
    for (const { r, at } of of) for (const q of at) most = Math.max(most, Math.abs(ownAt(q, belts, rugged, false) - middle) / r);
    grids.set(key, most);
  }
  return most;
};
/** Between its grid's points. */
const steepest = (of: typeof rings, belts: number, rugged: number, tilt: number) => {
  const [x, y] = [Math.max(0, belts) / STEPS, Math.max(0, rugged) / STEPS];
  const [i, j] = [Math.floor(x), Math.floor(y)];
  const [u, v] = [x - i, y - j];
  const most = (mostAt(of, i, j) * (1 - u) + mostAt(of, i + 1, j) * u) * (1 - v) + (mostAt(of, i, j + 1) * (1 - u) + mostAt(of, i + 1, j + 1) * u) * v;
  return (Math.atan(most + tilt) * 180) / Math.PI;
};
/** How steep the gate's own ground is (within `APRON[0]` of it, `OWN`), as mountainous and as cut as that, its planet sloping so much: degrees. */
export const flatAround = (belts: number, rugged: number, tilt = 0) => steepest(own, belts, rugged, tilt);
/**
 * How steep the land round the gate is at the region's scale (`REGION`), as mountainous and as cut as that and its planet sloping so much there (rise
 * over run), degrees: the most, all round, of how far it rises or falls from the gate to so far off, its finest bumps aside. Its own relief is the same
 * round every gate, only more or less of it.
 */
export const steepAround = (belts: number, rugged: number, tilt = 0) => steepest(rings, belts, rugged, tilt);

/**
 * The planet's land at a place (globe.ts tells it, from its map): how high over the gate's ground its map has it there, m, how mountainous it is, in
 * shares of a range's 2,500 m, and how much it is cut into hills and valleys, 0 to 1; its sea, m (under the gate's ground), and its climate at the gate.
 */
let planetAt: ((x: number, z: number) => Land) | null = null;
/**
 * The planet's numbers at a place (`planetAt`'s), `over` the gate's ground and as `high` over its sea, m, with its rolling land there (`mid`, m), where its own relief is read there (relief.ts `pointOf`) and how far it is from the gate, m;
 * where it lies among its map's land round it (relief.ts shapeFrom: a valley's floor, a ridge, a closed hollow's depth).
 */
export type Land = { over: number; high: number; mid: number; belts: number; rugged: number; q: V3; gate: number; shape: [number, number, number]; mean?: number; summer?: number; rain?: number; term?: number; water?: WaterHere };
/** As much with no planet: the land flat, round the gate. */
const flatLand = (x: number, z: number): Land => ({ over: 0, high: Infinity, mid: 0, belts: 0, rugged: 0, q: flatPoint(x, z), gate: Math.hypot(x, z), shape: [0, 0, 0] });
/**
 * The planet as its finest terrain reads it (globe.ts, docs/PLANET_TERRAIN_PLAN.md phase 5): the map's frame's way to a place of the flat land, and
 * back; the land's numbers the way q (its map's level read whole, exactly, as the graphics card's height maker reads it: lod.ts whole); its map's
 * levels' version (each tile in or out of it changes what is read).
 */
export type LeafLand = {
  toMap: (x: number, z: number) => V3;
  at: (q: V3) => Land & { whole: boolean };
  version: () => number;
};
let leafLand: LeafLand | null = null;
/** Its map's version, in how fine it is held: anything kept of its heights is read again once it changes. */
export const landVersion = () => leafLand?.version() ?? 0;
export const limits = { sea: -Infinity };
/** Whether its sea reaches a place of the chart (globe.ts tells it): not a hollow lower than it, which is land (globeMap.ts SEA_OVER). */
let seaReaches: (x: number, z: number) => boolean = () => true;
/** Its sea's level at a place whose ground stands at `y` there, m over the gate's ground: -Infinity where that lies lower than a sea that does not reach it. */
export const seaAt = (x: number, z: number, y: number): number => (y < limits.sea + 5 && !seaReaches(x, z) ? -Infinity : limits.sea);
/**
 * The gate's own climate, what grows round it (globeGlsl.ts `u_here`: the same): its summer's warmth at its ground, °C, its rain, m a year, how fast
 * its air cools with height, °C a m, Köppen's dry edge there, m a year (climate.ts edgeOf). As a 2D forest's till the planet says.
 */
export const here = { summer: 20, rain: 1.2, lapse: 0.0065, edge: 0.54, half: 10, term: 0.14, driest: 0.06 };
/** And as it was before any planet said: what another world placed in this one's stead starts from (planet.ts setWorld). */
const HERE_FIRST = { ...here };
/** Its craters (craters.ts: its map's, globe.ts; none with no planet). */
export const craters: { world: CraterWorld } = { world: NO_CRATERS };
export const planetLand = (at: typeof planetAt, sea: number, climate: typeof here, leaf: LeafLand | null = null, world: CraterWorld = NO_CRATERS, reaches: typeof seaReaches = () => true) => {
  seaReaches = reaches;
  planetAt = at;
  leafLand = leaf;
  limits.sea = sea;
  craters.world = world;
  Object.assign(here, climate);
  kept.clear();
  leafKept.clear();
  leafWet.clear();
};
/** Its summer's warmth so high over the gate's ground, °C. */
export const summerAt = (y: number, c: typeof here = here) => c.summer - c.lapse * y;
const SHARES = new Float32Array(N_COVERS);
/**
 * How wooded a spot is (docs/LAND_UP_CLOSE_PLAN.md phase 3): its cover there (cover.ts, as the far land is painted: the same choice, crisp), the
 * woods' share of it (WOODED); what the trees stand by. Its place (x, z), so high (y), in that climate.
 */
/**
 * The last spot `woodedAt` judged, and what grows there: its trees' share, how big they grow (1 well within their woods, down to THIN.smallest at
 * their limit), how many of them are firs (1 in the taiga, 0 in the jungle and the savanna, the woods' cover.ts firShare). docs/LAND_UP_CLOSE_PLAN.md
 * phase 5. And its ground (what a step there sounds of, tuner/camera/hearing.ts `underFoot`): its cover, whether it is bare rock too steep for
 * soil, whether it lies in the planet's south (its seasons a half year on). And its climate as its cover was chosen by it (its rain over its dry edge, its summer's
 * warmth and its year's, °C, the choosing field): what else lies there goes by it (thingPlaces.ts).
 */
export const TREE = { x: NaN, z: NaN, y: NaN, c: null as typeof here | null, wooded: 0, size: 1, firs: 0.5, cover: null as Cover | null, steep: false, south: false, wets: 1, summer: 20, warm: 10, field: 0, stand: [0, 0, 1] as Stood, low: NO_WATER_BY, spring: false, ash: false, lies: [0, 0, 0] as [floor: number, ridge: number, sunny: number] };
/** (`slope`: its big forms' there along x and z, where it is known: `bigSlope`.) A place's covers' shares (SHARES: cover.ts coverWeights, COVERS' order), as the planet terrain's land has them (glTrial.ts coversHere): its climate, its choosing field, how its slope lies. */
function sharesAt(x: number, z: number, y: number, c: typeof here, slope?: readonly [number, number], wide = 0) {
  // (Where it lies and how its slope faces, by its big forms as the land's colours have it: cover.ts shiftedBy, docs/LAND_UP_CLOSE_PLAN.md phase 4.)
  const shape = planetAt ? planetAt(x, z).shape : ([0, 0, 0] as const);
  const [dx, dz] = slope ?? bigSlope(x, z);
  const k = 1 / Math.hypot(1, dx, dz);
  const [north, lat] = points.north(x, z);
  const sunny = -Math.sign(lat) * smooth(0.05, 0.3, Math.abs(lat)) * (-dx * k * north[0] - dz * k * north[1]);
  const [summer, rain] = shiftedBy(summerAt(y, c), c.rain, shape[0], shape[1], shape[2], sunny);
  LIES[0] = shape[0];
  LIES[1] = shape[1];
  LIES[2] = sunny;
  const climate = coverClimate(summer, rain, c.half, c.term, c.driest, 0);
  const field = choiceAt(points.at(x, z));
  // (Its borders so wide (`wide`, m) as the field changes across it, as the ground's are a pixel wide: glTrial.ts coversHere.)
  const soft = wide > 0 ? 0.6 * (Math.abs(choiceAt(points.at(x + wide, z)) - field) + Math.abs(choiceAt(points.at(x, z + wide)) - field)) + 0.002 : 0;
  const over = y - (Number.isFinite(limits.sea) ? limits.sea : 0);
  const above = over < 5 && Number.isFinite(limits.sea) && !seaReaches(x, z) ? inland(over) : over;
  // (Its craters, on a world without water, where its height is near the ones that part its covers: cover.ts CRATER_NEAR, as the card has it.)
  const near = Math.abs(above - worldKit.high) < CRATER_NEAR || Math.abs(worldKit.oldSea - above) < CRATER_NEAR;
  // (How wet it is there: wetGround.ts.)
  const water = worldKit.noWater > 0.5 ? DRY_LAND : watersHere(x, z);
  WET.low = water.depth <= CLEAR || water.tides || water.salt > SALTED || water.gravel > BARRED.gravel ? NO_WATER_BY : -water.depth;
  WET.run = water.still ? 0 : 1;
  WET.tan = Math.hypot(dx, dz);
  WET.floor = shape[0];
  WET.tide = planetAt && Math.abs(above) < 2 * TIDE.top && WET.tan < TIDE.flat[1] ? tideOf(lookAt(points.at(x, z), 'country'), WET.low) : 0;
  coverWeights(climate, field, soft, SHARES, worldKit, above, worldKit.noWater > 0.5 && near ? craterHeight(x, z) : 0, planetAt ? WET : DRY_HERE);
  // (Its lava and its ash over them all: fire.ts.)
  if (planetAt && fires.all.length) fired(SHARES, climate, field, fireOf(planetAt(x, z).q, wide), worldKit, above);
  BURNT.field = planetAt && fires.all.length && above > 0 ? FIRE.field : -1e5;
  BURNT.pool = FIRE.pool;
  BURNT.ash = planetAt && fires.all.length ? ASH.share : 0;
  // (Their water enough for its plants, whatever its rain: wetGround.ts WATERED.)
  climate.wets = wateredBy(climate.wets, wateredShare(SHARES));
  return { climate, field, k, lat };
}
/** How far inside a hot springs' field the last spot `sharesAt` judged lies, m, and inside its nearest pool (fire.ts). */
export const BURNT = { field: -1e5, pool: -1e5, ash: 0 };
/** How wet the last spot `sharesAt` judged is. */
const WET: WetHere = { ...DRY_HERE };
/** Where the last spot `sharesAt` judged lies: its valley's floor, its ridge (relief.ts shapeFrom), how sunny its slope (cover.ts shiftedBy). */
const LIES = [0, 0, 0];
/** How far its woods' trees are grown there (fewer, smaller towards their limit: never none within their woods, the field leaving them in islands). */
const grownAt = (climate: ReturnType<typeof coverClimate>, field: number) =>
  smooth(0, THIN.within, forestMargin({ ...climate, wets: climate.wets * (1 + MED_THIN * SHARES[COVERS.indexOf('mediterranean')]!) }, field));
/** What grass is told of a place's covers (`coversAt`): each one's share, the only one where there is but one (-1: none), how far north it is (1 the north's seasons, 0 the south's), how many of its woods' trees are left (THIN). */
export type Covered = { shares: Float32Array; only: number; north: number; thin: number };
/**
 * A place's covers as the planet terrain's ground has them (glTrial.ts coversHere), for the grass on it: their borders soft over `wide` m (as the
 * ground's are over a pixel), so that read between places so far apart, a border lies where the ground has it. `slope`: its big forms' (`bigSlope`).
 */
export function coversAt(x: number, z: number, y: number, wide: number, slope?: readonly [number, number], c: typeof here = climates.at(x, z, y)): Covered {
  const { climate, field, lat } = sharesAt(x, z, y, c, slope, wide);
  // (No grass in its lakes, its rivers, nor on their salt and their gravel: as on bare rock, nearWater.ts.)
  const water = planetAt ? (planetAt(x, z).water ?? NO_WATER_HERE) : NO_WATER_HERE;
  // (On wet ground down to its water's edge: wetGround.ts.)
  const wet = isWet(COVERS[SHARES.indexOf(Math.max(...SHARES))]!);
  if (BURNT.field > 0 || (water !== NO_WATER_HERE && ((wet ? watersHere(x, z).depth > -0.03 : barredBy(watersHere(x, z))) || riverWithin(water, 0.7 * wide)))) {
    SHARES.fill(0);
    SHARES[COVERS.indexOf('bare rock')] = 1;
  }
  return { shares: SHARES.slice(), only: SHARES.findIndex((s) => s > 0.999), north: smooth(-0.05, 0.05, lat), thin: THIN.fewest + (1 - THIN.fewest) * grownAt(climate, field) };
}
/** So many covers have room in a place's numbers (packCovers): as many as there are since the biomes plan's phase 9 (cover.ts COVERS): one more asks for wider numbers here and in treePlaces.ts COVER_BITS. */
export const COVER_ROOM = 32;
/**
 * A square's covers in two numbers a card keeps whole (under 2^24), read by its tufts (turf.ts TUFT_VS): its two most, how far north it is, how many of
 * its trees are left, and how much of the first at each corner (x, then z), in 31sts: between them, a tuft stands on the first where that is over a half.
 * At a place in the square (s, t: a far card's own): the one cover there.
 */
export function packCovers([a, b, c, d]: readonly [Covered, Covered, Covered, Covered], place?: readonly [number, number]): [number, number] {
  const four = [a, b, c, d];
  const [s, t] = place ?? [0.5, 0.5];
  const by = [(1 - s) * (1 - t), s * (1 - t), (1 - s) * t, s * t];
  const most = (but: number) => {
    let [k, of] = [but === 0 ? 1 : 0, -1];
    for (let i = 0; i < N_COVERS; i++) {
      const v = i === but ? -1 : by[0]! * a.shares[i]! + by[1]! * b.shares[i]! + by[2]! * c.shares[i]! + by[3]! * d.shares[i]!;
      if (v > of) [k, of] = [i, v];
    }
    return k;
  };
  const same = a.only >= 0 && four.every((v) => v.only === a.only);
  const top = same ? a.only : most(-1);
  const second = same || place ? top : most(top);
  const of = four.map((v) => (same || place ? 31 : Math.round(31 * (v.shares[top]! + v.shares[second]! > 0 ? v.shares[top]! / (v.shares[top]! + v.shares[second]!) : 1))));
  const thin = four.reduce((sum, v) => sum + v.thin, 0) / 4;
  return [top + 32 * (second + 32 * (Math.round(15 * a.north) + 16 * (of[0]! + 32 * of[1]!))), Math.round(255 * Math.min(1, Math.max(0, thin))) + 256 * (of[2]! + 32 * of[3]!)];
}
export function woodedAt(x: number, z: number, y: number, c: typeof here = here): number {
  if (x === TREE.x && z === TREE.z && y === TREE.y && c === TREE.c) return TREE.wooded;
  const { climate, field, k, lat } = sharesAt(x, z, y, c);
  let w = 0;
  for (let i = 0; i < N_COVERS; i++) w += SHARES[i]! * WOODED[COVERS[i]!];
  // (A savanna's trees off its fires' patches; a desert's cacti where its world has them: cover.ts CACTI, FIRE, forms.ts.)
  const savanna = COVERS.indexOf('savanna');
  if (SHARES[savanna]!) w -= SHARES[savanna]! * WOODED.savanna * (1 - unburnt(lookAt(points.at(x, z), 'fire')));
  if (has(worldForms().bits, 'cactus')) w += SHARES[COVERS.indexOf('desert')]! * CACTI;
  // (A lifeless world's beach grows no palm: its kit. A tussock moor's giant rosettes on the hot belt's high moors alone: cover.ts ROSETTES.)
  w -= SHARES[COVERS.indexOf('beach')]! * WOODED.beach * worldKit.noPlants;
  w += SHARES[COVERS.indexOf('tussock moor')]! * ROSETTES * smooth(MOOR.hot[0], MOOR.hot[1], climate.warm);
  // (An evergreen forest's dry side, its gums', more sky than leaf: treePlaces.ts EVERGREEN_BY.)
  w -= SHARES[COVERS.indexOf('evergreen forest')]! * EVERGREEN_BY.sparse * gumsBy(climate.wets);
  // (A marsh's a step above its water, a swamp's fewer in deep water: wetGround.ts wetTrees.)
  const marsh = COVERS.indexOf('marsh');
  const swamp = COVERS.indexOf('swamp forest');
  w -= SHARES[marsh]! * WOODED.marsh * (1 - wetTrees('marsh', WET.low)) + SHARES[swamp]! * WOODED['swamp forest'] * (1 - wetTrees('swamp forest', WET.low));
  const grown = grownAt(climate, field);
  // (On lava and on ash, none where no wood would stand there, nor where nothing grows; in a hot springs' field, dead ones alone: fire.ts SPRING_TREES.)
  w -= SHARES[COVERS.indexOf('old lava')]! * WOODED['old lava'] * Math.max(worldKit.noPlants, 1 - grown);
  w += BURNT.ash * ASH_SNAGS * Math.min(1 - worldKit.noPlants, grown);
  if (BURNT.field > SPRING_TREES.from) w = BURNT.pool > SPRING_TREES.pool || BURNT.field > SPRING_TREES.to ? 0 : w * SPRING_TREES.dead;
  // (None on the bare rock of slopes too steep for soil: its height over the sea, globeGlsl.ts steepOver.)
  const rock = STEEP_ROCK.ny - k + STEEP_ROCK.perM * (y - (Number.isFinite(limits.sea) ? limits.sea : 0) - STEEP_ROCK.from);
  w *= 1 - smooth(-0.01, 0.01, rock);
  const cover = COVERS[SHARES.indexOf(Math.max(...SHARES))];
  Object.assign(TREE, { x, z, y, c, spring: BURNT.field > SPRING_TREES.from, ash: BURNT.ash > 0.5, wooded: w * (THIN.fewest + (1 - THIN.fewest) * grown), size: THIN.smallest + (1 - THIN.smallest) * grown, firs: cover === 'taiga' ? TAIGA_FIRS : cover === 'jungle' || cover === 'savanna' || cover === 'evergreen forest' || cover === 'mediterranean' || cover === 'heath and moor' || cover === 'temperate rainforest' || isWet(cover ?? null) ? 0 : firShare(climate.warm, field), cover: cover ?? null, steep: rock > 0, south: lat < 0, wets: climate.wets, summer: climate.summer, warm: climate.warm, field, low: WET.low, stand: standOf(SHARES, LIES[0]!, LIES[1]!, LIES[2]!), lies: [LIES[0]!, LIES[1]!, LIES[2]!] });
  return TREE.wooded;
}
/** How much grass, shrubs and flowers there can be so high, 0 to 1: drier and colder than trees bear. */
export const grassyAt = (y: number, c: typeof here = here) => smooth(0.35, 1.3, c.rain / c.edge) * smooth(3, 7, summerAt(y, c));
/**
 * The climate at a place of the chart whose ground stands y over the gate's, as here has it (globe.ts sets it: the map's there); with no planet,
 * the gate's. What stands on the planet terrain grows by the climate of its own place (treePlaces.ts, thingPlaces.ts): the same whatever the chart.
 */
export const climates = { at: (_x: number, _z: number, _y: number): typeof here => here };

/** The land, m over the gate's ground: the planet's (globe.ts), its hills and its ranges (globeGlsl.ts highAt and overAt: the same). */
export function farHeight(x: number, z: number): number {
  const land = planetAt ? planetAt(x, z) : flatLand(x, z);
  const relief = floored(ownAt(land.q, land.belts, land.rugged, false), land.shape[0], ownRise());
  if (!Number.isFinite(land.high)) return land.over + shored(land.high, land.mid, relief, ownAbout(land.belts));
  return land.over - land.high + shoredOver(land, relief, ownAbout(land.belts));
}

export function heightAt(x: number, z: number): number {
  return landOf(planetAt ? planetAt(x, z) : flatLand(x, z));
}
/** Its forms by its climate (relief.ts FORMED), from its map's numbers there (globe.ts yearOf); none with no planet. */
const formOf = ({ mean, rain, term }: Land): Formed => (mean === undefined ? UNFORMED : formedBy(mean, rain!, term!));
/**
 * Its map's height over its sea and its relief's share of it, by its own water (nearWater.ts): its rivers' plains, its shores' low land; how high it stands over
 * that water left in `OVER`, how much of its bumps is let be in `BANKS`. GLSL landAt: the same.
 */
let OVER = 0;
function shoredOver({ high, mid, rugged, water = NO_WATER_HERE }: Land, relief: number, about: number): number {
  const banks = banksAt(water, high);
  OVER = overWater(banks.base, water[SURFACE]!, water[CALM]!);
  return banks.base + shored(OVER, mid * banks.mid, ...hilly(relief, about, lowOf(about, rugged), banks));
}
/** The water where the land was last read (`landOf`): nearWater.ts `WETNESS`, its heights over the gate's ground; its salt and its gravel. */
const WATER_READ = { depth: CLEAR, surface: -Infinity, salt: 0, gravel: 0, sea: false, still: false, tides: false };
/** Its live volcanoes (globe.ts sets them: fire.ts), and those near where the land was last read: asked again once it is read `FIRES_KEPT` m off. */
export const fires: { all: readonly Fire[] } = { all: [] };
const FIRES_KEPT = 3000;
const BY = { all: fires.all, at: [NaN, 0, 0] as V3, near: [] as Fire[] };
const FIRE = noFire();
/** Those near the point q of the planet (`Land.q`). */
export function firesBy(q: V3): readonly Fire[] {
  if (!fires.all.length) return fires.all;
  if (BY.all !== fires.all || !(Math.hypot(q[0] - BY.at[0], q[1] - BY.at[1], q[2] - BY.at[2]) < FIRES_KEPT)) Object.assign(BY, { all: fires.all, at: [...q], near: firesNear(fires.all, q, FIRES_KEPT) });
  return BY.near;
}
/** What fire made of the planet's point q, as seen by pieces `px` m apart (fire.ts): written over each time. */
export const fireOf = (q: V3, px = 0): FireHere => fireAt(q, firesBy(q), px, FIRE);
/** How far inside molten rock a place of the chart lies, m (under 0: how far from it); whether any live volcano reaches near it at all. */
export const moltenAt = (x: number, z: number) => (planetAt ? fireOf(planetAt(x, z).q).molten : -1e5);
export const moltenNear = (x: number, z: number) => planetAt !== null && fires.all.length > 0 && firesBy(planetAt(x, z).q).some((v) => v.active);
/** How much of its relief fire lets be, and what it laid over it, m (fire.ts levelled, its lava, its pools); as it was round the gate. GLSL landAt: the same. */
const levelledOf = (h: FireHere, gate: number) => 1 - (1 - levelled(h)) * apronAt(gate);
const laidOver = (h: FireHere, gate: number, px = 0) => (h.thick + pooled(h, px)) * apronAt(gate);
/** The land where the planet's numbers are these (`planetAt`'s, or `LeafLand`'s at): its own relief over them. */
export function landOf(land: Land): number {
  const { over, high, mid, belts, rugged, q, gate, shape, mean, summer, rain, term } = land;
  const form = formOf(land);
  // (Its lava over it, its springs' ground level: fire.ts; none round the gate.)
  const burnt = fireOf(q);
  const even = levelledOf(burnt, gate);
  const held = SMOOTHED * (1 - even);
  const relief = floored(footed(heldRelief(q, belts, rugged, held, held, SLOPE, form), ownAbout(belts), form.foot), shape[0], ownRise());
  const fine = ownFine(q);
  if (!Number.isFinite(high)) return over + shored(high, mid, relief, ownAbout(belts)) + bumped(high) * (FINE_AT_GATE + (fine - FINE_AT_GATE) * apronAt(gate));
  // (Its finest bumps evened out towards their height at the gate, never down to nothing: the gate on the land's own height, in no pit.)
  // (Its relief kept to its mean on a valley's floor: docs/LAND_UP_CLOSE_PLAN.md phase 2.)
  // (Less of all three near its sea's level, its lake's, its river's: relief.ts `BY_SEA`, nearWater.ts.)
  // (Its frost's cracks where its year is cold, its peat's gullies where it is wet and cool, none round the gate: relief.ts frostAt, peatAt, its map's
  // year, summer and rain; its relief's slopes as ownAt left them.)
  // (Its craters, none round the gate: relief.ts cratersAt, by its ground's age there.)
  const water = land.water ?? NO_WATER_HERE;
  const h = laidOver(burnt, gate) + shoredOver(land, relief, ownAbout(belts)) + bumped(OVER) * BANKS.bumps * even * (FINE_AT_GATE + (fine - FINE_AT_GATE) * apronAt(gate)) + (mean === undefined || summer === undefined ? 0 : (frostAt(q, mean, summer) + peatAt(q, mean, summer, rain! / Math.max(0.02, 0.02 * mean + term!), SLOPE[3]!)) * apronAt(gate) * frostShore(OVER) * BANKS.bumps) + (craters.world.rate > 0 ? cratersAt(q, upOf(q), high, 0, craters.world) * apronAt(gate) : 0);
  if (water === NO_WATER_HERE) {
    [WATER_READ.depth, WATER_READ.surface, WATER_READ.salt, WATER_READ.gravel, WATER_READ.sea, WATER_READ.still, WATER_READ.tides] = [CLEAR, -Infinity, 0, 0, false, false, false];
    return over - high + h;
  }
  // Its rivers' beds cut into it, its water (nearWater.ts).
  const wet = waterOn(water, h, threadsAt(q, water), 0, WETNESS);
  [WATER_READ.depth, WATER_READ.surface, WATER_READ.salt, WATER_READ.gravel, WATER_READ.sea] = [wet.depth, wet.depth > 0 ? over - high + wet.surface : -Infinity, water[SALT]!, Math.max(water[GRAVEL]!, bedGravel(water)), wet.depth > 0 && Math.abs(wet.surface) < 0.5];
  // (Whether it is a lake's or a river's; whether the sea's own, as high over it as over its sea: wetGround.ts.)
  WATER_READ.still = Math.abs(water[SURFACE]! - wet.ground - wet.depth) < 1e-3;
  WATER_READ.tides = seasOwn(-wet.depth, wet.ground);
  return over - high + wet.ground;
}
/** The water of its own a place has (nearWater.ts), its lake's or its river's, not its sea's: how deep it is (m; under 0, how high the ground stands over it, down to CLEAR), its surface, m over the gate's ground (-Infinity: none); its salt and its gravel (globeMap.ts WET); whether it is the sea's drawn there, a lake's and not a river's, the sea's own level's. Kept for the place asked last. */
export type Waters = { depth: number; surface: number; salt: number; gravel: number; sea: boolean; still: boolean; tides: boolean };
const DRY_LAND: Waters = { depth: CLEAR, surface: -Infinity, salt: 0, gravel: 0, sea: false, still: false, tides: false };
let watersAt: { x: number; z: number; version: number; of: Waters } | null = null;
export function watersHere(x: number, z: number): Waters {
  if (!planetAt) return DRY_LAND;
  const version = leafLand?.version() ?? 0;
  if (watersAt && watersAt.x === x && watersAt.z === z && watersAt.version === version) return watersAt.of;
  const land = planetAt(x, z);
  let of = DRY_LAND;
  if (land.water && land.water !== NO_WATER_HERE) {
    landOf(land);
    of = { ...WATER_READ };
  }
  watersAt = { x, z, version, of };
  return of;
}
/**
 * Whether its water stands frozen there now, `deep` m of it: all year where its summer stays cold, else while its season is (nearWaterPaint.ts waterOver: the same
 * line, its ragged edge aside): walked on (`groundAt`).
 */
export function frozenAt(x: number, z: number, deep: number): boolean {
  const c = climates.at(x, z, heightAt(x, z));
  const summer = summerAt(heightAt(x, z), c);
  const sooner = 1.5 * smooth(-300, 0, -deep);
  const turn = Math.cos(2 * Math.PI * (season.phase - 0.25 - LAG));
  const north = smooth(-0.05, 0.05, points.north(x, z)[1]);
  const now = summer - c.half + c.half * turn * (2 * north - 1);
  return summer - sooner < 0.5 || now < SNOW.at + sooner;
}
/** Its craters' height at a place, m (none round the gate): what its covers are told by on a world without water (cover.ts coverWeights `crater`). */
export function craterHeight(x: number, z: number): number {
  if (craters.world.rate <= 0 || !planetAt) return 0;
  const { q, high, gate } = planetAt(x, z);
  return cratersAt(q, upOf(q), high, 0, craters.world, CRATERS_FOR_COVERS) * apronAt(gate);
}
/** The way out of the planet at its point q (relief.ts pointOf: its middle R under OWN_AT). */
const upOf = (q: V3): V3 => {
  const r = points.radius;
  return [(q[0] - OWN_AT[0]) / r, (q[1] - OWN_AT[1] + r) / r, (q[2] - OWN_AT[2]) / r];
};
/** How finely its big forms are seen, m (terrain.ts BIG_FORMS, faded as the card fades a piece so wide: GEOMETRY), and their slope's parts as they are read. */
const FORMS = GEOMETRY * BIG_FORMS;
const BIG = [0, 0, 0, 0, 0, 0];
/**
 * Its big forms' height there, m over the gate's ground: as the planet terrain keeps them beside its own (terrainGlsl.ts pass 1's second height). What
 * grows there is chosen by their slope, on the card (glTrial.ts coversHere) as here (`sharesAt`): by the bumps' under one's feet, some 18° over 47 m,
 * the grass stood on a desert's bare soil and left green land bare, tens of metres off its own ground's border (2026-12-12).
 */
export function bigHeight(x: number, z: number): number {
  const land = planetAt ? planetAt(x, z) : flatLand(x, z);
  const { over, high, mid, belts, rugged, q, gate, shape } = land;
  const form = formOf(land);
  const burnt = fireOf(q, BIG_FORMS);
  const even = levelledOf(burnt, gate);
  const held = FORMS + SMOOTHED * (1 - even);
  const relief = floored(footed(heldRelief(q, belts, rugged, held, held, BIG, form), reliefAbout(belts, BIG), form.foot), shape[0], BIG[4]!);
  const fine = heldFine(q, FORMS, BIG);
  if (!Number.isFinite(high)) return over + shored(high, mid, relief, reliefAbout(belts, BIG)) + bumped(high) * (FINE_AT_GATE + (fine - FINE_AT_GATE) * apronAt(gate));
  const h = laidOver(burnt, gate, BIG_FORMS) + shoredOver(land, relief, reliefAbout(belts, BIG)) + bumped(OVER) * BANKS.bumps * even * (FINE_AT_GATE + (fine - FINE_AT_GATE) * apronAt(gate));
  return over - high + (land.water && land.water !== NO_WATER_HERE ? waterOn(land.water, h, threadsAt(q, land.water), BIG_FORMS, WETNESS).ground : h);
}
/** Their slope there along x and z (rise over run). */
export const bigSlope = (x: number, z: number): [number, number] => [(bigHeight(x + 5, z) - bigHeight(x - 5, z)) / 10, (bigHeight(x, z + 5) - bigHeight(x, z - 5)) / 10];
/** How thick the wood is, 0 to 1: glades in it. */
/**
 * The woods (turf.ts `woodsAt`, the same; the owner, 2026-12-10: one pattern from space to the gate): their country, woods where it is over `over`
 * (the far land's), half of it, so `steep`ly; groves and glades in it (the near land's), their edges so `soft`; `mean`: the share of all the land.
 */
export const WOODS = { at: 0.5, steep: 3, over: 0.4, soft: 0.11, mean: 0.72 } as const;
/** How much of the land the groves cover where their threshold is t: 1 - smoothstep of t between these (measured over 400,000 places). */
export const WOODS_COVER = ['0.14', '0.86'] as const;
/**
 * The planet's point under a place of the chart, where the look of the land is read (look.ts lookPoint; globe.ts sets it): the same wherever the
 * chart is centred. With no planet, as flat.
 */
export const points = {
  at: (x: number, z: number): V3 => [x, 0, z],
  /** And the place of the chart the way d is at (globe.ts flatAt), on a planet of so great a radius, m. */
  chart: (d: V3): { x: number; z: number } => ({ x: d[0] * 7.5e6, z: d[2] * 7.5e6 }),
  radius: 7.5e6,
  /** A way of the planet's map in the gate's frame (globeMap.ts offMap: globe.ts tells it): where the planet's own lattices lie (treePlaces.ts). */
  fromMap: (q: V3): V3 => q,
  /** The way north along the chart where a place is (its x, its z), and its latitude's sine: globe.ts tells it (none: north the chart's -z). */
  north: (_x: number, _z: number): [[number, number], number] => [[0, -1], 0.5],
};
/** Wooded country over some hundreds of metres, 0 to 1 (turf.ts `broadAt`). */
const broadIn = (p: V3) => lookAt(p, 'broad') * 0.6 + lookAt(p, 'broad2') * 0.4;
export const broadOf = (x: number, z: number) => broadIn(points.at(x, z));
/**
 * How a place's trees stand (cover.ts standOf, docs/biomes-plan/10): how closed their roof is (1: one roof and the gaps of fallen trees; 0: the woods'
 * groves and glades of old), how fine its gaps (0 the woods', 1 the jungle's), what their noise opens them over.
 */
export type Stood = readonly [closed: number, fine: number, over: number];
/** The woods' groves and glades of old, every cover's that says nothing of how its trees stand. */
export const GROVES: Stood = [0, 0, 1];
/**
 * The gaps of fallen trees in a closed roof: their noise, of the groves' two (38 and 15 m) or the finer jungle's (15 and 11 m); their edges so `soft`;
 * how much of the land is under their noise's threshold t, smoothstep of t between these (measured, as WOODS_COVER: within 0.016 for both). The woods'
 * at 0.74, 5.9 % of the land in gaps, 2.8 a hectare, 230 m² on average (S227, S228); the jungle's at 0.76, 4.6 %, smaller (S230).
 */
export const GAPS = { soft: 0.02, cover: ['0.17', '0.83'] } as const;
const gapNoise = (p: V3, fine: number) => (1 - fine) * (0.5 * lookAt(p, 'close') + 0.5 * lookAt(p, 'close2')) + fine * (0.6 * lookAt(p, 'close2') + 0.4 * lookAt(p, 'tops'));
/** (At the planet's point there, look.ts lookPoint: what its trees stand by, treePlaces.ts; how they stand there, `m`.) turf.ts woodsBy: the same. */
export const woodBy = (p: V3, m: Stood) => {
  let groves = 0;
  if (m[0] < 1) {
    const t = WOODS.at - WOODS.steep * (broadIn(p) - WOODS.over);
    groves = smooth(t - WOODS.soft, t + WOODS.soft, lookAt(p, 'close') * 0.75 + lookAt(p, 'close2') * 0.25);
  }
  const closed = m[0] > 0 ? 1 - smooth(m[2] - GAPS.soft, m[2] + GAPS.soft, gapNoise(p, m[1])) : 0;
  return groves + (closed - groves) * m[0];
};
/**
 * How near a gap's or a wood's edge a place is where its trees stand so (`m`): 0 within, 1 at it, so far into the gap's noise (`EDGE`) or past the groves'
 * soft edge: where the young grow (treePlaces.ts AGES). turf.ts edgesBy: the same.
 */
export const EDGE = 0.08;
export const edgeBy = (p: V3, m: Stood) => {
  let groves = 0;
  if (m[0] < 1) {
    const t = WOODS.at - WOODS.steep * (broadIn(p) - WOODS.over);
    groves = 1 - smooth(t, t + WOODS.soft + EDGE, lookAt(p, 'close') * 0.75 + lookAt(p, 'close2') * 0.25);
  }
  const closed = m[0] > 0 ? smooth(m[2] - EDGE, m[2], gapNoise(p, m[1])) : 0;
  return groves + (closed - groves) * m[0];
};
/** How much of the land the trees stand on where they stand so (`m`), on the whole: as woodBy's mean, close or from afar. turf.ts woodsMean: the same. */
export const woodsMean = (m: Stood) => (1 - m[0]) * WOODS.mean + m[0] * smooth(Number(GAPS.cover[0]), Number(GAPS.cover[1]), m[2]);
/** The woods' groves of old there. */
export const woodIn = (p: V3) => woodBy(p, GROVES);
export const wood = (x: number, z: number) => woodIn(points.at(x, z));
/** What stands round the gate and its DHD keeps off them by its reach (lib/mount.ts `reach`: solid things clear of each other), m. */
const GATE_ROOM = 3.6;
const DHD_ROOM = 1.5;
/**
 * Where the kawoosh comes out (the owner's request, 2026-12-09: "an exclusion zone in front of it to prevent stuff from appearing in front"): as long and
 * as wide as the biggest the owner's numbers make it (lib/vortex.ts `roomiest`), and as far as it may lean, m: nothing stands there.
 */
export const KAWOOSH = (() => {
  const most = roomiest(VORTEX_DEFAULTS);
  return { wide: Math.max(GATE_ROOM, most.head + most.lean), long: most.length + most.lean };
})();
/** And 2 m more all round: in front of the gate always clear (the owner's, 2026-12-10). */
export const KAWOOSH_MARGIN = 2;
/** Whether something reaching so far round it (`room`, m) would stand in front of the gate, where the kawoosh comes out, or within its margin (x, z m from the gate). */
const before = (x: number, z: number, room: number) => Math.abs(x) < KAWOOSH.wide + KAWOOSH_MARGIN + room && z > -room && z < KAWOOSH.long + KAWOOSH_MARGIN + room;
/**
 * Where the puddle jumper is parked by every gate, for trying it (the owner, 2026-12-14: "Put a jumper down near all gates for testing purposes. Make an
 * exclusion zone for trees etc, so it doesn't spawn inside one"; camera/jumperHere.ts): beside the gate on its right as one comes out (the DHD on its left),
 * well within its own flat ground (`APRON`), clear of where the kawoosh comes out; its middle x and z m from the gate, turned as glShip.ts `Parked` (half
 * a turn: its nose towards the gate's back, its ramp towards its front). The same by every gate: the land there is as flat on every planet. What it covers
 * (`SHIP_ROOM`, m from its middle, with its ramp down: half its width, to its nose, to its ramp's end; ships/shape.ts `JUMPER`, ramp.ts `RAMP`, 9.11 m
 * long, 3.61 m wide, its ramp 2.42 m) and so much more all round, more behind its ramp, where one walks up to it (`SHIP_MARGIN`).
 */
export const SHIP_SPOT = { x: 11, z: 2, yaw: Math.PI } as const;
export const SHIP_ROOM = { half: 1.81, nose: 4.56, ramp: 6.98 } as const;
export const SHIP_MARGIN = { side: 1, ramp: 2 } as const;
/** Whether something reaching so far round it (`room`, m) x and z m from the gate would stand on the jumper's place, or within its margin. */
export const onShip = (x: number, z: number, room: number) =>
  Math.abs(x - SHIP_SPOT.x) < SHIP_ROOM.half + SHIP_MARGIN.side + room &&
  z > SHIP_SPOT.z - SHIP_ROOM.nose - SHIP_MARGIN.side - room &&
  z < SHIP_SPOT.z + SHIP_ROOM.ramp + SHIP_MARGIN.ramp + room;
/** Whether something so wide (its room, m) x and z m from the gate, whatever the chart, keeps clear of it, of the DHD, of where the kawoosh comes out and of the jumper parked by it (what lies among the trees: glThings.ts). */
export const clearBy = (x: number, z: number, room: number) =>
  Math.hypot(x, z) > GATE_ROOM + room && Math.hypot(x + 4.1, z - 4.6) > DHD_ROOM + room && !before(x, z, room) && !onShip(x, z, room);
/** The same for a tree whose crown reaches so far (m), x and z m from the gate whatever the chart: half its crown over their edges, none of it in front of the gate. */
export const clearOfGate = (x: number, z: number, reach: number) => clearBy(x, z, 0.5 * reach) && !before(x, z, reach);

export function pieceAt(px: number, pz: number): Piece {
  const [x0, z0] = [px * PIECE, pz * PIECE];
  // (One more all round, for how it slopes at its edges.)
  const side = CELLS + 3;
  const step = PIECE / CELLS;
  const heights = new Float32Array(side * side);
  for (let j = 0; j < side; j++) for (let i = 0; i < side; i++) heights[j * side + i] = heightAt(x0 + (i - 1) * step, z0 + (j - 1) * step);
  return { x: x0, z: z0, heights };
}

/**
 * How the land walked on is worked out (docs/PLANET_TERRAIN_PLAN.md phase 5): as the planet terrain's finest pieces draw it (`leaf`: the game's), or
 * in triangles of 2 m on the chart: without a planet (the event horizon's tool, some tests).
 */
export const walked = { leaf: true };
/**
 * The ground one stands on, m over the gate's ground: the land as it is drawn, which `heightAt` is some centimetres off (a decimetre or two where
 * the finest bumps curve most): the planet terrain's finest pieces' triangles (quadtree.ts LEAF), each square of their grid cut along its main
 * diagonal as glTerrain.ts draws it, their corners' heights read as its height maker reads them (terrainGlsl.ts landAt; the map's place exact there,
 * terrain.ts exactRead). Under the sea, its bed (the terrain draws the sea's surface over it).
 */
export function groundAt(x: number, z: number): number {
  const bed = bedAt(x, z);
  if (!leafWet.size) return bed;
  const top = waterTop(x, z);
  return top > bed && frozenAt(x, z, top - bed) ? top : bed;
}
/** Its lake's or its river's surface over a place, as it is drawn (its finest pieces' triangles, each corner its water's where that is over it), m over the gate's ground; -Infinity where there is none. */
export function waterTop(x: number, z: number): number {
  const leaf = leafLand;
  if (!leaf || !walked.leaf || !leafWet.size) return -Infinity;
  let wet = false;
  const top = onTriangle(leaf, x, z, (face, i, j) => {
    const h = leafHeight(leaf, face, i, j);
    const s = leafWet.get((face * (LEAF_WHOLE + 1) + i) * (LEAF_WHOLE + 1) + j);
    if (s === undefined || s <= h) return h;
    wet = true;
    return s;
  });
  return wet ? top : -Infinity;
}
/** The surface over a place's ground: its sea's, its lake's or its river's (`waterTop`, its ground read first), m over the gate's ground. */
export const surfaceAt = (x: number, z: number): number => {
  const y = groundAt(x, z);
  return Math.max(seaAt(x, z, y), waterTop(x, z));
};
/** The ground itself, under whatever water lies on it. */
export function bedAt(x: number, z: number): number {
  const leaf = leafLand;
  if (!leaf || !walked.leaf) return chartGroundAt(x, z);
  return onTriangle(leaf, x, z, (face, i, j) => leafHeight(leaf, face, i, j));
}
/** A height over a place between its finest triangle's three corners (a place of the finest grid on its face), as glTerrain.ts draws it. */
function onTriangle(leaf: LeafLand, x: number, z: number, height: (face: number, i: number, j: number) => number): number {
  const { node, a, b } = nodeAt(leaf.toMap(x, z), LEAF);
  const [i, j] = [Math.min(GRID - 1, Math.floor(a)), Math.min(GRID - 1, Math.floor(b))];
  const [u, v] = [a - i, b - j];
  const [gi, gj] = [node.i * GRID + i, node.j * GRID + j];
  const h00 = height(node.face, gi, gj);
  const h11 = height(node.face, gi + 1, gj + 1);
  if (u >= v) {
    const h10 = height(node.face, gi + 1, gj);
    return h00 + (h10 - h00) * u + (h11 - h10) * v;
  }
  const h01 = height(node.face, gi, gj + 1);
  return h00 + (h11 - h01) * u + (h01 - h00) * v;
}
/**
 * The finest grid's corners' heights, by face and place on it, kept; those read before the map's finest tile there came (`coarse`: the version of
 * its levels then) read again once they have changed: what is read from a tile never changes (the near land's things, its grass, one's feet).
 */
let leafKept = new Map<number, number>();
let leafCoarse = new Map<number, number>();
/** Those of them under water of their own (nearWater.ts): its surface. */
let leafWet = new Map<number, number>();
const LEAF_WHOLE = GRID * across(LEAF);
/** Whether a height read since it was last set false came from coarser than the map's finest level (`groundPatch`'s). */
let coarseRead = false;
function leafHeight(leaf: LeafLand, face: number, i: number, j: number): number {
  const key = (face * (LEAF_WHOLE + 1) + i) * (LEAF_WHOLE + 1) + j;
  let h = leafKept.get(key);
  const was = leafCoarse.get(key);
  if (h === undefined || (was !== undefined && was !== leaf.version())) {
    if (leafKept.size > 40_000) [leafKept.clear(), leafCoarse.clear(), leafWet.clear()];
    const at = leaf.at(faceWay(face, i / LEAF_WHOLE, j / LEAF_WHOLE));
    leafKept.set(key, (h = landOf(at)));
    if (WATER_READ.depth > 0 && !WATER_READ.sea) leafWet.set(key, WATER_READ.surface);
    else leafWet.delete(key);
    if (at.whole) leafCoarse.delete(key);
    else leafCoarse.set(key, leaf.version());
  }
  if (leafCoarse.has(key)) coarseRead = true;
  return h;
}
/**
 * A square of the ground's heights, `n` by `n` places `step` m apart from (x0, z0), row by row (z), as far grass stands on it (grassCards.ts): the land
 * itself, some centimetres from its triangles (groundAt) and half their cost; those known already (not NaN) left as they are. Whether all of it was read
 * at the map's finest level (`groundPatch`'s).
 */
export function groundSquare(x0: number, z0: number, step: number, n: number, out: Float32Array): boolean {
  const leaf = walked.leaf ? leafLand : null;
  let whole = true;
  for (let b = 0; b < n; b++)
    for (let a = 0; a < n; a++) {
      if (!Number.isNaN(out[b * n + a]!)) continue;
      const [x, z] = [x0 + a * step, z0 + b * step];
      if (leaf) {
        const at = leaf.at(leaf.toMap(x, z));
        whole &&= at.whole;
        out[b * n + a] = landOf(at);
      } else out[b * n + a] = heightAt(x, z);
    }
  return whole;
}
/** What the ground is read from: its version (-1: the chart's, which never changes). */
export const groundVersion = () => (leafLand && walked.leaf ? leafLand.version() : -1);

/** The chart's ground in triangles of 2 m, without a planet. */
let kept = new Map<string, number>();
/** That grid's corner a, b (2 m steps along x and z), its height kept. */
function chartAt(a: number, b: number): number {
  const key = `${a},${b}`;
  let h = kept.get(key);
  if (h === undefined) {
    if (kept.size > 12000) kept.clear();
    const step = PIECE / CELLS;
    kept.set(key, (h = heightAt(a * step, b * step)));
  }
  return h;
}
function chartGroundAt(x: number, z: number): number {
  const step = PIECE / CELLS;
  const [i, j] = [Math.floor(x / step), Math.floor(z / step)];
  const [u, v] = [x / step - i, z / step - j];
  const at = chartAt;
  const [right, down] = [at(i + 1, j), at(i, j + 1)];
  if (u + v < 1) {
    const here = at(i, j);
    return here + (right - here) * u + (down - here) * v;
  }
  const far = at(i + 1, j + 1);
  return far + (down - far) * (1 - u) + (right - far) * (1 - v);
}

/** How many corners of the ground's grid a square of it holds, each way (`groundPatch`). */
export const GROUND_BLOCK = 6;
/**
 * A square of the ground (its corner x0, z0 and side, m), as the grass stands on it (turf.ts TUFT_VS): exactly on the ground's triangles, each square of
 * their grid cut along its main diagonal. Written into `out` from `at`: how its places map onto that grid, from its corner (the grid's place =
 * ab0 + A (x - x0, z - z0): A's columns, then ab0), then the heights of the grid's corners round it, `GROUND_BLOCK` by `GROUND_BLOCK`, row by row
 * from ab0's whole cell. The finest pieces' grid (groundAt), turned over the flat land as it lies there; the chart's, its 2 m squares along x
 * and z, its z turned the other way (their diagonal is the other); where the finest grid's corners round it are too many (near a corner of the map's
 * cube, where its steps shrink) or on two faces, the ground itself every fifth of its side.
 */
export function groundPatch(x0: number, z0: number, side: number, out: Float32Array, at = 0): boolean {
  coarseRead = false;
  const B = GROUND_BLOCK;
  const write = (A: readonly number[], ab0: readonly number[], height: (k: number, l: number) => number) => {
    out.set(A, at);
    out.set(ab0, at + 4);
    for (let l = 0; l < B; l++) for (let k = 0; k < B; k++) out[at + 6 + l * B + k] = height(k, l);
  };
  const leaf = leafLand;
  if (!leaf || !walked.leaf) {
    const step = PIECE / CELLS;
    const [a0, b0] = [x0 / step, -z0 / step];
    const [i0, j0] = [Math.floor(a0), Math.floor(b0 - side / step)];
    write([1 / step, 0, 0, -1 / step], [a0 - i0, b0 - j0], (k, l) => chartAt(i0 + k, -(j0 + l)));
    return true;
  }
  const grid = (x: number, z: number) => {
    const { node, a, b } = nodeAt(leaf.toMap(x, z), LEAF);
    return [node.face, node.i * GRID + a, node.j * GRID + b] as const;
  };
  const [o, ex, ez, far] = [grid(x0, z0), grid(x0 + side, z0), grid(x0, z0 + side), grid(x0 + side, z0 + side)];
  const corners = [o, ex, ez, far];
  if (corners.every((c) => c[0] === o[0])) {
    const [i0, j0] = [Math.floor(Math.min(...corners.map((c) => c[1]))), Math.floor(Math.min(...corners.map((c) => c[2])))];
    const [i1, j1] = [Math.floor(Math.max(...corners.map((c) => c[1]))) + 1, Math.floor(Math.max(...corners.map((c) => c[2]))) + 1];
    if (i1 - i0 < B && j1 - j0 < B && i0 >= 0 && j0 >= 0 && i0 + B - 1 <= LEAF_WHOLE && j0 + B - 1 <= LEAF_WHOLE) {
      const A = [(ex[1] - o[1]) / side, (ex[2] - o[2]) / side, (ez[1] - o[1]) / side, (ez[2] - o[2]) / side];
      write(A, [o[1] - i0, o[2] - j0], (k, l) => leafHeight(leaf, o[0], i0 + k, j0 + l));
      return !coarseRead;
    }
  }
  const step = side / (B - 1);
  write([1 / step, 0, 0, 1 / step], [0, 0], (k, l) => groundAt(x0 + k * step, z0 + l * step));
  return !coarseRead;
}

// (Another world placed in this one's stead, in place: what was kept of this one let go, made again for the next as it is asked for. planet.ts setWorld,
// docs/ONE_SYSTEM_PLAN.md phase 1.)
onWorld(() => {
  grids = new Map();
  planetAt = null;
  limits.sea = -Infinity;
  seaReaches = () => true;
  Object.assign(here, HERE_FIRST);
  craters.world = NO_CRATERS;
  leafLand = null;
  leafKept = new Map();
  leafCoarse = new Map();
  leafWet = new Map();
  coarseRead = false;
  kept = new Map();
  watersAt = null;
}, () => {
  const was = [grids, planetAt, leafLand, leafKept, leafCoarse, leafWet, coarseRead, kept] as const;
  const reaches = seaReaches;
  const [sea, climate, world, p, c] = [limits.sea, { ...here }, craters.world, { ...points }, climates.at];
  return () => {
    [grids, planetAt, leafLand, leafKept, leafCoarse, leafWet, coarseRead, kept] = was;
    limits.sea = sea;
    seaReaches = reaches;
    Object.assign(here, climate);
    craters.world = world;
    Object.assign(points, p);
    climates.at = c;
    watersAt = null;
  };
});
