// The forest world as a whole planet, at its real size (the owner's request, 2026-12-09: the free camera out into space and back, without a cut): how the trial's flat land
// lies on the sphere, where the flying eye is on it, its seas, climates and mountains, its air. In metres; the planet's own directions are the land's at the gate (x right,
// y up, z towards the viewer), its middle straight under the gate. Its land is its map's (globeMap.ts: its plates, seas and climates from its own data), the gate
// placed on it among the places it can stand (place.ts); over its map, the trial's own hills. What the shaders do of it is globeGlsl.ts's. Pure.
import { season, worldKit } from './cover.ts';
import { starSystem, type Environment } from '@stargate/shared';
import { edgeOf } from './climate.ts';
import { coversHeld } from './coverMap.ts';
import { boundsHeld, boundsOf } from './quadtree.ts';
import { aside, CHANNELS, globePlan, LEVELS, levelSize, mapAt, offMap, onMap, toMap, wayFace, type GlobeMap, type TileKey } from './globeMap.ts';
import { LEAF } from './quadtree.ts';
import { levelOf } from './terrain.ts';
import { Lod, REACH } from './lod.ts';
import { NO_WATER_HERE, RIVERS_AT, type WaterHere } from './nearWater.ts';
import { bendsAt, bendsIn, bent } from './riverBends.ts';
import { MapClient } from './mapClient.ts';
import { fireOn } from './fire.ts';
import { climates, farHeight, fires, groundAt, heightAt, here, landOf, planetLand, points, seaAt } from './land.ts';
import { lookPoint } from './look.ts';
import { OWN_AT, pointOf, ringOf, shapeFrom } from './relief.ts';
import { dangersOf, drawnOf, midOf, MIDS, placedEnvironment, placeGate, ridgesOf, ruggedOf, type Placed } from './place.ts';
import { ASKED, BODY, GATED, LAND, SEED, SEEDED, SYSTEM_SEED, WHICH, apart, keepWorld, onWorld, placeWorld, setWorld, worldOf, type Kept, type WorldAsked } from './planet.ts';
import { worldMap } from './worldMap.ts';

export type V3 = readonly [number, number, number];
/** Its radius, m, where the gate stands; another world's once it is placed (planet.ts setWorld). */
export let RADIUS = BODY.radiusKm * 1000;
/** The land made piece by piece (trees, grass) goes so far from the gate, m: further off, only its shape and its colours. */
export const MADE = 200_000;
/** This far from the gate its far land is coloured as the woods and meadows round it, m; wholly by the planet's climates from there (its heights are the planet's everywhere). */
/** (Beyond where its land is made piece by piece.) */
export const HOME = [MADE + 10_000, MADE + 200_000] as const;

const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const unit = (v: V3): V3 => {
  const n = Math.hypot(...v) || 1;
  return [v[0] / n, v[1] / n, v[2] / n];
};
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
/** `v` turned as little as takes the way `a` to the way `b` (a unit long each, never opposite). */
export function carried(v: V3, a: V3, b: V3): V3 {
  const k = (dot(a, v) + dot(b, v)) / Math.max(1e-9, 1 + dot(a, b));
  const back = 2 * dot(a, v);
  return [v[0] - (a[0] + b[0]) * k + b[0] * back, v[1] - (a[1] + b[1]) * k + b[1] * back, v[2] - (a[2] + b[2]) * k + b[2] * back];
}
export const UP: V3 = [0, 1, 0];
/** Never quite the other side of the world, where every way leads back to the gate. */
const OTHER_SIDE = -1 + 1e-9;

/**
 * Where the trial's flat land is centred (docs/PLANET_TERRAIN_PLAN.md phase 6, a chart that moves): its axes there, the gate's land's frame, by
 * columns (its x, its up, its z): the gate's own while one is near it (`atGate`), elsewhere where one went, carried along (`recentre`). Its x, z
 * are always as far from there and the same way round as the places are on the planet; its y the height over the gate's ground.
 */
export const origin = { turn: [1, 0, 0, 0, 1, 0, 0, 0, 1], at: UP, atGate: true, unrolled: [0, 0] as [number, number] };
/** Whether the gate is here: the chart its own, on the world it stands on (none on another planet: docs/real-sky-plan/10 phase 8). */
export const gateHere = () => GATED && origin.atGate;
/** From the gate's land's frame to the chart's at its origin, and back. */
const toOrigin = (v: V3): V3 => {
  const m = origin.turn;
  return [m[0]! * v[0] + m[1]! * v[1] + m[2]! * v[2], m[3]! * v[0] + m[4]! * v[1] + m[5]! * v[2], m[6]! * v[0] + m[7]! * v[1] + m[8]! * v[2]];
};
const fromOrigin = (v: V3): V3 => {
  const m = origin.turn;
  return [m[0]! * v[0] + m[3]! * v[1] + m[6]! * v[2], m[1]! * v[0] + m[4]! * v[1] + m[7]! * v[2], m[2]! * v[0] + m[5]! * v[1] + m[8]! * v[2]];
};
/** A place of the flat land, as the way to it from the planet's middle: as far from its origin, the same way round. */
export function wayTo(x: number, z: number): V3 {
  const off = Math.hypot(x, z);
  if (off < 1e-6) return origin.at;
  const a = off / RADIUS;
  const d: V3 = [(x / off) * Math.sin(a), Math.cos(a), (z / off) * Math.sin(a)];
  return origin.atGate ? d : fromOrigin(d);
}
/** And back. */
export function flatAt(way: V3): { x: number; z: number } {
  const d = origin.atGate ? way : toOrigin(way);
  const flat = Math.hypot(d[0], d[2]);
  if (flat < 1e-12) return { x: 0, z: 0 };
  const off = RADIUS * Math.atan2(flat, d[1]);
  return { x: (d[0] / flat) * off, z: (d[2] / flat) * off };
}
/** The land's right, up and back over there, as the planet has them: the chart's at its origin, carried straight to it. By columns. */
export function frameAt(way: V3): V3[] {
  if (origin.atGate) return [[1, 0, 0] as V3, UP, [0, 0, 1] as V3].map((v) => carried(v, UP, way));
  return [[1, 0, 0] as V3, UP, [0, 0, 1] as V3].map((v) => fromOrigin(carried(v, UP, toOrigin(way))));
}

/** A flying eye: the way to it from the planet's middle, how high over the gate's ground (m), which way it looks, as the land lies there (`frameAt`): round and down, radians. */
export type Flyer = { up: V3; y: number; yaw: number; pitch: number };
export const flyerAt = (e: { x: number; y: number; z: number; yaw: number; pitch: number }): Flyer => ({ up: wayTo(e.x, e.z), y: e.y, yaw: e.yaw, pitch: e.pitch });
const lookOf = (yaw: number, pitch: number): V3 => [-Math.sin(yaw) * Math.cos(pitch), -Math.sin(pitch), -Math.cos(yaw) * Math.cos(pitch)];
const into = (f: readonly V3[], v: V3): V3 => [0, 1, 2].map((i) => f[0]![i]! * v[0] + f[1]![i]! * v[1] + f[2]![i]! * v[2]) as unknown as V3;
export const outOf = (f: readonly V3[], v: V3): V3 => [dot(f[0]!, v), dot(f[1]!, v), dot(f[2]!, v)];
/** From here up, going on, it keeps looking the same way among the stars, not at the same height over the ground: m, from and wholly. */
const SPACE = [200_000, 2_000_000] as const;

/** The eye gone so far (m: right, up, back, as the land lies under it), straight. */
export function flown(f: Flyer, by: V3): Flyer {
  const frame = frameAt(f.up);
  const go = into(frame, by);
  const at = f.up.map((c, i) => c * (RADIUS + f.y) + go[i]!) as unknown as V3;
  const far = Math.hypot(...at);
  let up = unit(at);
  if (up[1] < OTHER_SIDE) up = unit([1e-3, up[1], 0]);
  // (As its own way ahead goes round the world with it; among the stars it doesn't.)
  const look = into(frame, lookOf(f.yaw, f.pitch));
  const round = carried(look, f.up, up);
  const k = smooth(SPACE[0], SPACE[1], f.y);
  const ahead = outOf(frameAt(up), unit(round.map((c, i) => c + (look[i]! - c) * k) as unknown as V3));
  const pitch = Math.min(LOOKS, Math.max(-LOOKS, -Math.asin(Math.min(1, Math.max(-1, ahead[1])))));
  return { up, y: far - RADIUS, yaw: Math.hypot(ahead[0], ahead[2]) < 1e-3 ? f.yaw : Math.atan2(-ahead[0], -ahead[2]), pitch };
}
/** As far up and down as it looks, radians. */
export const LOOKS = 1.55;

/** How much of the planet's own drawing one sees from so high over the ground, 0 to 1: near it, the trial's as it was. */
export const spaceAt = (high: number) => smooth(500, 4500, high);
/** How far one sees from so high, to a level horizon, m. */
export const horizonAt = (high: number) => Math.sqrt(Math.max(0, high) * (2 * RADIUS + high));

// ------------------------------------------------------------------------------------------ its land

const hash3 = (x: number, y: number, z: number, n: number) => {
  let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(z, 2246822519) ^ Math.imul(n, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
/** Soft noise in space, 0 to 1 (globeGlsl.ts `same3`). */
export function noise3(x: number, y: number, z: number, n: number): number {
  const [ix, iy, iz] = [Math.floor(x), Math.floor(y), Math.floor(z)];
  const ease = (t: number) => t * t * (3 - 2 * t);
  const [u, v, w] = [ease(x - ix), ease(y - iy), ease(z - iz)];
  let sum = 0;
  for (let c = 0; c < 8; c++) sum += hash3(ix + (c & 1), iy + ((c >> 1) & 1), iz + (c >> 2), n) * (c & 1 ? u : 1 - u) * (c & 2 ? v : 1 - v) * (c & 4 ? w : 1 - w);
  return sum;
}
/** How much a place so far from the gate is coloured as the woods and meadows round it, 1 to 0. */
export const homeAt = (off: number) => 1 - smooth(HOME[0], HOME[1], off);

/**
 * The planet as a whole: its map (globeMap.ts) and where its gate stands on it (`place`: drawn among the places it can stand, place.ts), `turn`: from
 * the gate's land's ways to the map's (by columns); its sea, m over (under) the gate's ground; its axis as the gate's land has it: the pole that is up
 * over it, behind who looks at the gate when it faces as the 2D view does; its ranges' crests in shares of the trial's (place.ts ridgesOf); the gate's
 * own climate (`here`: its summer's warmth at its ground, °C, its rain, m a year, how fast its air cools with height, °C a m); its map's levels of
 * detail round where one is (`lod`: lod.ts). Made in a worker (`planetReady`), or here the first time it is asked for. Its world (planet.ts ENV)
 * becomes its gate's place's.
 */
export type Planet = { map: GlobeMap; place: Placed; turn: number[]; sea: number; axis: V3; ridges: number; here: number[]; lod: Lod };
/** What its climate's latitudes are counted from, in the gate's frame: its pole; on a world locked to its sun, the place under that. */
const poleOf = ({ map, turn: t }: Pick<Planet, 'map' | 'turn'>): V3 => {
  const [x, y, z] = map.sunward ?? [0, 1, 0];
  return [t[0]! * x + t[1]! * y + t[2]! * z, t[3]! * x + t[4]! * y + t[5]! * z, t[6]! * x + t[7]! * y + t[8]! * z];
};
/** The gate's own climate before the planet says (`Planet.here`): a 2D forest's. */
export const HERE: number[] = [20, 1.2, 0.0065, 0.54, 10, 0.14, 0.06];
let made: Planet | null = null;
/** Its planet of its map and where one is placed on it, a world's (`seeded`: its own, as the game has it), and its world there (place.ts): none of the page's touched. */
function planetOf(map: GlobeMap, place: Placed, seeded: Environment, levels = true): { planet: Planet; env: Environment } {
  const turn = toMap(place, place.latitude);
  const s = place.latitude < 0 ? -1 : 1;
  const env = placedEnvironment(seeded, place);
  return { planet: { map, place, turn, sea: 0, axis: [s * turn[1]!, s * turn[4]!, s * turn[7]!], ridges: ridgesOf(map), here: [...HERE], lod: new Lod(map, levels, { reach: REACH }) }, env };
}
/** The page's own: its world placed as it is (planet.ts ENV). */
function planetFrom(map: GlobeMap, place: Placed, levels = true): Planet {
  const { planet, env } = planetOf(map, place, SEEDED, levels);
  placeWorld(env);
  return planet;
}
/** The way of the map under a place of the flat land (as its map has it: read aside). */
export function mapWayAt(x: number, z: number): V3 {
  const p = planet();
  return aside(onMap(p.turn, wayTo(x, z)), p.map.radiusKm);
}
/** The world's gravity at its ground, in Earth's (shared bodies.ts: by its size and its make), worked out once. */
let gravity: number | null = null;
export const gravityHere = (): number => (gravity ??= starSystem(SEEDED, SEED).planet.gravity);
export function planet(): Planet {
  if (made) return made;
  // (Here, on the page: the tests, or whatever asks before `planetReady` has it. Another planet: as its worker makes it, docs/real-sky-plan/10 phase 8.)
  if (!GATED) {
    const { map, placed } = worldMap(SYSTEM_SEED, {}, { body: WHICH!, at: LAND });
    made = planetFrom(map, placed);
    settle(made);
    return made;
  }
  const system = starSystem(SEEDED, SEED);
  const { map, plan } = globePlan(SEEDED, SEED, BODY, system.star.age);
  made = planetFrom(map, placeGate(map, SEEDED, SEED, system.planet.gravity, dangersOf(SEEDED, system), drawnOf(map), plan));
  settle(made);
  return made;
}
let readying: Promise<Planet> | null = null;
/** Its map's worker's client (its tiles still come by it); which world this is, counted as they are placed (planet.ts setWorld): one still coming for a world left is dropped. */
let client: MapClient | null = null;
let placings = 0;
/** So far round the gate its land is all there before it is shown, m. */
const FIRST = 3000;
/** The places of its map its land is to be there at first: where its gate stands, or where one comes down, and six round it. */
const aroundGate = (p: Planet): V3[] => {
  const a = FIRST / (p.map.radiusKm * 1000);
  return [UP, ...[0, 1, 2, 3, 4, 5].map((k): V3 => [Math.sin(a) * Math.cos(k), Math.cos(a), Math.sin(a) * Math.sin(k)])].map((d) => aside(onMap(p.turn, d), p.map.radiusKm));
};
/**
 * The planet made in a worker (mapWorker.ts): its first level, then its finer ones round the gate, and once the land there is all there, its sea
 * under the gate's ground as they have it. Then, as one goes, the tiles round there (`follow`). Without `levels`, its first level alone (to compare).
 */
export function planetReady(levels = true): Promise<Planet> {
  if (made) return Promise.resolve(made);
  return (readying ??= (async () => {
    const placing = placings;
    const own = (client = new MapClient(SYSTEM_SEED, {}, GATED ? null : { body: WHICH!, at: LAND }));
    const { map, placed } = await own.ready;
    // (Another world placed in this one's stead meanwhile: this one's never made the page's.)
    if (placing !== placings) return new Promise<Planet>(() => {});
    const p = planetFrom(map, placed, levels);
    made = p;
    const around = aroundGate(p);
    const begin = { start: () => {} };
    const shown = new Promise<void>((resolve) => (begin.start = resolve));
    // (Before it is shown, a tile is there at once: nothing to fade from.)
    let early = true;
    own.onTile = (key: TileKey, data: Float32Array, water: Float32Array) => {
      p.lod.add(key, data, early ? -Infinity : performance.now(), water);
      p.lod.tick(performance.now());
      if (early && around.every((q) => p.lod.ready(q))) begin.start();
    };
    p.lod.onWant = (keys) => own.want(keys);
    p.lod.follow(around[0]!, 0, performance.now());
    if (around.every((q) => p.lod.ready(q))) begin.start();
    await shown;
    early = false;
    settle(p);
    return p;
  })());
}
/** The world's highest land as its map has it, m over its sea; 0 till its bounds are there (quadtree.ts, from its map's worker). */
export const highestLand = (): number => (made && boundsHeld(made.map) ? Math.max(0, boundsOf(made.map).highest) : 0);
/** Where one is now (the flat land's place under them, how high over the ground, m): its finer levels round there. */
export function follow(x: number, z: number, high: number, now: number, levels = 1, fromEye = false): void {
  if (!made) return;
  // (How far its finer levels reach, as set: detail.ts `levels`.)
  if (made.lod.levels) made.lod.setReach(levels);
  // (From the eye itself, where it is over the ground: the planet terrain's pieces are chosen so, lod.ts follow.)
  const way = mapWayAt(x, z);
  const lift = fromEye ? (RADIUS + Math.max(0, high)) / RADIUS : 1;
  made.lod.follow([way[0] * lift, way[1] * lift, way[2] * lift], high, now, fromEye);
}
/** Whether the land at a place of the flat land is all there: what is made there now will not change (none of the gate's own is from the map). */
export function landReady(x: number, z: number): boolean {
  return !made || made.lod.ready(mapWayAt(x, z));
}
/**
 * The ground's height there now, where it has moved from under someone who stands at `y`: his land still comes (a page opened there, a fast flight landed), and
 * from its first level to its last it moves by up to hundreds of metres. Null where it has not, or is all there: it never moves again. He is stood on it
 * anew (CameraTrial.tsx): lifted by it, his body was left in it to the thighs; gone from under him, he fell to it (2026-12-12).
 */
export function movedUnder(x: number, z: number, y: number): number | null {
  if (landReady(x, z)) return null;
  const ground = groundAt(x, z);
  return Math.abs(ground - y) > 0.02 ? ground : null;
}
const WATER_AT = new Float32Array(CHANNELS);
/** Its sea under the gate's ground, as high as the map has the gate over it; the land told what it is. */
function settle(p: Planet) {
  const m = mapHere(UP);
  const [belts, rugged] = [m[3]! * p.ridges, ruggedAt(UP, m[0]!)];
  // Its sea under the gate's ground: the gate stands where its land is, as it is drawn there (its map, its rolling land, its own hills), nothing made for it.
  // (Its hills by its climate there: relief.ts FORMED.)
  const year = yearOf(p, UP, m);
  // (As its land is worked out anywhere, by its own water too: land.ts landOf, nearWater.ts.)
  const ground = landOf({ over: m[0]!, high: m[0]!, mid: midAt(UP), belts, rugged, q: OWN_AT, gate: 0, shape: shapeAt(UP, m[0]!, (w) => mapHere(w)[0]!), water: waterHere(p, UP), ...year });
  p.sea = -ground;
  // Its own climate: its map's there, as cool as its ground stands over the map's height; its summer by its seasons' swing there, its dry edge by its
  // warmth and its rain's season (climate.ts).
  p.here = climateAt(p, UP, 0);
  const lapse = p.here[2]!;
  Object.assign(points, {
    at: (x: number, z: number) => lookPoint(wayTo(x, z), RADIUS),
    chart: flatAt,
    radius: RADIUS,
    fromMap: (q: V3) => offMap(p.turn, q),
    // (The map's pole, the gate's frame: its north there along the chart's axes, as the far land has it, glTrial.ts sunnyOf. On a world locked to its
    // sun, the way to that, as its south has the equator's: its sunny slopes face it, most where it is low, none under it nor in its night.)
    north: (x: number, z: number): [[number, number], number] => {
      const d = wayTo(x, z);
      const pole = poleOf(p);
      const lat = dot(pole, d);
      const t: V3 = [pole[0] - d[0] * lat, pole[1] - d[1] * lat, pole[2] - d[2] * lat];
      const [right, , back] = frameAt(d);
      const [nx, nz] = [dot(t, right!), dot(t, back!)];
      const n = Math.hypot(nx, nz) || 1;
      return [[nx / n, nz / n], p.map.sunward ? -Math.sqrt(Math.max(0, 1 - lat * lat)) * smooth(-0.1, 0.05, lat) : lat];
    },
  });
  // (What the world can have, as its land's chain reads it: kit.ts.)
  Object.assign(worldKit, p.map.kit);
  // (Its live volcanoes, in the gate's land's frame: fire.ts.)
  fires.all = p.map.fires.map((v) => fireOn(v, RADIUS, (d) => offMap(p.turn, d), pointOf));
  climates.at = (x, z, y) => {
    const c = climateAt(p, wayTo(x, z), y);
    return { summer: c[0]!, rain: c[1]!, lapse: c[2]!, edge: c[3]!, half: c[4]!, term: c[5]!, driest: c[6]! };
  };
  planetLand(
    (x, z) => {
      const d = wayTo(x, z);
      const m = mapHere(d);
      return { water: waterHere(p, d), over: m[0]! + p.sea, high: m[0]!, mid: midAt(d), belts: m[3]! * p.ridges, rugged: ruggedAt(d, m[0]!), q: pointOf(d, RADIUS), gate: gateOff(d), shape: shapeAt(d, m[0]!, (w) => mapHere(w)[0]!), ...yearOf(p, d, m) };
    },
    p.sea,
    { summer: p.here[0]!, rain: p.here[1]!, lapse, edge: p.here[3]!, half: p.here[4]!, term: p.here[5]!, driest: p.here[6]! },
    {
      toMap: (x, z) => onMap(p.turn, wayTo(x, z)),
      // (Its finest level, read as the planet terrain's finest pieces read it: terrain.ts mapCellOf, lod.ts whole.)
      at: (q) => {
        const a = aside(q, p.map.radiusKm);
        const [face, s, t] = wayFace(a);
        const size = levelSize(LEVELS);
        const finest = levelOf(LEAF, p.lod.levels ? LEVELS : 0);
        const m = p.lod.whole(face, s * size - 0.5, t * size - 0.5, finest, a);
        // (Whole only if it and all its ring were read at the finest level: each read says its own level.)
        let whole = p.lod.wholeLevel >= finest;
        const d = offMap(p.turn, q);
        // (Its map round it read as its own: the finest level, whole.)
        const ring = (w: V3) => {
          const b = aside(onMap(p.turn, w), p.map.radiusKm);
          const [f_, s_, t_] = wayFace(b);
          const v = p.lod.whole(f_, s_ * size - 0.5, t_ * size - 0.5, finest, b)[0]!;
          whole &&= p.lod.wholeLevel >= finest;
          return v;
        };
        const shape = shapeAt(d, m[0]!, ring);
        const water = waterBent(p, face, s, t, finest, pointOf(d, RADIUS));
        return { water, over: m[0]! + p.sea, high: m[0]!, mid: midAt(d), belts: m[3]! * p.ridges, rugged: ruggedAt(d, m[0]!), q: pointOf(d, RADIUS), gate: gateOff(d), shape, whole, ...yearOf(p, d, m) };
      },
      version: () => p.lod.version,
    },
    p.map.craters,
    // (Its map's own word of it; a world without water: as ever, none of its land drawn lower than its level.)
    (x, z) => p.map.kit.noWater > 0.5 || p.lod.at(aside(mapWayAt(x, z), p.map.radiusKm), WATER_AT, true)[0]! > -0.5,
  );
}
/**
 * The chart moved to the place (x, z) of it, its axes carried there (`origin`); or back to the gate, as its own. What was where on the old chart is
 * where `carry` puts it on the new one, a heading (radians from x towards z) turned by `turn` there: nothing on the planet moves.
 */
export function recentre(to: { x: number; z: number } | 'gate'): { carry: (x: number, z: number) => { x: number; z: number; turn: number }; by: { x: number; z: number } } {
  const was = { turn: [...origin.turn], at: origin.at, atGate: origin.atGate, unrolled: origin.unrolled };
  // (Its new middle on the old chart.)
  const by = to === 'gate' ? flatAt(UP) : to;
  const oldWay = wayTo;
  const ways = (x: number, z: number) => {
    const d = oldWay(x, z);
    const f = frameAt(d);
    return { d, x: f[0]! };
  };
  // (The old chart's way and right there, worked out before it moves.)
  const before = (x: number, z: number) => ways(x, z);
  if (to === 'gate') Object.assign(origin, { turn: [1, 0, 0, 0, 1, 0, 0, 0, 1], at: UP, atGate: true, unrolled: [0, 0] });
  else {
    const o = wayTo(to.x, to.z);
    const [ex, , ez] = frameAt(o);
    // (How far it has gone along its own axes since the gate's: what goes by the chart's x and z goes on from there, glTrial.ts u_unrolled.)
    Object.assign(origin, { turn: [...ex!, ...o, ...ez!], at: o, atGate: false, unrolled: [origin.unrolled[0] + to.x, origin.unrolled[1] + to.z] });
  }
  const now = { ...origin, turn: [...origin.turn] };
  // (What grows round one by its own climate there: docs/PLANET_TERRAIN_PLAN.md phase 6.)
  if (made) {
    made.here = climateAt(made, origin.at, origin.atGate ? 0 : heightAt(0, 0));
    Object.assign(here, { summer: made.here[0], rain: made.here[1], lapse: made.here[2], edge: made.here[3], half: made.here[4], term: made.here[5], driest: made.here[6] });
  }
  return {
    by,
    carry(x, z) {
      Object.assign(origin, was, { turn: [...was.turn] });
      const { d, x: right } = before(x, z);
      Object.assign(origin, now, { turn: [...now.turn] });
      const p = flatAt(d);
      const [ex, , ez] = frameAt(d);
      return { ...p, turn: Math.atan2(dot(right, ez!), dot(right, ex!)) };
    },
  };
}
/**
 * The climate where the chart is centred (its land's own, the gate's near it): what grows round one and how the near land looks (land.ts here,
 * globeGlsl.ts u_here), as its map has it at the way d (the gate's frame) whose ground stands y over the gate's: its summer's warmth at the gate's
 * ground's height, its rain, how fast its air cools, its dry edge (climate.ts edgeOf).
 */
function climateAt(p: Planet, d: V3, y: number): Planet['here'] {
  const m = mapHere(d);
  const lapse = p.map.land.lapse / 1000;
  const k = mapAt(p.map.climate, p.map.size, aside(onMap(p.turn, d), p.map.radiusKm));
  // (Its ground over its sea, m; as cool as it stands over the map's height there.)
  const warm = m[1]! - lapse * (y - p.sea - m[0]!);
  return [warm + k[0]! + lapse * y, m[2]!, lapse, edgeOf(warm, k[1]!), k[0]!, k[1]!, k[2]!];
}
/**
 * Its year's mean and its summer at its map's height the way d (the gate's frame), °C, its rain, m a year, what its rain's season adds to its dry edge;
 * its map's numbers there m (relief.ts frostAt, formedBy; GLSL landAt: the same).
 */
const yearOf = (p: Planet, d: V3, m: Float32Array) => {
  const k = mapAt(p.map.climate, p.map.size, aside(onMap(p.turn, d), p.map.radiusKm));
  return { mean: m[1]!, summer: m[1]! + k[0]!, rain: m[2]!, term: k[1]! };
};
/** Its water's numbers at a place of its map (lod.ts waterWhole), its rivers read a little aside: their bends (riverBends.ts; GLSL landAt: the same). */
function waterBent(p: Planet, face: number, s: number, t: number, level: number, q: V3): WaterHere {
  const size = levelSize(LEVELS);
  const own = p.lod.waterWhole(face, s * size - 0.5, t * size - 0.5, level);
  // (None near enough for its bends to bring one: valleys.ts RIVERS_FELT.)
  if (own === NO_WATER_HERE || !RIVERS_AT.some((r) => own[r + 1]! > 0)) return own;
  const by = bendsAt(q);
  const k = bendsIn(s * size, t * size, size) / (((Math.PI / 2) * RADIUS) / size);
  return bent(own, p.lod.waterWhole(face, s * size - 0.5 + k * by[0], t * size - 0.5 + k * by[1], level));
}
/** Its water's numbers the way d (the gate's frame), its finest level's there (nearWater.ts). */
const waterHere = (p: Planet, d: V3) => {
  const [face, s, t] = wayFace(aside(onMap(p.turn, d), p.map.radiusKm));
  return waterBent(p, face, s, t, LEVELS, pointOf(d, RADIUS));
};
/** Where the way d (the gate's frame) lies among its map's land round it (relief.ts shapeFrom), its map's height there h, read round it by `read`. */
const shapeAt = (d: V3, h: number, read: (w: V3) => number) => shapeFrom(h, ringOf(d, RADIUS).map(read));
/** How far the way d (the gate's frame) is from the gate, m on the planet. */
export const gateOff = (d: V3) => RADIUS * Math.atan2(Math.hypot(d[0], d[2]), d[1]);
/** The planet, if it has been worked out already (the event horizon's tool never needs it). */
export const planetMade = () => made;

/** Its rolling uplands and lowlands over some tens of km, m (as GLSL `midAt`), less of them near its sea's level (relief.ts `shored`). */
export { MIDS };
export const midAt = (d: V3) => midOf(d, RADIUS);
/** How much the land the way d is cut into hills and valleys, 0 to 1 (globeGlsl.ts ruggedAt): here and there, and the higher it stands over its sea, the more. */
export const ruggedAt = (d: V3, over: number) => ruggedOf(d, over, RADIUS);
/** The map's numbers the way d (the gate's land's way): its height over its sea, m, its warmth, °C, its rain, m a year, how mountainous it is, 0 to 1. */
export function mapHere(d: V3): Float32Array {
  const p = planet();
  return p.lod.at(aside(onMap(p.turn, d), p.map.radiusKm));
}

/** The planet's ground, m: its map's, its hills and ranges, down to its sea. */
export function globeHeight(x: number, z: number): number {
  const h = farHeight(x, z);
  return Math.max(seaAt(x, z, h), h);
}

const DEG = Math.PI / 180;
/** The map's way at a latitude and longitude, degrees (its pole is its y, globeMap.ts viewAt): docs/LAND_UP_CLOSE_PLAN.md phase 0, `?at=`. */
export const mapWayOf = (latitude: number, longitude: number): V3 => [Math.cos(latitude * DEG) * Math.cos(longitude * DEG), Math.sin(latitude * DEG), Math.cos(latitude * DEG) * Math.sin(longitude * DEG)];
/** And back: a place of the flat land's latitude and longitude, degrees. */
export function latLonAt(x: number, z: number): { latitude: number; longitude: number } {
  const q = onMap(planet().turn, wayTo(x, z));
  return { latitude: Math.asin(Math.max(-1, Math.min(1, q[1]))) / DEG, longitude: Math.atan2(q[2], q[0]) / DEG };
}
/** Where a latitude and longitude is on the chart as it is now. */
export const chartOfLatLon = (latitude: number, longitude: number) => flatAt(offMap(planet().turn, mapWayOf(latitude, longitude)));

/**
 * Another world of the system made ahead in this page, unseen (docs/ONE_SYSTEM_PLAN.md phase 2), where a page of its own was made before: its map by a
 * worker of its own, its planet of it, its finer levels round where one comes to it as they come (`aim`); none of the page's own world touched, till it
 * is placed in its stead (`takeAhead`).
 */
export type Ahead = {
  readonly asked: WorldAsked;
  /** Its planet, once its first level is there; null till then. */
  made(): Planet | null;
  /**
   * Its planet made, its covers kept from its worker (coverMap.ts: the forest's, as the scene is made again over it), and its land round its gate all there,
   * which its heights are from (`settle`: levelled on its first level alone, its gate stood 246 m under its ground); without workers, those made when asked for.
   */
  ready(): boolean;
  readonly planet: Promise<Planet>;
  /** Where one is now over it: the way on its map under them (x and z its equator, y its north pole), how high over its ground, m. */
  aim(way: V3, high: number): void;
  /** Seen from now on: its tiles come in softly, as the page's own do. */
  show(): void;
  /** What it has made so far: since when it was asked for, in how long its planet's first level (ms), its tiles held. */
  progress(): { since: number; planetIn: number | null; tiles: number };
  /** Given up (the ship turned away from it): its worker kept for the next. */
  stop(): void;
};
/** What placing it takes: its map's client, its world there. */
const aheadsOwn = new WeakMap<Ahead, () => { client: MapClient; env: Environment }>();
export function makeAhead(asked: WorldAsked): Ahead {
  const world = worldOf(asked);
  const since = performance.now();
  const own = new MapClient(SYSTEM_SEED, {}, world.gated ? null : { body: world.which!, at: world.land });
  let p: Planet | null = null;
  let env: Environment | null = null;
  let planetIn: number | null = null;
  let tiles = 0;
  let aimed: { way: V3; high: number } | null = null;
  let shown = false;
  let around: V3[] = [];
  // (Till it is placed, its land round its gate alone, its heights to be from there; then where one is over it.)
  const follow = () => {
    if (!p) return;
    if (!shown) p.lod.follow(around[0]!, 0, performance.now());
    else if (aimed) p.lod.follow(aside(aimed.way, p.map.radiusKm), aimed.high, performance.now());
  };
  const planet = own.ready.then(({ map, placed }) => {
    const made_ = planetOf(map, placed, world.seeded);
    [p, env, planetIn] = [made_.planet, made_.env, performance.now() - since];
    const q = made_.planet;
    around = aroundGate(q);
    // (Before it is shown, a tile is there at once: nothing to fade from.)
    own.onTile = (key: TileKey, data: Float32Array, water: Float32Array) => {
      q.lod.add(key, data, shown ? performance.now() : -Infinity, water);
      q.lod.tick(performance.now());
      tiles++;
    };
    q.lod.onWant = (keys) => own.want(keys);
    follow();
    return q;
  });
  const ahead: Ahead = {
    asked,
    made: () => p,
    ready: () => p !== null && around.every((q) => p!.lod.ready(q)) && (typeof Worker === 'undefined' || (coversHeld(p.map) && boundsHeld(p.map))),
    planet,
    aim(way, high) {
      aimed = { way, high };
      follow();
    },
    show() {
      shown = true;
      follow();
    },
    progress: () => ({ since, planetIn, tiles }),
    stop: () => own.close(),
  };
  aheadsOwn.set(ahead, () => ({ client: own, env: env! }));
  return ahead;
}
/**
 * The world made ahead placed in the page's stead, in place (planet.ts setWorld): its planet the page's, as a page opened there has it (its land, its
 * climate, its sea where one came down), its tiles still coming by its own worker. Only once its planet is there (`Ahead.made`).
 */
export function takeAhead(a: Ahead): Planet {
  const p = a.made();
  const own = aheadsOwn.get(a);
  if (!p || !own) throw new Error('takeAhead: its planet is not made yet');
  const { client: its, env } = own();
  setWorld(a.asked);
  made = p;
  readying = Promise.resolve(p);
  client = its;
  placeWorld(env);
  settle(p);
  return p;
}

/**
 * A world of the system held beside the page's own (docs/ONE_SYSTEM_PLAN.md phase 4): all its modules hold of it (planet.ts Kept, kept again each time
 * something was asked of it: `within`), its planet; let go of by `leave`, its worker kept for the next.
 */
export type HeldWorld = { readonly asked: WorldAsked; kept: Kept; readonly planet: Planet; leave(): void };
/** The world made ahead, its planet there (`Ahead.ready`), held: placed aside, settled, kept (`then`: what the page works out of it as it is placed). */
export function holdAhead(a: Ahead, then: () => void = () => undefined): HeldWorld {
  const { kept, got } = apart(() => {
    const p = takeAhead(a);
    then();
    return p;
  });
  a.show();
  return { asked: a.asked, kept, planet: got, leave: () => a.stop() };
}
/** A world's finer levels made round where one is over it (`way`: on its map, x and z its equator, y its north pole), so high over its ground, m: by its own worker. */
export const aimHeld = (p: Planet, way: V3, high: number): void => p.lod.follow(aside(way, p.map.radiusKm), high, performance.now());
/** The page's own world as one that is held, as another's pull takes the ship. */
export function holdOwn(): HeldWorld {
  const its = client;
  return { asked: ASKED, kept: keepWorld(), planet: planet(), leave: () => its?.close() };
}

// (Another world placed in this one's stead, in place: its radius, the chart back where one comes down on it, what was made of this one let go. planet.ts
// setWorld, docs/ONE_SYSTEM_PLAN.md phase 1.)
onWorld(() => {
  RADIUS = BODY.radiusKm * 1000;
  Object.assign(origin, { turn: [1, 0, 0, 0, 1, 0, 0, 0, 1], at: UP, atGate: true, unrolled: [0, 0] });
  made = null;
  gravity = null;
  readying = null;
  // (The world left, its map's worker with it: kept, or let go by whoever placed the next (`leave`); a planet still coming for it dropped.)
  client = null;
  placings++;
}, () => {
  const was = [RADIUS, made, gravity, readying, client] as const;
  // (Its chart where it was; what its world can have, and where its year was, cover.ts.)
  const [o, kit, year] = [{ ...origin }, { ...worldKit }, season.phase];
  return () => {
    [RADIUS, made, gravity, readying, client] = was;
    Object.assign(origin, o);
    Object.assign(worldKit, kit);
    season.phase = year;
  };
});
