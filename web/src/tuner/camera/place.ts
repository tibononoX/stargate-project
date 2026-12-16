// Where the gate stands on its planet (docs/TERRAIN_RULES.md section 0, docs/TERRAIN_PLAN.md phase 6; the owner's decision, 2026-12-09: "don't bend
// anything, just let the generation do its work and place the gate without altering the terrain"): the planet made, then its gate drawn among the places
// it can stand, and what it is there read off the place. Nothing of the land is changed for it. Pure.
import { rowOf } from './biomeKit.ts';
import type { KitNumbers } from './kit.ts';
import { gateSurvival, gateTemperature, seededRandom, survival, type Biome, type Environment, type StarSystem, type SurvivalProblem } from '@stargate/shared';
import { biomeAt, summerDry, type QuickBiome } from './biomes.ts';
import { pastNoon } from './climate.ts';
import { offFires, type LiveFire } from './fire.ts';
import { clearOfRiver } from './nearWater.ts';
import { bendsAt, bendsIn } from './riverBends.ts';
import { riverFrom, RIVERS_KEPT, wideFrom } from './valleys.ts';
import { CHANNELS, aside, faceWay, levelSize, LEVELS, mapAt, noise3, TILE, TILE_SIDE, TILE_WATER, tileOf, wayFace, WET, type GatePlace, type GlobeMap, type MapPlan, type V3 } from './globeMap.ts';
import { FLAT, flatAround, OWN, ownAbout, ownAt, steepAround } from './land.ts';
import { BY_SEA, bumped, fineOf, footed, formedBy, OWN_AT, rolled, shored } from './relief.ts';

/** Its own stream of draws (TERRAIN_RULES section 8). */
export const STREAM = 2030;
/** The steepest its region may be for its platform to sit on it, degrees. */
export const STEEPEST = 10;
/** How much likelier a place is where people could live unprotected (where the world has any: the builders chose kind places), and one by water. */
export const KIND = 4;
export const BY_WATER = 2;
/** On a world with one face for ever to its sun, so many times likelier where there is light: its sun no lower than `down` degrees under its horizon
 * (a dusk one still sees by: as the 2D game's, environment.ts lockedPlace, mostly its twilight or its day, now and then its night). */
export const LIGHT = { times: 4, down: 6 } as const;
/** A river the map shows, m³/s (the star system viewer draws them from there). */
export const RIVER = 1000;
/** How far aside its rivers are read by the gate, m along its map's face's two ways (riverBends.ts): its own land's noise there is always the same. */
const AT_GATE = bendsAt(OWN_AT);
/** So high over its sea at least, as it is drawn there, m. */
const DRY = 2;
/** So high over a lake by it at least, m. */
const OVER_WATER = 3;
/** Tries at a place drawn within its cell before its cell's middle. */
const TRIES = 8;
/**
 * Its own ground judged on the land as Play in 3D draws it under one's feet (the owner, 2026-12-10, a gate on a slope: "make it able to spawn only
 * on +/-2 degree slopes"): its finest level's, valleys and all (the first level alone missed them: 6.5° under the 3D world's gate, 19° on another
 * world). So many of that level's tiles made at most (some 50 to 140 ms each on the processor), so many a cell before another is drawn; places
 * tried round each, within so far (m).
 */
export const FINE = { tiles: 12, perCell: 3, tries: 160, within: 8000 } as const;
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
export function midOf(d: V3, radius: number, o: V3 = midShift(radius)): number {
  let sum = 0;
  for (let i = 0, k = radius / 80_000, a = 700; i < MIDS; i++, k *= 2.1, a *= 0.5) sum += a * (noise3(d[0] * k + o[0], d[1] * k + o[1], d[2] * k + o[2], 60 + i) - 0.5);
  return sum;
}
/**
 * Where in its noise its rolling land is read, by the planet's size (the owner, 2026-12-10: the gate "on max -/+1 degree slope"): drawn round the
 * gate, it is the same round every gate of a world, and on some it sloped a degree and more there wherever the gate was placed. So the first of
 * so many places in its noise where it slopes least under the gate (within 200 m, as `drawnOf` judges it); its noise's own place first. GLSL
 * `midAt` and system/surface.ts `midAt`: the same.
 */
const shifts = new Map<number, V3>();
export const MID_TRIES = 256;
export function midShift(radius: number): V3 {
  const kept = shifts.get(radius);
  if (kept) return kept;
  const UP: V3 = [0, 1, 0];
  const e = 200;
  const off = (x: number, z: number): V3 => {
    const l = Math.hypot(x / radius, 1, z / radius);
    return [x / radius / l, 1 / l, z / radius / l];
  };
  const [east, north] = [off(e, 0), off(0, e)];
  let best: { o: V3; tilt: number } | null = null;
  for (let t = 0; t < MID_TRIES; t++) {
    const o: V3 = [5.3 + 37.1 * t, 1.9 + 23.3 * t, 8.1 + 51.7 * t];
    const mid = midOf(UP, radius, o);
    const tilt = Math.hypot(midOf(east, radius, o) - mid, midOf(north, radius, o) - mid) / e;
    if (!best || tilt < best.tilt) best = { o, tilt };
    // (Under a twentieth of a degree: enough.)
    if (tilt < 0.0009) break;
  }
  shifts.set(radius, best!.o);
  return best!.o;
}
/** How cut its land is: its noise's size, m, where in it it is read, its salt (`ruggedOf`). */
export const CUT = { size: 350_000, at: 4.4, salt: 76 } as const;
/** How much its land the way d is cut into hills and valleys, 0 to 1, so high over its sea (globe.ts ruggedAt, GLSL `ruggedAt`). */
export function ruggedOf(d: V3, over: number, radius: number): number {
  const k = radius / CUT.size;
  return Math.min(1, smooth(0.42, 0.68, noise3(d[0] * k + CUT.at, d[1] * k + CUT.at, d[2] * k + CUT.at, CUT.salt)) + 0.5 * smooth(500, 2000, over));
}
/** The lattices its wide noises are read on: its rolling land's, each size its own, then how cut it is (`wideCells`). */
export const WIDE = MIDS + 1;
/**
 * Each wide lattice's whole cell at the way d and its place in it (GLSL u_wideCell and u_wideIn, as relief.ts cellsOf has the land's own relief's), 3 numbers
 * a lattice, into `cell` and `inside`: the graphics card reads both noises from there in small steps (globeGlsl.ts WIDE_GLSL), the same land to the float.
 */
export function wideCells(d: V3, radius: number, cell: Int32Array, inside: Float32Array): void {
  const o = midShift(radius);
  for (let i = 0, k = radius / 80_000; i < WIDE; i++, k *= 2.1)
    for (let j = 0; j < 3; j++) {
      const p = i < MIDS ? d[j]! * k + o[j]! : d[j]! * (radius / CUT.size) + CUT.at;
      const whole = Math.floor(p);
      cell[3 * i + j] = whole;
      inside[3 * i + j] = p - whole;
    }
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
  /** On a world with one face for ever to its sun, how far east of the place under it, degrees, -180 to 180 (environment.ts `day.locked`); else none. */
  locked: number | null;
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
  if (quick === 'sea') return 'beach';
  if (quick === 'sea ice') return 'ice';
  if (salt && (quick === 'meadows' || quick === 'steppe' || quick === 'desert')) return 'saltflat';
  if (dry && (quick === 'woods' || quick === 'meadows' || quick === 'evergreen forest')) return 'mediterranean';
  // (The rest by its row in the biomes' table, biomeKit.ts.)
  return rowOf(quick)!.game;
}

/** What a place is to the gate: its map there, whether it can stand there, how steep, whether kind, by water. */
export type Spot = { at: Float32Array; climate: Float32Array; wet: Float32Array; stands: boolean; flat: number; steep: number; livable: boolean; byWater: boolean; lit: boolean; belts: number; rugged: number };

/**
 * The gate placed on its planet: drawn on stream 2030 among the places it can stand (dry land as it is drawn, out of its lakes, its own ground under
 * land.ts `FLAT`, its region under `STEEPEST`), each as likely as its share of the planet, `KIND` times where people could live unprotected (the air, the warmth there, and the
 * dangers from its sky, `dangers`, none) where the world has any, `BY_WATER` times by a coast, a lake or a river, and on a world locked to its sun
 * `LIGHT` times where there is light; then a place within its cell, and
 * which way it faces, on the same stream. With no such place, the flattest dry land; with no land, its highest ground.
 */
export function placeGate(map: GlobeMap, env: Environment, seed: number, gravity: number, dangers: readonly SurvivalProblem[], drawn: Drawn, plan: MapPlan | null = null): Placed {
  const places = placesOf(map, env, gravity, dangers, drawn);
  return drawPlace(places, seed, plan ? finestOf(plan, map) : null);
}

/** The finest level's land, as Play in 3D stands on it (lod.ts at its finest): its tiles made as they are asked for, kept. */
export type Finest = {
  /** How many of its tiles have been made. */
  readonly made: number;
  /**
   * How steep it is round the way d (rise over run, the most all round within the gate's own ground, as land.ts `flatAround` judges it), or none where
   * water lies there (a lake, a river): read off the tile d's map way is in, made if it is not there yet.
   */
  tiltAt(d: V3): number | null;
  /** Whether the tile the way d's map way is in is made. */
  has(d: V3): boolean;
};

export function finestOf(plan: MapPlan, map: GlobeMap, level = LEVELS): Finest {
  const G = levelSize(level);
  const T = G / TILE;
  const radius = map.radiusKm * 1000;
  const kept = new Map<string, { land: Float32Array; water: Float32Array }>();
  const where = (d: V3) => {
    const [face, s, t] = wayFace(aside(d, map.radiusKm));
    const [x, y] = [s * G, t * G];
    const [i, j] = [Math.min(T - 1, Math.floor(x / TILE)), Math.min(T - 1, Math.floor(y / TILE))];
    return { face, x, y, i, j, id: `${face}:${i}:${j}` };
  };
  const tileAt = (w: ReturnType<typeof where>) => {
    let tile = kept.get(w.id);
    if (!tile) {
      const water = new Float32Array(TILE_WATER);
      tile = { land: tileOf(plan, map, { level, face: w.face, i: w.i, j: w.j }, water), water };
      kept.set(w.id, tile);
    }
    return tile;
  };
  // (A face's cell (i TILE - 1 + a) is the tile's a, its middle half a cell on: read between them as the graphics card does, in this tile and its
  // border, never the next tile's, so a place's ring is read off one tile.)
  const read = (w: ReturnType<typeof where>, x: number, y: number, values: Float32Array, per: number, k: number) => {
    const [u, v] = [Math.min(TILE_SIDE - 1.001, Math.max(0, x - w.i * TILE + 0.5)), Math.min(TILE_SIDE - 1.001, Math.max(0, y - w.j * TILE + 0.5))];
    const [a, b] = [Math.floor(u), Math.floor(v)];
    const [fu, fv] = [u - a, v - b];
    const h = (i: number, j: number) => values[(j * TILE_SIDE + i) * per + k]!;
    return (h(a, b) * (1 - fu) + h(a + 1, b) * fu) * (1 - fv) + (h(a, b + 1) * (1 - fu) + h(a + 1, b + 1) * fu) * fv;
  };
  const tangents = (d: V3): [V3, V3] => {
    const pole: V3 = Math.abs(d[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
    const a = norm([d[1] * pole[2] - d[2] * pole[1], d[2] * pole[0] - d[0] * pole[2], d[0] * pole[1] - d[1] * pole[0]]);
    return [a, norm([d[1] * a[2] - d[2] * a[1], d[2] * a[0] - d[0] * a[2], d[0] * a[1] - d[1] * a[0]])];
  };
  return {
    get made() {
      return kept.size;
    },
    has: (d) => kept.has(where(d).id),
    tiltAt(d) {
      const w = where(d);
      const tile = tileAt(w);
      const at = (q: V3) => {
        const [face, s, t] = wayFace(aside(q, map.radiusKm));
        // (A ring's place on another face than its middle's: too near a face's edge to be read off one tile; not stood on.)
        if (face !== w.face) return null;
        const [x, y] = [s * G, t * G];
        const ground = read(w, x, y, tile.land, 4, 0);
        const [surface, river] = [read(w, x, y, tile.water, WET, 0), read(w, x, y, tile.water, WET, 1)];
        return surface > ground - OVER_WATER || river > 0.02 ? null : ground;
      };
      const middle = at(d);
      if (middle === null) return null;
      // (Nor in a river's valley, whose hills rise from it as its own ground does not: nearWater.ts. Its nearest cell's rivers: so far off, as good as between.
      // Read aside by their bends as they are by the gate, whose place in its land's own noise is always the same: riverBends.ts, globe.ts waterBent.)
      const bend = bendsIn(w.x, w.y, G) / (((Math.PI / 2) * radius) / G);
      const [a, b] = [w.x - w.i * TILE + bend * AT_GATE[0], w.y - w.j * TILE + bend * AT_GATE[1]].map((v) => Math.min(TILE, Math.max(1, Math.round(v + 0.5)))) as [number, number];
      for (let block = 1; block <= RIVERS_KEPT; block++) {
        const c = (block * TILE_SIDE * TILE_SIDE + b * TILE_SIDE + a) * WET;
        if (!clearOfRiver(tile.water[c]!, ...wideFrom(tile.water[c + 1]!), riverFrom(tile.water[c + 3]!)[3])) return null;
      }
      const [e, n] = tangents(d);
      let most = 0;
      for (const r of OWN)
        for (let k = 0; k < 8; k++) {
          const [c, s] = [(Math.cos((k / 8) * 2 * Math.PI) * r) / radius, (Math.sin((k / 8) * 2 * Math.PI) * r) / radius];
          const h = at(norm([d[0] + e[0] * c + n[0] * s, d[1] + e[1] * c + n[1] * s, d[2] + e[2] * c + n[2] * s]));
          if (h === null) return null;
          most = Math.max(most, Math.abs(h - middle) / r);
        }
      return most;
    },
  };
}
const norm = (v: readonly number[]): V3 => {
  const l = Math.hypot(v[0]!, v[1]!, v[2]!);
  return [v[0]! / l, v[1]! / l, v[2]! / l];
};

/** Where on a planet its gate could stand: each cell's middle and what it is there, which it can stand on (`able`), how likely each is. */
export type Places = { kit: KitNumbers; size: number; ups: V3[]; spots: Spot[]; able: number[]; weights: number[]; makeDo: boolean; spot: (up: V3) => Spot; ok: (s: Spot) => boolean; tilt: number; radiusKm: number; sunward: V3 | null; fires: readonly LiveFire[] };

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
    // (Its hills by its climate: relief.ts FORMED.)
    const form = formedBy(at[1]!, at[2]!, climate[1]!);
    const relief = footed(ownAt(OWN_AT, belts, rugged, false, form), ownAbout(belts), form.foot);
    const stands = above + shored(above, drawn.mid, relief, ownAbout(belts)) + bumped(above) * fineOf(OWN_AT) > DRY && !(wet[0]! > above);
    // Its region's slope: its own relief, its map's and its rolling land's (the last two growing with the map's height near its sea's level: relief.ts `BY_SEA`).
    let tilt = drawn.tilt * rolled(above);
    const grows = 1 + (above < BY_SEA.rolls ? Math.abs(drawn.mid) / BY_SEA.rolls : 0) + (above < BY_SEA.hills ? Math.abs(relief) / BY_SEA.hills : 0);
    for (const k of [0, 1]) {
      const t = tangent(up, k);
      const there = read([up[0] + t[0] * E, up[1] + t[1] * E, up[2] + t[2] * E], near)[0]!;
      tilt += (grows * Math.abs(there - above)) / (E * radiusKm * 1000) / Math.SQRT2;
    }
    const [flat, steep] = [flatAround(belts, rugged, tilt), steepAround(belts, rugged, tilt)];
    const livable = dangers.length === 0 && survival(env, gravity, at[1]!).length === 0;
    // By water: its sea or a lake next to it (its surface read there over its ground's far under), or a river through it.
    const flow = 10 ** (mapAt(map.water, size, aside(up, radiusKm), near)[2] ?? 0) - 1;
    const byWater = wet[0]! > -1000 || flow >= RIVER;
    const lit = !map.sunward || up[0] * map.sunward[0] + up[1] * map.sunward[1] + up[2] * map.sunward[2] >= -Math.sin(LIGHT.down * RAD);
    return { at, climate, wet, stands, flat, steep, livable, byWater, lit, belts, rugged };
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
  const weights = able.map((c) => areas[c]! * (anyKind && spots[c]!.livable ? KIND : 1) * (spots[c]!.byWater ? BY_WATER : 1) * (spots[c]!.lit ? 1 : 1 / LIGHT.times));
  return { kit: map.kit, size, ups, spots, able, weights, makeDo, spot, ok, tilt: drawn.tilt, radiusKm, sunward: map.sunward, fires: map.fires };
}

/**
 * The gate's place drawn among them, on its seed's stream 2030 (`placeGate`). With its finest level (`finest`): its own ground judged there too,
 * places tried round one drawn in its cell, then in another cell, till one is within `FLAT` (none in `FINE.tiles` tiles: the gentlest found).
 */
export function drawPlace(places: Places, seed: number, finest: Finest | null = null): Placed {
  const { size, ups, spots, able, weights, makeDo, spot, ok, tilt, radiusKm, sunward } = places;
  const random = seededRandom(seed, STREAM);
  const total = weights.reduce((s, w) => s + w, 0);
  const drawCell = () => {
    let pick = random() * total;
    for (let k = 0; k < able.length; k++) if ((pick -= weights[k]!) < 0) return able[k]!;
    return able[able.length - 1]!;
  };
  let cell = drawCell();
  // (Never on a live volcano's lava, its ash or its hot springs, nor by them: fire.ts.)
  const cold = (d: V3) => offFires(places.fires, d, radiusKm * 1000);
  // A place within its cell where it can stand, as likely anywhere in it.
  const within = (c: number) => {
    const [f, j, i] = [Math.floor(c / (size * size)), Math.floor(c / size) % size, c % size];
    return faceWay(f, (i + random()) / size, (j + random()) / size);
  };
  let up = ups[cell]!;
  let here = spots[cell]!;
  for (let k = 0; k < TRIES; k++) {
    const d = within(cell);
    const s = spot(d);
    if (makeDo || (ok(s) && cold(d))) {
      [up, here] = [d, s];
      break;
    }
  }
  let flat = here.flat;
  if (finest && !makeDo) {
    // Its own ground on its finest level: places round one drawn in its cell (on the tile it is on), the first gentle enough; the gentlest kept.
    let best: { d: V3; s: Spot; flat: number } | null = null;
    const R = radiusKm * 1000;
    for (let round = 0; finest.made < FINE.tiles && !(best && best.flat <= FLAT); round++) {
      if (round > 0 && round % FINE.perCell === 0) cell = drawCell();
      const base = within(cell);
      // (Its tile made: the places tried round it are read off it.)
      finest.tiltAt(base);
      const pole: V3 = Math.abs(base[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
      const e = norm([base[1] * pole[2] - base[2] * pole[1], base[2] * pole[0] - base[0] * pole[2], base[0] * pole[1] - base[1] * pole[0]]);
      const north = norm([base[1] * e[2] - base[2] * e[1], base[2] * e[0] - base[0] * e[2], base[0] * e[1] - base[1] * e[0]]);
      for (let k = 0; k < FINE.tries; k++) {
        const [a, b] = [((2 * random() - 1) * FINE.within) / R, ((2 * random() - 1) * FINE.within) / R];
        const d = norm([base[0] + e[0] * a + north[0] * b, base[1] + e[1] * a + north[1] * b, base[2] + e[2] * a + north[2] * b]);
        // (Only on a tile made already: round one place, its own.)
        if (!finest.has(d)) continue;
        const s = spot(d);
        if (!ok(s) || !cold(d)) continue;
        const fine = finest.tiltAt(d);
        if (fine === null) continue;
        const steep = flatAround(s.belts, s.rugged, tilt + fine);
        if (!best || steep < best.flat) best = { d, s, flat: steep };
        if (steep <= FLAT) break;
      }
    }
    if (best) [up, here, flat] = [best.d, best.s, best.flat];
  }
  return placedFrom(places, up, here, flat, random() * 2 * Math.PI);
}
/**
 * A place asked for (its way on the map: where a ship comes down on another planet, docs/real-sky-plan/10 phase 8), told as a gate's place is: what it is
 * there, facing so (radians). Whatever its ground: one comes down where one flies.
 */
export function placeAt(map: GlobeMap, env: Environment, gravity: number, dangers: readonly SurvivalProblem[], drawn: Drawn, way: V3, facing = 0): Placed {
  const places = placesOf(map, env, gravity, dangers, drawn);
  const l = Math.hypot(...way);
  const up = way.map((c) => c / l) as unknown as V3;
  const here = places.spot(up);
  return placedFrom(places, up, here, here.flat, facing);
}
function placedFrom(places: Places, up: V3, here: Spot, flat: number, facing: number): Placed {
  const { spots, able, makeDo, ok, sunward } = places;
  const latitude = Math.asin(Math.max(-1, Math.min(1, up[1]))) / RAD;
  const [above, warmth, rain] = [here.at[0]!, here.at[1]!, here.at[2]!];
  const quick = biomeAt(Math.max(1, above), warmth, rain, here.climate, here.at[3] ?? 0, places.kit);
  return {
    up,
    facing,
    above,
    latitude,
    locked: sunward ? pastNoon(up, sunward) : null,
    warmth,
    rain,
    quick,
    // (A world locked to its sun has no dry summers: its dry edge is its sun's, climate.ts `LOCKED`.)
    biome: gameBiome(quick, here.wet[2]! > 0.5, !sunward && summerDry(warmth, here.climate)),
    flat,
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

/** Its world as the gate there has it: its latitude and its biome the place's (its look by seed, as the environment picks one); on a world locked to
 * its sun, where that stands over it for good. */
export function placedEnvironment(env: Environment, placed: Placed): Environment {
  const still = placed.locked === null ? {} : { locked: Math.round(placed.locked * 10) / 10 };
  const out: Environment = { ...env, biome: placed.biome, day: { ...env.day, latitude: Math.round(placed.latitude * 10) / 10, ...still } };
  delete out.variant;
  return out;
}
