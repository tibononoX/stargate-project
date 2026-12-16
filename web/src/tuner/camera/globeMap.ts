// The planet's map (docs/TERRAIN_RULES.md, section 9's "global map"; the owner's request, 2026-12-09: "realistic terrain formations, and realistic
// biome repartition, deduced from real parameters ... keep the planet static"): worked out once from the world's own data (shared geology.ts), never
// moving. Its plates and where they meet (sections 2.5 to 2.7: ranges where they push, rifts and ridges where they part, trenches and island arcs),
// its continents, its hot spots' volcanoes (2.8), its sea filling the lowest land to its share (2.4); its warmth by latitude, the tilt and the height
// (4.1, 4.4), its rain in belts by its spin (4.3), less inland and behind ranges. A cube of six faces, each `FACE` cells square, as a cube map the
// shaders read (globeGlsl.ts) and the land's heights (globe.ts). In the planet's own frame, its axis up. Its gate is placed on it apart (place.ts,
// section 0). Pure, from the seed.
import { bendAt, bedPacked, besideAt, chordsFed, leaving, noTwigs, piecesNear, ridgeOver, riverIn, riverPacked, RIVERS_FELT, RIVERS_KEPT, SWAY, widePacked, widthOf, streamsNear, TRIBUTARIES, valleyAt, valleysOf, type Cutter, type Piece, type Valley, type Valleys } from './valleys.ts';
import { HOLLOW, oceansOf, waterOf, type Water } from './water.ts';
import { ANASTOMOSING, BRAIDED, districtLake, type DistrictLake, lakeGround, LAKE_HOLDS, laidOut, MEANDERING, shapeAt as shapedAt, shapesOf, type Shaped, type Shapes } from './shapes.ts';
import { liveFires, type LiveFire } from './fire.ts';
import { bigVolcanoes, riseOf, roughOf, smallVolcanoes, type SmallFacts, type Volcano } from './volcanoes.ts';
import { climateOf, daySide, KOPPEN, lockedOf, RAIN, sunwardOf, swingsIn, SWINGS, tropicsOf, windAt, windFrom, zonalOf, type Climate } from './climate.ts';
import { BRINK, building, drowned, edgeAt, filled, floorDepth, mudOf, OLDEST, plainAt, REEFS, RIDGE_REACH, SHELVES, SPREADING, thinned, trench, wearing } from './coasts.ts';
import { CANYONS, DOMES, domesAt, FLOODS, GULLIES, marksOf, netAt, SCABS, stepped, TERRACES, type MarkFacts, type Marks } from './marks.ts';
import type { Tuning } from './tuning.ts';
import { groundKind, kitNumbers, kitOf, type KitNumbers } from './kit.ts';
import { craterWorld, type CraterWorld } from './craters.ts';
import { mapCraters } from './mapCraters.ts';
import { continentShare, EARTH_HEAT, gateTemperature, globeLand, hasWater, historyOf, innerHeat, raisersOf, seededRandom, starSystem, surfaceTemperature, tidalHeat, tidesOf, waterLayer, yearOf, type Biome, type Environment, type GlobeLand, type History, type PlanetBody, type TideRaiser } from '@stargate/shared';

export type V3 = readonly [number, number, number];
/** Cells along a face's side (some 120 km apart on the trial's world). */
export const FACE = 96;
/** What each cell holds, in this order. */
export const CHANNELS = 4;
/**
 * A planet's map: per cell, its height over the sea (m), its yearly mean warmth there (°C), its rain (m a year), how mountainous it is (0 to 1); its
 * history (shared history.ts: its climate's ages, its ice ages, its seas' long phase), as its land has it; its water on its land (water.ts: `WATER`
 * a cell: standing water's depth, its salt, its flow, whether it drains to no sea); and as the graphics card draws it, `wet` (`WET` a cell, its finer
 * levels' tiles the same: `tileOf`'s `water`).
 */
export type GlobeMap = {
  size: number;
  cells: Float32Array;
  land: GlobeLand;
  radiusKm: number;
  history: History;
  water: Float32Array;
  wet: Float32Array;
  /** Its climate as the graphics card reads it (climate.ts `CLIMATE` a cell): its seasons' swing, its rain's season, its driest moment. */
  climate: Float32Array;
  /** The way to its sun, for a world with one face for ever to it (climate.ts `sunwardOf`, TERRAIN_RULES 4.5); none for one that turns. */
  sunward: V3 | null;
  /** What it can have, as the chain and the shaders read it (kit.ts). */
  kit: KitNumbers;
  /** Its craters, as its land and its shaders read them (craters.ts craterWorld: docs/CRATER_PLAN.md). */
  craters: CraterWorld;
  /** Its live volcanoes, what lays its lava, its ash and its hot springs (fire.ts: docs/biomes-plan/14). */
  fires: LiveFire[];
};
/**
 * Its water as the graphics card draws it (docs/TERRAIN_PLAN.md phase 5), a cell: the surface of its sea or its lake there (m over the sea; its ground
 * under it is water; far under any ground where there is none, `DRY`, but next to the sea, its level, and next to a lake, a little under its own
 * ground: so that read between its cells, their shores lie where the ground goes under them), how much of it a river covers (0 to 1), whether it is
 * salt (a salt lake's water, its white shores and flats), and how much bare gravel lies there (a braided river's bed, a dry fan: shapes.ts; none at
 * the first level).
 */
export const WET = 4;
/**
 * Its water for the land near one (nearWater.ts; docs/biomes-plan/12), after a tile's `WET` numbers, a block of four a cell for each of its rivers (valleys.ts `besideAt`, `RIVERS_KEPT` of them):
 * how far off its middle (m, signed), half its width and how much of a river it is yet (widePacked), its bed's height and `calm` (bedPacked: how far its land's own relief is let be, 0 at a lake to 1 clear
 * of it), which river it is, which it runs into there and by which side, its threads (riverPacked).
 */
export const NEAR = 4 * RIVERS_KEPT;
/** Where there is no water, its surface, m. */
export const DRY = -30_000;
/** A salt flat is the lowest of its hollow: on the finer levels its salt lies where their ground stands no higher than that over the first level's, m (all of it, none of it). */
export const SALT_LIES = [2, 20] as const;
/** And a last `share` of it higher up its hollow's sides (so high, m: all of that, none): no salt to see, but where its land's hills come back by degrees (nearWater.ts SALT_FLAT): a flat's edge was the foot of a hill. */
export const SALT_SIDES = { share: 0.1, high: [10, 150] } as const;
/** How much of its salt lies where a finer level's ground stands so high over the first's, m. */
export const saltLies = (over: number): number => (1 - SALT_SIDES.share) * (1 - smooth(SALT_LIES[0], SALT_LIES[1], over)) + SALT_SIDES.share * (1 - smooth(SALT_SIDES.high[0], SALT_SIDES.high[1], over));
/**
 * A lake of the first level's on its finer ones: so much of it (its cells' share there, 0 to 1): under `falls`, its surface falls away under its land (`by`,
 * m), so that it ends nowhere in the open; under `sill`'s first its land no lower than that surface, as far as its second.
 * Its sea's the same where it ends before a hollow lower than it (`SEA_OVER`: its land over it there, m, past what its low coasts rise and fall by): dry land, or
 * a lake at its own level, under the sea's.
 */
export const LAKES = { falls: 0.1, by: 600, sill: [0.15, 0.3] } as const;
export const SEA_OVER = 6;
/** Next to a lake, its surface so far under its own ground, m. */
const SHORE = 50;
/** How far inland its finer levels' sea may come past where the first has its coast, its cells: their coasts wander, and what lies under its sea there is its sea (cut square along its first
 * level's cells otherwise: 2026-12-12), by a lake too (a bay some 100 km deep was left out by one: 2026-12-13). Not in a hollow of its own under its sea's level, which stays dry. */
const INLETS = 4;
/** Its water's surface as its finer levels read it: the first level's (`drawn`, `WET` a cell), its sea's level so much further in. */
function inletsOf(drawn: Float32Array, cells: Float32Array, neighbours: Int32Array): Float32Array {
  const n = drawn.length / WET;
  const out = Float32Array.from({ length: n }, (_, c) => drawn[c * WET]!);
  // (Cell by cell from its sea's own, each step's from the last's.)
  const seen = new Uint8Array(n);
  let from: number[] = [];
  for (let c = 0; c < n; c++) if (out[c] === 0) from.push(c);
  for (let k = 0; k < INLETS; k++) {
    const reached: number[] = [];
    for (const c of from)
      for (let e = 0; e < 8; e++) {
        const b = neighbours[c * 8 + e]!;
        if (b < 0 || seen[b] || out[b] !== DRY) continue;
        seen[b] = 1;
        if (cells[b * CHANNELS]! >= 0) reached.push(b);
      }
    for (const c of reached) out[c] = 0;
    from = reached;
  }
  return out;
}

const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (v: V3): V3 => {
  const n = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / n, v[1] / n, v[2] / n];
};
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const bell = (v: number, width: number) => Math.exp(-(v * v) / (width * width));
/**
 * A range across its belt (TERRAIN_RULES 3.8: a wedge): highest at its crest, `crest` km from the plates' edge, falling over `steep` km on the side the
 * rock is pushed up from (the trench, the plate that dives) and over `gentle` km on the other.
 */
export const wedge = (edge: number, crest: number, steep: number, gentle: number) => bell(edge - crest, edge < crest ? steep : gentle);
const RAD = Math.PI / 180;

/** A direction from a face and its place on it (s, t from 0 to 1), as WebGL lays out a cube map's faces (+x, -x, +y, -y, +z, -z). */
export function faceWay(face: number, s: number, t: number): V3 {
  return unit(facePoint(face, s, t));
}
/** The same on the cube itself, not brought onto the sphere: straight lines of the face stay straight (the planet terrain's patches, terrain.ts). */
export function facePoint(face: number, s: number, t: number): V3 {
  const a = 2 * s - 1;
  const b = 2 * t - 1;
  // (Its own row alone: the six made and one copied each call cost a world's map a second, some quarter of it; 2026-12-15.)
  switch (face) {
    case 0:
      return [1, -b, -a];
    case 1:
      return [-1, -b, a];
    case 2:
      return [a, 1, b];
    case 3:
      return [a, -1, -b];
    case 4:
      return [a, -b, 1];
    case 5:
      return [-a, -b, -1];
    default:
      throw new RangeError(`No face ${face}`);
  }
}
/** And back: which face, where on it. */
export function wayFace(d: V3): [face: number, s: number, t: number] {
  const [x, y, z] = d;
  const [ax, ay, az] = [Math.abs(x), Math.abs(y), Math.abs(z)];
  let face: number, sc: number, tc: number, ma: number;
  if (ax >= ay && ax >= az) [face, sc, tc, ma] = x > 0 ? [0, -z, -y, ax] : [1, z, -y, ax];
  else if (ay >= az) [face, sc, tc, ma] = y > 0 ? [2, x, z, ay] : [3, x, -z, ay];
  else [face, sc, tc, ma] = z > 0 ? [4, x, -y, az] : [5, -x, -y, az];
  return [face, (sc / ma + 1) / 2, (tc / ma + 1) / 2];
}
/** The first level's cell (as `size` a face's side) the way (x, y, z) is in, of any length, without making anything (the climate's sweeps ask a
 * million times). */
export function cellOf(x: number, y: number, z: number, size: number): number {
  const [ax, ay, az] = [Math.abs(x), Math.abs(y), Math.abs(z)];
  let face: number, sc: number, tc: number, ma: number;
  if (ax >= ay && ax >= az) {
    ma = ax;
    tc = -y;
    if (x > 0) (face = 0), (sc = -z);
    else (face = 1), (sc = z);
  } else if (ay >= az) {
    ma = ay;
    sc = x;
    if (y > 0) (face = 2), (tc = z);
    else (face = 3), (tc = -z);
  } else {
    ma = az;
    tc = -y;
    if (z > 0) (face = 4), (sc = x);
    else (face = 5), (sc = -x);
  }
  const i = Math.min(size - 1, Math.floor(((sc / ma + 1) / 2) * size));
  const j = Math.min(size - 1, Math.floor(((tc / ma + 1) / 2) * size));
  return (face * size + j) * size + i;
}
/** How far aside a map is read (a noise of so many m, by so much of the way: some of its cells), so that its cells' edges never run straight. */
export const WARP = { size: 260_000, by: 0.03 } as const;
/** The way d (the map's) read so far aside, on a world of so many km (globeGlsl.ts mapAt: the same). */
export function aside(d: V3, radiusKm: number): V3 {
  const k = (radiusKm * 1000) / WARP.size;
  const [x, y, z] = [d[0] * k, d[1] * k, d[2] * k];
  return unit([d[0] + WARP.by * (noise3(x, y, z, 72) - 0.5), d[1] + WARP.by * (noise3(x + 7, y + 7, z + 7, 73) - 0.5), d[2] + WARP.by * (noise3(x + 15, y + 15, z + 15, 74) - 0.5)]);
}
/** A map's numbers the way d, between its cells (as the graphics card reads them, but at a face's edges). */
export function mapAt(cells: Float32Array, size: number, d: V3, out = new Float32Array(CHANNELS)): Float32Array {
  const [face, s, t] = wayFace(d);
  const [x, y] = [s * size - 0.5, t * size - 0.5];
  const [i, j] = [Math.floor(x), Math.floor(y)];
  const [u, v] = [x - i, y - j];
  const [a, b, c, e] = [cellAround(face, i, j, size) * CHANNELS, cellAround(face, i + 1, j, size) * CHANNELS, cellAround(face, i, j + 1, size) * CHANNELS, cellAround(face, i + 1, j + 1, size) * CHANNELS];
  for (let k = 0; k < CHANNELS; k++) out[k] = (cells[a + k]! * (1 - u) + cells[b + k]! * u) * (1 - v) + (cells[c + k]! * (1 - u) + cells[e + k]! * u) * v;
  return out;
}
/**
 * A face's cell (i, j), or one just past its edges: the next face's cell there. So the map is read between its cells across its faces' edges as
 * the graphics card's cube map reads it (seamless): read only within each face, its numbers stepped along every edge of the cube, a biome's border
 * straight there.
 */
export function cellAround(face: number, i: number, j: number, size: number): number {
  if (i >= 0 && j >= 0 && i < size && j < size) return (face * size + j) * size + i;
  const [a, b] = [(2 * (i + 0.5)) / size - 1, (2 * (j + 0.5)) / size - 1];
  const w = ([[1, -b, -a], [-1, -b, a], [a, 1, b], [a, -1, -b], [a, -b, 1], [-a, -b, -1]] as const)[face]!;
  return cellOf(w[0], w[1], w[2], size);
}

export const hash3 = (x: number, y: number, z: number, n: number) => {
  let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(z, 2246822519) ^ Math.imul(n, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
/** Each finer size's own turn (radians about its own axis): so that no noise lines up with the cube's faces nor with the next. */
const TURNS: number[][] = Array.from({ length: 24 }, (_, i) => {
  const [ax, ay, az] = [Math.sin(2.1 * i + 0.4), Math.cos(1.3 * i + 1.1), Math.sin(0.7 * i + 2.3)];
  const l = Math.hypot(ax, ay, az);
  const [x, y, z] = [ax / l, ay / l, az / l];
  const t = 0.6 + 0.37 * i;
  const [c, s, k] = [Math.cos(t), Math.sin(t), 1 - Math.cos(t)];
  return [c + x * x * k, x * y * k - z * s, x * z * k + y * s, y * x * k + z * s, c + y * y * k, y * z * k - x * s, z * x * k - y * s, z * y * k + x * s, c + z * z * k];
});
/** (For the graphics card's own, tileGlsl.ts.) */
export const TURN_MATRICES: readonly (readonly number[])[] = TURNS;
/** The way d turned by the i-th of `TURNS`. */
export function turned(d: V3, i: number): V3 {
  const m = TURNS[i % TURNS.length]!;
  return [m[0]! * d[0] + m[1]! * d[1] + m[2]! * d[2], m[3]! * d[0] + m[4]! * d[1] + m[5]! * d[2], m[6]! * d[0] + m[7]! * d[1] + m[8]! * d[2]];
}
/** Soft noise in space, 0 to 1 (globeGlsl.ts `same3`: the same numbers). */
export function noise3(x: number, y: number, z: number, n: number): number {
  const [ix, iy, iz] = [Math.floor(x), Math.floor(y), Math.floor(z)];
  let [u, v, w] = [x - ix, y - iy, z - iz];
  [u, v, w] = [u * u * (3 - 2 * u), v * v * (3 - 2 * v), w * w * (3 - 2 * w)];
  const a = hash3(ix, iy, iz, n) * (1 - u) + hash3(ix + 1, iy, iz, n) * u;
  const b = hash3(ix, iy + 1, iz, n) * (1 - u) + hash3(ix + 1, iy + 1, iz, n) * u;
  const c = hash3(ix, iy, iz + 1, n) * (1 - u) + hash3(ix + 1, iy, iz + 1, n) * u;
  const e = hash3(ix, iy + 1, iz + 1, n) * (1 - u) + hash3(ix + 1, iy + 1, iz + 1, n) * u;
  return (a * (1 - v) + b * v) * (1 - w) + (c * (1 - v) + e * v) * w;
}
/**
 * Soft noise over the sphere, about 0 to 1: `octaves` sizes from a radius over `k`; and `finer` sizes more, each half the last, about their mean (a finer
 * level's detail, `tileOf`: on the whole the same field).
 */
const fbm = (d: V3, k: number, octaves: number, n: number, finer = 0) => {
  let [sum, a, all] = [0, 1, 0];
  for (let i = 0; i < octaves + finer; i++, k *= 2.03, a *= 0.5) {
    // (Its finer levels' sizes each turned its own way: a noise's cubes all square to the cube's faces, a flat coast followed them, the sea in
    // rows of rounded squares; the first level's as they were.)
    const p = i < octaves ? d : turned(d, i);
    const v = noise3(p[0] * k + 17.1 * i, p[1] * k + 3.3, p[2] * k - 9.7 * i, n + i);
    if (i < octaves) {
      sum += a * v;
      all += a;
    } else sum += a * (v - 0.5);
  }
  return sum / all;
};

/** A plate: its middle, how far it reaches (radians, taken off its places' distance), how it turns (an axis, its speed), whether it carries a continent. */
type Plate = { at: V3; weight: number; spin: V3; continent: boolean };

/** What two plates make where they meet (`GlobeSteps.meet`), by its number: none, then each kind. */
export const MEETINGS = ['', 'two continents pushed together', 'an ocean going under a continent', 'an arc of volcanic islands', 'a trench', 'an ocean ridge', 'a rift valley'] as const;

/**
 * What a map was made of, step by step, for the star system viewer (src/tuner/system/): its plates (where, how each turns, whether it carries a continent,
 * whether it is one of the big ones); per cell its plate, the next, how far their edge is (km), how they move there (over 0 together, under apart), what
 * that makes there (`MEETINGS`) and by how much it raised or lowered it (m), its continental crust (0 to 1); its height before the sea (m, its
 * volcanoes in) and those volcanoes; its sea's level in that height; the share of continental crust it was given; the tropics' edge (degrees), its
 * warmth, its warmest season's (°C) and its rain (m a year) by latitude alone, before its land changes them (a world locked to its sun: by how high
 * that stands, degrees, -90 to 90); its climate cell by cell (climate.ts).
 */
export type GlobeSteps = {
  plates: { at: V3; spin: V3; continent: boolean; major: boolean }[];
  plate: Int16Array;
  next: Int16Array;
  edge: Float32Array;
  push: Float32Array;
  meet: Int8Array;
  shift: Float32Array;
  crust: Float32Array;
  raw: Float32Array;
  /** The same as its plates and its volcanoes made it, before anything wore it; how much its rain and its rivers have worn off it since, m (`lowered`). */
  asMade: Float32Array;
  worn: Float32Array;
  /** How much its sea's floor has been filled, m, by what its land sent down (and, with little water, how much less deep it is); its coasts (`shelvesOf`); its sea against its land
   * now; how old its ocean's floors are, Myr. */
  laid: Float32Array;
  shelves: Float32Array;
  standing: Standing;
  ages: Float32Array;
  /** Its water on its land, all of it (water.ts); its rivers' beds and valleys (valleys.ts); their shapes and its lakes' (shapes.ts). */
  water: Water;
  valleys: Valleys;
  shapes: Shapes;
  /** Its marks of deep time (marks.ts). */
  marks: Marks;
  /** How much the glaciers wore off, m (the glacial buzzsaw). */
  cut: Float32Array;
  /** Its big volcanoes, those its first level shows (volcanoes.ts), and how much they raise each cell, m (its glaciers wear the land under them). */
  volcanoes: Volcano[];
  /** Its big craters, those its map holds (mapCraters.ts), the widest first. */
  craters: Volcano[];
  rose: Float32Array;
  level: number;
  continents: number;
  tropics: number;
  warmthAt: (latitude: number) => number;
  summerAt: (latitude: number) => number;
  rainAt: (latitude: number) => number;
  /** How long its year is, days (its orbit's), and how much of Earth's seasons its land has for it (climate.ts `swingsIn`). */
  year: number;
  seasons: number;
  climate: Climate;
};

/**
 * What a world's map is made from, for the whole of it, worked out with its first level (`globeMap`): its plates and which carry continents, its hot spots'
 * volcanoes, its sea's level, its tropics and its rain's measure, its summers by latitude (every tenth of a degree from the south pole). Any place's own
 * numbers come from it alone, at any level of detail (`tileOf`).
 */
export type MapPlan = {
  land: GlobeLand;
  radiusKm: number;
  plates: Plate[];
  /** Its big volcanoes (volcanoes.ts `bigVolcanoes`); its small ones each tile's (`smallVolcanoes`), from its seed, its heat and its gravity. */
  volcanoes: Volcano[];
  /** Its big craters, laid as its volcanoes are (mapCraters.ts; docs/CRATER_PLAN.md phase 3). */
  craters: Volcano[];
  /** Where each first-level cell may hold small ones (`VOLCANIC`'s bits): a cheap look before working out the plates at a lattice place. */
  volcanic: Uint8Array;
  seed: number;
  heat: number;
  gravity: number;
  /** The sea its land was worn down to, in its plates' heights, m; and its sea against that now (`Standing`). How much wider its continents have spread (`SPREAD`). */
  level: number;
  spread: number;
  /** Its coasts and its sea's floor (`shelvesOf`), four numbers a cell; how high each cell stands over its own shore (`shoreOf`). */
  shelves: Float32Array;
  shore: Float32Array;
  tropics: number;
  /** Its jets a hemisphere and whether it spins backwards: which way its wind blows (climate.ts `windFrom`). */
  jets: number;
  retrograde: boolean;
  /** The rain its belts bring each cell before its land changes it, m a year (climate.ts `CLIMATE`'s fourth). */
  baseRain: Float32Array;
  /** Its warmest season at its sea, °C, by latitude (or by how high its sun stands, where it never moves: `sunward`): its glaciers' snow line. */
  summers: Float32Array;
  sunward: V3 | null;
  history: History;
  water: Water;
  valleys: Valleys;
  shapes: Shapes;
  /** Where its rivers' rock settled in its hollows, for the finer levels: each cell's ground once settled (m over the sea), and 1 where it was raised. */
  settled: Float32Array;
  raised: Float32Array;
  /** Its water's surface (`inletsOf`) and its salt, each cell's (`GlobeMap.wet`), and 1 where a lake's water stands, for the finer levels. */
  surface: Float32Array;
  salt: Float32Array;
  lakes: Float32Array;
  /** Its marks of deep time (marks.ts), and those its finer levels draw as they read them, four numbers a cell: its benches (how much, from which
   * level, to which, a bench every so many m); its loess (m), its inselbergs and its scablands (how much), how high its continents' insides stand (m, `standAt`). */
  marks: Marks;
  benches: Float32Array;
  mantle: Float32Array;
} & Standing;
/** How fast rock wears where water runs, mm a year (TERRAIN_RULES 2.7: some 0.02 on old flat land, 0.5 to 2 in young ranges), by how mountainous. */
export const wearOf = (mountains: number, young: boolean) => 0.02 + mountains * (young ? 1.5 : 0.15);
/** A number a cell the way d, between the cells (as `mapAt`, one channel). */
export function oneAt(values: Float32Array, size: number, d: V3): number {
  const [face, s, t] = wayFace(d);
  const [x, y] = [s * size - 0.5, t * size - 0.5];
  const [i, j] = [Math.floor(x), Math.floor(y)];
  const [u, v] = [x - i, y - j];
  const at = (a: number, b: number) => values[cellAround(face, a, b, size)]!;
  return (at(i, j) * (1 - u) + at(i + 1, j) * u) * (1 - v) + (at(i, j + 1) * (1 - u) + at(i + 1, j + 1) * u) * v;
}

/** How much of a lake there is the way d, between the first level's cells, and its level (m): the lakes' own cells' alone, so that it lies level all over; and how much of its sea's level. */
export function lakeAt(lakes: Float32Array, surface: Float32Array, size: number, d: V3): [share: number, level: number, sea: number] {
  const [face, s, t] = wayFace(d);
  const [x, y] = [s * size - 0.5, t * size - 0.5];
  const [i, j] = [Math.floor(x), Math.floor(y)];
  const [u, v] = [x - i, y - j];
  let [share, level, sea] = [0, 0, 0];
  for (let k = 0; k < 4; k++) {
    const c = cellAround(face, i + (k & 1), j + (k >> 1), size);
    const by = (k & 1 ? u : 1 - u) * (k >> 1 ? v : 1 - v);
    const w = by * lakes[c]!;
    share += w;
    level += w * surface[c]!;
    if (!lakes[c] && surface[c]! >= 0) sea += by;
  }
  return [share, share > 0 ? level / share : 0, sea];
}
const NEIGHBOURS = new Map<number, Int32Array>();
/** Each cell's neighbours, up to 8 (−1: none), across the cube's faces too: a cell's side or corner stepped over, onto whichever face that is. */
export function neighboursOf(size: number): Int32Array {
  const kept = NEIGHBOURS.get(size);
  if (kept) return kept;
  const out = new Int32Array(6 * size * size * 8).fill(-1);
  for (let f = 0; f < 6; f++)
    for (let j = 0; j < size; j++)
      for (let i = 0; i < size; i++) {
        const c = (f * size + j) * size + i;
        let k = 0;
        for (const dj of [-1, 0, 1])
          for (const di of [-1, 0, 1]) {
            if (!di && !dj) continue;
            // (Off its face, the face's plane goes on: the way there is on the next face.)
            const [g, s, t] = wayFace(faceWay(f, (i + 0.5 + di) / size, (j + 0.5 + dj) / size));
            const b = (g * size + Math.min(size - 1, Math.floor(t * size))) * size + Math.min(size - 1, Math.floor(s * size));
            let twice = b === c;
            for (let e = 0; e < k; e++) twice ||= out[c * 8 + e] === b;
            if (!twice) out[c * 8 + k++] = b;
          }
      }
  NEIGHBOURS.set(size, out);
  return out;
}

/** How much colder its ice ages' summers were than today's, °C (none: no glaciers wore its ranges, but on a world frozen for good). */
export const COOLING: Record<History['iceAges'], number> = { none: 0, mild: 4, strong: 6 };
/** How much warmer its warmest season is than its year by latitude, °C, for its glaciers' snow line: some 4 at Earth's equator, 18 at its poles; as its
 * year is long (climate.ts `swingsIn`); none where its sun never moves. */
export const summerOver = (latitude: number, seasons: number) => seasons * (4 + 14 * Math.abs(Math.sin(latitude * RAD)));
/**
 * How high glaciers let its land stand where its warmest season is `summer` °C at its sea, m over it (TERRAIN_RULES 3.8, the glacial buzzsaw): some
 * 300 m over the snow line of its last ice age (where its summer was under 0 °C); none where it never had glaciers.
 */
export function iceCap(history: History, lapse: number, summer: number): number {
  if (history.iceAges === 'none' && history.climate !== 'frozen') return Infinity;
  return Math.max(0, ((summer - COOLING[history.iceAges]) / lapse) * 1000) + 300;
}
/** Where its ice lies today at its sea, its warmest season under −1 °C: so many degrees from its equator, or past the place under a sun that never
 * moves (`locked`: 90 its twilight ring, 180 the middle of its night); as far as there is, where it has none. */
export function iceEdge(summerAt: (latitude: number) => number, locked: boolean): number {
  const most = locked ? 180 : 90;
  for (let a = 0; a <= most; a += 0.5) if (summerAt(locked ? 90 - a : a) < -1) return a;
  return most;
}
/** The land worn down to that: what stands over it kept a quarter as high (only its peaks rise a kilometre or two over), m over its sea. */
export const worn = (over: number, cap: number) => (over > cap ? cap + 0.25 * (over - cap) : over);
/**
 * How high its continents stand over its sea (TERRAIN_RULES 2.13), m. They are made with their insides `inside` over where a sea that fills its basins
 * stands; with less water their sea is far down their sides, and they would stand like tables over it. But rain and rivers wear land down towards its
 * sea, the faster the higher it stands, within a few hundred million years: their insides come down to some `most`, two thirds of them between half of
 * that and twice it (`spread`, over a noise's own 0.137), plateaus and lowlands in swells some `km` across, each world's own; what stands over them
 * stands as high over them as it did, and the high ranges over the sea itself, from `ranges` over them: what pushes them up still does. Its corner at
 * their height rounded (`round` of it). `wet`: the share of sea from which its rain wears it wholly (less, on a world set nearly dry by hand).
 */
export const STANDS = { inside: 300, most: 400, spread: 6, km: 2000, ranges: [1000, 3500], round: 0.1, wet: 0.15 } as const;
/** The land `h` m over its sea, on continents whose insides would stand `inside` over it, worn down to where they stand at `to`: never raised, never under its sea. */
export function lowered(h: number, inside: number, to: number): number {
  if (h <= 0 || to >= inside) return h;
  const r = to / inside;
  const [e, w] = [h - inside, STANDS.round * inside];
  const low = e < 0 ? r * h * (1 + (1 - r) * (1 - h / inside)) : to + r * r * e;
  const over = e <= -w ? 0 : e >= w ? e : ((e + w) * (e + w)) / (4 * w);
  return low + (1 - r * r) * over + (inside - to) * smooth(STANDS.ranges[0], STANDS.ranges[1], e);
}
/** How high a world's insides stand against the Earth's: where what lifts them (its plates, as fast as its inner heat drives them) and what wears them down (`wears`: its rivers,
 * coasts.ts `wearing`; the stronger their pull, the faster they cut) even out. (By the square roots: ours, halfway between none of it and all.) */
export const liftedOf = (heat: number, wears: number, gravity: number) => Math.min(2, Math.max(0.5, Math.sqrt(heat / (wears * gravity))));
/** How high its continents' insides stand the way d, m over its sea, once worn, on a world whose land is lifted and worn as the Earth's (`liftedOf`). */
export function standAt(d: V3, seed: number, radiusKm: number): number {
  const [k, o] = [radiusKm / STANDS.km, 7.1 * (Math.abs(seed) % 997)];
  const swells = noise3(d[0] * k + o, d[1] * k + 7.7, d[2] * k - o, 2022);
  const finer = noise3(d[0] * 2.1 * k - o, d[1] * 2.1 * k + 1.7, d[2] * 2.1 * k + o, 2023);
  return STANDS.most * Math.exp(STANDS.spread * ((swells + 0.5 * finer) / 1.5 - 0.5));
}
/**
 * Rain on a range against at its foot (TERRAIN_RULES 3.8, Roe 2005): growing with height up to some 2.5 km in the middle latitudes, to some 1.25 km in
 * the tropics, drier above.
 */
export function rainUp(over: number, latitude: number, tropics: number): number {
  if (over <= 0) return 1;
  const top = 1250 + 1250 * smooth(tropics - 5, tropics + 5, Math.abs(latitude));
  return over < top ? 1 + (0.6 * over) / top : Math.max(0.6, 1.6 - (0.5 * (over - top)) / top);
}

/** How many sizes finer each of a place's noises goes at a level whose cells are so many km (`finerFor`): none at the first level. */
export type Finer = { warp: number; crust: number; interior: number; floor: number; worn: number; swell: number; rough: number; rift: number };
const NONE: Finer = { warp: 0, crust: 0, interior: 0, floor: 0, worn: 0, swell: 0, rough: 0, rift: 0 };
/** Down to some two and a half of its cells, each noise of a radius over k, its first `octaves` sizes the first level's. */
export function finerFor(cellKm: number, radiusKm: number): Finer {
  const more = (k: number, octaves: number) => Math.max(0, Math.floor(Math.log(radiusKm / (k * 2.5 * cellKm)) / Math.log(2.03)) + 1 - octaves);
  return { warp: more(2.2, 3), crust: more(2.4, 5), interior: more(4, 3), floor: more(6, 2), worn: more(5.5, 2), swell: more(1.6, 5), rough: more(5, 3), rift: more(12, 2) };
}

/**
 * Round a place: the plate it is on, the next two, and the nearest of the other kind (an ocean's beside a continent's, a continent's beside an ocean's; -1
 * where there is none); how far off each is, radians, their reach taken off.
 */
type Round = { first: number; second: number; third: number; facing: number; near: number; next: number; after: number; faced: number };
/** What a world's own land noises add to their salts: each world's continents its own, not only its plates (the same noise under them all gave every world the same bays). */
export const ownSalt = (land: GlobeLand) => 100 * (land.salt % 99_991);
/** A place's way as its plates see it: a little aside, so that their edges are never straight. */
const swerved = (land: GlobeLand, d: V3, finer: number): V3 => {
  const n = ownSalt(land);
  return unit([d[0] + 0.3 * (fbm(d, 2.2, 3, n + 41, finer) - 0.5), d[1] + 0.3 * (fbm(d, 2.2, 3, n + 42, finer) - 0.5), d[2] + 0.3 * (fbm(d, 2.2, 3, n + 43, finer) - 0.5)]);
};
const offOf = (p: Plate, w: V3) => Math.acos(Math.max(-1, Math.min(1, dot(w, p.at)))) - p.weight;
/** Which plates are round a place (`w`: its way, swerved). */
function roundOf(list: readonly Plate[], w: V3): Round {
  let [first, second, third, near, next, after] = [0, 0, 0, Infinity, Infinity, Infinity];
  let [land, landOff, sea, seaOff] = [-1, Infinity, -1, Infinity];
  for (let k = 0; k < list.length; k++) {
    const off = offOf(list[k]!, w);
    if (off < near) [third, after, second, next, first, near] = [second, next, first, near, k, off];
    else if (off < next) [third, after, second, next] = [second, next, k, off];
    else if (off < after) [third, after] = [k, off];
    if (list[k]!.continent) {
      if (off < landOff) [land, landOff] = [k, off];
    } else if (off < seaOff) [sea, seaOff] = [k, off];
  }
  const [facing, faced] = list[first]?.continent ? [sea, seaOff] : [land, landOff];
  return { first, second, third, facing, near, next, after, faced };
}
/** How two plates move against each other at a place of the first: over 0 they push together, under it they part, in their own speeds (1 some 6 cm a year). */
function pushOf(mine: Plate, other: Plate, d: V3): number {
  // (Across their edge, along the ground; how the other moves against the first that way. Plain numbers: asked for some hundreds of thousands of times a world.)
  const [x, y, z] = d;
  let [tx, ty, tz] = [other.at[0] - mine.at[0], other.at[1] - mine.at[1], other.at[2] - mine.at[2]];
  const up = x * tx + y * ty + z * tz;
  (tx -= x * up), (ty -= y * up), (tz -= z * up);
  const l = Math.sqrt(tx * tx + ty * ty + tz * tz) || 1;
  const [sx, sy, sz] = [other.spin[0] - mine.spin[0], other.spin[1] - mine.spin[1], other.spin[2] - mine.spin[2]];
  const v = -((sy * z - sz * y) * tx + (sz * x - sx * z) * ty + (sx * y - sy * x) * tz) / l;
  return v < -1.5 ? -1.5 : v > 1.5 ? 1.5 : v;
}

/** What a world's land is made from, as its plates have it: its numbers, its plates, its size, how much wider than its continents grew they have spread (`SPREAD`). */
type Ground = { land: GlobeLand; plates: readonly Plate[]; radiusKm: number; spread: number };
/** How much continental crust a plate's own places have, before its noise: a continent's, an ocean's (which has islands of old crust out at sea). */
export const CRUST = { land: 0.64, sea: 0.1 } as const;
/**
 * How wide its continents are (TERRAIN_RULES 2.14). Rain and rivers wear them down towards their sea and lay what they take off along their edges, so they spread,
 * thinner, until their water fills what is left of its basins to the brim (Whitehead and Clift 2009: "its own cistern"): with little water they cover what is dry, and
 * their sea stands at their `rim` (their crust there, of 1), not far down their sides. (With more than its basins hold, it stands over them, and they are as they
 * grew.) `most`: no further than that. `over`: how much more of its plates carry them than its land needs.
 */
export const SPREAD = { rim: 0.6, most: 0.5, over: 1.15 } as const;
/** Near where three plates meet, its two nearest edges each make so much of its land, so many km before one is wholly the nearer. */
export const JUNCTION = 150;
/** A place's crust, under 0.3 an ocean's floor, over 0.7 a continent's: its plate's, a noise over them all (their coasts their own, bays and peninsulas), thinned out
 * towards a plate of the other kind (coasts.ts `thinned`). `grain`: that noise there. */
function crustAt(g: Ground, d: V3, r: Round, grain: number): number {
  const mine = g.plates[r.first]!;
  if (r.facing < 0) return (mine.continent ? CRUST.land : CRUST.sea) + grain;
  const off = ((r.faced - r.near) / 2) * g.radiusKm;
  return CRUST.sea + (CRUST.land - CRUST.sea) * thinned(mine.continent ? off : -off, pushOf(mine, g.plates[r.facing]!, d), grain - g.spread) + grain;
}
const grainAt = (g: Ground, d: V3, finer: Finer) => 1.9 * (fbm(d, 2.4, 5, ownSalt(g.land) + 51, finer.crust) - 0.5) + g.spread;
/** How old its ocean's floor is there, Myr: since the nearest of its plate's ridges made it, as fast as its plates part there (none older than `OLDEST`). */
function floorAge(g: Ground, d: V3, w: V3, r: Round): number {
  const mine = g.plates[r.first]!;
  let age: number = OLDEST;
  for (let k = 0; k < g.plates.length; k++) {
    if (k === r.first) continue;
    const other = g.plates[k]!;
    const edge = ((offOf(other, w) - r.near) / 2) * g.radiusKm;
    // (Too far for its floor to be its, or for it to be any younger than it is already.)
    const near = 1 - smooth(RIDGE_REACH[0], RIDGE_REACH[1], (edge * 6371) / g.radiusKm);
    if (near <= 0 || edge >= age * SPREADING * 1.5) continue;
    const push = pushOf(mine, other, d);
    if (push < 0) age = Math.min(age, edge / (SPREADING * -push * near));
  }
  return age;
}

/** A place's land before its sea and its volcanoes: its height (m), how mountainous (0 to 1); how its plates move there, what they make, by how much, its crust. */
export type Shape = { raw: number; mount: number; push: number; meet: number; shift: number; crust: number };
/** What a place's land is, by the plates round it (none: one crust); `deep`: how deep its ocean's floor lies for its age there, m. */
function shapeAt(g: Ground, d: V3, r: Round | null, deep: number, finer: Finer, out: Shape): Shape {
  const { land, plates: list } = g;
  const own = ownSalt(land);
  if (!list.length || !r) {
    // One crust, one-peaked land: broad swells and basins, its lows filled by what water it has.
    out.raw = land.peak * 0.7 * (fbm(d, 1.6, 5, land.salt % 997, finer.swell) - 0.5);
    out.mount = smooth(0.55, 0.75, fbm(d, 5, 3, own + 31, finer.rough));
    out.push = out.meet = out.shift = out.crust = 0;
    return out;
  }
  const mine = list[r.first]!;
  const grain = grainAt(g, d, finer);
  const continent = smooth(0.3, 0.7, crustAt(g, d, r, grain));
  const interior = 300 + 800 * (fbm(d, 4, 3, own + 52, finer.interior) - 0.5);
  const floor = -deep - 600 * (fbm(d, 6, 2, own + 53, finer.floor) - 0.5);
  let h = floor + (interior - floor) * continent;
  const before = h;
  const peak = land.peak;
  // (How much of a continent each plate brings to their edge there: its own crust, before it thins out.)
  const brings = (p: Plate) => smooth(0.3, 0.7, (p.continent ? CRUST.land : CRUST.sea) + grain);
  const here = brings(mine);
  // What its two nearest edges make there, each as much as it is the nearer: never a step where one takes over from the other.
  const [e2, e3] = [((r.next - r.near) / 2) * g.radiusKm, ((r.after - r.near) / 2) * g.radiusKm];
  const nearer = 0.5 + 0.5 * smooth(0, JUNCTION, e3 - e2);
  let up = 0;
  let parted = 0;
  out.push = out.meet = 0;
  for (let k = 0; k < 2; k++) {
    const [with_, edge, part] = k ? [r.third, e3, 1 - nearer] : [r.second, e2, nearer];
    if (part <= 0 || !Number.isFinite(edge)) continue;
    const other = list[with_]!;
    const push = pushOf(mine, other, d);
    const there = brings(other);
    let meet = 0;
    if (push > 0.05) {
      const m = Math.min(1, push);
      // (How far over the plate that stays up, km, under 0 out on the one that dives: of two of a kind, the one listed first stays up.)
      const over = r.first < with_ ? edge : -edge;
      // Two continents: the highest range, its steep front over the plate that dives, a long slope and a plateau behind it over the other (the Himalaya and
      // Tibet). An ocean going under a continent: a cordillera on its coast (the Andes), steep towards the trench. Two oceans: an arc of volcanic islands
      // (Japan) behind its trench.
      const [both, landward, seaward, seas] = [here * there, here * (1 - there), (1 - here) * there, (1 - here) * (1 - there)];
      const range = m * (0.62 * bell(over, over < 0 ? 150 : 320) + 0.25 * bell(over - 360, 520));
      const coast = m * (landward * wedge(edge, 170, 110, 300) + seaward * wedge(-edge, 170, 110, 300));
      const arc = 0.7 * m * bell(over - 140, 80);
      up += part * (both * range + coast + seas * arc);
      h += part * (peak * (0.62 * both * range + 0.55 * coast) + (deep + 900) * 1.3 * seas * arc - 3500 * m * (landward * trench(edge) + seaward * trench(-edge) + seas * trench(over)));
      meet = here > 0.5 && there > 0.5 ? 1 : here > 0.5 ? 2 : there > 0.5 || over < 0 ? 4 : 3;
    } else if (push < -0.05) {
      const m = Math.min(1, -push);
      // Parting: its ocean's floor young and high (its age's), a rift valley and its shoulders in a continent; its floor broken along it into basins some hundreds of
      // km long, sills between them (TERRAIN_RULES 3.11: Tanganyika, Malawi, each its own basin of the East African rift).
      const basins = 0.25 + 0.75 * smooth(0.35, 0.65, fbm(d, 12, 2, own + 55, finer.rift));
      const shoulder = bell(edge - 170, 110);
      h += part * continent * (-1300 * basins * bell(edge, 90) + 600 * shoulder) * m;
      up += part * continent * 0.3 * m * shoulder;
      if (!k) parted = (1 - continent) * (floorDepth(OLDEST) - deep);
      meet = continent > 0.5 ? 6 : 5;
    }
    if (!k) [out.push, out.meet] = [push, meet];
  }
  // Old ranges worn low across the continents' insides (the Appalachians, the Urals).
  const worn = continent * smooth(0.82, 0.95, 1 - Math.abs(2 * fbm(d, 5.5, 2, own + 54, finer.worn) - 1)) * 0.35;
  out.raw = h + peak * 0.18 * worn;
  out.mount = Math.min(1, up + worn);
  out.shift = h - before + parted;
  out.crust = continent;
  return out;
}

/** Its sea against its land, as its history left them (`standsAt`): how high its continents' insides would stand over the sea they were worn down to, m; how much higher
 * its sea stands now (its seas' long phase), how much lower, m; how deep its ocean floors are, over what its plates' own would be under a full sea (its water's). */
export type Standing = { inside: number; up: number; down: number; scale: number };
/**
 * A place's height over its sea as it stands now, m (TERRAIN_RULES 2.13 and 2.14): `made`, as its plates made it, over the sea its land was worn down to; `rise`, its
 * volcanoes' over that. Its land worn (`lowered`, to `to`); then its sea, risen over its low land or not, its shores' plains and its floor filled by what its land sent down (coasts.ts `plainAt`, `drowned`)
 * or, its sea fallen since, the inner part of that shelf laid bare.
 */
export function standsAt(s: Standing, made: number, rise: number, to: number, fill: number, brink: number, steeper: number): number {
  const h = (made > 0 ? lowered(made, s.inside, to) : made) + rise - s.up;
  return (h < 0 ? -drowned(-h, fill, brink, steeper, s.scale) : plainAt(h, fill)) + s.down;
}

/** How far its low seas may fall, of its shelves' brink's depth: never off them. How deep its floors may be, over what its plates' own would be. */
const LOW_SEA = 0.6;
const DEEPS = [0.2, 1.6] as const;
/** What its shelves are made from, besides its plates: its cells, their crust (before it is an ocean's or a continent's), which are land, how mountainous; how fast its land wears against
 * the Earth's (`wearing`); how deep its shelves end at each, and how much of a reef its sea would let grow there, its mud aside (0 to 1). */
type ShelfFacts = { ground: Ground; ways: readonly V3[]; areas: Float32Array; rounds: readonly Round[]; ages: Float32Array; crusts: Float32Array; size: number; land: (c: number) => boolean; mountains: Float32Array; wears: number; brink: (c: number) => number; reefs: (c: number) => number };
/**
 * Its coasts (coasts.ts, TERRAIN_RULES 2.14), four numbers a cell: how far down its crust's edge it is filled (m), where its shelf ends (m under its sea), how many times as steep
 * as that edge its front goes down, how deep its ocean's floor lies for its age (m, under a full sea). Each from how steeply its crust thins out there, how long its coast has been building,
 * what its land sends down to it.
 */
function shelvesOf(f: ShelfFacts): Float32Array {
  const n = f.ways.length;
  const { plates, radiusKm } = f.ground;
  const neighbours = neighboursOf(f.size);
  const perArea = (4 * Math.PI * radiusKm * radiusKm) / f.areas.reduce((s, v) => s + v, 0);
  const [steep, time] = [new Float32Array(n), new Float32Array(n)];
  for (let c = 0; c < n; c++) {
    const r = f.rounds[c]!;
    const mine = plates[r.first]!;
    const d = f.ways[c]!;
    const into = r.facing < 0 ? Infinity : ((r.faced - r.near) / 2) * radiusKm * (mine.continent ? 1 : -1);
    const push = r.facing < 0 ? 0 : pushOf(mine, plates[r.facing]!, d);
    // (How fast its crust thins out, a km: its noise's, as the cells round it have it; its plates' edge's, narrower than a cell. Its edge goes down from its continent to its
    // ocean's floor while its crust goes from 0.7 to 0.3.)
    let [sum, all] = [0, 0];
    for (let e = 0; e < 8; e++) {
      const b = neighbours[c * 8 + e]!;
      if (b < 0) continue;
      const q = f.ways[b]!;
      sum += Math.abs(f.crusts[b]! - f.crusts[c]!) / Math.max(1e-6, Math.sqrt((q[0] - d[0]) ** 2 + (q[1] - d[1]) ** 2 + (q[2] - d[2]) ** 2) * radiusKm);
      all++;
    }
    const [middle, wide] = edgeAt(push);
    const edge = ((CRUST.land - CRUST.sea) / (2 * wide)) * (1 - smooth(1, 1.6, Math.abs(into - middle) / wide));
    // (Every way round it alike, its mean slope is some 0.64 of its steepest.)
    steep[c] = Math.log(Math.max(1e-4, ((floorDepth(f.ages[c]!) + 300) * Math.max(sum / Math.max(1, all) / 0.64, edge)) / 400));
    time[c] = building(f.ages[c]!, into, push);
  }
  const { mud, along } = mudOf(
    { areas: Float32Array.from(f.areas, (v) => v * perArea), km: Math.sqrt((4 * Math.PI * radiusKm * radiusKm) / n), land: Uint8Array.from({ length: n }, (_, c) => (f.land(c) ? 1 : 0)), mountains: f.mountains, neighbours },
    [steep, time],
  );
  const out = new Float32Array(n * 4);
  for (let c = 0; c < n; c++) {
    const slope = Math.exp(along[0]![c]!);
    const rock = mud[c]! * f.wears;
    const reef = f.reefs(c) * (1 - smooth(REEFS.mud, 2 * REEFS.mud, rock));
    out[c * 4] = filled(slope, rock * along[1]![c]!);
    out[c * 4 + 1] = f.brink(c) * (1 - reef) + REEFS.top * reef;
    out[c * 4 + 2] = (SHELVES.front * (1 + (REEFS.front - 1) * reef)) / slope;
    out[c * 4 + 3] = floorDepth(f.ages[c]!);
  }
  return out;
}
/**
 * How high each cell stands over its own shore, m, in its plates' heights: where its coasts lie between its cells (by its heights over its sea alone, a shelf a few metres deep beside a
 * range's foot would put them far out on it). Only beside its coasts; elsewhere, whether it is land.
 */
function shoreOf(s: Standing, made: Float32Array, rose: Float32Array, stands: Float32Array, shelves: Float32Array, size: number): Float32Array {
  const n = made.length;
  const neighbours = neighboursOf(size);
  const now = (c: number, from = made[c]!) => standsAt(s, from, rose[c]!, stands[c]!, shelves[c * 4]!, shelves[c * 4 + 1]!, shelves[c * 4 + 2]!);
  const land = Uint8Array.from({ length: n }, (_, c) => (now(c) > 0 ? 1 : 0));
  return Float32Array.from({ length: n }, (_, c) => {
    if (!s.up && !s.down) return made[c]! + rose[c]!;
    let beside = false;
    for (let e = 0; e < 8 && !beside; e++) beside = neighbours[c * 8 + e]! >= 0 && land[neighbours[c * 8 + e]!] !== land[c];
    if (!beside) return land[c] ? 1000 : -1000;
    let [lo, hi] = [-6000, 6000];
    for (let k = 0; k < 16; k++) {
      const at = (lo + hi) / 2;
      if (now(c, at) > 0) hi = at;
      else lo = at;
    }
    const over = made[c]! - (lo + hi) / 2;
    return land[c] ? Math.max(0.1, over) : Math.min(-0.1, over);
  });
}

/**
 * What a world's map reads of its system: its year, days (its seasons' length), what raises its tides (its moons and its sun), whether a big moon
 * steadies its axis. A gate's world's from its own system (`starSystem`, history.ts `raisersOf`); one of its system's other planets' given, as the
 * system has them (neighbours.ts `mapOrbitOf`): `starSystem` on its own environment would make it a system of its own round other stars.
 */
export type MapOrbit = { yearDays: number; raisers: TideRaiser[]; steadied: boolean };
/** A gate's world's, from its own system. */
export function gateOrbit(env: Environment, seed: number): MapOrbit {
  return { yearDays: starSystem(env, seed).orbit.periodDays, ...raisersOf(env, seed) };
}

/**
 * The map of a world: `seed` its own, `env` its environment, `body` its body (system.ts), `age` its star's (Gyr); what is set by hand over its
 * draws (tuning.ts, the 3D planet viewer's: its warmth, its water, its ice ages, its seas' long phase, its orbit's eccentricity; the rest is in its
 * environment and body, `tunedWorld`); `orbit`, what it reads of its system (a gate's world's own unless given).
 */
export function globeMap(env: Environment, seed: number, body: PlanetBody, age: number, size = FACE, tuning: Tuning = {}, orbit: MapOrbit | null = null): GlobeMap {
  return build(env, seed, body, age, size, null, tuning, orbit).map;
}
/** The same map, and what it was made of: for the finer levels (`tileOf`), and step by step. */
export function globePlan(env: Environment, seed: number, body: PlanetBody, age: number, size = FACE, tuning: Tuning = {}, orbit: MapOrbit | null = null): { map: GlobeMap; plan: MapPlan } {
  return build(env, seed, body, age, size, null, tuning, orbit);
}
export function globeSteps(env: Environment, seed: number, body: PlanetBody, age: number, size = FACE, tuning: Tuning = {}): { map: GlobeMap; steps: GlobeSteps; plan: MapPlan } {
  const steps = {} as GlobeSteps;
  return { ...build(env, seed, body, age, size, steps, tuning), steps };
}

function build(env: Environment, seed: number, body: PlanetBody, age: number, size: number, steps: GlobeSteps | null, tuning: Tuning, given: MapOrbit | null = null): { map: GlobeMap; plan: MapPlan } {
  const orbit = given ?? gateOrbit(env, seed);
  const land = globeLand(env, seed, body, age, tuning.water);
  const radiusKm = body.radiusKm;
  const plates = body.regime === 'plates';
  // (What it can have, Play in 3D's own (kit.ts): on a world of lava from pole to pole its water is steam, geology.ts seaShare: no sea, no rain, no lakes in
  // its hollows; plants wherever its air has the oxygen and its water is liquid, the owner's B1.)
  const kit = kitOf(env, body, tuning.life);
  const liquid = kit.water;
  const random = seededRandom(seed, 2002);
  random();
  const sphere = (r: () => number): V3 => {
    const z = 2 * r() - 1;
    const a = 2 * Math.PI * r();
    return [Math.sqrt(1 - z * z) * Math.cos(a), z, Math.sqrt(1 - z * z) * Math.sin(a)];
  };
  // Its plates: as many big ones as its size makes (Earth's 7), as many small ones, each turning its own way. Their count, centres and weights on
  // stream 2002, each one's pole of motion and how fast it turns on 2003 (TERRAIN_RULES section 8, the owner's word, 2026-12-10): a draw added to
  // one never moves the other.
  const poles = seededRandom(seed, 2003);
  const majors = Math.min(16, Math.max(3, Math.round(7 * body.radius ** 2 * (0.7 + 0.7 * random()))));
  const list: Plate[] = Array.from({ length: plates ? majors * 2 : 0 }, (_, i) => {
    const at = sphere(random);
    const weight = i < majors ? 0.18 + 0.12 * random() : 0;
    // (One speed a plate: its pole scaled whole. Each of its three numbers was scaled by a draw of its own before, which turned it off its pole.)
    const pole = sphere(poles);
    const speed = 0.5 + poles();
    const spin = pole.map((c) => c * speed) as unknown as V3;
    return { at, weight, spin, continent: false };
  });
  const n = size * size * 6;
  const ways: V3[] = new Array(n);
  const areas = new Float32Array(n);
  const raw = new Float32Array(n);
  const mount = new Float32Array(n);
  // Which plate each place is on and the next one; how far their edge is, km.
  const firsts = new Int16Array(n);
  const seconds = new Int16Array(n);
  const edges = new Float32Array(n);
  const owned = new Float64Array(list.length);
  const swerves: V3[] = plates ? new Array(n) : [];
  for (let f = 0; f < 6; f++)
    for (let j = 0; j < size; j++)
      for (let i = 0; i < size; i++) {
        const c = (f * size + j) * size + i;
        const [a, b] = [(2 * (i + 0.5)) / size - 1, (2 * (j + 0.5)) / size - 1];
        const d = faceWay(f, (i + 0.5) / size, (j + 0.5) / size);
        ways[c] = d;
        areas[c] = 1 / (1 + a * a + b * b) ** 1.5;
        if (!plates) continue;
        swerves[c] = swerved(land, d, 0);
        const { first, second, near, next } = roundOf(list, swerves[c]!);
        firsts[c] = first;
        seconds[c] = second;
        edges[c] = ((next - near) / 2) * radiusKm;
        owned[first] = owned[first]! + areas[c]!;
      }
  // Which carry continents: in a seeded order, until they make its share of continental crust (geology.ts), a little more: their edges are shelves; or, where its
  // water leaves more of it dry than that, all it leaves (`SPREAD`).
  const grown = plates ? continentShare(seed, age) : 0;
  const share = Math.max(grown, plates ? SPREAD.over * (1 - land.sea) : 0);
  const all = owned.reduce((s, v) => s + v, 0);
  const pick = seededRandom(seed, 2004);
  pick();
  let carried = 0;
  for (const k of list.map((_, k) => [k, pick()] as const).sort((a, b) => a[1] - b[1]).map(([k]) => k)) {
    if (carried >= share * 1.1 || carried + owned[k]! / all > share * 1.6) continue;
    list[k]!.continent = true;
    carried += owned[k]! / all;
  }
  // How far those have spread: until its land is all theirs, its sea at their rim. Then how old its ocean's floors are.
  const ground: Ground = { land, plates: list, radiusKm, spread: 0 };
  const rounds: Round[] = swerves.map((w) => roundOf(list, w));
  const crustOf = new Float32Array(n);
  const ages = new Float32Array(n);
  if (plates) {
    for (let c = 0; c < n; c++) crustOf[c] = crustAt(ground, ways[c]!, rounds[c]!, grainAt(ground, ways[c]!, NONE));
    const most = Array.from(crustOf.keys()).sort((a, b) => crustOf[b]! - crustOf[a]!);
    const whole = areas.reduce((s, v) => s + v, 0);
    for (let k = 0, dry = 0; k < n; k++) {
      dry += areas[most[k]!]!;
      if (dry < (1 - land.sea) * whole) continue;
      ground.spread = Math.min(SPREAD.most, Math.max(0, SPREAD.rim - crustOf[most[k]!]!));
      break;
    }
    for (let c = 0; c < n; c++) {
      crustOf[c] = crustOf[c]! + ground.spread;
      ages[c] = floorAge(ground, ways[c]!, swerves[c]!, rounds[c]!);
    }
  }
  // Its big volcanoes (volcanoes.ts): by its regime, its size and its heat (geology.ts innerHeat, Earth's 1: its rock's own and, on a giant's moon,
  // its tides', TERRAIN_RULES 2.2's Q), on its plates as they move.
  const heat = innerHeat(body.gravity, age, tidalHeat(env, seed)) / EARTH_HEAT;
  const under: Shape = { raw: 0, mount: 0, push: 0, meet: 0, shift: 0, crust: 0 };
  const volcanoes = bigVolcanoes({
    seed,
    radiusKm,
    regime: body.regime,
    heat,
    shield: land.shield,
    plateAt: (d) => {
      if (!plates) return { plate: -1, motion: [0, 0, 0], speed: 0, continent: false, parting: Infinity };
      const r = roundOf(list, swerved(land, d, 0));
      const edge = ((r.next - r.near) / 2) * radiusKm;
      shapeAt(ground, d, r, 0, NONE, under);
      // (Its motion there: its plate turning about its axis, some 6 cm a year for each of its units.)
      const motion = cross(list[r.first]!.spin, d);
      return { plate: r.first, motion, speed: 6 * Math.hypot(...motion), continent: under.crust > 0.5, parting: under.push < -0.05 ? edge : Infinity };
    },
  });
  if (steps)
    Object.assign(steps, {
      plates: list.map((p, i) => ({ at: p.at, spin: p.spin, continent: p.continent, major: i < majors })),
      plate: firsts,
      next: seconds,
      edge: edges,
      push: new Float32Array(n),
      meet: new Int8Array(n),
      shift: new Float32Array(n),
      crust: new Float32Array(n),
      cut: new Float32Array(n),
      ages,
      raw,
      volcanoes,
      continents: grown,
    });
  const shape: Shape = { raw: 0, mount: 0, push: 0, meet: 0, shift: 0, crust: 0 };
  // (What made its hollows: a rift's floor sinks as fast as it fills.)
  const kind = new Uint8Array(n);
  // (Where its finer levels may stand small volcanoes, a cell's width either side: `VOLCANIC`.)
  const volcanic = new Uint8Array(n);
  const crusts = new Float32Array(n);
  for (let c = 0; c < n; c++) {
    shapeAt(ground, ways[c]!, plates ? rounds[c]! : null, floorDepth(ages[c]!), NONE, shape);
    raw[c] = shape.raw;
    mount[c] = shape.mount;
    crusts[c] = shape.crust;
    if (shape.meet === 6 && shape.shift < -200) kind[c] = HOLLOW.rift;
    const e = edges[c]!;
    if (((shape.meet === 2 || shape.meet === 3) && shape.push > 0.1 && e > 20 && e < 330) || (shape.meet === 6 && shape.push < -0.1 && e < 280)) volcanic[c] = volcanic[c]! | VOLCANIC.vents;
    if (steps && plates) {
      steps.push[c] = shape.push;
      steps.meet[c] = shape.meet;
      steps.shift[c] = shape.shift;
      steps.crust[c] = shape.crust;
    }
  }
  // Its big craters (mapCraters.ts, rule 2.9): by its age, its regime, its air, its water, its pull; laid over its land as its volcanoes are, before its
  // sea fills its lowest ground and its rivers find their hollows. (Its crater numbers again at its end, with the height of its old high ground.)
  const craterFacts = { env, seed, regime: body.regime, age, gravity: body.gravity * 9.80665, water: liquid, ice: env.biome === 'ice' || body.regime === 'ice', giantMoon: tidalHeat(env, seed) > 0, titan: groundKind(env) === 'titan', dusty: groundKind(env) === 'mars' };
  // (On a world of plates, only those on its continents: its sea floors are too young to keep any so big, rule 2.9.)
  const craters = mapCraters(craterWorld({ ...craterFacts, high: 0 }), radiusKm).filter((v) => !plates || crustOf[cellOf(v.at[0], v.at[1], v.at[2], size)]! > 0.5);
  const laid = [...volcanoes, ...craters];
  // Its volcanoes, over everything: each face in blocks, each block with those that reach it. (How much they raise each cell kept: its glaciers wear the
  // land under them, never them: they are built faster than ice cuts.)
  const rose = new Float32Array(n);
  {
    const cell = Math.PI / 2 / size;
    const blocks = Math.max(1, Math.round(size / 12));
    const angle = (a: V3, b: V3) => Math.acos(Math.max(-1, Math.min(1, dot(a, b))));
    for (let f = 0; f < 6; f++)
      for (let bj = 0; bj < blocks; bj++)
        for (let bi = 0; bi < blocks; bi++) {
          const middle = faceWay(f, (bi + 0.5) / blocks, (bj + 0.5) / blocks);
          const reach = Math.max(...[0, 1].flatMap((x) => [0, 1].map((y) => angle(middle, faceWay(f, (bi + x) / blocks, (bj + y) / blocks)))));
          const near = laid.filter((v) => angle(v.at, middle) < reach + Math.max(v.wide, 1.2 * cell));
          if (!near.length) continue;
          const [i0, i1, j0, j1] = [Math.floor((bi * size) / blocks), Math.floor(((bi + 1) * size) / blocks), Math.floor((bj * size) / blocks), Math.floor(((bj + 1) * size) / blocks)];
          for (let j = j0; j < j1; j++)
            for (let i = i0; i < i1; i++) {
              const c = (f * size + j) * size + i;
              for (const v of near) {
                const off = angle(ways[c]!, v.at);
                const up = riseOf(v, off, cell);
                raw[c] = raw[c]! + up;
                // (A crater is a hollow of its land, worn as it is towards its sea, never under it: not built over it as a volcano.)
                if (v.kind !== 'impact' && v.kind !== 'basin') rose[c] = rose[c]! + up;
                mount[c] = Math.max(mount[c]!, roughOf(v, off, cell));
              }
            }
        }
  }
  if (steps) Object.assign(steps, { rose, asMade: raw.slice(), craters });
  // Its sea: the lowest of its land filled until the water covers its share (geology.ts seaShare).
  const order = Array.from(raw.keys()).sort((a, b) => raw[a]! - raw[b]!);
  const total = areas.reduce((s, v) => s + v, 0);
  let level = raw[order[0]!]! - 1;
  for (let k = 0, filled = 0; land.sea > 0 && k < n; k++) {
    filled += areas[order[k]!]!;
    if (filled >= land.sea * total) {
      level = raw[order[k]!]!;
      break;
    }
  }

  // Its climate: warmth by latitude and the tilt (environment.ts gateTemperature), its contrast by its spin and its sea (climate.ts zonalOf), cooler
  // with height (geology.ts lapseRate).
  const tilt = yearOf(env, seed).tilt;
  // (Its mean warmth by hand: every latitude as much warmer or colder.)
  const shift = tuning.warmth === undefined ? 0 : tuning.warmth - surfaceTemperature(env);
  // (A world with one face for ever to its sun, TERRAIN_RULES 4.5: what follows counts its latitudes from there, how high its sun stands, degrees.)
  const sunward = env.day.locked === undefined ? null : sunwardOf(seed);
  const warmthAt = sunward
    ? lockedOf({ mean: surfaceTemperature(env) + shift, air: env.atmosphere.pressure / body.gravity, daySea: daySide(ways, areas, (c) => raw[c]! <= level, sunward).daySea })
    : zonalOf({
        mean: surfaceTemperature(env) + shift,
        warmthAt: (latitude) => gateTemperature({ ...env, day: { ...env.day, latitude, locked: undefined } }, tilt) + shift,
        dayHours: body.dayHours,
        seaShare: land.sea,
        seed,
        wet: liquid,
        ...(tuning.eccentricity !== undefined && { eccentricity: tuning.eccentricity }),
      });
  const latitudeOf = (d: V3) => Math.asin(Math.max(-1, Math.min(1, sunward ? dot(d, sunward) : d[1]))) / RAD;
  const warmths = Float32Array.from({ length: 1801 }, (_, k) => warmthAt(-90 + k / 10));
  // Its seasons as its year is long (its orbit's, days; climate.ts swingsIn), half way from its coasts to its inland: its glaciers' summers.
  const year = orbit.yearDays;
  const seasons = sunward ? 0 : swingsIn(2 * SWINGS.coast, year)[0] / (2 * SWINGS.coast);
  const summerAt = (latitude: number) => warmthAt(latitude) + summerOver(latitude, seasons);
  const summers = Float32Array.from({ length: 1801 }, (_, k) => summerAt(-90 + k / 10));
  // How high each place stands over a sea at that level once its rain and its rivers have worn it down towards it (`lowered`): all but its volcanoes,
  // built faster than that. No coast moves for it, nor its sea's share: what is over its sea stays over it.
  const wet = plates ? smooth(0, STANDS.wet, land.sea) : 0;
  // (How fast its land wears, by its warmth and its rain, as climate.ts has its world's mean; so how high its insides stand, what lifts them against that.)
  const mean = surfaceTemperature(env) + shift;
  const wears = wearing(mean, Math.exp(RAIN.perDegree * (mean - 15)) * Math.min(1, land.sea / 0.5) ** 0.5);
  const lifted = liftedOf(heat, wears, body.gravity);
  const insideAt = (at: number) => (wet > 0 ? STANDS.inside - at : 0);
  const stands = new Float32Array(n);
  const standsOn = (at: number) => {
    const inside = insideAt(at);
    for (let c = 0; c < n && inside > 0; c++) {
      const to = lifted * standAt(ways[c]!, seed, radiusKm);
      stands[c] = to + (1 - wet) * Math.max(0, inside - to);
    }
  };
  const standing = (c: number, at: number) => lowered(raw[c]! - rose[c]! - at, insideAt(at), stands[c]!) + rose[c]!;
  standsOn(level);
  // Its history (shared history.ts, TERRAIN_RULES 3.9): an icehouse needs land for ice to sit on, near a pole (within 30 degrees of it), or ranges over
  // the snow line of a summer some 5 °C colder than today's; its seas' long phase raises or lowers its sea over its land as it is.
  let [polar, polarLand, sea, ranges] = [0, 0, 0, false];
  for (let c = 0; c < n; c++) {
    const lat = latitudeOf(ways[c]!);
    const over = standing(c, level);
    if (over <= 0) sea += areas[c]!;
    // (Its cold end: within 30 degrees of a pole, or of the middle of a night that never ends.)
    if (sunward ? lat <= -60 : Math.abs(lat) >= 60) {
      polar += areas[c]!;
      if (over > 0) polarLand += areas[c]!;
    }
    if (over > 0 && !ranges) ranges = over > ((summers[Math.round((lat + 90) * 10)]! - 5) / land.lapse) * 1000;
  }
  const history = historyOf(env, seed, {
    regime: body.regime,
    gravity: body.gravity,
    coldLand: polarLand > 0.02 * polar || ranges,
    sea: sea / total,
    steadied: orbit.steadied,
    ...(tuning.warmth !== undefined && { warmth: tuning.warmth }),
    ...(tuning.water !== undefined && { water: tuning.water }),
    ...(tuning.iceAges !== undefined && { iceAges: tuning.iceAges }),
    ...(tuning.longSea !== undefined && { longSea: tuning.longSea }),
  });
  // Its coasts and its sea's floor, each by what its plates do there (coasts.ts, TERRAIN_RULES 2.14): how far down its crust's edge each coast is filled, where its
  // shelf ends, how much steeper its front is than that edge, how deep its ocean's floor lies for its age.
  const iceLine = iceEdge(summerAt, sunward !== null);
  const iceLay = history.iceAges === 'none' ? null : iceLine - history.iceReach;
  // (How far into its cold a place is, degrees: its latitude, either way; on a world locked to its sun, how far past its noon.)
  const coldOf = (c: number) => (sunward ? 90 - latitudeOf(ways[c]!) : Math.abs(latitudeOf(ways[c]!)));
  const brink = Math.max(BRINK.waves / Math.max(0.2, body.gravity), history.seaFall);
  const reefs = (c: number) => {
    if (!kit.plants) return 0;
    const [d, k, o] = [ways[c]!, radiusKm / REEFS.km, 5.3 * (Math.abs(seed) % 997)];
    const warm = smooth(REEFS.from, REEFS.whole, warmths[Math.round((latitudeOf(d) + 90) * 10)]!);
    return warm > 0 ? warm * smooth(0.45, 0.55, noise3(d[0] * k + o, d[1] * k + 2.9, d[2] * k - o, 2024)) : 0;
  };
  const shelves =
    plates && land.sea > 0
      ? shelvesOf({ ground, ways, areas, rounds, ages, crusts: crustOf, size, land: (c) => raw[c]! > level, mountains: mount, wears, brink: (c) => brink + BRINK.ice * smooth(-2, 4, coldOf(c) - (iceLay ?? iceLine)), reefs })
      : new Float32Array(n * 4);
  // Its sea as it stands now: its land was worn down to where it stood on the whole; over tens of millions of years it has risen over the low middles of its continents,
  // or fallen, the inner part of its shelves laid bare.
  const standingNow: Standing = { inside: insideAt(level), up: Math.max(0, history.longSea), down: Math.min(LOW_SEA * brink, Math.max(0, -history.longSea)), scale: 1 };
  const at0 = (c: number) => standsAt(standingNow, raw[c]! - rose[c]! - level, rose[c]!, stands[c]!, shelves[c * 4]!, shelves[c * 4 + 1]!, shelves[c * 4 + 2]!);
  // (Its floors as deep as its water fills them: the less it has, the thinner its continents have spread, the less they stand over its floors.)
  if (plates && land.sea > 0) {
    const layer = tuning.water ?? waterLayer(env, seed, body.regime, body.gravity);
    for (let k = 0; k < 3 && layer > 0; k++) {
      let held = 0;
      for (let c = 0; c < n; c++) held += areas[c]! * Math.max(0, -at0(c));
      standingNow.scale = Math.min(DEEPS[1], Math.max(DEEPS[0], (standingNow.scale * layer * 1000 * total) / Math.max(1, held)));
    }
  }
  const graded = level;
  level += standingNow.up - standingNow.down;
  if (steps) Object.assign(steps, { level, worn: new Float32Array(n), laid: new Float32Array(n), shelves, standing: standingNow });
  const shore = shoreOf(standingNow, Float32Array.from(raw, (v, c) => v - rose[c]! - graded), rose, stands, shelves, size);
  for (let c = 0; c < n; c++) {
    const [was, now] = [raw[c]! - level, at0(c)];
    raw[c] = level + now;
    if (now < -1000 && crusts[c]! < 0.5) volcanic[c] = volcanic[c]! | VOLCANIC.deep;
    if (steps) (now > 0 ? steps.worn : steps.laid)[c] = now > 0 ? Math.max(0, was - now) : Math.max(0, now - was);
  }
  // Its glaciers wore its ranges down to near their snow line (crests lower too: fewer of their heights stand as mountains).
  for (let c = 0; c < n; c++) {
    const over = raw[c]! - rose[c]! - level;
    if (over <= 300) continue;
    const cap = iceCap(history, land.lapse, summers[Math.round((latitudeOf(ways[c]!) + 90) * 10)]!);
    const cut = over - worn(over, cap);
    if (cut <= 0) continue;
    raw[c] = raw[c]! - cut;
    mount[c] = mount[c]! * (1 - 0.6 * smooth(0, 1500, cut));
    // (Its glaciers scoured its hollows there.)
    if (kind[c] !== HOLLOW.rift) kind[c] = HOLLOW.ice;
    if (steps) steps.cut[c] = cut;
  }
  // Its climate cell by cell (climate.ts, TERRAIN_RULES 4.7): the edge of the tropics' cell by its spin and its size (Earth's 30 degrees); its seasons
  // by its sunlight, its windward sea and its currents; its rain in belts by its jets, following the sun, carried from its windward sea, lost over its
  // land and its ranges, more up the slopes its wind climbs.
  const tropics = sunward ? 90 : tropicsOf(body.dayHours, body.radius);
  const above = Float32Array.from(raw, (v) => v - level);
  const heights = new Float32Array(n * CHANNELS);
  for (let c = 0; c < n; c++) heights[c * CHANNELS] = above[c]!;
  const at = new Float32Array(CHANNELS);
  const climate = climateOf({
    ways,
    areas,
    above,
    lapse: land.lapse,
    // (Read off its table: worked out for each cell and moment, it cost most of a second.)
    zonal: (lat) => {
      const k = Math.min(1799.999, Math.max(0, (lat + 90) * 10));
      const i = Math.floor(k);
      return warmths[i]! + (warmths[i + 1]! - warmths[i]!) * (k - i);
    },
    sunward,
    year,
    tilt,
    dayHours: body.dayHours,
    retrograde: body.retrograde,
    radius: body.radius,
    pressure: env.atmosphere.pressure,
    insolation: env.star.insolation,
    liquid,
    plants: kit.plants,
    tropics,
    radiusKm,
    seed,
    ...(tuning.eccentricity !== undefined && { eccentricity: tuning.eccentricity }),
    // (Its oceans as its water finds them, from its heights as the map keeps them.)
    ocean: oceansOf(Float32Array.from(above, (v) => Math.round(v)), areas, neighboursOf(size)),
    cellAt: (x, y, z) => cellOf(x, y, z, size),
    rainUp: (h, lat) => rainUp(h, lat, tropics),
    neighbours: neighboursOf(size),
    // (Its currents' meanders, a noise of its own: its swirls, and eddies a third their size on them; its rain belts' bends, another part of it, by its seed.)
    wander: (d, km, other = 0) => {
      const [k, e, o] = [radiusKm / km, (3 * radiusKm) / km, other * (31 + (Math.abs(seed) % 997))];
      const swirls = noise3(d[0] * k + 5.3 + o, d[1] * k + 1.7, d[2] * k + 9.1 - o, 2052);
      const eddies = noise3(d[0] * e + 2.9 - o, d[1] * e + 7.3, d[2] * e + 4.1 + o, 2053);
      return (swirls + 0.5 * eddies) / 1.5 - 0.5;
    },
  });
  if (steps) Object.assign(steps, { tropics, warmthAt, summerAt, climate, rainAt: climate.bandAt, year, seasons });
  const cells = new Float32Array(n * CHANNELS);
  for (let c = 0; c < n; c++) {
    cells[c * CHANNELS] = Math.round(above[c]!);
    cells[c * CHANNELS + 1] = Math.round(climate.warmth[c]! * 10) / 10;
    cells[c * CHANNELS + 2] = Math.round(Math.max(0, climate.rain[c]!) * 1000) / 1000;
    cells[c * CHANNELS + 3] = Math.round(mount[c]! * 1000) / 1000;
  }
  // (Its rain a little smoothed over the cells round each: what was worked out along a few ways.)
  const fell = cells.filter((_, i) => i % CHANNELS === 2);
  for (let f = 0; f < 6; f++)
    for (let j = 0; j < size; j++)
      for (let i = 0; i < size; i++) {
        let [sum, all] = [0, 0];
        for (let b = Math.max(0, j - 1); b <= Math.min(size - 1, j + 1); b++)
          for (let a = Math.max(0, i - 1); a <= Math.min(size - 1, i + 1); a++) {
            const w = a === i && b === j ? 2 : 1;
            sum += w * fell[(f * size + b) * size + a]!;
            all += w;
          }
        cells[((f * size + j) * size + i) * CHANNELS + 2] = Math.round((sum / all) * 1000) / 1000;
      }
  // Its water on its land (water.ts): its runoff, its rivers, its lakes, the land that drains to no sea. Its last ice age's ice lay from where its summer
  // at the sea stays under −1 °C today, so many degrees nearer the equator (history.ts `iceReach`), or nearer its sun.
  const channel = (k: number) => Float32Array.from({ length: n }, (_, c) => cells[c * CHANNELS + k]!);
  const iced = (c: number) => iceLay !== null && coldOf(c) >= iceLay;
  for (let c = 0; c < n; c++) if (iced(c) && kind[c] !== HOLLOW.rift) kind[c] = HOLLOW.ice;
  const water = waterOf({
    over: channel(0),
    rain: channel(2),
    warmth: channel(1),
    summer: Float32Array.from({ length: n }, (_, c) => cells[c * CHANNELS + 1]! + climate.summer[c]!),
    pet: climate.pet,
    kind,
    wear: Float32Array.from({ length: n }, (_, c) => wearOf(cells[c * CHANNELS + 3]!, land.young)),
    areas,
    neighbours: neighboursOf(size),
    liquid,
    km: radiusKm,
    length: (a, b) => Math.acos(Math.max(-1, Math.min(1, dot(ways[a]!, ways[b]!)))) * radiusKm,
  });
  if (steps) steps.water = water;
  // Where its rivers' rock settled: its ground raised, a little cooler for it.
  const settled = Float32Array.from(water.ground);
  const raised = new Float32Array(n);
  for (let c = 0; c < n; c++) {
    const [was, now] = [cells[c * CHANNELS]!, water.ground[c]!];
    if (now <= was + 0.5) continue;
    raised[c] = 1;
    cells[c * CHANNELS] = Math.round(now);
    cells[c * CHANNELS + 1] = Math.round((cells[c * CHANNELS + 1]! - (land.lapse * (Math.max(0, now) - Math.max(0, was))) / 1000) * 10) / 10;
  }
  // What its past climates left on it (marks.ts, TERRAIN_RULES 3.9): each where its conditions meet.
  const perArea = (4 * Math.PI * (radiusKm * 1000) ** 2) / areas.reduce((s, v) => s + v, 0);
  const glacial = Uint8Array.from({ length: n }, (_, c) => (kind[c] === HOLLOW.ice && cells[c * CHANNELS + 3]! > 0.1 ? 1 : 0));
  const iceLain = Uint8Array.from({ length: n }, (_, c) => (iced(c) ? 1 : 0));
  const classOf = (names: readonly string[]) => (k: number) => names.includes(KOPPEN[k] ?? '');
  const markFacts: MarkFacts = {
    ways,
    neighbours: neighboursOf(size),
    areaKm2: (c) => (areas[c]! * perArea) / 1e6,
    ground: channel(0),
    mountains: channel(3),
    rain: channel(2),
    summer: Float32Array.from({ length: n }, (_, c) => cells[c * CHANNELS + 1]! + climate.summer[c]!),
    koppen: climate.koppen,
    desert: classOf(['BWh', 'BWk']),
    dry: classOf(['BWh', 'BWk', 'BSh', 'BSk']),
    rotting: classOf(['Af', 'Am', 'Aw', 'Cw', 'Cfa']),
    crust: crusts,
    edge: plates ? edges : new Float32Array(n).fill(Infinity),
    water,
    glacial,
    iceLay: iceLain,
    history,
    windAt: (d) => windAt(d, { tropics, jets: climate.jets, retrograde: body.retrograde, sunward }),
    cellAt: (x, y, z) => cellOf(x, y, z, size),
    cellRad: Math.PI / 2 / size,
  };
  // (Its canyons twice: every river that might run in one, its valleys cut so; then only those their fall lets cut deep, the rest as they were.)
  const valleysWith = (m: Marks) =>
    valleysOf(water, {
      spacing: ((Math.PI / 2) * radiusKm * 1000) / size,
      ground: channel(0),
      mountains: channel(3),
      glacial,
      young: land.young,
      seaFall: history.iceAges === 'none' ? 0 : history.seaFall,
      metres: (a, b) => Math.acos(Math.max(-1, Math.min(1, dot(ways[a]!, ways[b]!)))) * radiusKm * 1000,
      canyon: { cells: m.canyon, deep: CANYONS.deep, side: CANYONS.side },
      dried: m.dried,
    });
  const might = marksOf(markFacts);
  const cutDeep = might.canyons ? valleysWith(might).bed : null;
  const marks = cutDeep ? marksOf({ ...markFacts, canyonDeep: (c) => cells[c * CHANNELS]! - cutDeep[c]! }) : might;
  if (steps) steps.marks = marks;
  // Its rivers' beds from their mouths up, and their valleys (valleys.ts): glaciers carved them where its last ice age's ice lay on high land; its
  // canyons and a dried sea's gorges as its marks have them.
  const valleys = valleysWith(marks);
  if (steps) steps.valleys = valleys;
  // Its rivers' and lakes' shapes (shapes.ts): each river's pattern, its mouths and fans, its lake districts.
  const shapes = shapesOf(water, valleys, {
    ground: channel(0).map((_, c) => cells[c * CHANNELS]!),
    mountains: channel(3),
    rain: channel(2),
    warmth: channel(1),
    summer: Float32Array.from({ length: n }, (_, c) => cells[c * CHANNELS + 1]! + climate.summer[c]!),
    plants: kit.plants,
    tides: tidesOf(body, orbit.raisers),
    iceLay: iceLain,
    metres: (a, b) => Math.acos(Math.max(-1, Math.min(1, dot(ways[a]!, ways[b]!)))) * radiusKm * 1000,
    area: (c) => areas[c]! * perArea,
  });
  if (steps) steps.shapes = shapes;
  // Its loess laid over its land, once its rivers are cut: higher by it, a little cooler, smoother.
  for (let c = 0; c < n; c++) {
    const thick = marks.loess[c]!;
    if (thick <= 0) continue;
    const was = cells[c * CHANNELS]!;
    cells[c * CHANNELS] = Math.round(was + thick);
    cells[c * CHANNELS + 1] = Math.round((cells[c * CHANNELS + 1]! - (land.lapse * (Math.max(0, was + thick) - Math.max(0, was))) / 1000) * 10) / 10;
    cells[c * CHANNELS + 3] = Math.round(cells[c * CHANNELS + 3]! * (1 - 0.6 * smooth(0, 150, thick)) * 1000) / 1000;
  }
  // Its water as the graphics card draws it.
  const drawn = new Float32Array(n * WET);
  const neighbours = neighboursOf(size);
  const cellM = ((Math.PI / 2) * radiusKm * 1000) / size;
  for (let c = 0; c < n; c++) {
    const l = water.lake[c]! >= 0 ? water.lakes[water.lake[c]!]! : null;
    const next = Array.from(neighbours.subarray(c * 8, c * 8 + 8)).filter((b) => b >= 0);
    let surface = DRY;
    if (water.ocean[c] || next.some((b) => water.ocean[b])) surface = 0;
    else if (l && water.channels[c * 4]! > 0) surface = l.level;
    else if (next.some((b) => water.channels[b * 4]! > 0)) surface = cells[c * CHANNELS]! - SHORE;
    drawn[c * WET] = surface;
    drawn[c * WET + 1] = water.ocean[c] ? 0 : Math.min(1, widthOf(water.flow[c]!) / cellM);
    // (Its salt, where its closed lakes stand or stood last, their hollows' lowest ground, not up to their rims: 2026-12-13; under 0, its loess: how much of its ground is that pale silt.)
    drawn[c * WET + 2] = water.channels[c * 4 + 1]! > 0 ? 1 : marks.loess[c]! > 0 ? -Math.min(1, marks.loess[c]! / LOESS_SHOWS) : 0;
  }
  const channelOf = (k: number) => Float32Array.from({ length: n }, (_, c) => drawn[c * WET + k]!);
  const inlets = inletsOf(drawn, cells, neighbours);
  const kitNow = kitNumbers(kit, cells, climate.cells, env, seed);
  // (Its craters by its age, its regime, its air, its water, its pull: craters.ts, rule 2.9.)
  const craterNumbers = craterWorld({ ...craterFacts, high: kitNow.high });
  const map: GlobeMap = { size, cells, land, radiusKm, history, water: water.channels, wet: drawn, climate: climate.cells, sunward, kit: kitNow, craters: craterNumbers, fires: [] };
  const plan: MapPlan = { land, radiusKm, plates: list, spread: ground.spread, volcanoes, craters, volcanic, seed, heat, gravity: body.gravity, level: graded, ...standingNow, shelves, shore, tropics, jets: climate.jets, retrograde: body.retrograde, baseRain: Float32Array.from({ length: n }, (_, c) => climate.cells[c * 4 + 3]!), summers, sunward, history, water, valleys, shapes, settled, raised, surface: inlets, salt: channelOf(2), lakes: Float32Array.from({ length: n }, (_, c) => (!water.ocean[c] && water.channels[c * 4]! > 0 ? 1 : 0)), marks, benches: Float32Array.from({ length: n * 4 }, (_, k) => [marks.bench, marks.benchBase, marks.benchTop, marks.benchStep][k % 4]![k >> 2]!), mantle: Float32Array.from({ length: n * 4 }, (_, k) => [marks.loess, marks.domes, marks.scab, stands][k % 4]![k >> 2]!) };
  // (Its live volcanoes, its small ones too: what lays its lava, its ash, its hot springs, fire.ts.)
  const own = new Float32Array(CHANNELS);
  map.fires = liveFires(volcanoes, smallFacts(plan), radiusKm, (d) => mapAt(cells, size, d, own)[0]!, kitNow.noWater < 0.5);
  return { map, plan };
}

// ------------------------------------------------------------------------------------------ its finer levels

/** How many levels finer than the first there are, each cell a quarter of the last's side (on the 3D world some 30, 7, 1.9 and 0.5 km). */
export const LEVELS = 4;
/** Cells along a tile's side; it holds one more all round, read between its cells at its edges. */
export const TILE = 64;
export const TILE_SIDE = TILE + 2;
/** Cells along a face's side at a level (0: the first map's). */
export const levelSize = (level: number) => FACE * 4 ** level;
/** About how big a level's cells are, km (bigger in a face's middle, smaller at its edges). */
export const cellKm = (level: number, radiusKm: number) => (1.5 * radiusKm) / levelSize(level);
/** A piece of a finer level: its level (1 on), its face, which along it and down it. */
export type TileKey = { level: number; face: number; i: number; j: number };
export const tileId = (k: TileKey) => ((k.level * 6 + k.face) * 1024 + k.i) * 1024 + k.j;

/**
 * A tile's numbers (as the map's, `CHANNELS` a cell, one more cell all round): each cell's own place worked out from the plan as the first level's are,
 * its noises finer as its cells are (`finerFor`), its volcanoes over it. Its warmth by its latitude and height; its rain the first level's, with what its
 * own height changes on the slopes the wind climbs (the rest of it is the land round it, far bigger than a cell).
 */
/** What a first-level cell may hold of the small volcanoes: an arc's or a rift's, a seamount (its floor some km under its sea). */
export const VOLCANIC = { vents: 1, deep: 2 } as const;
/** Each plan's small volcanoes, by their lattice place, worked out once (volcanoes.ts `smallVolcanoes`). */
const KEPT = new WeakMap<MapPlan, Map<number, Volcano | null>>();
const keptFor = (plan: MapPlan) => {
  let kept = KEPT.get(plan);
  if (!kept) KEPT.set(plan, (kept = new Map()));
  return kept;
};
/** What its small volcanoes need of its map: its plates there, as its first level has them, and its floor under its sea. */
export function smallFacts(plan: MapPlan): SmallFacts {
  const shape: Shape = { raw: 0, mount: 0, push: 0, meet: 0, shift: 0, crust: 0 };
  const own = new Float32Array(CHANNELS);
  return {
    seed: plan.seed,
    radiusKm: plan.radiusKm,
    regime: plan.land.regime,
    heat: plan.heat,
    gravity: plan.gravity,
    faceWay,
    maybe: (d) => plan.volcanic[cellOf(d[0], d[1], d[2], Math.round(Math.sqrt(plan.volcanic.length / 6)))]!,
    noise: (d, km, salt) => {
      const k = plan.radiusKm / km;
      return noise3(d[0] * k + 3.1, d[1] * k + 7.7, d[2] * k + 1.9, salt);
    },
    placeAt: (d) => {
      const r = plan.plates.length ? roundOf(plan.plates, swerved(plan.land, d, 0)) : null;
      shapeAt(plan, d, r, mapAt(plan.shelves, Math.round(Math.sqrt(plan.shelves.length / 24)), d, own)[3]!, NONE, shape);
      // (Its floor as deep as its water fills it: far from any coast, where its seamounts stand.)
      return { meet: shape.meet, edge: r ? ((r.next - r.near) / 2) * plan.radiusKm : 0, push: shape.push, crust: shape.crust, below: plan.scale * (plan.level + plan.up - shape.raw) - plan.down };
    },
  };
}
/** Its low coasts' relief (m): within so many metres of the sea's level, so much up and down, in swells of those sizes (km) with their salts. */
export const LOW_COAST = { within: 6, by: 4, sizes: [[12, 1], [4, 2], [1.3, 3], [0.45, 4]] as const };
/** Loess so thick (m) and more colours its ground wholly (the water's third number, under 0). */
export const LOESS_SHOWS = 60;
/** Its benches (raised beaches, old shorelines) show on levels whose cells are under so many m, wholly under the first. */
export const BENCHES_SHOWN = [2000, 6000] as const;
/** How much of half its relief its ridges stand over its mean before its valleys cut it, each level: so that its mean stays its first level's. */
const RIDGES = [0, 1, 1, 1, 1];
/**
 * What a tile's cells are worked out from, besides the plan: how much finer its noises go, the volcanoes that reach it, its rivers' pieces by the first
 * level's cell and its streams' by their own (valleys.ts), its mouths and fans laid out (shapes.ts). The short lists the processor makes once a tile:
 * its cells' own work is `tileOf`'s here, or the graphics card's (tileLists.ts, glTiles.ts), from these same lists.
 */
export function tileSetup(plan: MapPlan, base: GlobeMap, key: TileKey) {
  const G = levelSize(key.level);
  const finer = finerFor(cellKm(key.level, plan.radiusKm), plan.radiusKm);
  const middle = faceWay(key.face, ((key.i + 0.5) * TILE) / G, ((key.j + 0.5) * TILE) / G);
  // (Only the volcanoes that reach it: its big ones, and its small ones those its cells show, volcanoes.ts.)
  const cellRad = cellKm(key.level, plan.radiusKm) / plan.radiusKm;
  const angle = (a: V3, b: V3) => Math.acos(Math.max(-1, Math.min(1, dot(a, b))));
  const reach = (1.6 * TILE) / G;
  const volcanoes = [
    ...plan.volcanoes.filter((v) => angle(v.at, middle) < reach + Math.max(v.wide, 1.2 * cellRad)),
    ...smallVolcanoes(smallFacts(plan), middle, reach, cellKm(key.level, plan.radiusKm), keptFor(plan)),
    // (And its big craters, laid as they are: mapCraters.ts.)
    ...plan.craters.filter((v) => angle(v.at, middle) < reach + Math.max(v.wide, 1.2 * cellRad)),
  ];
  const m = new Float32Array(CHANNELS);
  const step = 280 / plan.radiusKm;
  const box = cellKm(key.level, plan.radiusKm) * 1000;
  // (Its rivers' valleys: each cell's chords once, as its samples ask for them.)
  const cutter: Cutter = {
    way: (c) => faceWay(Math.floor(c / base.size / base.size), ((c % base.size) + 0.5) / base.size, ((Math.floor(c / base.size) % base.size) + 0.5) / base.size),
    cellAt: (d) => {
      const [f, s, t] = wayFace(d);
      return (f * base.size + Math.min(base.size - 1, Math.floor(t * base.size))) * base.size + Math.min(base.size - 1, Math.floor(s * base.size));
    },
    neighbours: neighboursOf(base.size),
    valleys: plan.valleys,
    water: plan.water,
    radiusM: plan.radiusKm * 1000,
    cellRad: Math.PI / 2 / base.size,
    size: base.size,
    faceWay,
    wayFace,
    coarse: (d) => {
      mapAt(base.cells, base.size, d, m);
      return [m[0]!, m[3]!];
    },
    young: plan.land.young,
    warp: (d) => {
      // (Some 6 km aside over some 30, 2 km over 8, 0.6 over 2.5: no river runs straight. Each finer bend only where this level's cells are small
      // enough to show it: elsewhere less than a cell.)
      const at = (k: number, n: number) => noise3(d[0] * k + n, d[1] * k - n, d[2] * k + 2 * n, 2053 + n) - 0.5;
      const way = (i: number) =>
        (12 * at(plan.radiusKm / 30, i) + (box < 10_000 ? 4 * at(plan.radiusKm / 8, i + 3) : 0) + (box < 3000 ? 1.2 * at(plan.radiusKm / 2.5, i + 6) : 0)) / plan.radiusKm;
      return unit([d[0] + way(0), d[1] + way(1), d[2] + way(2)]);
    },
    pattern: plan.shapes.pattern,
    steps: plan.marks.step,
  };
  // (Its mouths and fans that reach it, laid out: shapes.ts.)
  const laid = laidOut(plan.shapes, plan.water, { leaving: (c) => leaving(cutter, c), ground: (d) => oneAt(plan.shore, base.size, d), way: cutter.way, cellRad: cutter.cellRad }, middle, (1.6 * TILE) / G, plan.radiusKm * 1000);
  const [fans, mouths] = [laid.filter((l) => l.kind === 'fan'), laid.filter((l) => l.kind !== 'fan')];
  const faceSide = (Math.PI / 2) * plan.radiusKm * 1000;
  const twigs = noTwigs(Math.min(TRIBUTARIES, key.level - 1));
  const streams = Array.from({ length: TRIBUTARIES }, () => new Map<number, Piece[]>());
  const chords = new Map<number, ReturnType<typeof chordsFed>>();
  const chordsAt = (c: number) => {
    let k = chords.get(c);
    if (!k) chords.set(c, (k = chordsFed(cutter, { level: 0, face: Math.floor(c / base.size / base.size), i: c % base.size, j: Math.floor(c / base.size) % base.size }, twigs)));
    return k;
  };
  const nearBy = new Map<number, Piece[]>();
  /** The rivers' pieces round a first level's cell (valleys.ts piecesNear), worked out once. */
  const piecesOf = (c: number) => {
    let k = nearBy.get(c);
    if (!k) nearBy.set(c, (k = piecesNear(cutter, chordsAt, c)));
    return k;
  };
  const piecesAt = (d: V3) => piecesOf(cutter.cellAt(d));
  return { G, finer, cellRad, volcanoes, step, box, cutter, fans, mouths, faceSide, twigs, streams, piecesAt, piecesOf };
}
export type TileSetup = ReturnType<typeof tileSetup>;
/** Numbers a tile's water takes: what the card draws from afar, then the land near one's. */
export const TILE_WATER = TILE_SIDE * TILE_SIDE * (WET + NEAR);
/** A tile of a finer level: its land (`CHANNELS` a sample) and, where asked for, its water (`WET` a sample, filled in `water`; `NEAR` after them where it has room: `TILE_WATER`). */
export function tileOf(plan: MapPlan, base: GlobeMap, key: TileKey, water: Float32Array | null = null): Float32Array {
  const { G, finer, cellRad, volcanoes, step, box, cutter, fans, mouths, faceSide, twigs, streams, piecesAt } = tileSetup(plan, base, key);
  const out = new Float32Array(TILE_SIDE * TILE_SIDE * CHANNELS);
  const angle = (a: V3, b: V3) => Math.acos(Math.max(-1, Math.min(1, dot(a, b))));
  const shape: Shape = { raw: 0, mount: 0, push: 0, meet: 0, shift: 0, crust: 0 };
  const m = new Float32Array(CHANNELS);
  const shaped: Shaped = { h: 0, river: 0, gravel: 0, sea: false };
  const valley: Valley = { low: 0, bed: 0, off: 0, floor: 0, wide: 0, pattern: 0, side: 1, phase: 0, step: 0, slope: 1 };
  const marked = new Float32Array(CHANNELS);
  const radiusM = plan.radiusKm * 1000;
  const domesG = Math.max(1, Math.round(faceSide / DOMES.spacing));
  const { land, tropics } = plan;
  const pond: DistrictLake = { at: null, id: 0, off: 0, deep: 0, knob: 0, holds: 0 };
  // (Its lake districts' lakes' levels, each once: its ground at its middle.)
  const levels = new Map<number, number>();
  const nearWater = water !== null && water.length >= TILE_WATER;
  let [mount, lat, lake, level, still] = [0, 0, 0, 0, DRY];
  let lists: Piece[][] = [];
  let wd: V3 = [0, 1, 0];
  /** Its ground the way d, before its lake districts' lakes: `mount`, `lat`, the lake there, its rivers and its gravel left as they are there. */
  const groundOf = (d: V3): number => {
    mapAt(plan.shelves, base.size, d, marked);
    const [fill, brink, steeper, deep] = [marked[0]!, marked[1]!, marked[2]!, marked[3]!];
    shapeAt(plan, d, plan.plates.length ? roundOf(plan.plates, swerved(land, d, finer.warp)) : null, deep, finer, shape);
    mount = shape.mount;
    let raw = shape.raw;
    // (Its volcanoes stand over all the rest: built faster than its glaciers and its rivers cut, they raise the land once it is worn and carved. Its
    // craters hollows of its land, worn with it, as the first level has them.)
    let [rise, rough] = [0, 0];
    for (const v of volcanoes) {
      const off = angle(d, v.at);
      if (v.kind === 'impact' || v.kind === 'basin') raw += riseOf(v, off, cellRad);
      else rise += riseOf(v, off, cellRad);
      rough = Math.max(rough, roughOf(v, off, cellRad));
    }
    // (Its latitude; on a world locked to its sun, how high that stands.)
    lat = Math.asin(Math.max(-1, Math.min(1, plan.sunward ? dot(d, plan.sunward) : d[1]))) / RAD;
    // (Worn down towards its sea, or its sea's floor filled by what came off it, then worn by its glaciers, as the first level is.)
    mapAt(plan.mantle, base.size, d, marked);
    const [loess, domes, scab, stand] = [marked[0]!, marked[1]!, marked[2]!, marked[3]!];
    let h = standsAt(plan, raw - plan.level, rise, stand, fill, brink, steeper) - rise;
    if (h > 300) {
      const cut = h - worn(h, iceCap(plan.history, land.lapse, plan.summers[Math.round((lat + 90) * 10)]!));
      h -= cut;
      mount *= 1 - 0.6 * smooth(0, 1500, cut);
    }
    // (Its hollows filled by its rivers' rock as the first level's are: flat where they settled.)
    const raise = oneAt(plan.raised, base.size, d);
    if (raise > 0) h += raise * Math.max(0, oneAt(plan.settled, base.size, d) - h);
    // Its loess (marks.ts): a mantle over its land, smoothing it, cut by steep gullies where its cells show them. Its inselbergs and scablands below.
    if (loess > 0 && h > 0) {
      mount *= 1 - 0.6 * smooth(0, 150, loess);
      const k = radiusM / GULLIES.size;
      h += loess * (1 - (box < GULLIES.shown ? GULLIES.cut * netAt(noise3(d[0] * k, d[1] * k, d[2] * k, GULLIES.salt), 0.82, 0.95) : 0));
    }
    // (Its rivers' valleys cut into it, never filled up to a river's bed after: a small stream is laid out on its land as it stands before the great valley
    // beside it is cut, and the ground heaped up to its bed, left hanging over it, stood as cones a kilometre high, 2026-12-12.)
    // (Its ridges stand over its mean as far as its valleys go under it: TERRAIN_RULES 3.8.)
    h += RIDGES[key.level]! * ridgeOver(mount, h);
    // (Its fans laid over the basin floor, before its rivers cut through them.)
    [shaped.h, shaped.river, shaped.gravel, shaped.sea] = [h, 0, 0, false];
    for (const l of fans) shapedAt(l, d, cutter.radiusM, box, shaped);
    h = shaped.h;
    wd = cutter.warp(d);
    lists = [piecesAt(wd)];
    // (A level's streams only in tiles finer than its own cells: in its own, a cell's mean hardly shows them.)
    for (let l = 1; l <= Math.min(TRIBUTARIES, key.level - 1); l++) lists.push(streamsNear(cutter, l, wd, twigs, streams[l - 1]!));
    valleyAt(cutter, lists, wd, box, h, valley);
    if (valley.low < h) {
      const cut = h - valley.low;
      h = valley.low;
      // Its valley's sides in steps (marks.ts): its terraces, the first few up from its river; a canyon's walls, all the way; where a tread is
      // as wide as its cells, and its valley has cut a step's height at least (none at its rim: its land there as it is).
      const s = Math.abs(valley.step);
      if (s > 0 && h > valley.bed) {
        const rel = h - valley.bed;
        const k = smooth(0.5 * box, 1.5 * box, s / valley.slope) * smooth(0, s, cut) * (valley.step > 0 ? 1 - smooth((TERRACES.steps - 1) * s, TERRACES.steps * s, rel) : 1);
        h += k * (valley.bed + stepped(rel, s) - h);
      }
    }
    // (Under a lake's water, never higher than its floor: its finer land's ridges and noise stay under its surface.)
    let sea: number;
    [lake, level, sea] = lakeAt(plan.lakes, plan.surface, base.size, d);
    still = DRY;
    if (lake > 0) {
      h += lake * Math.min(0, oneAt(plan.settled, base.size, d) - h);
      // (Its surface falling away under its land at its end, and its land no lower there: LAKES.)
      level -= LAKES.by * (1 - smooth(0, LAKES.falls, lake));
      h = Math.max(h, level + 2 - 1000 * smooth(LAKES.sill[0], LAKES.sill[1], lake));
      still = level;
    }
    // (Its sea, where no lake is: held back from a hollow lower than it the same way.)
    sea *= 1 - smooth(0, LAKES.falls, lake);
    if (sea > 0) {
      const top = -LAKES.by * (1 - smooth(0, LAKES.falls, sea));
      if (sea < LAKES.sill[1]) h = Math.max(h, top + SEA_OVER - 20_000 * smooth(LAKES.sill[0], LAKES.sill[1], sea));
      still = Math.max(still, top);
    }
    // (Its rivers' mouths: deltas built out over the sea, funnels letting it in.)
    shaped.h = h;
    for (const l of mouths) shapedAt(l, d, cutter.radiusM, box, shaped);
    h = shaped.h;
    // Its benches (marks.ts): raised beaches, a dried lake's old shorelines, level steps between two heights.
    const bench = mapAt(plan.benches, base.size, d, marked)[0]!;
    if (bench > 0) {
      const c0 = cutter.cellAt(d) * 4;
      const [lo, hi, st] = [plan.benches[c0 + 1]!, plan.benches[c0 + 2]!, plan.benches[c0 + 3]!];
      // (None at the edge of the cells that have them, where the next cell's land is as it is: read between them, half there.)
      if (st > 0 && h > lo && h < hi) h += smooth(0.5, 1, bench) * (1 - smooth(BENCHES_SHOWN[0], BENCHES_SHOWN[1], box)) * (1 - smooth(0.2, 0.5, mount)) * (lo + stepped(h - lo, st) - h);
    }
    // A megaflood's scabland: bare rock, cut in dry channels.
    if (scab > 0 && h > 0) {
      const k = radiusM / SCABS.size;
      if (box < SCABS.shown) h -= scab * FLOODS.deep * netAt(noise3(d[0] * k, d[1] * k, d[2] * k, SCABS.salt), 0.55, 0.75);
      shaped.gravel = Math.max(shaped.gravel, 0.7 * scab);
    }
    h += rise;
    // Its inselbergs: domes of sound rock over its worn plain.
    if (domes > 0 && h > 5 && !shaped.sea) {
      const [face, s, t] = wayFace(d);
      const [a2, b2] = [(2 * s - 1) ** 2, (2 * t - 1) ** 2];
      h += domes * domesAt(face, s, t, domesG, (radiusM * 2 * Math.sqrt(1 + b2)) / (1 + a2 + b2), (radiusM * 2 * Math.sqrt(1 + a2)) / (1 + a2 + b2), box);
    }
    // (Its low coasts never flat at the sea's level: river plains, deltas and filled basins there rise and fall by a metre or two, marshes and
    // flats, each size only where this level's cells show it; flat, its coast followed its cells, the sea in their squares.)
    const low = 1 - smooth(1.5, LOW_COAST.within, Math.abs(h));
    if (low > 0) {
      let wobble = 0;
      for (const [km, n] of LOW_COAST.sizes)
        if (box < (km * 1000) / 2.5) {
          const p = turned(d, n + 7);
          wobble += noise3(p[0] * (plan.radiusKm / km) + n, p[1] * (plan.radiusKm / km) - n, p[2] * (plan.radiusKm / km), 2070 + n) - 0.5;
        }
      h += low * LOW_COAST.by * wobble;
    }
    mount = Math.max(mount, rough);
    return h;
  };
  for (let b = 0; b < TILE_SIDE; b++)
    for (let a = 0; a < TILE_SIDE; a++) {
      // (Its cells one more all round: past its face's edge, the next face's land there, so that it is read across the edge as within a face.)
      const [gi, gj] = [key.i * TILE - 1 + a, key.j * TILE - 1 + b];
      const d = faceWay(key.face, (gi + 0.5) / G, (gj + 0.5) / G);
      // A lake district's lakes, as many of each size as the power law has them, on its land: each level at its ground's at its own middle.
      const share = oneAt(plan.shapes.lakeShare, base.size, d);
      districtLake(d, share, share > 0 ? plan.shapes.district[cutter.cellAt(d)]! : 0, box, faceSide, wayFace, faceWay, cutter.radiusM, pond);
      let pondAt = NaN;
      if (pond.at) {
        if (!levels.has(pond.id)) {
          const at = groundOf(pond.at);
          levels.set(pond.id, at > 2 && !shaped.sea && lake <= 0 ? Math.round(at) : NaN);
        }
        pondAt = levels.get(pond.id)!;
      }
      let h = groundOf(d);
      // (None where it would stand in the sea or in a greater lake.)
      const ponded = !Number.isNaN(pondAt) && h > 2 && !shaped.sea && lake <= 0;
      if (ponded) h = lakeGround(pond, pondAt, h);
      // Its warmth: the first level's, cooler or warmer as it stands higher or lower than the first level has it.
      mapAt(base.cells, base.size, d, m);
      const [rain0, h0] = [m[2]!, m[0]!];
      const warmth = m[1]! + (land.lapse * (Math.max(0, h0) - Math.max(0, h))) / 1000;
      // Its rain: the first level's, but for its own height on a slope the wind climbs (climate.ts's `climb`).
      // (Its wind east or west along its latitude; on a world locked to its sun, from its night.)
      const from = Math.sign(windFrom(lat, tropics, plan.jets, plan.retrograde)[0]);
      const way = plan.sunward ? windAt(d, plan) : (unit(cross([0, 1, 0], d)).map((v) => v * from) as unknown as V3);
      const upwind = mapAt(base.cells, base.size, unit(d.map((v, i) => v + way[i]! * step) as unknown as V3), m)[0]!;
      const climb = (high: number) => (high > 0 ? Math.max(0, Math.min(2, (high - Math.max(0, upwind)) / 1500)) : 0);
      // (And as much more or less as its own height makes on a range.)
      const rain = (rain0 + oneAt(plan.baseRain, base.size, d) * 0.3 * (climb(h) - climb(h0))) * (rainUp(h, lat, tropics) / rainUp(h0, lat, tropics));
      const o = (b * TILE_SIDE + a) * CHANNELS;
      // (To a tenth of a metre: in whole metres a low coast's land came out at 0 in patches of cells, the sea's.)
      out[o] = Math.round(h * 10) / 10;
      out[o + 1] = Math.round(warmth * 10) / 10;
      out[o + 2] = Math.round(Math.max(0, rain) * 1000) / 1000;
      out[o + 3] = Math.round(mount * 1000) / 1000;
      if (water) {
        // Its water: the surface of its sea or lake between the first level's cells, the river that covers so much of it, its salt.
        const w = (b * TILE_SIDE + a) * WET;
        water[w] = shaped.sea ? 0 : Math.round(ponded ? pondAt : still);
        // Its river by its pattern (shapes.ts): meanders wandering over its floodplain, braids across a wide bed of bare gravel, several channels
        // round long islands, or one straight.
        const W = valley.wide;
        let [river, gravel] = [0, shaped.gravel];
        if (valley.pattern === MEANDERING) {
          river = riverIn(valley.side * valley.off - SWAY * 2 * W * bendAt(valley.phase), W, box);
        } else if (valley.pattern === BRAIDED) {
          const bed = riverIn(valley.off, 2.5 * W, box);
          [river, gravel] = [0.4 * bed, Math.max(gravel, 0.6 * bed)];
        } else if (valley.pattern === ANASTOMOSING) river = 0.5 * riverIn(valley.off, 2 * W, box);
        else river = riverIn(valley.off, W, box);
        if (ponded && pond.off < 0) river = 0;
        water[w + 1] = Math.round(Math.max(river, shaped.river) * 1000) / 1000;
        const salt = oneAt(plan.salt, base.size, d);
        water[w + 2] = Math.round((salt > 0 ? salt * saltLies(h - h0) : salt) * 1000) / 1000;
        water[w + 3] = Math.round(gravel * 1000) / 1000;
        if (nearWater) {
          // Its rivers for the land near one, each once; how far its land's relief is let be, with the first (a cell without any: its width 0, so far off).
          const rivers = besideAt(cutter, lists, wd, box);
          const calm = lake > 0 ? 0 : ponded ? smooth(0, pond.holds - LAKE_HOLDS[1] * box, pond.off) : 1;
          for (let k = 0; k < RIVERS_KEPT; k++) {
            const [it, at] = [rivers[k], (k + 1) * TILE_SIDE * TILE_SIDE * WET + w];
            water[at] = it ? Math.round(it.off * 10) / 10 : RIVERS_FELT * box;
            water[at + 1] = it ? widePacked(it.wide, it.full) : 0;
            water[at + 2] = bedPacked(it?.bed ?? 0, calm);
            water[at + 3] = it ? riverPacked(it.stem, it.into, it.joins, it.threads) : 0;
          }
        }
      }
    }
  return out;
}

/** Where the gate stands on the map: the way to it, which way it faces (radians round its up, from the 2D view's way, towards the equator), how high over the sea. */
export type GatePlace = { up: V3; facing: number; above: number };

/** What the 2D view has at a place of the map: the way it looks (to the equator; in the south, north), its right. */
function viewAt(up: V3, latitude: number): [V3, V3] {
  const pole: V3 = [0, latitude < 0 ? -1 : 1, 0];
  // (Away from the pole behind the view, along the ground.)
  const toEquator = unit(pole.map((c, m) => up[m]! * dot(up, pole) - c) as unknown as V3);
  return [toEquator, cross(toEquator, up)];
}
/**
 * From the gate's land's directions (x right, y up, z towards who faces the gate) to the map's, by columns: the gate's up is its place on the map; the
 * view it faces, `facing` round from the equator's way; the pole the map's up.
 */
export function toMap(place: GatePlace, latitude: number): number[] {
  const up = place.up;
  const [toEquator, right0] = viewAt(up, latitude);
  const ahead = unit(toEquator.map((c, m) => c * Math.cos(place.facing) + right0[m]! * Math.sin(place.facing)) as unknown as V3);
  // The gate's land: x right of the view, y up, z behind it (towards who faces the gate).
  const right = cross(ahead, up);
  const back: V3 = [-ahead[0], -ahead[1], -ahead[2]];
  return [...right, ...up, ...back];
}
/** The map's way for a way of the gate's land (`turn`: by columns). */
export const onMap = (turn: readonly number[], d: V3): V3 => [0, 1, 2].map((r) => turn[r]! * d[0] + turn[3 + r]! * d[1] + turn[6 + r]! * d[2]) as unknown as V3;
/** And back: a way in the map's frame turned into the gate's land's. */
export const offMap = (turn: readonly number[], q: V3): V3 => [0, 1, 2].map((c) => turn[3 * c]! * q[0] + turn[3 * c + 1]! * q[1] + turn[3 * c + 2]! * q[2]) as unknown as V3;
