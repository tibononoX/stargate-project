// The puddle jumper as one who walks meets it (docs/jumper-plan/09-flight.md, phase 2; the owner, 2026-12-14: "The jumper will need accurate physics"),
// worked out from its own triangles, in its own frame (m; y 0 the hull's floor line, the ground STANDS under it parked): every triangle sampled a few
// centimetres apart into columns 4 cm square (`CELL`); in each column, the heights where something is, in runs (a gap of more than `GAP` parts two);
// those over the ground's step laid as boxes he bumps into (lib/character/ground.ts `Solid`: its top and its underside, `low`), the like ones side by
// side merged into one. What he stands on: its floors at their own height, its ramp down a slope along it, and the top of whatever has room over it (its
// hull's outside, a bench), so that one who jumps onto it lands there (the owner, 2026-12-14: "I managed to clip through the nose of the jumper as I was
// trying to jump on it"). The door's two leaves apart, slid as far as the door is open; the ramp shut, a wall in its doorway, down, a slope and its plate
// as it rests (its sides stop one); on its way, its plate where it is, in slices along it (the owner: "Ramp collision only switches when it's fully open, it should follow the ramp's position"). The
// cockpit's seats each one slim box, not their own triangles: their arms let one pass between them (the owner: "minimize the seats width collision so the
// player can pass in the middle"). And how far a camera can go back from a place before it meets something (`clearFor`). Pure.
import { BULKHEAD, FLOOR } from './cabin.ts';
import type { Level } from './detail.ts';
import { inOne, leafAt, type Jumper } from './jumper.ts';
import { MAT, STRIDE } from './mesh.ts';
import { SEATS } from './cockpit.ts';
import { RAMP } from './ramp.ts';
import { WALL } from './room.ts';

type V3 = readonly [number, number, number];
/** A box in its own frame: across it (x), along it (z), from its underside to its top (y), m. */
export type Box = { x0: number; x1: number; z0: number; z1: number; low: number; top: number };
/** What is stood on, its top level, or sloping along it from `top0` at `z0` to `top1` at `z1`. */
export type Floor = { x0: number; x1: number; z0: number; z1: number; top0: number; top1: number };

/** How wide a column is, m; how far apart the samples of a triangle are, of it; how wide a gap parts two runs in one column, m. */
export const CELL = 0.04;
const SPACING = 0.6;
export const GAP = 0.2;
/** How much higher than the ground one steps without a jump (lib/character/ground.ts STEP), m. */
const STEP = 0.22;
/** A run's ends, rounded out to so much, m: boxes that differ by less are merged. */
const ROUND = 0.02;

/** Columns over its plan: their corner, how many across and along; each one's runs (`at[k]` to `at[k + 1]`, by twos in `runs`: from, to). */
export type Cells = { x0: number; z0: number; nx: number; nz: number; at: Uint32Array; runs: Float32Array };

/** The columns of some triangles (STRIDE floats a corner), only what lies within `band` (y, m): sampled no further apart than `SPACING` of a column. */
export function cellsOf(data: Float32Array, band: readonly [number, number]): Cells {
  let [x0, x1, z0, z1] = [Infinity, -Infinity, Infinity, -Infinity];
  for (let i = 0; i < data.length; i += STRIDE) {
    [x0, x1, z0, z1] = [Math.min(x0, data[i]!), Math.max(x1, data[i]!), Math.min(z0, data[i + 2]!), Math.max(z1, data[i + 2]!)];
  }
  if (!(x1 >= x0)) return { x0: 0, z0: 0, nx: 0, nz: 0, at: new Uint32Array(1), runs: new Float32Array(0) };
  const nx = Math.floor((x1 - x0) / CELL) + 1;
  const nz = Math.floor((z1 - z0) / CELL) + 1;
  const heights: number[][] = Array.from({ length: nx * nz }, () => []);
  const step = CELL * SPACING;
  const put = (x: number, y: number, z: number) => {
    if (y < band[0] || y > band[1]) return;
    const [i, j] = [Math.min(nx - 1, Math.max(0, Math.floor((x - x0) / CELL))), Math.min(nz - 1, Math.max(0, Math.floor((z - z0) / CELL)))];
    heights[j * nx + i]!.push(y);
  };
  for (let i = 0; i < data.length; i += STRIDE * 3) {
    const [ax, ay, az, bx, by, bz, cx, cy, cz] = [data[i]!, data[i + 1]!, data[i + 2]!, data[i + STRIDE]!, data[i + STRIDE + 1]!, data[i + STRIDE + 2]!, data[i + 2 * STRIDE]!, data[i + 2 * STRIDE + 1]!, data[i + 2 * STRIDE + 2]!];
    if (Math.max(ay, by, cy) < band[0] || Math.min(ay, by, cy) > band[1]) continue;
    // (Along its first two edges each by its own length, then its third: a long thin one costs no more than its area.)
    const nu = Math.max(1, Math.ceil(Math.hypot(bx - ax, by - ay, bz - az) / step));
    const nv = Math.max(1, Math.ceil(Math.hypot(cx - ax, cy - ay, cz - az) / step));
    for (let u = 0; u <= nu; u++)
      for (let v = 0; v <= nv; v++) {
        const [s, t] = [u / nu, v / nv];
        if (s + t > 1 + 1e-9) break;
        put(ax + (bx - ax) * s + (cx - ax) * t, ay + (by - ay) * s + (cy - ay) * t, az + (bz - az) * s + (cz - az) * t);
      }
    const nw = Math.max(1, Math.ceil(Math.hypot(cx - bx, cy - by, cz - bz) / step));
    for (let w = 1; w < nw; w++) put(bx + ((cx - bx) * w) / nw, by + ((cy - by) * w) / nw, bz + ((cz - bz) * w) / nw);
  }
  const at = new Uint32Array(nx * nz + 1);
  const runs: number[] = [];
  heights.forEach((h, k) => {
    at[k] = runs.length / 2;
    if (!h.length) return;
    h.sort((a, b) => a - b);
    let from = h[0]!;
    for (let i = 1; i <= h.length; i++)
      if (i === h.length || h[i]! - h[i - 1]! > GAP) {
        runs.push(from, h[i - 1]!);
        if (i < h.length) from = h[i]!;
      }
  });
  at[nx * nz] = runs.length / 2;
  return { x0, z0, nx, nz, at, runs: Float32Array.from(runs) };
}

/** The runs of the column a place is in (from, to by twos; none outside them). */
export function runsAt(c: Cells, x: number, z: number): Float32Array {
  const [i, j] = [Math.floor((x - c.x0) / CELL), Math.floor((z - c.z0) / CELL)];
  if (i < 0 || j < 0 || i >= c.nx || j >= c.nz) return new Float32Array(0);
  const k = j * c.nx + i;
  return c.runs.subarray(c.at[k]! * 2, c.at[k + 1]! * 2);
}

/** The columns as boxes, what of each run is within `band`: its ends rounded out (`ROUND`), the same ones side by side merged into rectangles, row by row. */
export function boxesOf(c: Cells, band: readonly [number, number] = [-Infinity, Infinity]): Box[] {
  const keyed = new Map<string, Set<number>>();
  for (let k = 0; k < c.nx * c.nz; k++)
    for (let r = c.at[k]!; r < c.at[k + 1]!; r++) {
      const [from, to] = [Math.max(band[0], c.runs[r * 2]!), Math.min(band[1], c.runs[r * 2 + 1]!)];
      if (from > to) continue;
      const key = `${Math.floor(from / ROUND)},${Math.ceil(to / ROUND)}`;
      let set = keyed.get(key);
      if (!set) keyed.set(key, (set = new Set()));
      set.add(k);
    }
  const out: Box[] = [];
  for (const [key, set] of keyed) {
    const [lo, hi] = key.split(',').map((v) => Number(v) * ROUND) as [number, number];
    for (const k of [...set].sort((a, b) => a - b)) {
      if (!set.has(k)) continue;
      const [i, j] = [k % c.nx, Math.floor(k / c.nx)];
      let w = 1;
      while (i + w < c.nx && set.has(k + w)) w++;
      let h = 1;
      while (j + h < c.nz && Array.from({ length: w }, (_, d) => k + h * c.nx + d).every((q) => set.has(q))) h++;
      for (let b = 0; b < h; b++) for (let a = 0; a < w; a++) set.delete(k + b * c.nx + a);
      out.push({ x0: c.x0 + i * CELL, x1: c.x0 + (i + w) * CELL, z0: c.z0 + j * CELL, z1: c.z0 + (j + h) * CELL, low: lo, top: hi });
    }
  }
  return out;
}

/** What stands in the way of one on the ground beside it (`stands` m under its frame), on its floor or on it: all over a step over the ground. */
export const bandOf = (stands: number): [number, number] => [-stands + STEP, Infinity];
/** How much room over the top of something lets one land on it, m; what lies within so much over its floor is the floor's. */
const ROOM_OVER = 1.0;
const ON_FLOOR = 0.05;
/** The tops of its columns' runs with room over them, over its floor, as what is stood on: the like ones side by side merged, each as high as its highest. */
export function topsOf(c: Cells): Floor[] {
  const keyed = new Map<number, Set<number>>();
  for (let k = 0; k < c.nx * c.nz; k++)
    for (let r = c.at[k]!; r < c.at[k + 1]!; r++) {
      const top = c.runs[r * 2 + 1]!;
      const over = r + 1 < c.at[k + 1]! ? c.runs[(r + 1) * 2]! : Infinity;
      if (top < FLOOR + ON_FLOOR || over - top < ROOM_OVER) continue;
      const key = Math.ceil(top / ROUND);
      let set = keyed.get(key);
      if (!set) keyed.set(key, (set = new Set()));
      set.add(k);
    }
  const out: Floor[] = [];
  for (const [key, set] of keyed)
    for (const k of [...set].sort((a, b) => a - b)) {
      if (!set.has(k)) continue;
      const [i, j] = [k % c.nx, Math.floor(k / c.nx)];
      let w = 1;
      while (i + w < c.nx && set.has(k + w)) w++;
      let h = 1;
      while (j + h < c.nz && Array.from({ length: w }, (_, d) => k + h * c.nx + d).every((q) => set.has(q))) h++;
      for (let b = 0; b < h; b++) for (let a = 0; a < w; a++) set.delete(k + b * c.nx + a);
      out.push({ x0: c.x0 + i * CELL, x1: c.x0 + (i + w) * CELL, z0: c.z0 + j * CELL, z1: c.z0 + (j + h) * CELL, top0: key * ROUND, top1: key * ROUND });
    }
  return out;
}

/**
 * All of it as he meets it, `stands` m over the ground, ramp down so far as that leaves it (ramp.ts `rampDown`): what never moves (its hull, its cabin,
 * its windshield, its pods and weapon bays in) in columns and boxes; each leaf of its door shut, apart; its ramp shut; its floors; its ramp down, a slope.
 */
export type ShipSolid = {
  cells: Cells;
  fixed: Box[];
  /** The tops of what never moves, with room over them (`topsOf`). */
  tops: Floor[];
  leaves: { side: 1 | -1; boxes: Box[] }[];
  shut: Box[];
  floors: Floor[];
  deck: Floor;
  /** How far down its ramp is when it rests on the ground, radians. */
  down: number;
};
const NONE = new Float32Array(0);
export function solidOf(j: Jumper, stands: number, down: number): ShipSolid {
  const band = bandOf(stands);
  const bare: Jumper = { ...j, solid: NONE, glass: NONE, ramp: NONE, pods: [], weapons: [], leaves: [] };
  // (All its height, for a camera's way; what is in the band, for the boxes.)
  const fixed = cellsOf(withoutSeats(inOne({ ...j, solid: concat(j.solid, j.glass), ramp: NONE, leaves: [] }, 0, 0, 1, 0)), [-stands - 0.1, Infinity]);
  const leaves = j.leaves.map((leaf) => ({ side: leaf.side, boxes: boxesOf(cellsOf(inOne({ ...bare, leaves: [leaf] }, 0, 0, 0, 0), band)) }));
  const shut = boxesOf(cellsOf(inOne({ ...bare, ramp: j.ramp }, 0), band));
  // (Its floors: as high as the cabin's floor is laid in each room, its mats on it aft; fore to where the cockpit's floor ends under its desks.)
  const floorTop = (z0: number, z1: number) => {
    let top = FLOOR;
    for (let z = z0; z < z1; z += CELL) for (let x = -0.3; x <= 0.3; x += CELL) for (const [, to] of pairs(runsAt(fixed, x, z))) if (to >= FLOOR - 0.01 && to < FLOOR + 0.04) top = Math.max(top, to);
    return top;
  };
  let end = BULKHEAD;
  while (pairs(runsAt(fixed, 0.01, end + CELL)).some(([from, to]) => from <= FLOOR + 0.01 && to >= FLOOR - 0.01)) end += CELL;
  const [hinge, wall] = [RAMP.hinge[1], WALL[0]![0]];
  const floors: Floor[] = [
    { x0: -wall, x1: wall, z0: hinge, z1: BULKHEAD, top0: 0, top1: 0 },
    { x0: -wall, x1: wall, z0: BULKHEAD - 0.6, z1: end, top0: 0, top1: 0 },
  ].map((f) => {
    const top = floorTop(f.z0 + 0.3, f.z1 - 0.3);
    return { ...f, top0: top, top1: top };
  });
  // (Its ramp down: the top of its middle, a line from its end to its hinge, fitted to it.)
  const ramp = cellsOf(inOne({ ...bare, ramp: j.ramp }, down), [-stands - 0.1, FLOOR + 0.1]);
  const tops: [number, number][] = [];
  for (let z = ramp.z0 + CELL / 2; z < hinge - 0.1; z += CELL) {
    let top = -Infinity;
    for (let x = -0.3; x <= 0.3; x += CELL) for (const [, to] of pairs(runsAt(ramp, x, z))) top = Math.max(top, to);
    if (Number.isFinite(top)) tops.push([z, top]);
  }
  const [a, b] = fit(tops);
  const z0 = ramp.z0;
  const deck: Floor = { x0: -0.78, x1: 0.78, z0, z1: hinge, top0: a + b * z0, top1: a + b * hinge };
  return { cells: fixed, fixed: [...boxesOf(fixed, band), ...seatBoxes()], tops: topsOf(fixed), leaves, shut, floors, deck, down };
}

/** A cockpit's seat as one walks by it: as wide as its cushion and its back, not its arms; from behind its back to its cushion's front edge, as high as its head (seat.ts, grown). */
export const SLIM = { half: 0.2, behind: 0.12, ahead: 0.5, high: 1.06 } as const;
export const seatBoxes = (): Box[] =>
  SEATS.map(({ x, d }) => ({ x0: x - SLIM.half, x1: x + SLIM.half, z0: BULKHEAD + d - SLIM.behind, z1: BULKHEAD + d + SLIM.ahead, low: FLOOR, top: FLOOR + SLIM.high }));
/** Some triangles but the cockpit's seats' own (their material, within so much of each). */
function withoutSeats(data: Float32Array): Float32Array {
  const kept: number[] = [];
  const near = (x: number, z: number) => SEATS.some((q) => Math.abs(x - q.x) < 0.45 && z > BULKHEAD + q.d - 0.3 && z < BULKHEAD + q.d + 0.7);
  for (let i = 0; i < data.length; i += STRIDE * 3) {
    const seat = data[i + 13] === MAT.seat && near((data[i]! + data[i + STRIDE]! + data[i + 2 * STRIDE]!) / 3, (data[i + 2]! + data[i + STRIDE + 2]! + data[i + 2 * STRIDE + 2]!) / 3);
    if (!seat) for (let k = 0; k < STRIDE * 3; k++) kept.push(data[i + k]!);
  }
  return Float32Array.from(kept);
}

/** Its triangles one after another. */
function concat(a: Float32Array, b: Float32Array): Float32Array {
  const out = new Float32Array(a.length + b.length);
  out.set(a);
  out.set(b, a.length);
  return out;
}
const pairs = (r: Float32Array): [number, number][] => Array.from({ length: r.length / 2 }, (_, i) => [r[i * 2]!, r[i * 2 + 1]!]);
/** The straight line nearest some points (least squares): where it crosses 0, how much it rises a metre. */
function fit(p: readonly [number, number][]): [number, number] {
  const n = p.length || 1;
  const [mx, my] = [p.reduce((s, q) => s + q[0], 0) / n, p.reduce((s, q) => s + q[1], 0) / n];
  const [sxy, sxx] = [p.reduce((s, q) => s + (q[0] - mx) * (q[1] - my), 0), p.reduce((s, q) => s + (q[0] - mx) ** 2, 0) || 1];
  const b = sxy / sxx;
  return [my - b * mx, b];
}

/** Its ramp's plate, how thick under its walked side, m (its end's top over the ground it rests on); in how many slices along it it is met on its way. */
const PLATE = 0.15;
const SLICES = 24;
/** A place of its ramp as it is when down (y, z) where it is once turned so far (radians): turned about its hinge as ramp.ts `rampAt` turns it. */
function turnedTo(s: ShipSolid, [y, z]: readonly [number, number], turn: number): [number, number] {
  const a = turn - s.down;
  const [c, n] = [Math.cos(a), Math.sin(a)];
  const [up, along] = [y - RAMP.hinge[0], z - RAMP.hinge[1]];
  return [RAMP.hinge[0] + up * c + along * n, RAMP.hinge[1] - up * n + along * c];
}
/**
 * Its ramp's plate on its way, so far turned down (between shut and down): its walked side the line its deck has down, turned about the hinge, `PLATE`
 * thick under it, in `SLICES` boxes along it, each from the lowest to the highest of it there.
 */
export function plateAt(s: ShipSolid, turn: number): Box[] {
  return plateOf(s, turn).boxes;
}
/** The steepest its plate is walked on, on its way, radians: steeper, nothing of it is stood on and one stays on the cabin's floor by its hinge. */
export const WALKED = (35 * Math.PI) / 180;
/**
 * Its plate on its way: in slices (`plateAt`); its walked side, each slice's part of it a slope along it, while it is no steeper than `WALKED`; else a
 * sill at its hinge, across its doorway, from its floor up: one stops there, on the floor, and does not step off its edge onto a plate too steep.
 */
export function plateOf(s: ShipSolid, turn: number): { boxes: Box[]; floors: Floor[] } {
  const [end, hinge] = [turnedTo(s, [s.deck.top0, s.deck.z0], turn), turnedTo(s, [s.deck.top1, s.deck.z1], turn)] as const;
  // (Under its walked side: down when it is down, turned with it.)
  const [dy, dz] = [hinge[0] - end[0], hinge[1] - end[1]];
  const l = Math.hypot(dy, dz) || 1;
  let [ny, nz] = [-dz / l, dy / l];
  const [dn] = turnedTo(s, [s.deck.top1 - 1, s.deck.z1], turn).map((v, i) => v - hinge[i]!);
  if (ny * dn! < 0) [ny, nz] = [-ny, -nz];
  const at = (u: number, under: number): [number, number] => [end[0] + dy * u + ny * PLATE * under, end[1] + dz * u + nz * PLATE * under];
  const [x0, x1] = [s.deck.x0 - 0.06, s.deck.x1 + 0.06];
  const boxes = Array.from({ length: SLICES }, (_, i): Box => {
    const corners = [at(i / SLICES, 0), at((i + 1) / SLICES, 0), at(i / SLICES, 1), at((i + 1) / SLICES, 1)];
    const ys = corners.map((p) => p[0]);
    const zs = corners.map((p) => p[1]);
    return { x0, x1, z0: Math.min(...zs), z1: Math.max(...zs), low: Math.min(...ys), top: Math.max(...ys) };
  });
  if (Math.atan2(Math.abs(dy), Math.abs(dz)) > WALKED) {
    const sill: Box = { x0: x0 - 0.1, x1: x1 + 0.1, z0: RAMP.hinge[1] - 0.3, z1: RAMP.hinge[1], low: FLOOR - 0.5, top: FLOOR + 2.1 };
    return { boxes: [...boxes, sill], floors: [] };
  }
  const floors = Array.from({ length: SLICES }, (_, i): Floor => {
    const [a, b] = [at(i / SLICES, 0), at((i + 1) / SLICES, 0)];
    const [lo, hi] = a[1] <= b[1] ? [a, b] : [b, a];
    return { x0, x1, z0: lo[1], z1: Math.max(hi[1], lo[1] + 1e-6), top0: lo[0], top1: hi[0] };
  });
  return { boxes, floors };
}

/** How wide each edge of its ramp is, down, as one bumps into it from its side, m. */
const EDGE = 0.1;
/** What its ramp sweeps on its way, from shut to down: as wide as its deck and a little more, from its end down to its hinge, from the ground to over its doorway. */
export const sweptBy = (s: ShipSolid): Box => ({ x0: s.deck.x0 - 0.12, x1: s.deck.x1 + 0.12, z0: s.deck.z0 - 0.05, z1: s.deck.z1 + 0.02, low: s.deck.top0 - 0.3, top: FLOOR + 2.3 });

/** As it is now, its ramp turned down so far (radians), its door so far open: what is stood on, what is bumped into, and of that what moves. */
export function solidNow(s: ShipSolid, { turn, door }: { turn: number; door: number }): { floors: Floor[]; boxes: Box[]; moving: Box[]; parts: { ramp: Box[]; door: Box[] } } {
  const down = turn >= s.down - 1e-3;
  const leaves = s.leaves.flatMap(({ side, boxes }) => {
    const dx = leafAt(side, door)[0];
    return boxes.map((b) => ({ ...b, x0: b.x0 + dx, x1: b.x1 + dx }));
  });
  const plate = !down && turn > 1e-3 ? plateOf(s, turn) : null;
  // (Down, its plate's two edges as it rests: one walking into its side is stopped by it, or steps onto it where it is low enough (the owner: "there
  // is a problem with the ramp's collision, I keep going through it (when opened)": down it had been stood on alone, its deck, and walked through); up it
  // from its end, its deck alone, its slope (the owner: "we just need to be able to walk up the ramp": its whole plate met him a slice ahead of his feet);
  // its end slice whole, not walked under where it is higher than one gets up onto.)
  const ramp = down ? plateAt(s, s.down).flatMap((b, i) => (i === 0 ? [b] : [{ ...b, x1: b.x0 + EDGE }, { ...b, x0: b.x1 - EDGE }])) : plate ? plate.boxes : s.shut;
  const moving = [...leaves, ...ramp];
  return { floors: [...(down ? [...s.floors, s.deck] : s.floors), ...(plate?.floors ?? []), ...s.tops], boxes: [...s.fixed, ...moving], moving, parts: { ramp, door: leaves } };
}

/**
 * How far from a place (its own frame) a camera can go back along a way (a unit long) before it comes within `keep` of what is there (its columns, its
 * door's leaves and its ramp shut as they are now: `solidNow`'s `moving`), at most `far`.
 */
export function clearFor(s: ShipSolid, boxes: readonly Box[], from: V3, way: V3, far: number, keep = 0.25): number {
  const step = CELL * 0.75;
  const hit = (x: number, y: number, z: number) => {
    for (const [lo, hi] of pairs(runsAt(s.cells, x, z))) if (y >= lo - 0.06 && y <= hi + 0.06) return true;
    return boxes.some((b) => x >= b.x0 && x <= b.x1 && z >= b.z0 && z <= b.z1 && y >= b.low - 0.06 && y <= b.top + 0.06);
  };
  for (let d = step; d < far + keep; d += step) if (hit(from[0] + way[0] * d, from[1] + way[1] * d, from[2] + way[2] * d)) return Math.max(0, d - keep);
  return far;
}

/** The level its triangles are taken from: the finest, as it is made. */
export const SOLID_LEVEL: Level = 0;
