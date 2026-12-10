// The rising camera's trial land: rough, only to walk about in (the real one is docs/GROUND_PLAN.md's, not started). Its planet's land with hills of its
// own, woods with glades and rocks as its gate's climate grows them, made piece by piece from a seed as one walks, endless. In metres, the gate at its
// middle. Pure.
import { seededRandom } from '@stargate/shared';
import { roomiest, VORTEX_DEFAULTS } from '../../lib/vortex.ts';
import { KINDS, type Kind } from './things.ts';
import { faceWay, type V3 } from './globeMap.ts';
import { across, GRID, LEAF, nodeAt } from './quadtree.ts';
import { lookAt, spaceNoise } from './look.ts';
import { cubeSeed, middleOf, spotIn, type Cube } from './cells.ts';
import { fineOf, flatPoint, hillsOf, massifsOf, OWN_AT, uplandsOf, warpedOf } from './relief.ts';

export const PIECE = 40;
const CELLS = 20;
/** Each thing: where it is, how big, which way it is turned, how light it is. */
export const THING = 6;
export type Piece = { x: number; z: number; heights: Float32Array; things: Record<Kind, Float32Array> };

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
/** How much of its hills it has, by how mountainous it is: its plains smoother than its uplands. */
const reliefOf = (belts: number) => 0.45 + 0.55 * smooth(0, 0.6, belts);
/** The trial's own relief at its point q (relief.ts `pointOf`), as mountainous and as cut as that (`belts`, `rugged`); its finest too, or not (the far land's), m. */
export function ownAt(q: V3, belts: number, rugged: number, fine = true): number {
  let h = reliefOf(belts) * hillsOf(q) + (fine ? fineOf(q) : 0);
  if (belts <= 0 && rugged <= 0) return h;
  const w = warpedOf(q);
  if (rugged > 0) h += rugged * uplandsOf(w);
  if (belts > 0) h += belts * massifsOf(w, q);
  return h;
}

/** How far round the gate its region is, where its slope is judged, m; and its own ground, within its apron. */
export const REGION = [100, 300] as const;
export const OWN = [5, 10, APRON[0]] as const;
const ringsOf = (radii: readonly number[]) =>
  radii.map((r) => ({
    r,
    parts: Array.from({ length: 16 }, (_, k) => {
      // (Round the gate's point as its land lies there: flat, its planet's curve no more than millimetres so near.)
      const q: V3 = [OWN_AT[0] + r * Math.cos((k / 16) * 2 * Math.PI), OWN_AT[1], OWN_AT[2] + r * Math.sin((k / 16) * 2 * Math.PI)];
      const [w, w0] = [warpedOf(q), warpedOf(OWN_AT)];
      // (Not its finest bumps: none on its own ground, its apron; local, not its region's slope.)
      return [hillsOf(q) - hillsOf(OWN_AT), uplandsOf(w) - uplandsOf(w0), massifsOf(w, q) - massifsOf(w0, OWN_AT)];
    }),
  }));
let rings: { r: number; parts: number[][] }[] | null = null;
let own: { r: number; parts: number[][] }[] | null = null;
const steepest = (of: { r: number; parts: number[][] }[], belts: number, rugged: number, tilt: number) => {
  const relief = reliefOf(belts);
  let most = 0;
  for (const { r, parts } of of) for (const [h, u, p] of parts) most = Math.max(most, Math.abs(relief * h! + rugged * u! + belts * p!) / r);
  return (Math.atan(most + tilt) * 180) / Math.PI;
};
/** How steep the gate's own ground is (within `APRON[0]` of it, `OWN`), as mountainous and as cut as that, its planet sloping so much: degrees. */
export const flatAround = (belts: number, rugged: number, tilt = 0) => steepest((own ??= ringsOf(OWN)), belts, rugged, tilt);
/**
 * How steep the land round the gate is at the region's scale (`REGION`), as mountainous and as cut as that and its planet sloping so much there (rise
 * over run), degrees: the most, all round, of how far it rises or falls from the gate to so far off, its finest bumps aside. Its own relief is the same
 * round every gate, only more or less of it.
 */
export const steepAround = (belts: number, rugged: number, tilt = 0) => steepest((rings ??= ringsOf(REGION)), belts, rugged, tilt);

/**
 * The planet's land at a place (globe.ts tells it, from its map): how high over the gate's ground its map has it there, m, how mountainous it is, in
 * shares of a range's 2,500 m, and how much it is cut into hills and valleys, 0 to 1; its sea, m (under the gate's ground), and its climate at the gate.
 */
let planetAt: ((x: number, z: number) => Land) | null = null;
/** The planet's numbers at a place (`planetAt`'s), with where its own relief is read there (relief.ts `pointOf`) and how far it is from the gate, m. */
export type Land = { over: number; belts: number; rugged: number; q: V3; gate: number };
/** As much with no planet: the land flat, round the gate. */
const flatLand = (x: number, z: number): Land => ({ over: 0, belts: 0, rugged: 0, q: flatPoint(x, z), gate: Math.hypot(x, z) });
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
export const limits = { sea: -Infinity };
/**
 * The gate's own climate, what grows round it (globeGlsl.ts `u_here`: the same): its summer's warmth at its ground, °C, its rain, m a year, how fast
 * its air cools with height, °C a m, Köppen's dry edge there, m a year (climate.ts edgeOf). As a 2D forest's till the planet says.
 */
export const here = { summer: 20, rain: 1.2, lapse: 0.0065, edge: 0.54 };
export const planetLand = (at: typeof planetAt, sea: number, climate: typeof here, leaf: LeafLand | null = null) => {
  planetAt = at;
  leafLand = leaf;
  limits.sea = sea;
  Object.assign(here, climate);
  kept.clear();
  leafKept.clear();
};
/** Its summer's warmth so high over the gate's ground, °C. */
export const summerAt = (y: number, c: typeof here = here) => c.summer - c.lapse * y;
/** How much woods there can be so high over the gate's ground, 0 to 1: where it rains enough over its dry edge and is warm enough for trees
 * (globeGlsl.ts groundAt's `wet`, biomes.ts biomeAt). */
export const woodyAt = (y: number, c: typeof here = here) => smooth(1, 2.6, c.rain / c.edge) * smooth(7, 10, summerAt(y, c));
/** How much grass, shrubs and flowers there can be so high, 0 to 1: drier and colder than trees bear. */
export const grassyAt = (y: number, c: typeof here = here) => smooth(0.35, 1.3, c.rain / c.edge) * smooth(3, 7, summerAt(y, c));
/**
 * The climate at a place of the chart whose ground stands y over the gate's, as here has it (globe.ts sets it: the map's there); with no planet,
 * the gate's. What stands on the planet terrain grows by the climate of its own place (land.ts pieceIn, far.ts treesIn): the same whatever the chart.
 */
export const climates = { at: (_x: number, _z: number, _y: number): typeof here => here };

/** The land, m over the gate's ground: the planet's (globe.ts), its hills and its ranges (globeGlsl.ts highAt and overAt: the same). */
export function farHeight(x: number, z: number): number {
  const { over, belts, rugged, q } = planetAt ? planetAt(x, z) : flatLand(x, z);
  return over + ownAt(q, belts, rugged, false);
}

export function heightAt(x: number, z: number): number {
  return landOf(planetAt ? planetAt(x, z) : flatLand(x, z));
}
/** The land where the planet's numbers are these (`planetAt`'s, or `LeafLand`'s at): its own relief over them. */
function landOf({ over, belts, rugged, q, gate }: Land): number {
  // (Its finest bumps evened out towards their height at the gate, never down to nothing: the gate on the land's own height, in no pit.)
  return over + ownAt(q, belts, rugged, false) + FINE_AT_GATE + (fineOf(q) - FINE_AT_GATE) * apronAt(gate);
}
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
};
/** Wooded country over some hundreds of metres, 0 to 1 (turf.ts `broadAt`). */
export const broadOf = (x: number, z: number, p: V3 = points.at(x, z)) => lookAt(p, 'broad') * 0.6 + lookAt(p, 'broad2') * 0.4;
export const wood = (x: number, z: number) => {
  const p = points.at(x, z);
  const t = WOODS.at - WOODS.steep * (broadOf(x, z, p) - WOODS.over);
  return smooth(t - WOODS.soft, t + WOODS.soft, lookAt(p, 'close') * 0.75 + lookAt(p, 'close2') * 0.25);
};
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
/** Whether something reaching so far round it (m) would stand in front of the gate, where the kawoosh comes out, or within its margin. */
/** Whether the chart is the gate's own (globe.ts origin): elsewhere its clearing is far off, nothing kept clear for it. */
export const gateNear = { here: true };
export const inKawoosh = (x: number, z: number, room: number) => gateNear.here && Math.abs(x) < KAWOOSH.wide + KAWOOSH_MARGIN + room && z > -room && z < KAWOOSH.long + KAWOOSH_MARGIN + room;
/** Whether a thing so wide (its room, m) keeps clear of the gate, the DHD and where the kawoosh comes out. */
export const clear = (x: number, z: number, room: number) => !gateNear.here || Math.hypot(x, z) > GATE_ROOM + room && Math.hypot(x + 4.1, z - 4.6) > DHD_ROOM + room && !inKawoosh(x, z, room);

export function pieceAt(px: number, pz: number): Piece {
  const [x0, z0] = [px * PIECE, pz * PIECE];
  // (One more all round, for how it slopes at its edges.)
  const side = CELLS + 3;
  const step = PIECE / CELLS;
  const heights = new Float32Array(side * side);
  for (let j = 0; j < side; j++) for (let i = 0; i < side; i++) heights[j * side + i] = heightAt(x0 + (i - 1) * step, z0 + (j - 1) * step);
  const random = seededRandom(Math.floor(hash(px, pz, 9) * 2 ** 31), 1);
  return { x: x0, z: z0, heights, things: thingsOf(random, () => [x0 + random() * PIECE, z0 + random() * PIECE]) };
}
/**
 * What stands on the planet's part in a cube of its lattice (cells.ts, the planet terrain's: keyed by the planet, docs/PLANET_TERRAIN_PLAN.md phase
 * 6), where it is on the chart as it is now; its corner so that its middle is the cube's, laid on the land; its heights what stands there.
 */
export function pieceIn(c: Cube): Piece {
  const random = seededRandom(cubeSeed(c, 9), 1);
  const spot = (): [number, number] | null => {
    const d = spotIn(c, PIECE, points.radius, random);
    if (!d) return null;
    const { x, z } = points.chart(d);
    return [x, z];
  };
  // (It grows by the climate of its own place: the same whatever the chart.)
  const middle = points.chart(middleOf(c, PIECE, points.radius));
  const things = thingsOf(random, spot, climates.at(middle.x, middle.z, groundAt(middle.x, middle.z)));
  const heights = new Float32Array([groundAt(middle.x, middle.z), ...KINDS.flatMap((k) => Array.from(things[k].filter((_, i) => i % THING === 1)))]);
  return { x: middle.x - PIECE / 2, z: middle.z - PIECE / 2, heights, things };
}
/** Its noises (a place of the chart: the planet's point there, look.ts spaceNoise): the same wherever the chart is centred. */
export const noiseAt = (x: number, z: number, size: number, n: number) => spaceNoise(points.at(x, z), size, n);
const at = noiseAt;
/** What stands in a piece, its places drawn by `spot` (none: none there), `random` its own stream. */
function thingsOf(random: () => number, spot: () => [number, number] | null, climate: typeof here = here): Record<Kind, Float32Array> {
  const woody = (y: number) => woodyAt(y, climate);
  const grassy = (y: number) => grassyAt(y, climate);
  const lists = Object.fromEntries(KINDS.map((k) => [k, [] as number[]])) as Record<Kind, number[]>;
  const taken: [number, number, number][] = [];
  const put = (kind: Kind, x: number, z: number, size: number, room: number, grows: (y: number) => number = () => 1) => {
    if (!clear(x, z, room) || (room > 0 && taken.some(([a, b, r]) => Math.hypot(a - x, b - z) < r + room))) return;
    const y = groundAt(x, z);
    // (Nothing under its sea; nothing where its climate grows none.)
    if (y < limits.sea + 0.5 || (grows(y) < 1 && random() > grows(y))) return;
    if (room > 0) taken.push([x, z, room]);
    lists[kind].push(x, y, z, size, random() * Math.PI * 2, 0.82 + 0.34 * random());
  };
  for (let i = 0; i < 96; i++) {
    const s = spot();
    if (!s) continue;
    const [x, z] = s;
    const thick = wood(x, z);
    if (random() > thick * 0.9) continue;
    const fir = at(x, z, 60, 7) + 0.3 * (random() - 0.5) > 0.48;
    const other = random() < 0.45;
    put(fir ? (other ? 'fir2' : 'fir') : other ? 'tree2' : 'tree', x, z, (fir ? 8 : 6.5) * (0.55 + 0.8 * random()), 1.5, woody);
  }
  for (let i = 0; i < 22; i++) {
    const s = spot();
    if (s && random() < 0.35 + 0.5 * wood(...s)) put('bush', ...s, 0.5 + 0.8 * random(), 0.7, grassy);
  }
  for (let i = 0; i < 14; i++) {
    const s = spot();
    if (!s) continue;
    const stony = at(...s, 26, 8);
    if (stony * stony > random() * 0.9) put(random() < 0.5 ? 'rock' : 'rock2', ...s, 0.25 + 1.9 * random() ** 3, 0.8);
  }
  for (let i = 0; i < 5; i++) {
    const s = spot();
    if (s && random() < wood(...s) * 0.9) put(random() < 0.7 ? 'log' : 'stump', ...s, random() < 0.5 ? 1.2 + 1.8 * random() : 0.8 + 0.7 * random(), 1.2, woody);
  }
  // Small things, each where it would be: ferns and mushrooms under the trees, flowers in drifts in the open, stones where it is stony.
  const small = (n: number, kind: Kind, size: number, more: number, odds: (x: number, z: number) => number, grows: (y: number) => number) => {
    for (let i = 0; i < n; i++) {
      const s = spot();
      if (s && random() < odds(...s)) put(kind, ...s, size + more * random(), 0, grows);
    }
  };
  small(150, 'fern', 0.35, 0.4, (x, z) => wood(x, z) * smooth(0.42, 0.62, at(x, z, 9, 41)), woody);
  small(40, 'mushroom', 0.08, 0.09, (x, z) => 0.12 + 0.6 * wood(x, z) * smooth(0.5, 0.7, at(x, z, 5, 42)), woody);
  small(120, 'stone', 0.1, 0.4, (x, z) => 0.16 + 0.8 * smooth(0.5, 0.75, at(x, z, 26, 8)), () => 1);
  small(260, 'tuft', 0.24, 0.24, (x, z) => (1 - 0.6 * wood(x, z)) * smooth(0.42, 0.66, at(x, z, 7, 10)), grassy);
  const drift = (n: number) => (x: number, z: number) => (1 - 0.85 * wood(x, z)) * (0.04 + smooth(0.52, 0.74, at(x, z, 11, n) * 0.7 + at(x, z, 3, n + 9) * 0.3));
  small(420, 'yellow', 0.2, 0.14, drift(43), grassy);
  small(220, 'orange', 0.2, 0.14, drift(44), grassy);
  small(260, 'white', 0.18, 0.12, drift(45), grassy);
  return Object.fromEntries(KINDS.map((k) => [k, new Float32Array(lists[k])])) as Record<Kind, Float32Array>;
}

/**
 * How the land walked on is worked out (docs/PLANET_TERRAIN_PLAN.md phase 5): as the planet terrain's finest pieces draw it (`leaf`: the game's), or
 * as the old near land's 2 m triangles did (?terrain=old, glTrial.ts). Without a planet (the event horizon's tool, some tests), the old way.
 */
export const walked = { leaf: true };
/**
 * The ground one stands on, m over the gate's ground: the land as it is drawn, which `heightAt` is some centimetres off (a decimetre or two where
 * the finest bumps curve most): the planet terrain's finest pieces' triangles (quadtree.ts LEAF), each square of their grid cut along its main
 * diagonal as glTerrain.ts draws it, their corners' heights read as its height maker reads them (terrainGlsl.ts landAt; the map's place exact there,
 * terrain.ts exactRead). Under the sea, its bed (the terrain draws the sea's surface over it).
 */
export function groundAt(x: number, z: number): number {
  const leaf = leafLand;
  if (!leaf || !walked.leaf) return chartGroundAt(x, z);
  const { node, a, b } = nodeAt(leaf.toMap(x, z), LEAF);
  const [i, j] = [Math.min(GRID - 1, Math.floor(a)), Math.min(GRID - 1, Math.floor(b))];
  const [u, v] = [a - i, b - j];
  const [gi, gj] = [node.i * GRID + i, node.j * GRID + j];
  const h00 = leafHeight(leaf, node.face, gi, gj);
  const h11 = leafHeight(leaf, node.face, gi + 1, gj + 1);
  if (u >= v) {
    const h10 = leafHeight(leaf, node.face, gi + 1, gj);
    return h00 + (h10 - h00) * u + (h11 - h10) * v;
  }
  const h01 = leafHeight(leaf, node.face, gi, gj + 1);
  return h00 + (h11 - h01) * u + (h01 - h00) * v;
}
/**
 * The finest grid's corners' heights, by face and place on it, kept; those read before the map's finest tile there came (`coarse`: the version of
 * its levels then) read again once they have changed: what is read from a tile never changes (the near land's things, its grass, one's feet).
 */
const leafKept = new Map<number, number>();
const leafCoarse = new Map<number, number>();
const LEAF_WHOLE = GRID * across(LEAF);
/** Whether a height read since it was last set false came from coarser than the map's finest level (`groundPatch`'s). */
let coarseRead = false;
function leafHeight(leaf: LeafLand, face: number, i: number, j: number): number {
  const key = (face * (LEAF_WHOLE + 1) + i) * (LEAF_WHOLE + 1) + j;
  let h = leafKept.get(key);
  const was = leafCoarse.get(key);
  if (h === undefined || (was !== undefined && was !== leaf.version())) {
    if (leafKept.size > 40_000) [leafKept.clear(), leafCoarse.clear()];
    const at = leaf.at(faceWay(face, i / LEAF_WHOLE, j / LEAF_WHOLE));
    leafKept.set(key, (h = landOf(at)));
    if (at.whole) leafCoarse.delete(key);
    else leafCoarse.set(key, leaf.version());
  }
  if (leafCoarse.has(key)) coarseRead = true;
  return h;
}
/** What the ground is read from: its version (-1: the old near land's, which never changes). */
export const groundVersion = () => (leafLand && walked.leaf ? leafLand.version() : -1);

/** The old near land's ground as it was drawn (`groundOfPiece`: triangles of 2 m): ?terrain=old's, and without a planet. */
const kept = new Map<string, number>();
/** The old near land's grid's corner a, b (2 m steps along x and z), its height kept. */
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
 * A square of the ground (its corner x0, z0 and side, m), as the grass stands on it (turf.ts grassVs): exactly on the ground's triangles, each square of
 * their grid cut along its main diagonal. Written into `out` from `at`: how its places map onto that grid, from its corner (the grid's place =
 * ab0 + A (x - x0, z - z0): A's columns, then ab0), then the heights of the grid's corners round it, `GROUND_BLOCK` by `GROUND_BLOCK`, row by row
 * from ab0's whole cell. The finest pieces' grid (groundAt), turned over the flat land as it lies there; the old near land's, its 2 m squares along x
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

/** A piece's ground as triangles: place, way up. */
export function groundOfPiece(p: Piece): { corners: Float32Array; triangles: Uint16Array } {
  const side = CELLS + 1;
  const step = PIECE / CELLS;
  const h = (i: number, j: number) => p.heights[(j + 1) * (CELLS + 3) + i + 1]!;
  const corners = new Float32Array(side * side * 6);
  for (let j = 0; j < side; j++)
    for (let i = 0; i < side; i++) {
      const n = [(h(i - 1, j) - h(i + 1, j)) / (2 * step), 1, (h(i, j - 1) - h(i, j + 1)) / (2 * step)];
      const long = Math.hypot(...n);
      corners.set([p.x + i * step, h(i, j), p.z + j * step, n[0]! / long, n[1]! / long, n[2]! / long], (j * side + i) * 6);
    }
  const triangles = new Uint16Array(CELLS * CELLS * 6);
  for (let j = 0, t = 0; j < CELLS; j++)
    for (let i = 0; i < CELLS; i++, t += 6) {
      const a = j * side + i;
      triangles.set([a, a + side, a + 1, a + 1, a + side, a + side + 1], t);
    }
  return { corners, triangles };
}
