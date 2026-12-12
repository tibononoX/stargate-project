// The planet's map (docs/TERRAIN_RULES.md, section 9's "global map"; the owner's request, 2026-12-09: "realistic terrain formations, and realistic
// biome repartition, deduced from real parameters ... keep the planet static"): worked out once from the world's own data (shared geology.ts), never
// moving. Its plates and where they meet (sections 2.5 to 2.7: ranges where they push, rifts and ridges where they part, trenches and island arcs),
// its continents, its hot spots' volcanoes (2.8), its sea filling the lowest land to its share (2.4); its warmth by latitude, the tilt and the height
// (4.1, 4.4), its rain in belts by its spin (4.3), less inland and behind ranges. A cube of six faces, each `FACE` cells square, as a cube map the
// shaders read (globeGlsl.ts) and the land's heights (globe.ts). In the planet's own frame, its axis up. Its gate is placed on it apart (place.ts,
// section 0). Pure, from the seed.
import { chordsOf, leaving, piecesNear, ridgeOver, riverIn, SWAY, widthOf, streamsNear, TRIBUTARIES, valleyAt, valleysOf, type Cutter, type Piece, type Twigs, type Valley, type Valleys } from './valleys.ts';
import { HOLLOW, oceansOf, waterOf, type Water } from './water.ts';
import { ANASTOMOSING, BRAIDED, districtLake, laidOut, MEANDERING, shapeAt as shapedAt, shapesOf, type Shaped, type Shapes } from './shapes.ts';
import { bigVolcanoes, riseOf, roughOf, smallVolcanoes, type SmallFacts, type Volcano } from './volcanoes.ts';
import { climateOf, daySide, KOPPEN, lockedOf, sunwardOf, swingsIn, SWINGS, tropicsOf, windAt, windFrom, zonalOf, type Climate } from './climate.ts';
import { CANYONS, DOMES, domesAt, FLOODS, GULLIES, marksOf, netAt, SCABS, stepped, TERRACES, type MarkFacts, type Marks } from './marks.ts';
import type { Tuning } from './tuning.ts';
import { continentShare, EARTH_HEAT, gateTemperature, globeLand, hasWater, historyOf, innerHeat, raisersOf, seededRandom, starSystem, surfaceTemperature, tidalHeat, tidesOf, yearOf, type Biome, type Environment, type GlobeLand, type History, type PlanetBody } from '@stargate/shared';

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
};
/**
 * Its water as the graphics card draws it (docs/TERRAIN_PLAN.md phase 5), a cell: the surface of its sea or its lake there (m over the sea; its ground
 * under it is water; far under any ground where there is none, `DRY`, but next to the sea, its level, and next to a lake, a little under its own
 * ground: so that read between its cells, their shores lie where the ground goes under them), how much of it a river covers (0 to 1), whether it is
 * salt (a salt lake's water, its white shores and flats), and how much bare gravel lies there (a braided river's bed, a dry fan: shapes.ts; none at
 * the first level).
 */
export const WET = 4;
/** Where there is no water, its surface, m. */
export const DRY = -30_000;
/** Next to a lake, its surface so far under its own ground, m. */
const SHORE = 50;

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
  const [a, b] = [2 * s - 1, 2 * t - 1];
  return ([[1, -b, -a], [-1, -b, a], [a, 1, b], [a, -1, -b], [a, -b, 1], [-a, -b, -1]] as const)[face]!.slice() as unknown as V3;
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
  /** Where each first-level cell may hold small ones (`VOLCANIC`'s bits): a cheap look before working out the plates at a lattice place. */
  volcanic: Uint8Array;
  seed: number;
  heat: number;
  gravity: number;
  level: number;
  /** How high its continents' insides would stand over its sea, m, had nothing worn them down (`lowered`; 0: nothing does). */
  inside: number;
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
  /** Its water's surface and its salt, each cell's (`GlobeMap.wet`), and 1 where a lake's water stands, for the finer levels. */
  surface: Float32Array;
  salt: Float32Array;
  lakes: Float32Array;
  /** Its marks of deep time (marks.ts), and those its finer levels draw as they read them, four numbers a cell: its benches (how much, from which
   * level, to which, a bench every so many m); its loess (m), its inselbergs and its scablands (how much), how high its continents' insides stand (m, `standAt`). */
  marks: Marks;
  benches: Float32Array;
  mantle: Float32Array;
};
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
/** How high its continents' insides stand the way d, m over its sea, once worn. */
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

/** Which plate a place is on and the next one; how far each is (radians, their reach taken off). Their edges are never straight. */
function nearest(list: readonly Plate[], d: V3, finer: number): [first: number, second: number, near: number, next: number] {
  const w = unit([d[0] + 0.3 * (fbm(d, 2.2, 3, 41, finer) - 0.5), d[1] + 0.3 * (fbm(d, 2.2, 3, 42, finer) - 0.5), d[2] + 0.3 * (fbm(d, 2.2, 3, 43, finer) - 0.5)]);
  let [first, second, near, next] = [0, 0, Infinity, Infinity];
  for (let k = 0; k < list.length; k++) {
    const off = Math.acos(Math.max(-1, Math.min(1, dot(w, list[k]!.at)))) - list[k]!.weight;
    if (off < near) [second, next, first, near] = [first, near, k, off];
    else if (off < next) [second, next] = [k, off];
  }
  return [first, second, near, next];
}

/** A place's land before its sea and its volcanoes: its height (m), how mountainous (0 to 1); how its plates move there, what they make, by how much, its crust. */
export type Shape = { raw: number; mount: number; push: number; meet: number; shift: number; crust: number };
/** What a place's land is, on plate `first` by plate `second`, their edge `edge` km off (none: one crust). */
function shapeAt(land: GlobeLand, list: readonly Plate[], d: V3, first: number, second: number, edge: number, finer: Finer, out: Shape): Shape {
  if (!list.length) {
    // One crust, one-peaked land: broad swells and basins, its lows filled by what water it has.
    out.raw = land.peak * 0.7 * (fbm(d, 1.6, 5, land.salt % 997, finer.swell) - 0.5);
    out.mount = smooth(0.55, 0.75, fbm(d, 5, 3, 31, finer.rough));
    out.push = out.meet = out.shift = out.crust = 0;
    return out;
  }
  const [mine, other] = [list[first]!, list[second]!];
  // Whether the two push together there (over 0) or part, against a mean speed.
  const toward = other.at.map((v, k) => v - mine.at[k]!) as unknown as V3;
  const across = unit(toward.map((v, k) => v - d[k]! * dot(d, toward)) as unknown as V3);
  const [a, b] = [cross(other.spin, d), cross(mine.spin, d)];
  const push = Math.max(-1.5, Math.min(1.5, -dot([a[0] - b[0], a[1] - b[1], a[2] - b[2]], across)));
  // Continents on their plates, but never cut to their edges: their coasts their own, bays and peninsulas, islands of old crust out at sea.
  const crust = (mine.continent ? 0.64 : 0.1) + 1.9 * (fbm(d, 2.4, 5, 51, finer.crust) - 0.5);
  const continent = smooth(0.3, 0.7, crust);
  const interior = 300 + 800 * (fbm(d, 4, 3, 52, finer.interior) - 0.5);
  // Ocean floors deepen as they age away from the ridges where they were made (Parsons and Sclater).
  const floor = -(land.abyss - 2000) - 2000 * smooth(0, 1800, push < 0 ? edge : 3000) - 600 * (fbm(d, 6, 2, 53, finer.floor) - 0.5);
  let h = floor + (interior - floor) * continent;
  const before = h;
  let up = 0;
  let meet = 0;
  const peak = land.peak;
  if (push > 0.05) {
    const m = Math.min(1, push);
    if (continent > 0.5 && other.continent) {
      // Two continents: the highest range, its steep front over the plate that dives (the one listed after the other), a long slope and a plateau
      // behind it over the other (the Himalaya and Tibet).
      const dives = first > second;
      up = m * (0.62 * bell(edge, dives ? 150 : 320) + 0.25 * bell(dives ? edge + 360 : edge - 360, 520));
      h += peak * 0.62 * up;
      meet = 1;
    } else if (continent > 0.5) {
      // An ocean going under a continent: a cordillera on its coast (the Andes), steep towards the trench.
      up = m * wedge(edge, 170, 110, 300);
      h += peak * 0.55 * up;
      meet = 2;
    } else if (other.continent) {
      h -= 3500 * m * bell(edge - 50, 70);
      meet = 4;
    } else if (first < second) {
      // Two oceans: an arc of volcanic islands (Japan), a trench before it.
      up = 0.7 * m * bell(edge - 140, 80);
      h += (land.abyss + 900) * up * 1.3;
      meet = 3;
    } else {
      h -= 3500 * m * bell(edge - 40, 60);
      meet = 4;
    }
  } else if (push < -0.05) {
    const m = Math.min(1, -push);
    // Parting: a ridge in the ocean, a rift valley and its shoulders in a continent; its floor broken along it into basins some hundreds of km long,
    // sills between them (TERRAIN_RULES 3.11: Tanganyika, Malawi, each its own basin of the East African rift).
    const basins = 0.25 + 0.75 * smooth(0.35, 0.65, fbm(d, 12, 2, 55, finer.rift));
    h += (2300 * (1 - continent) * bell(edge, 420) + continent * (-1300 * basins * bell(edge, 90) + 600 * bell(edge - 170, 110))) * m;
    up = continent * 0.3 * m * bell(edge - 170, 110);
    meet = continent > 0.5 ? 6 : 5;
  }
  // Old ranges worn low across the continents' insides (the Appalachians, the Urals).
  const worn = continent * smooth(0.82, 0.95, 1 - Math.abs(2 * fbm(d, 5.5, 2, 54, finer.worn) - 1)) * 0.35;
  out.raw = h + peak * 0.18 * worn;
  out.mount = Math.min(1, up + worn);
  out.push = push;
  out.meet = meet;
  out.shift = h - before;
  out.crust = continent;
  return out;
}

/**
 * The map of a world: `seed` its own, `env` its environment, `body` its body (system.ts), `age` its star's (Gyr); what is set by hand over its
 * draws (tuning.ts, the 3D planet viewer's: its warmth, its water, its ice ages, its seas' long phase, its orbit's eccentricity; the rest is in its
 * environment and body, `tunedWorld`).
 */
export function globeMap(env: Environment, seed: number, body: PlanetBody, age: number, size = FACE, tuning: Tuning = {}): GlobeMap {
  return build(env, seed, body, age, size, null, tuning).map;
}
/** The same map, and what it was made of: for the finer levels (`tileOf`), and step by step. */
export function globePlan(env: Environment, seed: number, body: PlanetBody, age: number, size = FACE, tuning: Tuning = {}): { map: GlobeMap; plan: MapPlan } {
  return build(env, seed, body, age, size, null, tuning);
}
export function globeSteps(env: Environment, seed: number, body: PlanetBody, age: number, size = FACE, tuning: Tuning = {}): { map: GlobeMap; steps: GlobeSteps; plan: MapPlan } {
  const steps = {} as GlobeSteps;
  return { ...build(env, seed, body, age, size, steps, tuning), steps };
}

function build(env: Environment, seed: number, body: PlanetBody, age: number, size: number, steps: GlobeSteps | null, tuning: Tuning): { map: GlobeMap; plan: MapPlan } {
  const land = globeLand(env, seed, body, age, tuning.water);
  const radiusKm = body.radiusKm;
  const plates = body.regime === 'plates';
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
  for (let f = 0; f < 6; f++)
    for (let j = 0; j < size; j++)
      for (let i = 0; i < size; i++) {
        const c = (f * size + j) * size + i;
        const [a, b] = [(2 * (i + 0.5)) / size - 1, (2 * (j + 0.5)) / size - 1];
        const d = faceWay(f, (i + 0.5) / size, (j + 0.5) / size);
        ways[c] = d;
        areas[c] = 1 / (1 + a * a + b * b) ** 1.5;
        if (!plates) continue;
        const [first, second, near, next] = nearest(list, d, 0);
        firsts[c] = first;
        seconds[c] = second;
        edges[c] = ((next - near) / 2) * radiusKm;
        owned[first] = owned[first]! + areas[c]!;
      }
  // Which carry continents: in a seeded order, until they make its share of continental crust (geology.ts), a little more: their edges are shelves.
  const share = plates ? continentShare(seed, age) : 0;
  const all = owned.reduce((s, v) => s + v, 0);
  const pick = seededRandom(seed, 2004);
  pick();
  let carried = 0;
  for (const k of list.map((_, k) => [k, pick()] as const).sort((a, b) => a[1] - b[1]).map(([k]) => k)) {
    if (carried >= share * 1.1 || carried + owned[k]! / all > share * 1.6) continue;
    list[k]!.continent = true;
    carried += owned[k]! / all;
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
      const [first, second, near, next] = nearest(list, d, 0);
      const edge = ((next - near) / 2) * radiusKm;
      shapeAt(land, list, d, first, second, edge, NONE, under);
      // (Its motion there: its plate turning about its axis, some 6 cm a year for each of its units.)
      const motion = cross(list[first]!.spin, d);
      return { plate: first, motion, speed: 6 * Math.hypot(...motion), continent: under.crust > 0.5, parting: under.push < -0.05 ? edge : Infinity };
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
      raw,
      volcanoes,
      continents: share,
    });
  const shape: Shape = { raw: 0, mount: 0, push: 0, meet: 0, shift: 0, crust: 0 };
  // (What made its hollows: a rift's floor sinks as fast as it fills.)
  const kind = new Uint8Array(n);
  // (Where its finer levels may stand small volcanoes, a cell's width either side: `VOLCANIC`.)
  const volcanic = new Uint8Array(n);
  const crusts = new Float32Array(n);
  for (let c = 0; c < n; c++) {
    shapeAt(land, list, ways[c]!, firsts[c]!, seconds[c]!, edges[c]!, NONE, shape);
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
          const near = volcanoes.filter((v) => angle(v.at, middle) < reach + Math.max(v.wide, 1.2 * cell));
          if (!near.length) continue;
          const [i0, i1, j0, j1] = [Math.floor((bi * size) / blocks), Math.floor(((bi + 1) * size) / blocks), Math.floor((bj * size) / blocks), Math.floor(((bj + 1) * size) / blocks)];
          for (let j = j0; j < j1; j++)
            for (let i = i0; i < i1; i++) {
              const c = (f * size + j) * size + i;
              for (const v of near) {
                const off = angle(ways[c]!, v.at);
                const up = riseOf(v, off, cell);
                raw[c] = raw[c]! + up;
                rose[c] = rose[c]! + up;
                mount[c] = Math.max(mount[c]!, roughOf(v, off, cell));
              }
            }
        }
  }
  if (steps) Object.assign(steps, { rose, asMade: raw.slice() });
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
        ...(tuning.eccentricity !== undefined && { eccentricity: tuning.eccentricity }),
      });
  const latitudeOf = (d: V3) => Math.asin(Math.max(-1, Math.min(1, sunward ? dot(d, sunward) : d[1]))) / RAD;
  const warmths = Float32Array.from({ length: 1801 }, (_, k) => warmthAt(-90 + k / 10));
  // Its seasons as its year is long (its orbit's, days; climate.ts swingsIn), half way from its coasts to its inland: its glaciers' summers.
  const year = starSystem(env, seed).orbit.periodDays;
  const seasons = sunward ? 0 : swingsIn(2 * SWINGS.coast, year)[0] / (2 * SWINGS.coast);
  const summerAt = (latitude: number) => warmthAt(latitude) + summerOver(latitude, seasons);
  const summers = Float32Array.from({ length: 1801 }, (_, k) => summerAt(-90 + k / 10));
  // How high each place stands over a sea at that level once its rain and its rivers have worn it down towards it (`lowered`): all but its volcanoes,
  // built faster than that. No coast moves for it, nor its sea's share: what is over its sea stays over it.
  const wet = plates ? smooth(0, STANDS.wet, land.sea) : 0;
  const insideAt = (at: number) => (wet > 0 ? STANDS.inside - at : 0);
  const stands = new Float32Array(n);
  const standsOn = (at: number) => {
    const inside = insideAt(at);
    for (let c = 0; c < n && inside > 0; c++) {
      const to = standAt(ways[c]!, seed, radiusKm);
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
    steadied: raisersOf(env, seed).steadied,
    ...(tuning.warmth !== undefined && { warmth: tuning.warmth }),
    ...(tuning.water !== undefined && { water: tuning.water }),
    ...(tuning.iceAges !== undefined && { iceAges: tuning.iceAges }),
    ...(tuning.longSea !== undefined && { longSea: tuning.longSea }),
  });
  level += history.longSea;
  for (let c = 0; c < n; c++) if (raw[c]! - level < -1000 && crusts[c]! < 0.5) volcanic[c] = volcanic[c]! | VOLCANIC.deep;
  if (steps) Object.assign(steps, { level, worn: new Float32Array(n) });
  // Its land worn down towards its sea as it stands now.
  if (wet < 1) standsOn(level);
  for (let c = 0; c < n; c++) {
    const off = raw[c]! - level - standing(c, level);
    if (off <= 0) continue;
    raw[c] = raw[c]! - off;
    if (steps) steps.worn[c] = off;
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
    liquid: hasWater(env),
    plants: body.life === 'complex',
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
  const iceLine = iceEdge(summerAt, sunward !== null);
  const iceLay = history.iceAges === 'none' ? null : iceLine - history.iceReach;
  // (How far into its cold a place is, degrees: its latitude, either way; on a world locked to its sun, how far past its noon.)
  const coldOf = (c: number) => (sunward ? 90 - latitudeOf(ways[c]!) : Math.abs(latitudeOf(ways[c]!)));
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
    liquid: hasWater(env),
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
    plants: body.life === 'complex',
    tides: tidesOf(body, raisersOf(env, seed).raisers),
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
    // (Its salt; under 0, its loess: how much of its ground is that pale silt.)
    drawn[c * WET + 2] = l?.closed ? 1 : marks.loess[c]! > 0 ? -Math.min(1, marks.loess[c]! / LOESS_SHOWS) : 0;
  }
  const channelOf = (k: number) => Float32Array.from({ length: n }, (_, c) => drawn[c * WET + k]!);
  return {
    map: { size, cells, land, radiusKm, history, water: water.channels, wet: drawn, climate: climate.cells, sunward },
    plan: { land, radiusKm, plates: list, volcanoes, volcanic, seed, heat, gravity: body.gravity, level, inside: insideAt(level), tropics, jets: climate.jets, retrograde: body.retrograde, baseRain: Float32Array.from({ length: n }, (_, c) => climate.cells[c * 4 + 3]!), summers, sunward, history, water, valleys, shapes, settled, raised, surface: channelOf(0), salt: channelOf(2), lakes: Float32Array.from({ length: n }, (_, c) => (!water.ocean[c] && water.channels[c * 4]! > 0 ? 1 : 0)), marks, benches: Float32Array.from({ length: n * 4 }, (_, k) => [marks.bench, marks.benchBase, marks.benchTop, marks.benchStep][k % 4]![k >> 2]!), mantle: Float32Array.from({ length: n * 4 }, (_, k) => [marks.loess, marks.domes, marks.scab, stands][k % 4]![k >> 2]!) },
  };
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
      let [first, second, edge] = [0, 0, 0];
      if (plan.plates.length) {
        const [f, s, near, next] = nearest(plan.plates, d, 0);
        [first, second, edge] = [f, s, ((next - near) / 2) * plan.radiusKm];
      }
      shapeAt(plan.land, plan.plates, d, first, second, edge, NONE, shape);
      return { meet: shape.meet, edge, push: shape.push, crust: shape.crust, below: plan.level - shape.raw };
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
  const laid = laidOut(plan.shapes, plan.water, { leaving: (c) => leaving(cutter, c), ground: (d) => cutter.coarse(d)[0], way: cutter.way, cellRad: cutter.cellRad }, middle, (1.6 * TILE) / G, plan.radiusKm * 1000);
  const [fans, mouths] = [laid.filter((l) => l.kind === 'fan'), laid.filter((l) => l.kind !== 'fan')];
  const faceSide = (Math.PI / 2) * plan.radiusKm * 1000;
  const twigs: Twigs = new Map();
  const streams = Array.from({ length: TRIBUTARIES }, () => new Map<number, Piece[]>());
  const chords = new Map<number, ReturnType<typeof chordsOf>>();
  const chordsAt = (c: number) => {
    let k = chords.get(c);
    if (!k) chords.set(c, (k = chordsOf(cutter, c)));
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
/** A tile of a finer level: its land (`CHANNELS` a sample) and, where asked for, its water (`WET` a sample, filled in `water`). */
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
  for (let b = 0; b < TILE_SIDE; b++)
    for (let a = 0; a < TILE_SIDE; a++) {
      // (Its cells one more all round: past its face's edge, the next face's land there, so that it is read across the edge as within a face.)
      const [gi, gj] = [key.i * TILE - 1 + a, key.j * TILE - 1 + b];
      const d = faceWay(key.face, (gi + 0.5) / G, (gj + 0.5) / G);
      let [first, second, edge] = [0, 0, 0];
      if (plan.plates.length) {
        const [f, s, near, next] = nearest(plan.plates, d, finer.warp);
        [first, second, edge] = [f, s, ((next - near) / 2) * plan.radiusKm];
      }
      shapeAt(land, plan.plates, d, first, second, edge, finer, shape);
      let mount = shape.mount;
      const raw = shape.raw;
      // (Its volcanoes stand over all the rest: built faster than its glaciers and its rivers cut, they raise the land once it is worn and carved.)
      let [rise, rough] = [0, 0];
      for (const v of volcanoes) {
        const off = angle(d, v.at);
        rise += riseOf(v, off, cellRad);
        rough = Math.max(rough, roughOf(v, off, cellRad));
      }
      // (Its latitude; on a world locked to its sun, how high that stands.)
      const lat = Math.asin(Math.max(-1, Math.min(1, plan.sunward ? dot(d, plan.sunward) : d[1]))) / RAD;
      // (Worn down towards its sea, then by its glaciers, as the first level is.)
      mapAt(plan.mantle, base.size, d, marked);
      const [loess, domes, scab, stand] = [marked[0]!, marked[1]!, marked[2]!, marked[3]!];
      let h = lowered(raw - plan.level, plan.inside, stand);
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
      const wd = cutter.warp(d);
      const lists = [piecesAt(wd)];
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
      const lake = oneAt(plan.lakes, base.size, d);
      if (lake > 0) h += lake * Math.min(0, oneAt(plan.settled, base.size, d) - h);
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
        water[w] = shaped.sea ? 0 : Math.round(oneAt(plan.surface, base.size, d));
        // Its river by its pattern (shapes.ts): meanders wandering over its floodplain, braids across a wide bed of bare gravel, several channels
        // round long islands, or one straight.
        const W = valley.wide;
        let [river, gravel] = [0, shaped.gravel];
        if (valley.pattern === MEANDERING) {
          // (Its bends by its phase along it, some irregular: larger and smaller, closer and further apart.)
          const p = valley.phase;
          const bend = Math.sin(p + 0.9 * Math.sin(p / 3.7)) * (0.75 + 0.25 * Math.sin(p / 5.3));
          river = riverIn(valley.side * valley.off - SWAY * 2 * W * bend, W, box);
        } else if (valley.pattern === BRAIDED) {
          const bed = riverIn(valley.off, 2.5 * W, box);
          [river, gravel] = [0.4 * bed, Math.max(gravel, 0.6 * bed)];
        } else if (valley.pattern === ANASTOMOSING) river = 0.5 * riverIn(valley.off, 2 * W, box);
        else river = riverIn(valley.off, W, box);
        // A lake district's lakes, as many of each size as the power law has them, on its land.
        const share = oneAt(plan.shapes.lakeShare, base.size, d);
        const kind = share > 0 ? plan.shapes.district[cutter.cellAt(d)]! : 0;
        const deep = share > 0 && h > 2 && !shaped.sea ? districtLake(d, share, kind, box, faceSide, wayFace, faceWay, cutter.radiusM) : 0;
        if (deep > 0) [water[w], river] = [Math.max(water[w]!, Math.round(h + deep)), 0];
        water[w + 1] = Math.round(Math.max(river, shaped.river) * 1000) / 1000;
        water[w + 2] = Math.round(oneAt(plan.salt, base.size, d) * 1000) / 1000;
        water[w + 3] = Math.round(gravel * 1000) / 1000;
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
