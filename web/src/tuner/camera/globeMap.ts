// The planet's map (docs/TERRAIN_RULES.md, section 9's "global map"; the owner's request, 2026-12-09: "realistic terrain formations, and realistic
// biome repartition, deduced from real parameters ... keep the planet static"): worked out once from the world's own data (shared geology.ts), never
// moving. Its plates and where they meet (sections 2.5 to 2.7: ranges where they push, rifts and ridges where they part, trenches and island arcs),
// its continents, its hot spots' volcanoes (2.8), its sea filling the lowest land to its share (2.4); its warmth by latitude, the tilt and the height
// (4.1, 4.4), its rain in belts by its spin (4.3), less inland and behind ranges. A cube of six faces, each `FACE` cells square, as a cube map the
// shaders read (globeGlsl.ts) and the land's heights (globe.ts). In the planet's own frame, its axis up. Then the gate placed on it (`placeGate`,
// section 0), where its biome is and where the planet round it looks as its 2D scene does, turned any way round to face that. Pure, from the seed.
import { chordsOf, piecesNear, reliefOf, riverIn, widthOf, streamsNear, TRIBUTARIES, valleyAt, valleysOf, type Cutter, type Piece, type Twigs, type Valleys } from './valleys.ts';
import { HOLLOW, waterOf, type Water } from './water.ts';
import { continentShare, gateTemperature, globeLand, hasWater, historyOf, innerHeat, raisersOf, seededRandom, waterLayer, yearOf, type Biome, type Environment, type GlobeLand, type History, type PlanetBody } from '@stargate/shared';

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
  /** The gate's warmth, as its 2D scene has it (environment.ts gateTemperature), °C. */
  gateWarmth: number;
  history: History;
  water: Float32Array;
  wet: Float32Array;
};
/**
 * Its water as the graphics card draws it (docs/TERRAIN_PLAN.md phase 5), a cell: the surface of its sea or its lake there (m over the sea; its ground
 * under it is water; far under any ground where there is none, `DRY`, but next to the sea, its level, and next to a lake, a little under its own
 * ground: so that read between its cells, their shores lie where the ground goes under them), how much of it a river covers (0 to 1), whether it is
 * salt (a salt lake's water, its white shores and flats), and one kept for later.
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
  const [a, b] = [2 * s - 1, 2 * t - 1];
  const v = ([[1, -b, -a], [-1, -b, a], [a, 1, b], [a, -1, -b], [a, -b, 1], [-a, -b, -1]] as const)[face]!;
  return unit(v);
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
  const [x, y] = [Math.min(size - 1, Math.max(0, s * size - 0.5)), Math.min(size - 1, Math.max(0, t * size - 0.5))];
  const [i, j] = [Math.min(size - 2, Math.floor(x)), Math.min(size - 2, Math.floor(y))];
  const [u, v] = [x - i, y - j];
  const base = face * size * size;
  const [a, b, c, e] = [(base + j * size + i) * CHANNELS, (base + j * size + i + 1) * CHANNELS, (base + (j + 1) * size + i) * CHANNELS, (base + (j + 1) * size + i + 1) * CHANNELS];
  for (let k = 0; k < CHANNELS; k++) out[k] = (cells[a + k]! * (1 - u) + cells[b + k]! * u) * (1 - v) + (cells[c + k]! * (1 - u) + cells[e + k]! * u) * v;
  return out;
}

const hash3 = (x: number, y: number, z: number, n: number) => {
  let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(z, 2246822519) ^ Math.imul(n, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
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
    const v = noise3(d[0] * k + 17.1 * i, d[1] * k + 3.3, d[2] * k - 9.7 * i, n + i);
    if (i < octaves) {
      sum += a * v;
      all += a;
    } else sum += a * (v - 0.5);
  }
  return sum / all;
};

/** A plate: its middle, how far it reaches (radians, taken off its places' distance), how it turns (an axis, its speed), whether it carries a continent. */
type Plate = { at: V3; weight: number; spin: V3; continent: boolean };
/** A hot spot's volcano: where, how wide (radians), how high (m), which of its hot spots' chains. */
export type Peak = { at: V3; wide: number; high: number; chain: number };

/** What two plates make where they meet (`GlobeSteps.meet`), by its number: none, then each kind. */
export const MEETINGS = ['', 'two continents pushed together', 'an ocean going under a continent', 'an arc of volcanic islands', 'a trench', 'an ocean ridge', 'a rift valley'] as const;

/**
 * What a map was made of, step by step, for the star system viewer (src/tuner/system/): its plates (where, how each turns, whether it carries a continent,
 * whether it is one of the big ones); per cell its plate, the next, how far their edge is (km), how they move there (over 0 together, under apart), what
 * that makes there (`MEETINGS`) and by how much it raised or lowered it (m), its continental crust (0 to 1); its height before the sea (m, its
 * volcanoes in) and those volcanoes; its sea's level in that height; the share of continental crust it was given; the tropics' edge (degrees), its
 * warmth (°C) and rain (m a year) by latitude alone, before its land changes them.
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
  /** Its water on its land, all of it (water.ts); its rivers' beds and valleys (valleys.ts). */
  water: Water;
  valleys: Valleys;
  /** How much the glaciers wore off, m (the glacial buzzsaw). */
  cut: Float32Array;
  peaks: Peak[];
  level: number;
  continents: number;
  tropics: number;
  warmthAt: (latitude: number) => number;
  rainAt: (latitude: number) => number;
};

/**
 * What a world's map is made from, for the whole of it, worked out with its first level (`globeMap`): its plates and which carry continents, its hot spots'
 * volcanoes, its sea's level, its tropics and its rain's measure, its warmth by latitude (every tenth of a degree from the south pole). Any place's own
 * numbers come from it alone, at any level of detail (`tileOf`).
 */
export type MapPlan = {
  land: GlobeLand;
  radiusKm: number;
  plates: Plate[];
  peaks: Peak[];
  level: number;
  tropics: number;
  rains: number;
  warmths: Float32Array;
  history: History;
  water: Water;
  valleys: Valleys;
  /** Where its rivers' rock settled in its hollows, for the finer levels: each cell's ground once settled (m over the sea), and 1 where it was raised. */
  settled: Float32Array;
  raised: Float32Array;
  /** Its water's surface and its salt, each cell's (`GlobeMap.wet`), and 1 where a lake's water stands, for the finer levels. */
  surface: Float32Array;
  salt: Float32Array;
  lakes: Float32Array;
};
/** How fast rock wears where water runs, mm a year (TERRAIN_RULES 2.7: some 0.02 on old flat land, 0.5 to 2 in young ranges), by how mountainous. */
export const wearOf = (mountains: number, young: boolean) => 0.02 + mountains * (young ? 1.5 : 0.15);
/** A number a cell the way d, between the cells (as `mapAt`, one channel). */
export function oneAt(values: Float32Array, size: number, d: V3): number {
  const [face, s, t] = wayFace(d);
  const [x, y] = [Math.min(size - 1, Math.max(0, s * size - 0.5)), Math.min(size - 1, Math.max(0, t * size - 0.5))];
  const [i, j] = [Math.min(size - 2, Math.floor(x)), Math.min(size - 2, Math.floor(y))];
  const [u, v] = [x - i, y - j];
  const base = face * size * size;
  const at = (a: number, b: number) => values[base + b * size + a]!;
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
const COOLING: Record<History['iceAges'], number> = { none: 0, mild: 4, strong: 6 };
/**
 * How high glaciers let its land stand at a latitude, m over its sea (TERRAIN_RULES 3.8, the glacial buzzsaw): some 300 m over the snow line of its last
 * ice age (where its summer was under 0 °C); none where it never had glaciers.
 */
export function iceCap(history: History, lapse: number, warmth: number, latitude: number): number {
  if (history.iceAges === 'none' && history.climate !== 'frozen') return Infinity;
  const summer = warmth + 4 + 14 * Math.abs(Math.sin(latitude * RAD)) - COOLING[history.iceAges];
  return Math.max(0, (summer / lapse) * 1000) + 300;
}
/** The land worn down to that: what stands over it kept a quarter as high (only its peaks rise a kilometre or two over), m over its sea. */
export const worn = (over: number, cap: number) => (over > cap ? cap + 0.25 * (over - cap) : over);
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

/** Its rain in belts by latitude, before its land changes it, in shares of its measure (TERRAIN_RULES 4.3): the edge of the tropics' cell at `tropics` degrees. */
function beltAt(tropics: number, lat: number): number {
  const a = Math.abs(lat);
  return (2.4 * bell(lat, 12) + 1.25 * bell(a - (tropics + 22), 16) + 0.55) * (1 - 0.85 * bell(a - tropics + 3, 9)) * (1 - 0.65 * smooth(62, 85, a));
}

/**
 * The map of a world: `seed` its own, `env` its environment, `body` its body (system.ts), `age` its star's (Gyr).
 */
export function globeMap(env: Environment, seed: number, body: PlanetBody, age: number, size = FACE): GlobeMap {
  return build(env, seed, body, age, size, null).map;
}
/** The same map, and what it was made of: for the finer levels (`tileOf`), and step by step. */
export function globePlan(env: Environment, seed: number, body: PlanetBody, age: number, size = FACE): { map: GlobeMap; plan: MapPlan } {
  return build(env, seed, body, age, size, null);
}
export function globeSteps(env: Environment, seed: number, body: PlanetBody, age: number, size = FACE): { map: GlobeMap; steps: GlobeSteps; plan: MapPlan } {
  const steps = {} as GlobeSteps;
  return { ...build(env, seed, body, age, size, steps), steps };
}

function build(env: Environment, seed: number, body: PlanetBody, age: number, size: number, steps: GlobeSteps | null): { map: GlobeMap; plan: MapPlan } {
  const land = globeLand(env, seed, body, age);
  const radiusKm = body.radiusKm;
  const plates = body.regime === 'plates';
  const random = seededRandom(seed, 2002);
  random();
  const sphere = (r: () => number): V3 => {
    const z = 2 * r() - 1;
    const a = 2 * Math.PI * r();
    return [Math.sqrt(1 - z * z) * Math.cos(a), z, Math.sqrt(1 - z * z) * Math.sin(a)];
  };
  // Its plates: as many big ones as its size makes (Earth's 7), as many small ones, each turning its own way.
  const majors = Math.min(16, Math.max(3, Math.round(7 * body.radius ** 2 * (0.7 + 0.7 * random()))));
  const list: Plate[] = Array.from({ length: plates ? majors * 2 : 0 }, (_, i) => ({ at: sphere(random), weight: i < majors ? 0.18 + 0.12 * random() : 0, spin: sphere(random).map((c) => c * (0.5 + random())) as unknown as V3, continent: false }));
  // Hot spots: by its heat (geology.ts innerHeat), the biggest of them, each with the older, worn ones its plate carried off.
  const heat = innerHeat(body.gravity, age, 0) / 0.09;
  const spots = seededRandom(seed, 2007);
  const peaks: Peak[] = [];
  for (let i = 0, count = Math.round(Math.min(30, Math.max(2, 10 * body.radius ** 2 * heat))); i < count; i++) {
    let at = sphere(spots);
    const way = unit(cross(at, [spots() - 0.5, spots() - 0.5, spots() - 0.5]));
    let high = land.shield * (0.25 + 0.5 * spots());
    const wide = (60 + 120 * spots()) / radiusKm;
    for (let k = 0; k < 5 && high > 300; k++, high *= 0.55) {
      peaks.push({ at, wide: wide * (1 - 0.1 * k), high, chain: i });
      at = unit(at.map((c, j) => c + way[j]! * wide * 2.2) as unknown as V3);
    }
  }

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
      peaks,
      continents: share,
    });
  const shape: Shape = { raw: 0, mount: 0, push: 0, meet: 0, shift: 0, crust: 0 };
  // (What made its hollows: a rift's floor sinks as fast as it fills.)
  const kind = new Uint8Array(n);
  for (let c = 0; c < n; c++) {
    shapeAt(land, list, ways[c]!, firsts[c]!, seconds[c]!, edges[c]!, NONE, shape);
    raw[c] = shape.raw;
    mount[c] = shape.mount;
    if (shape.meet === 6 && shape.shift < -200) kind[c] = HOLLOW.rift;
    if (steps && plates) {
      steps.push[c] = shape.push;
      steps.meet[c] = shape.meet;
      steps.shift[c] = shape.shift;
      steps.crust[c] = shape.crust;
    }
  }
  // Its volcanoes, over everything.
  for (const p of peaks)
    for (let c = 0; c < n; c++) {
      const near = 1 - dot(ways[c]!, p.at);
      if (near > p.wide * p.wide * 4) continue;
      const off = Math.sqrt(2 * near) / p.wide;
      raw[c] = raw[c]! + p.high * Math.exp(-off * off * 1.3);
      mount[c] = Math.max(mount[c]!, 0.25 * Math.exp(-off * off));
    }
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

  // Its climate: warmth by latitude and the tilt (environment.ts gateTemperature), cooler with height (geology.ts lapseRate).
  const tilt = yearOf(env, seed).tilt;
  const warmthAt = (latitude: number) => gateTemperature({ ...env, day: { ...env.day, latitude, locked: undefined } }, tilt);
  const warmths = Float32Array.from({ length: 1801 }, (_, k) => warmthAt(-90 + k / 10));
  // Its history (shared history.ts, TERRAIN_RULES 3.9): an icehouse needs land for ice to sit on, near a pole (within 30 degrees of it), or ranges over
  // the snow line of a summer some 5 °C colder than today's; its seas' long phase raises or lowers its sea over its land as it is.
  let [polar, polarLand, sea, ranges] = [0, 0, 0, false];
  for (let c = 0; c < n; c++) {
    const lat = Math.asin(Math.max(-1, Math.min(1, ways[c]![1]))) / RAD;
    const over = raw[c]! - level;
    if (over <= 0) sea += areas[c]!;
    if (Math.abs(lat) >= 60) {
      polar += areas[c]!;
      if (over > 0) polarLand += areas[c]!;
    }
    if (over > 0 && !ranges) ranges = over > ((warmths[Math.round((lat + 90) * 10)]! + 4 + 14 * Math.abs(Math.sin(lat * RAD)) - 5) / land.lapse) * 1000;
  }
  const history = historyOf(env, seed, { regime: body.regime, gravity: body.gravity, coldLand: polarLand > 0.02 * polar || ranges, sea: sea / total, steadied: raisersOf(env, seed).steadied });
  level += history.longSea;
  if (steps) steps.level = level;
  // Its glaciers wore its ranges down to near their snow line (crests lower too: fewer of their heights stand as mountains).
  for (let c = 0; c < n; c++) {
    const over = raw[c]! - level;
    if (over <= 300) continue;
    const lat = Math.asin(Math.max(-1, Math.min(1, ways[c]![1]))) / RAD;
    const cap = iceCap(history, land.lapse, warmths[Math.round((lat + 90) * 10)]!, lat);
    const cut = over - worn(over, cap);
    if (cut <= 0) continue;
    raw[c] = raw[c]! - cut;
    mount[c] = mount[c]! * (1 - 0.6 * smooth(0, 1500, cut));
    // (Its glaciers scoured its hollows there.)
    if (kind[c] !== HOLLOW.rift) kind[c] = HOLLOW.ice;
    if (steps) steps.cut[c] = cut;
  }
  // Its rain in belts (TERRAIN_RULES 4.3): the edge of the tropics' cell by its spin and its size (Earth's 30 degrees); rain where the air rises
  // (the equator, the storms of the middle latitudes), little where it sinks (the deserts' belt) and at the poles. Its mean by its water and warmth.
  const tropics = Math.min(75, Math.max(12, (30 * Math.sqrt(body.dayHours / 24)) / Math.sqrt(body.radius)));
  const belt = (lat: number) => beltAt(tropics, lat);
  let beltMean = 0;
  for (let k = 0; k < 180; k++) {
    const lat = -89.5 + k;
    beltMean += (belt(lat) * Math.cos(lat * RAD)) / 114.59;
  }
  const wet = Math.min(2, waterLayer(env, seed, body.regime, body.gravity) / 2.6);
  const rains = (1.15 * (0.4 + 0.6 * wet) * Math.exp((warmthAt(35) - 14) / 35)) / beltMean;
  if (steps) Object.assign(steps, { tropics, warmthAt, rainAt: (lat: number) => rains * belt(lat) });
  const above = Float32Array.from(raw, (v) => v - level);
  const heights = new Float32Array(n * CHANNELS);
  for (let c = 0; c < n; c++) heights[c * CHANNELS] = above[c]!;
  const cells = new Float32Array(n * CHANNELS);
  const at = new Float32Array(CHANNELS);
  const step = 280 / radiusKm;
  for (let c = 0; c < n; c++) {
    const d = ways[c]!;
    const lat = Math.asin(Math.max(-1, Math.min(1, d[1]))) / RAD;
    const h = above[c]!;
    let rain = rains * belt(lat) * rainUp(h, lat, tropics);
    if (h > 0) {
      // Inland, drier: how much sea there is round it, nearer counting more. The wind's way (from the east in the tropics and round the poles, from the
      // west between): what rises upwind keeps its rain, the slope it climbs gets more.
      const east = unit(cross([0, 1, 0], d));
      const north = cross(d, east);
      const from = Math.abs(lat) < tropics || Math.abs(lat) > tropics + 38 ? 1 : -1;
      let [sea, weights] = [0, 0];
      for (const r of [1, 2.5, 5]) {
        for (let k = 0; k < 4; k++) {
          const a = (k / 4) * 2 * Math.PI + r;
          mapAt(heights, size, unit(d.map((v, m) => v + (east[m]! * Math.cos(a) + north[m]! * Math.sin(a)) * step * r) as unknown as V3), at);
          sea += at[0]! <= 0 ? 1 / r : 0;
          weights += 1 / r;
        }
      }
      let [rise, climbs] = [0, 0];
      for (let k = 1; k <= 4; k++) {
        mapAt(heights, size, unit(d.map((v, m) => v + east[m]! * from * step * k) as unknown as V3), at);
        rise = Math.max(rise, at[0]! - h);
        if (k === 1) climbs = h - Math.max(0, at[0]!);
        sea += at[0]! <= 0 ? 0.6 : 0;
        weights += 0.6;
      }
      rain *= (0.45 + 0.55 * Math.sqrt(sea / weights)) / (1 + Math.max(0, rise) / 2500) + 0.3 * Math.max(0, Math.min(2, climbs / 1500));
    }
    const warmth = warmthAt(lat) - (land.lapse * Math.max(0, h)) / 1000;
    cells[c * CHANNELS] = Math.round(h);
    cells[c * CHANNELS + 1] = Math.round(warmth * 10) / 10;
    cells[c * CHANNELS + 2] = Math.round(Math.max(0, rain) * 1000) / 1000;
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
  // at the sea stays under −1 °C today, so many degrees nearer the equator (history.ts `iceReach`).
  const channel = (k: number) => Float32Array.from({ length: n }, (_, c) => cells[c * CHANNELS + k]!);
  const latOf = (c: number) => Math.asin(Math.max(-1, Math.min(1, ways[c]![1]))) / RAD;
  let iceToday = 90;
  for (let lat = 0; lat <= 90; lat += 0.5)
    if (warmthAt(lat) + 4 + 14 * Math.sin(lat * RAD) < -1) {
      iceToday = lat;
      break;
    }
  const iceLay = history.iceAges === 'none' ? 91 : iceToday - history.iceReach;
  for (let c = 0; c < n; c++) if (Math.abs(latOf(c)) >= iceLay && kind[c] !== HOLLOW.rift) kind[c] = HOLLOW.ice;
  const water = waterOf({
    over: channel(0),
    rain: channel(2),
    warmth: channel(1),
    summer: Float32Array.from({ length: n }, (_, c) => cells[c * CHANNELS + 1]! + 4 + 14 * Math.abs(Math.sin(latOf(c) * RAD))),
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
  // Its rivers' beds from their mouths up, and their valleys (valleys.ts): glaciers carved them where its last ice age's ice lay on high land.
  const valleys = valleysOf(water, {
    spacing: ((Math.PI / 2) * radiusKm * 1000) / size,
    ground: channel(0).map((_, c) => cells[c * CHANNELS]!),
    mountains: channel(3),
    glacial: Uint8Array.from({ length: n }, (_, c) => (kind[c] === HOLLOW.ice && cells[c * CHANNELS + 3]! > 0.1 ? 1 : 0)),
    young: land.young,
    seaFall: history.iceAges === 'none' ? 0 : history.seaFall,
    metres: (a, b) => Math.acos(Math.max(-1, Math.min(1, dot(ways[a]!, ways[b]!)))) * radiusKm * 1000,
  });
  if (steps) steps.valleys = valleys;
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
    drawn[c * WET + 2] = l?.closed ? 1 : 0;
  }
  const channelOf = (k: number) => Float32Array.from({ length: n }, (_, c) => drawn[c * WET + k]!);
  return {
    map: { size, cells, land, radiusKm, gateWarmth: Math.round(warmthAt(env.day.latitude) * 10) / 10, history, water: water.channels, wet: drawn },
    plan: { land, radiusKm, plates: list, peaks, level, tropics, rains, warmths, history, water, valleys, settled, raised, surface: channelOf(0), salt: channelOf(2), lakes: Float32Array.from({ length: n }, (_, c) => (!water.ocean[c] && water.channels[c * 4]! > 0 ? 1 : 0)) },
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
/** How much of half its relief its ridges stand over its mean before its valleys cut it, each level: so that its mean stays its first level's. */
const RIDGES = [0, 1, 1, 1, 1];
/** A tile of a finer level: its land (`CHANNELS` a sample) and, where asked for, its water (`WET` a sample, filled in `water`). */
export function tileOf(plan: MapPlan, base: GlobeMap, key: TileKey, water: Float32Array | null = null): Float32Array {
  const G = levelSize(key.level);
  const finer = finerFor(cellKm(key.level, plan.radiusKm), plan.radiusKm);
  const out = new Float32Array(TILE_SIDE * TILE_SIDE * CHANNELS);
  const middle = faceWay(key.face, ((key.i + 0.5) * TILE) / G, ((key.j + 0.5) * TILE) / G);
  // (Only the volcanoes that reach it.)
  const peaks = plan.peaks.filter((p) => Math.acos(Math.max(-1, Math.min(1, dot(p.at, middle)))) < (1.6 * TILE) / G + 2 * p.wide);
  const shape: Shape = { raw: 0, mount: 0, push: 0, meet: 0, shift: 0, crust: 0 };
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
  };
  const twigs: Twigs = new Map();
  const streams = Array.from({ length: TRIBUTARIES }, () => new Map<number, Piece[]>());
  const chords = new Map<number, ReturnType<typeof chordsOf>>();
  const chordsAt = (c: number) => {
    let k = chords.get(c);
    if (!k) chords.set(c, (k = chordsOf(cutter, c)));
    return k;
  };
  const nearBy = new Map<number, Piece[]>();
  const piecesAt = (d: V3) => {
    const c = cutter.cellAt(d);
    let k = nearBy.get(c);
    if (!k) nearBy.set(c, (k = piecesNear(cutter, chordsAt, c)));
    return k;
  };
  const valley = { low: 0, bed: 0, off: 0, floor: 0, wide: 0 };
  const { land, tropics } = plan;
  for (let b = 0; b < TILE_SIDE; b++)
    for (let a = 0; a < TILE_SIDE; a++) {
      const gi = Math.min(G - 1, Math.max(0, key.i * TILE - 1 + a));
      const gj = Math.min(G - 1, Math.max(0, key.j * TILE - 1 + b));
      const d = faceWay(key.face, (gi + 0.5) / G, (gj + 0.5) / G);
      let [first, second, edge] = [0, 0, 0];
      if (plan.plates.length) {
        const [f, s, near, next] = nearest(plan.plates, d, finer.warp);
        [first, second, edge] = [f, s, ((next - near) / 2) * plan.radiusKm];
      }
      shapeAt(land, plan.plates, d, first, second, edge, finer, shape);
      let [raw, mount] = [shape.raw, shape.mount];
      for (const p of peaks) {
        const near = 1 - dot(d, p.at);
        if (near > p.wide * p.wide * 4) continue;
        const off = Math.sqrt(2 * near) / p.wide;
        raw += p.high * Math.exp(-off * off * 1.3);
        mount = Math.max(mount, 0.25 * Math.exp(-off * off));
      }
      const lat = Math.asin(Math.max(-1, Math.min(1, d[1]))) / RAD;
      const k = Math.min(1799.999, (lat + 90) * 10);
      const here = plan.warmths[Math.floor(k)]! + (plan.warmths[Math.floor(k) + 1]! - plan.warmths[Math.floor(k)]!) * (k - Math.floor(k));
      // (Worn by its glaciers as the first level is.)
      let h = raw - plan.level;
      if (h > 300) {
        const cut = h - worn(h, iceCap(plan.history, land.lapse, plan.warmths[Math.round((lat + 90) * 10)]!, lat));
        h -= cut;
        mount *= 1 - 0.6 * smooth(0, 1500, cut);
      }
      // (Its hollows filled by its rivers' rock as the first level's are: flat where they settled.)
      const raise = oneAt(plan.raised, base.size, d);
      if (raise > 0) h += raise * Math.max(0, oneAt(plan.settled, base.size, d) - h);
      // (Its rivers' valleys cut into it; its floodplains filled level where its rivers left their rock.)
      // (Its ridges stand over its mean as far as its valleys go under it: TERRAIN_RULES 3.8.)
      h += RIDGES[key.level]! * (h > 0 ? reliefOf(mount) / 2 : 0);
      const wd = cutter.warp(d);
      const lists = [piecesAt(wd)];
      // (A level's streams only in tiles finer than its own cells: in its own, a cell's mean hardly shows them.)
      for (let l = 1; l <= Math.min(TRIBUTARIES, key.level - 1); l++) lists.push(streamsNear(cutter, l, wd, twigs, streams[l - 1]!));
      valleyAt(cutter, lists, wd, box, h, valley);
      if (valley.low < h) h = valley.low;
      if (valley.bed > 0 && h > -50) h += (1 - smooth(valley.floor, valley.floor + box, valley.off)) * Math.max(0, valley.bed - h);
      // (Under a lake's water, never higher than its floor: its finer land's ridges and noise stay under its surface.)
      const lake = oneAt(plan.lakes, base.size, d);
      if (lake > 0) h += lake * Math.min(0, oneAt(plan.settled, base.size, d) - h);
      const warmth = here - (land.lapse * Math.max(0, h)) / 1000;
      // Its rain: the first level's, but for its own height on a slope the wind climbs (globeMap's `climbs`).
      mapAt(base.cells, base.size, d, m);
      const [rain0, h0] = [m[2]!, m[0]!];
      const from = Math.abs(lat) < tropics || Math.abs(lat) > tropics + 38 ? 1 : -1;
      const east = unit(cross([0, 1, 0], d));
      const upwind = mapAt(base.cells, base.size, unit(d.map((v, i) => v + east[i]! * from * step) as unknown as V3), m)[0]!;
      const climb = (high: number) => (high > 0 ? Math.max(0, Math.min(2, (high - Math.max(0, upwind)) / 1500)) : 0);
      // (And as much more or less as its own height makes on a range.)
      const rain = (rain0 + plan.rains * beltAt(tropics, lat) * 0.3 * (climb(h) - climb(h0))) * (rainUp(h, lat, tropics) / rainUp(h0, lat, tropics));
      const o = (b * TILE_SIDE + a) * CHANNELS;
      out[o] = Math.round(h);
      out[o + 1] = Math.round(warmth * 10) / 10;
      out[o + 2] = Math.round(Math.max(0, rain) * 1000) / 1000;
      out[o + 3] = Math.round(mount * 1000) / 1000;
      if (water) {
        // Its water: the surface of its sea or lake between the first level's cells, the river that covers so much of it, its salt.
        const w = (b * TILE_SIDE + a) * WET;
        water[w] = Math.round(oneAt(plan.surface, base.size, d));
        water[w + 1] = Math.round(riverIn(valley.off, valley.wide, box) * 1000) / 1000;
        water[w + 2] = Math.round(oneAt(plan.salt, base.size, d) * 1000) / 1000;
      }
    }
  return out;
}

/** How well a climate suits a biome: 0 at best, less and less (TERRAIN_RULES 5.1's table; warmth °C, rain m a year). */
export function biomeFit(biome: Biome, warmth: number, rain: number): number {
  const range = (v: number, lo: number, hi: number, soft: number) => -Math.max(0, lo - v, v - hi) / soft;
  const [w, r] = [(lo: number, hi: number) => range(warmth, lo, hi, 4), (lo: number, hi: number) => range(Math.log(Math.max(0.01, rain)), Math.log(lo), Math.log(hi), 0.4)];
  switch (biome) {
    case 'forest':
      return w(3, 17) + r(0.6, 2.2);
    case 'taiga':
      return w(-6, 4) + r(0.3, 1.2);
    case 'tundra':
      return w(-14, -3) + r(0.1, 0.6);
    case 'ice':
    case 'icecave':
      return w(-60, -10);
    case 'jungle':
      return w(20, 32) + r(1.8, 5);
    case 'savanna':
      return w(18, 30) + r(0.5, 1.5);
    case 'desert':
    case 'saltflat':
      return w(-10, 40) + r(0.02, 0.25);
    case 'plains':
      return w(2, 18) + r(0.25, 0.6);
    case 'mediterranean':
      return w(12, 20) + r(0.3, 0.9);
    case 'heath':
    case 'swamp':
      return w(5, 15) + r(0.9, 3);
    default:
      return 0;
  }
}

/** What the gate's 2D scene shows ahead of it (web lib/terrain.ts `buildTerrain`): each range's landform, how far (km), how high over the gate (km). */
export type SceneRange = { form: string; distance: number; elevation: number };
/** Where the gate stands on the map: the way to it, which way it faces (radians round its up, from the 2D view's way, towards the equator), how high over the sea. */
export type GatePlace = { up: V3; facing: number; above: number };

/** What the 2D view has at a place of the map: the way it looks (to the equator; in the south, north), its right. */
function viewAt(up: V3, latitude: number): [V3, V3] {
  const pole: V3 = [0, latitude < 0 ? -1 : 1, 0];
  // (Away from the pole behind the view, along the ground.)
  const toEquator = unit(pole.map((c, m) => up[m]! * dot(up, pole) - c) as unknown as V3);
  return [toEquator, cross(toEquator, up)];
}
/** The way on the map from latitude and longitude (radians). */
const onSphere = (latitude: number, longitude: number): V3 => [Math.cos(latitude) * Math.cos(longitude), Math.sin(latitude), Math.cos(latitude) * Math.sin(longitude)];

/**
 * The gate placed (TERRAIN_RULES section 0, and the owner's request, 2026-12-09: "where the Gate is on the planet, it looks close to the 2D version of
 * it ... you can make it face the whole 360deg"): at its latitude (its sky is the 2D's), where its biome's climate is, on land, inland enough, and turned
 * so that what it faces is what its 2D scene shows: its ranges as high, as far, sea where the 2D has some.
 */
export function placeGate(map: GlobeMap, env: Environment, scene: readonly SceneRange[], ridges: number): GatePlace {
  const { cells, size } = map;
  const latitude = env.day.latitude * RAD;
  const at = new Float32Array(CHANNELS);
  const wantsSea = env.biome === 'beach' || scene.some((r) => r.form === 'isles' || r.form === 'headland');
  let best: GatePlace & { score: number } = { up: onSphere(latitude, 0), facing: 0, above: 0, score: -Infinity };
  for (let k = 0; k < 360; k++) {
    const up = onSphere(latitude, (k / 360) * 2 * Math.PI);
    mapAt(cells, size, aside(up, map.radiusKm), at);
    const [above, warmth, rain] = [at[0]!, at[1]!, at[2]!];
    // On land, a little over the sea, not on a summit; as warm as its 2D scene has it, as rainy as its biome wants.
    let base = -Math.abs(warmth - map.gateWarmth) / 3 + biomeFit(env.biome, map.gateWarmth, rain) - (above < 40 ? 6 : 0) - Math.max(0, 200 - above) / 60 - Math.max(0, above - 1500) / 800;
    if (base < best.score - 4) continue;
    const [toEquator, right] = viewAt(up, env.day.latitude);
    // Inland enough: land round it.
    let room = 0;
    for (let s = 0; s < 6; s++) {
      const a = (s / 6) * 2 * Math.PI;
      room += mapAt(cells, size, aside(unit(up.map((c, m) => c + (right[m]! * Math.cos(a) + toEquator[m]! * Math.sin(a)) * (250 / map.radiusKm)) as unknown as V3), map.radiusKm), at)[0]! > 0 ? 1 : 0;
    }
    base += 0.25 * room;
    for (let f = 0; f < 12; f++) {
      const facing = (f / 12) * 2 * Math.PI;
      // Which way it looks: the 2D's turned round by so much, to its right.
      const ahead = unit(toEquator.map((c, m) => c * Math.cos(facing) + right[m]! * Math.sin(facing)) as unknown as V3);
      const side = cross(up, ahead);
      let score = base;
      let sea = 0;
      for (const range of scene) {
        const seen = seenAhead(map, { up, ahead, side, above }, range.distance, ridges, at);
        sea += seen.sea;
        const want = range.elevation * 1000;
        score -= Math.abs(Math.max(-300, seen.most) - want) / Math.max(600, want);
      }
      score += wantsSea ? Math.min(2, sea) * 0.5 : -0.3 * sea;
      if (score > best.score) best = { up, facing, above, score };
    }
  }
  return { up: best.up, facing: best.facing, above: best.above };
}

/**
 * What the gate's view has so far ahead (km), across it (some 40 degrees wide): the highest of it over the gate (m, its crests counted as `ridges` m each
 * share of mountains), and how many of the three ways looked along it end at sea. `side`: the view's left (up × ahead).
 */
export function seenAhead(map: GlobeMap, view: { up: V3; ahead: V3; side: V3; above: number }, distance: number, ridges: number, at = new Float32Array(CHANNELS)): { most: number; sea: number } {
  const { up, ahead, side, above } = view;
  let [most, sea] = [-Infinity, 0];
  for (const a of [-0.3, 0, 0.3]) {
    const far = Math.max(20, distance) / map.radiusKm;
    mapAt(map.cells, map.size, aside(unit(up.map((c, m) => c + (ahead[m]! * Math.cos(a) + side[m]! * Math.sin(a)) * far) as unknown as V3), map.radiusKm), at);
    most = Math.max(most, at[0]! - above + at[3]! * ridges);
    if (at[0]! <= 0) sea++;
  }
  return { most, sea };
}

/** How much a share of mountains counts as crests where the gate's view looks (`seenAhead`'s `ridges`), m. */
export const crestsOf = (map: GlobeMap) => map.land.peak * 0.4;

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
