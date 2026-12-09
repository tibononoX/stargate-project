// The forest world as a whole planet, at its real size (the owner's request, 2026-12-09: the free camera out into space and back, without a cut): how the trial's flat land
// lies on the sphere, where the flying eye is on it, its seas, climates and mountains, its air. In metres; the planet's own directions are the land's at the gate (x right,
// y up, z towards the viewer), its middle straight under the gate. Its land is its map's (globeMap.ts: its plates, seas and climates from its own data), the gate
// placed on it where it looks as its 2D scene does; near the gate, the trial's own land. What the shaders do of it is globeGlsl.ts's. Pure.
import { starSystem, surfaceTemperature } from '@stargate/shared';
import { buildTerrain } from '../../lib/terrain.ts';
import { aside, globeMap, mapAt, onMap, placeGate, toMap, type GatePlace, type GlobeMap } from './globeMap.ts';
import { farHeight, planetLand } from './land.ts';
import { ENV, BODY, SEED } from './planet.ts';

export type V3 = readonly [number, number, number];
/** Its radius, m, where the gate stands. */
export const RADIUS = BODY.radiusKm * 1000;
/** The land made piece by piece (trees, grass) goes so far from the gate, m: further off, only its shape and its colours. */
export const MADE = 200_000;
/** This far from the gate its far land is coloured as the woods and meadows round it, m; wholly by the planet's climates from there (its heights are the planet's everywhere). */
/** (Beyond where its land is made piece by piece.) */
export const HOME = [MADE + 10_000, MADE + 200_000] as const;
/** How high over the gate's ground trees grow, m (as the 2D forest has them: bare rock from some 760 m). */
export const TREE_LINE = 700;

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

/** A place of the flat land, as the way to it from the planet's middle: as far from the gate, the same way round. */
export function wayTo(x: number, z: number): V3 {
  const off = Math.hypot(x, z);
  if (off < 1e-6) return UP;
  const a = off / RADIUS;
  return [(x / off) * Math.sin(a), Math.cos(a), (z / off) * Math.sin(a)];
}
/** And back. */
export function flatAt(d: V3): { x: number; z: number } {
  const flat = Math.hypot(d[0], d[2]);
  if (flat < 1e-12) return { x: 0, z: 0 };
  const off = RADIUS * Math.atan2(flat, d[1]);
  return { x: (d[0] / flat) * off, z: (d[2] / flat) * off };
}
/** The land's right, up and back over there, as the planet has them: the gate's, carried straight to it. By columns. */
export function frameAt(d: V3): V3[] {
  return [[1, 0, 0] as V3, UP, [0, 0, 1] as V3].map((v) => carried(v, UP, d));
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
 * The planet as a whole: its map (globeMap.ts) and where its gate stands on it (`place`: where its land looks most as the 2D scene's, its view turned
 * any way round), `turn`: from the gate's land's ways to the map's (by columns); its sea, m over (under) the gate's ground; its axis as the gate's land
 * has it: the pole that is up over it, behind who looks at the gate when it faces as the 2D view does. Worked out the first time it is asked for.
 */
export type Planet = { map: GlobeMap; place: GatePlace; turn: number[]; sea: number; axis: V3; ridges: number };
let made: Planet | null = null;
export function planet(): Planet {
  if (made) return made;
  const map = globeMap(ENV, SEED, BODY, starSystem(ENV, SEED).star.age);
  const scene = buildTerrain({ seed: SEED, environment: ENV, width: 1920, height: 1080, viewportWidth: 1920, temperature: surfaceTemperature(ENV), gravity: BODY.gravity }).ranges;
  const place = placeGate(map, ENV, scene, map.land.peak * 0.4);
  const turn = toMap(place, ENV.day.latitude);
  const s = ENV.day.latitude < 0 ? -1 : 1;
  // (Its ranges' crests in shares of the trial's, land.ts farHeight's 2,500 m: as high as its rock bears them, geology.ts peakHeight.)
  made = { map, place, turn, sea: 0, axis: [s * turn[1]!, s * turn[4]!, s * turn[7]!], ridges: Math.min(2.4, map.land.peak / 5000) };
  // Its sea under the gate's ground: as high as the map has the gate over it.
  const p = made;
  p.sea = -Math.round(Math.max(20, mapHere(UP)[0]! + midAt(UP)));
  planetLand(
    (x, z) => {
      const d = wayTo(x, z);
      const m = mapHere(d);
      return { over: m[0]! + p.sea + midAt(d), belts: m[3]! * p.ridges, rugged: ruggedAt(d, m[0]!) };
    },
    p.sea,
    TREE_LINE,
  );
  return p;
}
/** The planet, if it has been worked out already (the event horizon's tool never needs it). */
export const planetMade = () => made;

/** Its rolling uplands and lowlands over some tens of km, m (as GLSL `midAt`): what makes its coasts ragged between its map's cells. */
export const MIDS = 4;
export function midAt(d: V3): number {
  let sum = 0;
  for (let i = 0, k = RADIUS / 80_000, a = 700; i < MIDS; i++, k *= 2.1, a *= 0.5) sum += a * (noise3(d[0] * k + 5.3, d[1] * k + 1.9, d[2] * k + 8.1, 60 + i) - 0.5);
  return sum;
}
/** How much the land the way d is cut into hills and valleys, 0 to 1 (globeGlsl.ts ruggedAt): here and there, and the higher it stands over its sea, the more. */
export function ruggedAt(d: V3, over: number): number {
  const k = RADIUS / 350_000;
  return Math.min(1, smooth(0.42, 0.68, noise3(d[0] * k + 4.4, d[1] * k + 4.4, d[2] * k + 4.4, 76)) + 0.5 * smooth(500, 2000, over));
}
/** The map's numbers the way d (the gate's land's way): its height over its sea, m, its warmth, °C, its rain, m a year, how mountainous it is, 0 to 1. */
export function mapHere(d: V3): Float32Array {
  const p = planet();
  return mapAt(p.map.cells, p.map.size, aside(onMap(p.turn, d), p.map.radiusKm));
}

/** The planet's ground, m: its map's, its hills and ranges, down to its sea. */
export function globeHeight(x: number, z: number): number {
  return Math.max(planet().sea, farHeight(x, z));
}
