// The planet's map (docs/TERRAIN_RULES.md, section 9's "global map"; the owner's request, 2026-12-09: "realistic terrain formations, and realistic
// biome repartition, deduced from real parameters ... keep the planet static"): worked out once from the world's own data (shared geology.ts), never
// moving. Its plates and where they meet (sections 2.5 to 2.7: ranges where they push, rifts and ridges where they part, trenches and island arcs),
// its continents, its hot spots' volcanoes (2.8), its sea filling the lowest land to its share (2.4); its warmth by latitude, the tilt and the height
// (4.1, 4.4), its rain in belts by its spin (4.3), less inland and behind ranges. A cube of six faces, each `FACE` cells square, as a cube map the
// shaders read (globeGlsl.ts) and the land's heights (globe.ts). In the planet's own frame, its axis up. Then the gate placed on it (`placeGate`,
// section 0), where its biome is and where the planet round it looks as its 2D scene does, turned any way round to face that. Pure, from the seed.
import { continentShare, gateTemperature, globeLand, innerHeat, seededRandom, surfaceTemperature, waterLayer, yearOf, type Biome, type Environment, type GlobeLand, type PlanetBody } from '@stargate/shared';
import { buildTerrain } from '../../lib/terrain.ts';

export type V3 = readonly [number, number, number];
/** Cells along a face's side (some 120 km apart on the trial's world). */
export const FACE = 96;
/** What each cell holds, in this order. */
export const CHANNELS = 4;
/** A planet's map: per cell, its height over the sea (m), its yearly mean warmth there (°C), its rain (m a year), how mountainous it is (0 to 1). */
export type GlobeMap = { size: number; cells: Float32Array; land: GlobeLand; radiusKm: number; /** The gate's warmth, as its 2D scene has it (environment.ts gateTemperature), °C. */ gateWarmth: number };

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
/** Soft noise over the sphere, about 0 to 1: `octaves` sizes from a radius over `k`. */
const fbm = (d: V3, k: number, octaves: number, n: number) => {
  let [sum, a, all] = [0, 1, 0];
  for (let i = 0; i < octaves; i++, k *= 2.03, a *= 0.5) {
    sum += a * noise3(d[0] * k + 17.1 * i, d[1] * k + 3.3, d[2] * k - 9.7 * i, n + i);
    all += a;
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
  peaks: Peak[];
  level: number;
  continents: number;
  tropics: number;
  warmthAt: (latitude: number) => number;
  rainAt: (latitude: number) => number;
};

/**
 * The map of a world: `seed` its own, `env` its environment, `body` its body (system.ts), `age` its star's (Gyr).
 */
export function globeMap(env: Environment, seed: number, body: PlanetBody, age: number, size = FACE): GlobeMap {
  return build(env, seed, body, age, size, null);
}
/** The same map, and what it was made of. */
export function globeSteps(env: Environment, seed: number, body: PlanetBody, age: number, size = FACE): { map: GlobeMap; steps: GlobeSteps } {
  const steps = {} as GlobeSteps;
  return { map: build(env, seed, body, age, size, steps), steps };
}

function build(env: Environment, seed: number, body: PlanetBody, age: number, size: number, steps: GlobeSteps | null): GlobeMap {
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
        // (Their edges are never straight.)
        const w = unit([d[0] + 0.3 * (fbm(d, 2.2, 3, 41) - 0.5), d[1] + 0.3 * (fbm(d, 2.2, 3, 42) - 0.5), d[2] + 0.3 * (fbm(d, 2.2, 3, 43) - 0.5)]);
        let [first, second, near, next] = [0, 0, Infinity, Infinity];
        for (let k = 0; k < list.length; k++) {
          const off = Math.acos(Math.max(-1, Math.min(1, dot(w, list[k]!.at)))) - list[k]!.weight;
          if (off < near) [second, next, first, near] = [first, near, k, off];
          else if (off < next) [second, next] = [k, off];
        }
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
  const moving = (p: Plate, d: V3): V3 => cross(p.spin, d);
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
      raw,
      peaks,
      continents: share,
    });
  for (let c = 0; c < n; c++) {
    const d = ways[c]!;
    if (!plates) {
      // One crust, one-peaked land: broad swells and basins, its lows filled by what water it has.
      raw[c] = land.peak * 0.7 * (fbm(d, 1.6, 5, land.salt % 997) - 0.5);
      mount[c] = smooth(0.55, 0.75, fbm(d, 5, 3, 31));
      continue;
    }
    const [mine, other] = [list[firsts[c]!]!, list[seconds[c]!]!];
    const edge = edges[c]!;
    // Whether the two push together there (over 0) or part, against a mean speed.
    const toward = other.at.map((v, k) => v - mine.at[k]!) as unknown as V3;
    const across = unit(toward.map((v, k) => v - d[k]! * dot(d, toward)) as unknown as V3);
    const [a, b] = [moving(other, d), moving(mine, d)];
    const push = Math.max(-1.5, Math.min(1.5, -dot([a[0] - b[0], a[1] - b[1], a[2] - b[2]], across)));
    // Continents on their plates, but never cut to their edges: their coasts their own, bays and peninsulas, islands of old crust out at sea.
    const crust = (mine.continent ? 0.64 : 0.1) + 1.9 * (fbm(d, 2.4, 5, 51) - 0.5);
    const continent = smooth(0.3, 0.7, crust);
    const interior = 300 + 800 * (fbm(d, 4, 3, 52) - 0.5);
    // Ocean floors deepen as they age away from the ridges where they were made (Parsons and Sclater).
    const floor = -(land.abyss - 2000) - 2000 * smooth(0, 1800, push < 0 ? edge : 3000) - 600 * (fbm(d, 6, 2, 53) - 0.5);
    let h = floor + (interior - floor) * continent;
    const before = h;
    let up = 0;
    let meet = 0;
    const peak = land.peak;
    if (push > 0.05) {
      const m = Math.min(1, push);
      if (continent > 0.5 && other.continent) {
        // Two continents: the highest range, a plateau behind it (the Himalaya and Tibet).
        up = m * (0.62 * bell(edge, 380) + 0.25 * bell(edge - 300, 600));
        h += peak * 0.62 * up;
        meet = 1;
      } else if (continent > 0.5) {
        // An ocean going under a continent: a cordillera on its coast (the Andes).
        up = m * bell(edge - 170, 200);
        h += peak * 0.55 * up;
        meet = 2;
      } else if (other.continent) {
        h -= 3500 * m * bell(edge - 50, 70);
        meet = 4;
      } else if (firsts[c]! < seconds[c]!) {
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
      // Parting: a ridge in the ocean, a rift valley and its shoulders in a continent.
      h += (2300 * (1 - continent) * bell(edge, 420) + continent * (-1300 * bell(edge, 90) + 600 * bell(edge - 170, 110))) * m;
      up = continent * 0.3 * m * bell(edge - 170, 110);
      meet = continent > 0.5 ? 6 : 5;
    }
    if (steps) {
      steps.push[c] = push;
      steps.meet[c] = meet;
      steps.shift[c] = h - before;
      steps.crust[c] = continent;
    }
    // Old ranges worn low across the continents' insides (the Appalachians, the Urals).
    const worn = continent * smooth(0.82, 0.95, 1 - Math.abs(2 * fbm(d, 5.5, 2, 54) - 1)) * 0.35;
    raw[c] = h + peak * 0.18 * worn;
    mount[c] = Math.min(1, up + worn);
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
  if (steps) steps.level = level;

  // Its climate: warmth by latitude and the tilt (environment.ts gateTemperature), cooler with height (geology.ts lapseRate).
  const tilt = yearOf(env, seed).tilt;
  const warmthAt = (latitude: number) => gateTemperature({ ...env, day: { ...env.day, latitude, locked: undefined } }, tilt);
  // Its rain in belts (TERRAIN_RULES 4.3): the edge of the tropics' cell by its spin and its size (Earth's 30 degrees); rain where the air rises
  // (the equator, the storms of the middle latitudes), little where it sinks (the deserts' belt) and at the poles. Its mean by its water and warmth.
  const tropics = Math.min(75, Math.max(12, (30 * Math.sqrt(body.dayHours / 24)) / Math.sqrt(body.radius)));
  const belt = (lat: number) => {
    const a = Math.abs(lat);
    return (2.4 * bell(lat, 12) + 1.25 * bell(a - (tropics + 22), 16) + 0.55) * (1 - 0.85 * bell(a - tropics + 3, 9)) * (1 - 0.65 * smooth(62, 85, a));
  };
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
    let rain = rains * belt(lat);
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
  return { size, cells, land, radiusKm, gateWarmth: Math.round(warmthAt(env.day.latitude) * 10) / 10 };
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

/**
 * A world's gate on its map: what its 2D scene shows ahead (as a computer's screen has it, 1920 by 1080), and its place by it (`placeGate`), its ranges'
 * crests counted as `crests` m each share of mountains (`seenAhead`'s `ridges`).
 */
export function gateOn(map: GlobeMap, env: Environment, seed: number, body: PlanetBody): { scene: SceneRange[]; place: GatePlace; crests: number } {
  const scene = buildTerrain({ seed, environment: env, width: 1920, height: 1080, viewportWidth: 1920, temperature: surfaceTemperature(env), gravity: body.gravity }).ranges;
  const crests = map.land.peak * 0.4;
  return { scene, place: placeGate(map, env, scene, crests), crests };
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
