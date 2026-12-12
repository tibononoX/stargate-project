// The rising camera's trial land: rough, only to walk about in (the real one is docs/GROUND_PLAN.md's, not started). Its planet's land with hills of its
// own, woods with glades and rocks as its gate's climate grows them, made piece by piece from a seed as one walks, endless. In metres, the gate at its
// middle. Pure.
import { seededRandom } from '@stargate/shared';
import { roomiest, VORTEX_DEFAULTS } from '../../lib/vortex.ts';
import { KINDS, type Kind } from './things.ts';
import { faceWay, type V3 } from './globeMap.ts';
import { across, GRID, LEAF, nodeAt } from './quadtree.ts';
import { BIG_FORMS, GEOMETRY } from './terrain.ts';
import { lookAt, spaceNoise } from './look.ts';
import { choiceAt, coverClimate, coverWeights, firShare, forestMargin, N_COVERS, shiftedBy, THIN, WOODED, COVERS, type Cover } from './cover.ts';
import { cubeSeed, middleOf, spotIn, type Cube } from './cells.ts';
import { fineOf, flatPoint, floored, heldFine, heldRelief, OWN_AT, STEEP_ROCK } from './relief.ts';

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
/** Its relief's slope where it was last read (relief.ts heldRelief), and its parts' slopes²: what holds its finest bumps (`ownFine`). */
const SLOPE = [0, 0, 0, 0, 0];
export function ownAt(q: V3, belts: number, rugged: number, fine = true): number {
  // (Each size held by the slope of the larger ones: docs/LAND_UP_CLOSE_PLAN.md phase 2.)
  const h = heldRelief(q, belts, rugged, 0, 0, SLOPE);
  return fine ? h + heldFine(q, 0, SLOPE) : h;
}
/** Its finest bumps where `ownAt` was last read, held by the slope of its relief there. */
export const ownFine = (q: V3) => heldFine(q, 0, SLOPE);
/** Its sizes under a kilometre's rise where `ownAt` was last read: what a valley's floor smooths (relief.ts floored). */
export const ownRise = () => SLOPE[4]!;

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
const grids = new Map<string, number>();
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
 * The planet's numbers at a place (`planetAt`'s), with where its own relief is read there (relief.ts `pointOf`) and how far it is from the gate, m;
 * where it lies among its map's land round it (relief.ts shapeFrom: a valley's floor, a ridge, a closed hollow's depth).
 */
export type Land = { over: number; belts: number; rugged: number; q: V3; gate: number; shape: [number, number, number] };
/** As much with no planet: the land flat, round the gate. */
const flatLand = (x: number, z: number): Land => ({ over: 0, belts: 0, rugged: 0, q: flatPoint(x, z), gate: Math.hypot(x, z), shape: [0, 0, 0] });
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
export const here = { summer: 20, rain: 1.2, lapse: 0.0065, edge: 0.54, half: 10, term: 0.14, driest: 0.06 };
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
/** The old ring mesh (?terrain=old, CameraTrial): its trees by `woodyAt` again, as its colours. */
export const oldLand = { on: false };
export const woodyAt = (y: number, c: typeof here = here) => smooth(1, 2.6, c.rain / c.edge) * smooth(7, 10, summerAt(y, c));
const SHARES = new Float32Array(N_COVERS);
/**
 * How wooded a spot is (docs/LAND_UP_CLOSE_PLAN.md phase 3): its cover there (cover.ts, as the far land is painted: the same choice, crisp), the
 * woods' share of it (WOODED); what the trees stand by. Its place (x, z), so high (y), in that climate.
 */
/**
 * The last spot `woodedAt` judged, and what grows there: its trees' share, how big they grow (1 well within their woods, down to THIN.smallest at
 * their limit), how many of them are firs (1 in the taiga, 0 in the jungle and the savanna, the woods' cover.ts firShare). docs/LAND_UP_CLOSE_PLAN.md
 * phase 5. And its ground (what a step there sounds of, tuner/camera/hearing.ts `underFoot`): its cover, whether it is bare rock too steep for
 * soil, whether it lies in the planet's south (its seasons a half year on).
 */
export const TREE = { x: NaN, z: NaN, y: NaN, c: null as typeof here | null, wooded: 0, size: 1, firs: 0.5, cover: null as Cover | null, steep: false, south: false };
/** (`slope`: its big forms' there along x and z, where it is known: `bigSlope`.) A place's covers' shares (SHARES: cover.ts coverWeights, COVERS' order), as the planet terrain's land has them (glTrial.ts coversHere): its climate, its choosing field, how its slope lies. */
function sharesAt(x: number, z: number, y: number, c: typeof here, slope?: readonly [number, number], wide = 0) {
  // (Where it lies and how its slope faces, by its big forms as the land's colours have it: cover.ts shiftedBy, docs/LAND_UP_CLOSE_PLAN.md phase 4.)
  const shape = planetAt ? planetAt(x, z).shape : ([0, 0, 0] as const);
  const [dx, dz] = slope ?? bigSlope(x, z);
  const k = 1 / Math.hypot(1, dx, dz);
  const [north, lat] = points.north(x, z);
  const sunny = -Math.sign(lat) * smooth(0.05, 0.3, Math.abs(lat)) * (-dx * k * north[0] - dz * k * north[1]);
  const [summer, rain] = shiftedBy(summerAt(y, c), c.rain, shape[0], shape[1], shape[2], sunny);
  const climate = coverClimate(summer, rain, c.half, c.term, c.driest, 0);
  const field = choiceAt(points.at(x, z));
  // (Its borders so wide (`wide`, m) as the field changes across it, as the ground's are a pixel wide: glTrial.ts coversHere.)
  const soft = wide > 0 ? 0.6 * (Math.abs(choiceAt(points.at(x + wide, z)) - field) + Math.abs(choiceAt(points.at(x, z + wide)) - field)) + 0.002 : 0;
  coverWeights(climate, field, soft, SHARES);
  return { climate, field, k, lat };
}
/** How far its woods' trees are grown there (fewer, smaller towards their limit: never none within their woods, the field leaving them in islands). */
const grownAt = (climate: ReturnType<typeof coverClimate>, field: number) => smooth(0, THIN.within, forestMargin(climate, field));
/** What grass is told of a place's covers (`coversAt`): each one's share, the only one where there is but one (-1: none), how far north it is (1 the north's seasons, 0 the south's), how many of its woods' trees are left (THIN). */
export type Covered = { shares: Float32Array; only: number; north: number; thin: number };
/**
 * A place's covers as the planet terrain's ground has them (glTrial.ts coversHere), for the grass on it: their borders soft over `wide` m (as the
 * ground's are over a pixel), so that read between places so far apart, a border lies where the ground has it. `slope`: its big forms' (`bigSlope`).
 */
export function coversAt(x: number, z: number, y: number, wide: number, slope?: readonly [number, number], c: typeof here = climates.at(x, z, y)): Covered {
  const { climate, field, lat } = sharesAt(x, z, y, c, slope, wide);
  return { shares: SHARES.slice(), only: SHARES.findIndex((s) => s > 0.999), north: smooth(-0.05, 0.05, lat), thin: THIN.fewest + (1 - THIN.fewest) * grownAt(climate, field) };
}
/** So many covers have room in a place's numbers (packCovers): more than there are (cover.ts COVERS), for those to come (docs/BIOMES_PLAN.md: 31). */
export const COVER_ROOM = 32;
/**
 * A square's covers in two numbers a card keeps whole (under 2^24), read by its tufts (turf.ts TUFT_VS): its two most, how far north it is, how many of
 * its trees are left, and how much of the first at each corner (x, then z), in 31sts: between them, a tuft stands on the first where that is over a half.
 * At a place in the square (s, t: a far card's own): the one cover there. The old ring mesh's land, the gate's own grass: -1.
 */
export function packCovers([a, b, c, d]: readonly [Covered, Covered, Covered, Covered], place?: readonly [number, number]): [number, number] {
  if (oldLand.on) return [-1, 0];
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
  if (oldLand.on) return Object.assign(TREE, { x, z, y, c, wooded: woodyAt(y, c), size: 1, firs: 0.5, cover: null, steep: false, south: false }).wooded;
  const { climate, field, k, lat } = sharesAt(x, z, y, c);
  let w = 0;
  for (let i = 0; i < N_COVERS; i++) w += SHARES[i]! * WOODED[COVERS[i]!];
  const grown = grownAt(climate, field);
  // (None on the bare rock of slopes too steep for soil: its height over the sea, globeGlsl.ts steepOver.)
  const rock = STEEP_ROCK.ny - k + STEEP_ROCK.perM * (y - (Number.isFinite(limits.sea) ? limits.sea : 0) - STEEP_ROCK.from);
  w *= 1 - smooth(-0.01, 0.01, rock);
  const cover = COVERS[SHARES.indexOf(Math.max(...SHARES))];
  Object.assign(TREE, { x, z, y, c, wooded: w * (THIN.fewest + (1 - THIN.fewest) * grown), size: THIN.smallest + (1 - THIN.smallest) * grown, firs: cover === 'taiga' ? 1 : cover === 'jungle' || cover === 'savanna' ? 0 : firShare(climate.warm, field), cover: cover ?? null, steep: rock > 0, south: lat < 0 });
  return TREE.wooded;
}
/** How much grass, shrubs and flowers there can be so high, 0 to 1: drier and colder than trees bear. */
export const grassyAt = (y: number, c: typeof here = here) => smooth(0.35, 1.3, c.rain / c.edge) * smooth(3, 7, summerAt(y, c));
/**
 * The climate at a place of the chart whose ground stands y over the gate's, as here has it (globe.ts sets it: the map's there); with no planet,
 * the gate's. What stands on the planet terrain grows by the climate of its own place (pieceIn; its trees, treePlaces.ts): the same whatever the chart.
 */
export const climates = { at: (_x: number, _z: number, _y: number): typeof here => here };

/** The land, m over the gate's ground: the planet's (globe.ts), its hills and its ranges (globeGlsl.ts highAt and overAt: the same). */
export function farHeight(x: number, z: number): number {
  const { over, belts, rugged, q, shape } = planetAt ? planetAt(x, z) : flatLand(x, z);
  return over + floored(ownAt(q, belts, rugged, false), shape[0], ownRise());
}

export function heightAt(x: number, z: number): number {
  return landOf(planetAt ? planetAt(x, z) : flatLand(x, z));
}
/** The land where the planet's numbers are these (`planetAt`'s, or `LeafLand`'s at): its own relief over them. */
function landOf({ over, belts, rugged, q, gate, shape }: Land): number {
  // (Its finest bumps evened out towards their height at the gate, never down to nothing: the gate on the land's own height, in no pit.)
  // (Its relief kept to its mean on a valley's floor: docs/LAND_UP_CLOSE_PLAN.md phase 2.)
  return over + floored(ownAt(q, belts, rugged, false), shape[0], ownRise()) + FINE_AT_GATE + (ownFine(q) - FINE_AT_GATE) * apronAt(gate);
}
/** How finely its big forms are seen, m (terrain.ts BIG_FORMS, faded as the card fades a piece so wide: GEOMETRY), and their slope's parts as they are read. */
const FORMS = GEOMETRY * BIG_FORMS;
const BIG = [0, 0, 0, 0, 0];
/**
 * Its big forms' height there, m over the gate's ground: as the planet terrain keeps them beside its own (terrainGlsl.ts pass 1's second height). What
 * grows there is chosen by their slope, on the card (glTrial.ts coversHere) as here (`sharesAt`): by the bumps' under one's feet, some 18° over 47 m,
 * the grass stood on a desert's bare soil and left green land bare, tens of metres off its own ground's border (2026-12-12).
 */
export function bigHeight(x: number, z: number): number {
  const { over, belts, rugged, q, gate, shape } = planetAt ? planetAt(x, z) : flatLand(x, z);
  const h = over + floored(heldRelief(q, belts, rugged, FORMS, FORMS, BIG), shape[0], BIG[4]!);
  return h + FINE_AT_GATE + (heldFine(q, FORMS, BIG) - FINE_AT_GATE) * apronAt(gate);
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
/** (At the planet's point there, look.ts lookPoint: what its trees stand by, treePlaces.ts.) */
export const woodIn = (p: V3) => {
  const t = WOODS.at - WOODS.steep * (broadIn(p) - WOODS.over);
  return smooth(t - WOODS.soft, t + WOODS.soft, lookAt(p, 'close') * 0.75 + lookAt(p, 'close2') * 0.25);
};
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
/** Whether it keeps clear of the gate and the DHD too. */
const off = (x: number, z: number, room: number) => Math.hypot(x, z) > GATE_ROOM + room && Math.hypot(x + 4.1, z - 4.6) > DHD_ROOM + room && !before(x, z, room);
/** Whether the chart is the gate's own (globe.ts origin): elsewhere its clearing is far off, nothing kept clear for it. */
export const gateNear = { here: true };
/** Whether a thing so wide (its room, m) at a place of the chart keeps clear of the gate, the DHD and where the kawoosh comes out. */
export const clear = (x: number, z: number, room: number) => !gateNear.here || off(x, z, room);
/** The same for a tree whose crown reaches so far (m), x and z m from the gate whatever the chart: half its crown over their edges, none of it in front of the gate. */
export const clearOfGate = (x: number, z: number, reach: number) => off(x, z, 0.5 * reach) && !before(x, z, reach);

/** What stands there already (treePlaces.ts's trees): where, and how much room it takes round it, m. */
export type Standing = readonly (readonly [x: number, z: number, room: number])[];
export function pieceAt(px: number, pz: number, trees: Standing = []): Piece {
  const [x0, z0] = [px * PIECE, pz * PIECE];
  // (One more all round, for how it slopes at its edges.)
  const side = CELLS + 3;
  const step = PIECE / CELLS;
  const heights = new Float32Array(side * side);
  for (let j = 0; j < side; j++) for (let i = 0; i < side; i++) heights[j * side + i] = heightAt(x0 + (i - 1) * step, z0 + (j - 1) * step);
  const random = seededRandom(Math.floor(hash(px, pz, 9) * 2 ** 31), 1);
  return { x: x0, z: z0, heights, things: thingsOf(random, () => [x0 + random() * PIECE, z0 + random() * PIECE], trees) };
}
/**
 * What stands on the planet's part in a cube of its lattice (cells.ts, the planet terrain's: keyed by the planet, docs/PLANET_TERRAIN_PLAN.md phase
 * 6), where it is on the chart as it is now; its corner so that its middle is the cube's, laid on the land; its heights what stands there. `trees`: those
 * round there, what lies on the ground keeping clear of them.
 */
export function pieceIn(c: Cube, trees: Standing = []): Piece {
  const random = seededRandom(cubeSeed(c, 9), 1);
  const spot = (): [number, number] | null => {
    const d = spotIn(c, PIECE, points.radius, random);
    if (!d) return null;
    const { x, z } = points.chart(d);
    return [x, z];
  };
  // (It grows by the climate of its own place: the same whatever the chart.)
  const middle = points.chart(middleOf(c, PIECE, points.radius));
  const things = thingsOf(random, spot, trees, climates.at(middle.x, middle.z, groundAt(middle.x, middle.z)));
  const heights = new Float32Array([groundAt(middle.x, middle.z), ...KINDS.flatMap((k) => Array.from(things[k].filter((_, i) => i % THING === 1)))]);
  return { x: middle.x - PIECE / 2, z: middle.z - PIECE / 2, heights, things };
}
/** Its noises (a place of the chart: the planet's point there, look.ts spaceNoise): the same wherever the chart is centred. */
export const noiseAt = (x: number, z: number, size: number, n: number) => spaceNoise(points.at(x, z), size, n);
const at = noiseAt;
/** What lies in a piece but its trees (treePlaces.ts), its places drawn by `spot` (none: none there), `random` its own stream, clear of the `trees` round it. */
function thingsOf(random: () => number, spot: () => [number, number] | null, trees: Standing, climate: typeof here = here): Record<Kind, Float32Array> {
  const woody = (y: number, x: number, z: number) => woodedAt(x, z, y, climate);
  const grassy = (y: number) => grassyAt(y, climate);
  const lists = Object.fromEntries(KINDS.map((k) => [k, [] as number[]])) as Record<Kind, number[]>;
  const taken: (readonly [number, number, number])[] = [...trees];
  const put = (kind: Kind, x: number, z: number, size: number, room: number, grows: (y: number, x: number, z: number) => number = () => 1) => {
    if (!clear(x, z, room) || (room > 0 && taken.some(([a, b, r]) => Math.hypot(a - x, b - z) < r + room))) return;
    const y = groundAt(x, z);
    // (Nothing under its sea; nothing where its climate grows none.)
    const g = grows(y, x, z);
    if (y < limits.sea + 0.5 || (g < 1 && random() > g)) return;
    if (room > 0) taken.push([x, z, room]);
    lists[kind].push(x, y, z, size, random() * Math.PI * 2, 0.82 + 0.34 * random());
  };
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
  const small = (n: number, kind: Kind, size: number, more: number, odds: (x: number, z: number) => number, grows: (y: number, x: number, z: number) => number) => {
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
 * A square of the ground (its corner x0, z0 and side, m), as the grass stands on it (turf.ts TUFT_VS): exactly on the ground's triangles, each square of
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
