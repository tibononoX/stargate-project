// Where the gate stands on its planet (docs/TERRAIN_RULES.md section 0, docs/TERRAIN_PLAN.md phase 6; the owner's decision, 2026-12-09: "don't bend
// anything, just let the generation do its work and place the gate without altering the terrain"): the planet made, then its gate drawn among the places
// it can stand, and what it is there read off the place. Nothing of the land is changed for it. Pure.
import { gateSurvival, gateTemperature, seededRandom, survival, type Biome, type Environment, type StarSystem, type SurvivalProblem } from '@stargate/shared';
import { biomeAt, summerDry, type QuickBiome } from './biomes.ts';
import { CHANNELS, aside, faceWay, mapAt, noise3, type GatePlace, type GlobeMap, type V3 } from './globeMap.ts';
import { FLAT, flatAround, ownAt, steepAround } from './land.ts';

/** Its own stream of draws (TERRAIN_RULES section 8). */
export const STREAM = 2030;
/** The steepest its region may be for its platform to sit on it, degrees. */
export const STEEPEST = 10;
/** How much likelier a place is where people could live unprotected (where the world has any: the builders chose kind places), and one by water. */
export const KIND = 4;
export const BY_WATER = 2;
/** A river the map shows, m³/s (the star system viewer draws them from there). */
export const RIVER = 1000;
/** So high over its sea at least, as it is drawn there, m. */
const DRY = 2;
/** Tries at a place drawn within its cell before its cell's middle. */
const TRIES = 8;
const RAD = Math.PI / 180;

/**
 * What the trial draws over its map at the gate (globe.ts): its rolling land there, m, and how much that slopes (rise over run); how cut its land is,
 * by how high its map has it; how much a share of mountains raises its crests (globe.ts Planet `ridges`).
 */
export type Drawn = { mid: number; tilt: number; rugged: (above: number) => number; ridges: number };

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
/** Its rolling uplands and lowlands over some tens of km, m (globe.ts midAt, GLSL `midAt`): the way d of the gate's land, on a planet so big (m). */
export const MIDS = 4;
export function midOf(d: V3, radius: number): number {
  let sum = 0;
  for (let i = 0, k = radius / 80_000, a = 700; i < MIDS; i++, k *= 2.1, a *= 0.5) sum += a * (noise3(d[0] * k + 5.3, d[1] * k + 1.9, d[2] * k + 8.1, 60 + i) - 0.5);
  return sum;
}
/** How much its land the way d is cut into hills and valleys, 0 to 1, so high over its sea (globe.ts ruggedAt, GLSL `ruggedAt`). */
export function ruggedOf(d: V3, over: number, radius: number): number {
  const k = radius / 350_000;
  return Math.min(1, smooth(0.42, 0.68, noise3(d[0] * k + 4.4, d[1] * k + 4.4, d[2] * k + 4.4, 76)) + 0.5 * smooth(500, 2000, over));
}
/** How much a share of mountains raises the trial's crests, in shares of its 2,500 m: as high as its rock bears them (geology.ts peakHeight). */
export const ridgesOf = (map: GlobeMap) => Math.min(2.4, map.land.peak / 5000);
/** What the trial draws over a planet's map at its gate (the gate's land's way up: the same round every gate). */
export function drawnOf(map: GlobeMap): Drawn {
  const radius = map.radiusKm * 1000;
  const UP: V3 = [0, 1, 0];
  const e = 200;
  const off = (x: number, z: number): V3 => {
    const l = Math.hypot(x / radius, 1, z / radius);
    return [x / radius / l, 1 / l, z / radius / l];
  };
  const mid = midOf(UP, radius);
  return { mid, tilt: Math.hypot(midOf(off(e, 0), radius) - mid, midOf(off(0, e), radius) - mid) / e, rugged: (above) => ruggedOf(UP, above, radius), ridges: ridgesOf(map) };
}
/** What its sky does to whoever stands on it anywhere (its stars, a giant's belts): its gate's dangers but those of its warmth and air there. */
export function dangersOf(env: Environment, system: Pick<StarSystem, 'planet' | 'stars' | 'layout' | 'giant' | 'orbit'>): SurvivalProblem[] {
  const own = new Set(survival(env, system.planet.gravity, gateTemperature(env, system.orbit.tilt)));
  return gateSurvival(env, system).filter((p) => !own.has(p));
}

/** The gate placed: where (its up, its facing, its height over the sea), and what it is there. */
export type Placed = GatePlace & {
  /** Its latitude, degrees. */
  latitude: number;
  /** Its yearly warmth, °C, and its rain, m a year, as its map has them there. */
  warmth: number;
  rain: number;
  /** Its quick biome (biomes.ts), and the game's for it. */
  quick: QuickBiome;
  biome: Biome;
  /** How steep its own ground is (land.ts `FLAT`) and its region, degrees; whether people could live there unprotected; whether it is by water (a coast, a lake, a river). */
  flat: number;
  steep: number;
  livable: boolean;
  byWater: boolean;
  /** Of the planet's places: how many it could stand on, of them how many kind, how many by water; whether it had to make do (none could). */
  places: number;
  kind: number;
  wet: number;
  makeDo: boolean;
  /** Each cell of its map: 1 where it can stand, 2 where people could live unprotected, 4 by water. */
  cells: Uint8Array;
};

/** The game's biome for a quick one: its climate's (a salt flat where its salt lies dry). */
export function gameBiome(quick: QuickBiome, salt: boolean, dry = false): Biome {
  switch (quick) {
    case 'ice':
    case 'sea ice':
      return 'ice';
    case 'bare rock':
      return 'rocky';
    case 'tundra':
      return 'tundra';
    case 'taiga':
      return 'taiga';
    case 'woods':
      return dry ? 'mediterranean' : 'forest';
    case 'meadows':
      return salt ? 'saltflat' : dry ? 'mediterranean' : 'plains';
    case 'steppe':
      return salt ? 'saltflat' : 'plains';
    case 'savanna':
      return 'savanna';
    case 'jungle':
      return 'jungle';
    case 'desert':
      return salt ? 'saltflat' : 'desert';
    case 'sea':
      return 'beach';
  }
}

/** What a place is to the gate: its map there, whether it can stand there, how steep, whether kind, by water. */
export type Spot = { at: Float32Array; climate: Float32Array; wet: Float32Array; stands: boolean; flat: number; steep: number; livable: boolean; byWater: boolean };

/**
 * The gate placed on its planet: drawn on stream 2030 among the places it can stand (dry land as it is drawn, out of its lakes, its own ground under
 * land.ts `FLAT`, its region under `STEEPEST`), each as likely as its share of the planet, `KIND` times where people could live unprotected (the air, the warmth there, and the
 * dangers from its sky, `dangers`, none) where the world has any, `BY_WATER` times by a coast, a lake or a river; then a place within its cell, and
 * which way it faces, on the same stream. With no such place, the flattest dry land; with no land, its highest ground.
 */
export function placeGate(map: GlobeMap, env: Environment, seed: number, gravity: number, dangers: readonly SurvivalProblem[], drawn: Drawn): Placed {
  return drawPlace(placesOf(map, env, gravity, dangers, drawn), seed);
}

/** Where on a planet its gate could stand: each cell's middle and what it is there, which it can stand on (`able`), how likely each is. */
export type Places = { size: number; ups: V3[]; spots: Spot[]; able: number[]; weights: number[]; makeDo: boolean; spot: (up: V3) => Spot; ok: (s: Spot) => boolean };

export function placesOf(map: GlobeMap, env: Environment, gravity: number, dangers: readonly SurvivalProblem[], drawn: Drawn): Places {
  const { size, cells, radiusKm } = map;
  const n = 6 * size * size;
  const tangent = (d: V3, k: number): V3 => {
    const pole: V3 = Math.abs(d[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
    const a = [d[1] * pole[2] - d[2] * pole[1], d[2] * pole[0] - d[0] * pole[2], d[0] * pole[1] - d[1] * pole[0]];
    const b = [d[1] * a[2]! - d[2] * a[1]!, d[2] * a[0]! - d[0] * a[2]!, d[0] * a[1]! - d[1] * a[0]!];
    const t = k === 0 ? a : b;
    const l = Math.hypot(t[0]!, t[1]!, t[2]!);
    return [t[0]! / l, t[1]! / l, t[2]! / l];
  };
  const E = 5 / radiusKm;
  const read = (d: V3, out = new Float32Array(CHANNELS)) => mapAt(cells, size, aside(d, radiusKm), out);
  const near = new Float32Array(CHANNELS);
  const spot = (up: V3): Spot => {
    const at = read(up);
    const climate = mapAt(map.climate, size, aside(up, radiusKm));
    const wet = mapAt(map.wet, size, aside(up, radiusKm));
    const above = at[0]!;
    const [belts, rugged] = [at[3]! * drawn.ridges, drawn.rugged(above)];
    // Dry as it is drawn there (its map, its rolling land, its own hills at the gate), out of a lake's water.
    const stands = above + drawn.mid + ownAt(0, 0, belts, rugged) > DRY && !(wet[0]! > above);
    // Its region's slope: its own relief, its map's and its rolling land's.
    let tilt = drawn.tilt;
    for (const k of [0, 1]) {
      const t = tangent(up, k);
      const there = read([up[0] + t[0] * E, up[1] + t[1] * E, up[2] + t[2] * E], near)[0]!;
      tilt += Math.abs(there - above) / (E * radiusKm * 1000) / Math.SQRT2;
    }
    const [flat, steep] = [flatAround(belts, rugged, tilt), steepAround(belts, rugged, tilt)];
    const livable = dangers.length === 0 && survival(env, gravity, at[1]!).length === 0;
    // By water: its sea or a lake next to it (its surface read there over its ground's far under), or a river through it.
    const flow = 10 ** (mapAt(map.water, size, aside(up, radiusKm), near)[2] ?? 0) - 1;
    const byWater = wet[0]! > -1000 || flow >= RIVER;
    return { at, climate, wet, stands, flat, steep, livable, byWater };
  };
  // Every cell's middle, as the map reads it there.
  const ups: V3[] = [];
  const spots: Spot[] = [];
  const areas = new Float64Array(n);
  for (let f = 0; f < 6; f++)
    for (let j = 0; j < size; j++)
      for (let i = 0; i < size; i++) {
        const c = (f * size + j) * size + i;
        const [a, b] = [(2 * (i + 0.5)) / size - 1, (2 * (j + 0.5)) / size - 1];
        ups[c] = faceWay(f, (i + 0.5) / size, (j + 0.5) / size);
        spots[c] = spot(ups[c]!);
        areas[c] = 1 / (1 + a * a + b * b) ** 1.5;
      }
  const ok = (s: Spot) => s.stands && s.flat <= FLAT && s.steep <= STEEPEST;
  let able = spots.map((s, c) => (ok(s) ? c : -1)).filter((c) => c >= 0);
  const makeDo = able.length === 0;
  // (None: the gentlest dry land; none dry: its highest ground.)
  if (makeDo) {
    const dry = spots.map((s, c) => (s.stands ? c : -1)).filter((c) => c >= 0);
    able = dry.length ? [dry.reduce((best, c) => (spots[c]!.flat < spots[best]!.flat ? c : best))] : [spots.reduce((best, s, c) => (s.at[0]! > spots[best]!.at[0]! ? c : best), 0)];
  }
  const anyKind = able.some((c) => spots[c]!.livable);
  const weights = able.map((c) => areas[c]! * (anyKind && spots[c]!.livable ? KIND : 1) * (spots[c]!.byWater ? BY_WATER : 1));
  return { size, ups, spots, able, weights, makeDo, spot, ok };
}

/** The gate's place drawn among them, on its seed's stream 2030 (`placeGate`). */
export function drawPlace(places: Places, seed: number): Placed {
  const { size, ups, spots, able, weights, makeDo, spot, ok } = places;
  const random = seededRandom(seed, STREAM);
  let pick = random() * weights.reduce((s, w) => s + w, 0);
  let cell = able[able.length - 1]!;
  for (let k = 0; k < able.length; k++)
    if ((pick -= weights[k]!) < 0) {
      cell = able[k]!;
      break;
    }
  // A place within its cell where it can stand, as likely anywhere in it.
  const [f, j, i] = [Math.floor(cell / (size * size)), Math.floor(cell / size) % size, cell % size];
  let up = ups[cell]!;
  let here = spots[cell]!;
  for (let k = 0; k < TRIES; k++) {
    const d = faceWay(f, (i + random()) / size, (j + random()) / size);
    const s = spot(d);
    if (makeDo || ok(s)) {
      [up, here] = [d, s];
      break;
    }
  }
  const facing = random() * 2 * Math.PI;
  const latitude = Math.asin(Math.max(-1, Math.min(1, up[1]))) / RAD;
  const [above, warmth, rain] = [here.at[0]!, here.at[1]!, here.at[2]!];
  const quick = biomeAt(Math.max(1, above), warmth, rain, here.climate);
  return {
    up,
    facing,
    above,
    latitude,
    warmth,
    rain,
    quick,
    biome: gameBiome(quick, here.wet[2]! > 0.5, summerDry(warmth, here.climate)),
    flat: here.flat,
    steep: here.steep,
    livable: here.livable,
    byWater: here.byWater,
    places: makeDo ? 0 : able.length,
    kind: makeDo ? 0 : able.filter((c) => spots[c]!.livable).length,
    wet: makeDo ? 0 : able.filter((c) => spots[c]!.byWater).length,
    makeDo,
    cells: Uint8Array.from(spots, (s) => (ok(s) ? 1 : 0) | (s.livable ? 2 : 0) | (s.byWater ? 4 : 0)),
  };
}

/** Its world as the gate there has it: its latitude and its biome the place's (its look by seed, as the environment picks one). */
export function placedEnvironment(env: Environment, placed: Placed): Environment {
  const out: Environment = { ...env, biome: placed.biome, day: { ...env.day, latitude: Math.round(placed.latitude * 10) / 10 } };
  delete out.variant;
  return out;
}
