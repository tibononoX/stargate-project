// The rising camera's trial land: rough, only to walk about in (the real one is docs/GROUND_PLAN.md's, not started). Its planet's land with hills of its
// own, woods with glades and rocks as its gate's climate grows them, made piece by piece from a seed as one walks, endless. In metres, the gate at its
// middle. Pure.
import { seededRandom } from '@stargate/shared';
import { roomiest, VORTEX_DEFAULTS } from '../../lib/vortex.ts';
import { KINDS, type Kind } from './things.ts';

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
/** Ridges: sharp crests, 0 to 1. */
const ridge = (x: number, z: number, n: number) => 1 - Math.abs(2 * noise(x, z, n) - 1);

// The trial's own relief over its planet's (globeGlsl.ts highAt: the same), m: its hills, as much as its ranges give it (`reliefOf`); its uplands cut by
// their valleys, as much as its land is cut (`rugged`); its massifs, as mountainous as its map has it (`belts`); and its finest, only near (`fineOf`). Its
// heights over the gate's ground: nothing of it made to suit the gate (docs/TERRAIN_PLAN.md phase 6, the owner's decision of 2026-12-09).
const hillsOf = (x: number, z: number) => 400 * (noise(x / 1900, z / 1900, 11) - 0.34) + 120 * (noise(x / 620, z / 620, 12) - 0.5) + 34 * (noise(x / 210, z / 210, 13) - 0.5);
const warped = (x: number, z: number): [number, number] => [x + 2600 * (noise(x / 3900, z / 3900, 18) - 0.5), z + 2600 * (noise(x / 3900, z / 3900, 19) - 0.5)];
// (Uplands cut by their valleys: hill country, dissected plateaus.)
const uplandOf = (a: number, b: number) => 420 * (0.6 * ridge(a / 9000, b / 9000, 23) + 0.4 * ridge(a / 3700, b / 3700, 24) - 0.64);
// (A massif, its crests branching over it: seen from above, they were thin walls in loops.)
function peaksOf(a: number, b: number, x: number, z: number): number {
  const r = ridge(a / 5200, b / 5200, 14);
  const s = ridge(a / 2100, b / 2100, 15);
  return 2500 * (0.17 + 0.38 * r * r + 0.25 * (0.3 + 0.7 * r) * s + 0.14 * (0.2 + 0.8 * s) * ridge(a / 860, b / 860, 16) + 0.06 * ridge(x / 340, z / 340, 17));
}
/**
 * Where in its own relief's pattern the gate stands, m (the owner, 2026-12-10: the gate "spawned on a slope", then "make the gate spawn on max -/+1
 * degree slope"): its pattern is the same round every gate, and at its origin its uplands sloped 2.9° and its massifs 21°, so every gate on cut land
 * stood on 3.3° at least, wherever it was placed. Here, found by a search of 80 km square for where its three parts are gentlest at once (within
 * 20 m: its hills 0.6°, its uplands 0.15°, its massifs 1.6°). Nothing of the land bent: the gate stands elsewhere on the same land (globeGlsl.ts
 * highAt: the same).
 */
export const OWN_AT = [13865, 36331] as const;
/** Its own relief's three parts at a place of its pattern (not shifted to the gate: `OWN_AT`), m: hills, uplands, massifs, each at its full. */
export function ownParts(x: number, z: number): [hills: number, uplands: number, massifs: number] {
  const [a, b] = warped(x, z);
  return [hillsOf(x, z), uplandOf(a, b), peaksOf(a, b, x, z)];
}
const fineOf = (x: number, z: number) => 26 * (noise(x / 130, z / 130, 1) - 0.42) + 9 * (noise(x / 47, z / 47, 2) - 0.5) + 1.3 * (noise(x / 13, z / 13, 3) - 0.5) + 0.12 * (noise(x / 3, z / 3, 4) - 0.5);
/**
 * The gate's own ground (the owner's request, 2026-12-09: "make sure the area around the gate is flat +/- 3 or 4 degrees"): its finest bumps evened out to
 * their height at the gate within so far of it, in full from so far, m; its larger relief as it is, the gate standing only where that is `FLAT` (place.ts).
 */
export const APRON = [20, 50] as const;
/** The steepest the gate's own ground may be, within `APRON[0]` of it, degrees (the owner's: within 1°, 2026-12-10; 3.5° before). */
export const FLAT = 1;
const apronAt = (x: number, z: number) => smooth(APRON[0], APRON[1], Math.hypot(x, z));
/** Its finest bumps' height at the gate, m: what its own ground stays at. */
export const FINE_AT_GATE = fineOf(0, 0);
/** How much of its hills it has, by how mountainous it is: its plains smoother than its uplands. */
const reliefOf = (belts: number) => 0.45 + 0.55 * smooth(0, 0.6, belts);
/** The trial's own relief at a place, as mountainous and as cut as that (`belts`, `rugged`); its finest too, or not (the far land's), m. */
export function ownAt(x: number, z: number, belts: number, rugged: number, fine = true): number {
  // (Its finest bumps where they are, evened out round the gate; the rest of its pattern so far on: `OWN_AT`.)
  const f = fine ? fineOf(x, z) : 0;
  [x, z] = [x + OWN_AT[0], z + OWN_AT[1]];
  let h = reliefOf(belts) * hillsOf(x, z) + f;
  if (belts <= 0 && rugged <= 0) return h;
  const [a, b] = warped(x, z);
  if (rugged > 0) h += rugged * uplandOf(a, b);
  if (belts > 0) h += belts * peaksOf(a, b, x, z);
  return h;
}

/** How far round the gate its region is, where its slope is judged, m; and its own ground, within its apron. */
export const REGION = [100, 300] as const;
export const OWN = [5, 10, APRON[0]] as const;
const ringsOf = (radii: readonly number[]) =>
  radii.map((r) => ({
    r,
    parts: Array.from({ length: 16 }, (_, k) => {
      const [x, z] = [OWN_AT[0] + r * Math.cos((k / 16) * 2 * Math.PI), OWN_AT[1] + r * Math.sin((k / 16) * 2 * Math.PI)];
      const [x0, z0] = OWN_AT;
      const [a, b] = warped(x, z);
      const [a0, b0] = warped(x0, z0);
      // (Not its finest bumps: none on its own ground, its apron; local, not its region's slope.)
      return [hillsOf(x, z) - hillsOf(x0, z0), uplandOf(a, b) - uplandOf(a0, b0), peaksOf(a, b, x, z) - peaksOf(a0, b0, x0, z0)];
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
let planetAt: ((x: number, z: number) => { over: number; belts: number; rugged: number }) | null = null;
export const limits = { sea: -Infinity };
/**
 * The gate's own climate, what grows round it (globeGlsl.ts `u_here`: the same): its summer's warmth at its ground, °C, its rain, m a year, how fast
 * its air cools with height, °C a m, Köppen's dry edge there, m a year (climate.ts edgeOf). As a 2D forest's till the planet says.
 */
export const here = { summer: 20, rain: 1.2, lapse: 0.0065, edge: 0.54 };
export const planetLand = (at: typeof planetAt, sea: number, climate: typeof here) => {
  planetAt = at;
  limits.sea = sea;
  Object.assign(here, climate);
  kept.clear();
};
/** Its summer's warmth so high over the gate's ground, °C. */
export const summerAt = (y: number) => here.summer - here.lapse * y;
/** How much woods there can be so high over the gate's ground, 0 to 1: where it rains enough over its dry edge and is warm enough for trees
 * (globeGlsl.ts groundAt's `wet`, biomes.ts biomeAt). */
export const woodyAt = (y: number) => smooth(1, 2.6, here.rain / here.edge) * smooth(7, 10, summerAt(y));
/** How much grass, shrubs and flowers there can be so high, 0 to 1: drier and colder than trees bear. */
export const grassyAt = (y: number) => smooth(0.35, 1.3, here.rain / here.edge) * smooth(3, 7, summerAt(y));

/** The land, m over the gate's ground: the planet's (globe.ts), its hills and its ranges (globeGlsl.ts highAt and overAt: the same). */
export function farHeight(x: number, z: number): number {
  const { over, belts, rugged } = planetAt ? planetAt(x, z) : { over: 0, belts: 0, rugged: 0 };
  return over + ownAt(x, z, belts, rugged, false);
}

export function heightAt(x: number, z: number): number {
  // (Its finest bumps evened out towards their height at the gate, never down to nothing: the gate on the land's own height, in no pit.)
  return farHeight(x, z) + FINE_AT_GATE + (fineOf(x, z) - FINE_AT_GATE) * apronAt(x, z);
}
/** How thick the wood is, 0 to 1: glades in it. */
/**
 * The woods (turf.ts `woodsAt`, the same; the owner, 2026-12-10: one pattern from space to the gate): their country, woods where it is over `over`
 * (the far land's), half of it, so `steep`ly; groves and glades in it (the near land's), their edges so `soft`; `mean`: the share of all the land.
 */
export const WOODS = { at: 0.5, steep: 3, over: 0.4, soft: 0.11, mean: 0.72 } as const;
/** How much of the land the groves cover where their threshold is t: 1 - smoothstep of t between these (measured over 400,000 places). */
export const WOODS_COVER = ['0.14', '0.86'] as const;
/** Wooded country over some hundreds of metres, 0 to 1 (turf.ts `broadAt`). */
export const broadOf = (x: number, z: number) => noise(x / 420, z / 420, 90) * 0.6 + noise(x / 150 + 9, z / 150 + 9, 91) * 0.4;
export const wood = (x: number, z: number) => {
  const t = WOODS.at - WOODS.steep * (broadOf(x, z) - WOODS.over);
  return smooth(t - WOODS.soft, t + WOODS.soft, noise(x / 38, z / 38, 5) * 0.75 + noise(x / 15, z / 15, 6) * 0.25);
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
export const inKawoosh = (x: number, z: number, room: number) => Math.abs(x) < KAWOOSH.wide + KAWOOSH_MARGIN + room && z > -room && z < KAWOOSH.long + KAWOOSH_MARGIN + room;
/** Whether a thing so wide (its room, m) keeps clear of the gate, the DHD and where the kawoosh comes out. */
export const clear = (x: number, z: number, room: number) => Math.hypot(x, z) > GATE_ROOM + room && Math.hypot(x + 4.1, z - 4.6) > DHD_ROOM + room && !inKawoosh(x, z, room);

export function pieceAt(px: number, pz: number): Piece {
  const [x0, z0] = [px * PIECE, pz * PIECE];
  // (One more all round, for how it slopes at its edges.)
  const side = CELLS + 3;
  const step = PIECE / CELLS;
  const heights = new Float32Array(side * side);
  for (let j = 0; j < side; j++) for (let i = 0; i < side; i++) heights[j * side + i] = heightAt(x0 + (i - 1) * step, z0 + (j - 1) * step);
  const random = seededRandom(Math.floor(hash(px, pz, 9) * 2 ** 31), 1);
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
  const spot = (): [number, number] => [x0 + random() * PIECE, z0 + random() * PIECE];
  for (let i = 0; i < 96; i++) {
    const [x, z] = spot();
    const thick = wood(x, z);
    if (random() > thick * 0.9) continue;
    const fir = noise(x / 60, z / 60, 7) + 0.3 * (random() - 0.5) > 0.48;
    const other = random() < 0.45;
    put(fir ? (other ? 'fir2' : 'fir') : other ? 'tree2' : 'tree', x, z, (fir ? 8 : 6.5) * (0.55 + 0.8 * random()), 1.5, woodyAt);
  }
  for (let i = 0; i < 22; i++) {
    const [x, z] = spot();
    if (random() < 0.35 + 0.5 * wood(x, z)) put('bush', x, z, 0.5 + 0.8 * random(), 0.7, grassyAt);
  }
  for (let i = 0; i < 14; i++) {
    const [x, z] = spot();
    const stony = noise(x / 26, z / 26, 8);
    if (stony * stony > random() * 0.9) put(random() < 0.5 ? 'rock' : 'rock2', x, z, 0.25 + 1.9 * random() ** 3, 0.8);
  }
  for (let i = 0; i < 5; i++) {
    const [x, z] = spot();
    if (random() < wood(x, z) * 0.9) put(random() < 0.7 ? 'log' : 'stump', x, z, random() < 0.5 ? 1.2 + 1.8 * random() : 0.8 + 0.7 * random(), 1.2, woodyAt);
  }
  // Small things, each where it would be: ferns and mushrooms under the trees, flowers in drifts in the open, stones where it is stony.
  const small = (n: number, kind: Kind, size: number, more: number, odds: (x: number, z: number) => number, grows: (y: number) => number) => {
    for (let i = 0; i < n; i++) {
      const [x, z] = spot();
      if (random() < odds(x, z)) put(kind, x, z, size + more * random(), 0, grows);
    }
  };
  small(150, 'fern', 0.35, 0.4, (x, z) => wood(x, z) * smooth(0.42, 0.62, noise(x / 9, z / 9, 41)), woodyAt);
  small(40, 'mushroom', 0.08, 0.09, (x, z) => 0.12 + 0.6 * wood(x, z) * smooth(0.5, 0.7, noise(x / 5, z / 5, 42)), woodyAt);
  small(120, 'stone', 0.1, 0.4, (x, z) => 0.16 + 0.8 * smooth(0.5, 0.75, noise(x / 26, z / 26, 8)), () => 1);
  small(260, 'tuft', 0.24, 0.24, (x, z) => (1 - 0.6 * wood(x, z)) * smooth(0.42, 0.66, noise(x / 7, z / 7, 10)), grassyAt);
  const drift = (n: number) => (x: number, z: number) => (1 - 0.85 * wood(x, z)) * (0.04 + smooth(0.52, 0.74, noise(x / 11, z / 11, n) * 0.7 + noise(x / 3, z / 3, n + 9) * 0.3));
  small(420, 'yellow', 0.2, 0.14, drift(43), grassyAt);
  small(220, 'orange', 0.2, 0.14, drift(44), grassyAt);
  small(260, 'white', 0.18, 0.12, drift(45), grassyAt);
  return { x: x0, z: z0, heights, things: Object.fromEntries(KINDS.map((k) => [k, new Float32Array(lists[k])])) as Record<Kind, Float32Array> };
}

/** The ground as it is drawn (`groundOfPiece`: triangles of 2 m), which `heightAt` is up to 5 cm off: what one stands on. */
const kept = new Map<string, number>();
export function groundAt(x: number, z: number): number {
  const step = PIECE / CELLS;
  const [i, j] = [Math.floor(x / step), Math.floor(z / step)];
  const [u, v] = [x / step - i, z / step - j];
  const at = (a: number, b: number) => {
    const key = `${a},${b}`;
    let h = kept.get(key);
    if (h === undefined) {
      if (kept.size > 12000) kept.clear();
      kept.set(key, (h = heightAt(a * step, b * step)));
    }
    return h;
  };
  const [right, down] = [at(i + 1, j), at(i, j + 1)];
  if (u + v < 1) {
    const here = at(i, j);
    return here + (right - here) * u + (down - here) * v;
  }
  const far = at(i + 1, j + 1);
  return far + (down - far) * (1 - u) + (right - far) * (1 - v);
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
