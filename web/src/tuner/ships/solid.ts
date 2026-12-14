// The puddle jumper as one who walks meets it (docs/jumper-plan/09-flight.md, phase 2; the owner, 2026-12-14: "The jumper will need accurate physics"),
// worked out from its own triangles, in its own frame (m; y 0 the hull's floor line, the ground STANDS under it parked): every triangle sampled a few
// centimetres apart into columns 4 cm square (`CELL`); in each column, the heights where something is, in runs (a gap of more than `GAP` parts two);
// those between the ground's step and the head of one standing on its floor (`BAND`) laid as boxes he bumps into (lib/character/ground.ts `Solid`: its
// top and its underside, `low`), the like ones side by side merged into one. What he stands on: its floors at their own height, its ramp down a slope
// along it. The door's two leaves apart, slid as far as the door is open; the ramp shut, a wall in its doorway, down, a slope; on its way, the wall
// still, and all it sweeps on its way down, from its hinge to where its end rests (docs/jumper-plan/09-flight.md, phase 3). And how far a camera can go back from a place before it meets something (`clearFor`). Pure.
import { BULKHEAD, FLOOR } from './cabin.ts';
import type { Level } from './detail.ts';
import { inOne, leafAt, type Jumper } from './jumper.ts';
import { STRIDE } from './mesh.ts';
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
/** How much higher than the ground one steps without a jump, how tall one is standing (lib/character/ground.ts STEP, TALL), m. */
const STEP = 0.22;
const TALL = 1.84;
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

/** What stands in the way of one on the ground beside it (`stands` m under its frame) or on its floor: from a step over the ground to a head over the floor. */
export const bandOf = (stands: number): [number, number] => [-stands + STEP, FLOOR + 0.02 + TALL];

/**
 * All of it as he meets it, `stands` m over the ground, ramp down so far as that leaves it (ramp.ts `rampDown`): what never moves (its hull, its cabin,
 * its windshield, its pods and weapon bays in) in columns and boxes; each leaf of its door shut, apart; its ramp shut; its floors; its ramp down, a slope.
 */
export type ShipSolid = {
  cells: Cells;
  fixed: Box[];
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
  const fixed = cellsOf(inOne({ ...j, solid: concat(j.solid, j.glass), ramp: NONE, leaves: [] }, 0, 0, 1, 0), [-stands - 0.1, Infinity]);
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
  return { cells: fixed, fixed: boxesOf(fixed, band), leaves, shut, floors, deck, down };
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

/** What its ramp sweeps on its way, from shut to down: as wide as its deck and a little more, from its end down to its hinge, from the ground to over its doorway. */
export const sweptBy = (s: ShipSolid): Box => ({ x0: s.deck.x0 - 0.12, x1: s.deck.x1 + 0.12, z0: s.deck.z0 - 0.05, z1: s.deck.z1, low: s.deck.top0 - 0.3, top: FLOOR + 2.3 });

/** As it is now, its ramp turned down so far (radians), its door so far open: what is stood on, what is bumped into, and of that what moves. */
export function solidNow(s: ShipSolid, { turn, door }: { turn: number; door: number }): { floors: Floor[]; boxes: Box[]; moving: Box[]; parts: { ramp: Box[]; door: Box[] } } {
  const down = turn >= s.down - 1e-3;
  const leaves = s.leaves.flatMap(({ side, boxes }) => {
    const dx = leafAt(side, door)[0];
    return boxes.map((b) => ({ ...b, x0: b.x0 + dx, x1: b.x1 + dx }));
  });
  const ramp = [...(down ? [] : s.shut), ...(turn > 1e-3 && !down ? [sweptBy(s)] : [])];
  const moving = [...leaves, ...ramp];
  return { floors: down ? [...s.floors, s.deck] : s.floors, boxes: [...s.fixed, ...moving], moving, parts: { ramp, door: leaves } };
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
