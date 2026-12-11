// The puddle jumper (the owner's request, 2026-12-10), its drive pods in: Atlantis's little ship, made to go through a gate. Redone from
// scratch on 2026-12-11 on the show's own pictures of the full-size set piece (docs/JUMPER_PLAN.md), its shape fitted through cameras fitted
// to them and to the owner's card of the screen-used model, nothing of anyone's model copied. Its hull is one tube, flat under, its nose cut
// aslant by its face, a chin under that, its rear leaning the other way. Each corner: place, normal, colour, then where it is in its own
// frame and how big that is (m, for glShip.ts's shading of walls), its material, its edges, a number of its own. Pure.

import { area2, inset, pieces, ribbon, triangles, type Surface } from './relief.ts';

type V3 = [number, number, number];
type P2 = [number, number];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const mul = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const unit = (a: V3): V3 => mul(a, 1 / (Math.hypot(a[0], a[1], a[2]) || 1));

/** Floats a corner. */
export const STRIDE = 16;
/** Materials, as glShip.ts paints them. */
export const MAT = { hull: 0, gap: 1, bezel: 2, glass: 3, cabin: 4, lamp: 5, seat: 6, engine: 7, belly: 8, beacon: 9, floor: 10 } as const;
const COLOURS: Record<number, V3> = {
  // (The set piece's olive grey, as the clips in the forest show it in a plain daylight.)
  [MAT.hull]: [0.31, 0.31, 0.27],
  [MAT.gap]: [0.1, 0.11, 0.09],
  [MAT.bezel]: [0.42, 0.33, 0.2],
  [MAT.glass]: [0.1, 0.11, 0.08],
  [MAT.cabin]: [0.31, 0.3, 0.27],
  [MAT.lamp]: [1, 0.93, 0.62],
  // (The cockpit's seats are a light grey on the set's still through the windshield, 36.)
  [MAT.seat]: [0.4, 0.4, 0.39],
  [MAT.engine]: [0.86, 0.94, 1],
  [MAT.belly]: [0.14, 0.15, 0.15],
  [MAT.beacon]: [1, 0.16, 0.1],
  [MAT.floor]: [0.2, 0.2, 0.19],
};
/** A corner's edges for glShip.ts: none here but walls (`WALL`, darker to their foot); its cell marks are kept for its shader. */
export const EDGE = { none: 0, foot: 1, rim: 2, seam: 3 } as const;
export const SPLIT = 1024;
export const CORNERS = 4096;
export const WALL = -1;

/**
 * Its shape, m: its length from its nose's lip to its roof's rear edge, its width and height (its pods in); how high it is widest; how round
 * its section is over that and under it (a superellipse's power each), how wide it is flat under; its nose's face from its lip (so high) up
 * and back to the roof (so far back), the chin under the lip back to the floor (so far back); its rear leaning out from the floor to the
 * roof (so far).
 */
export type Shape = { long: number; wide: number; tall: number; waist: number; top: number; low: number; keel: number; lip: number; noseRun: number; chinRun: number; rearRun: number };
export const SHAPE: Shape = { long: 8.68, wide: 3.61, tall: 2.73, waist: 1.24, top: 1.87, low: 1.86, keel: 0.88, lip: 0.59, noseRun: 3.53, chinRun: 0.42, rearRun: 1.17 };
/** How big it is, its pods in. */
export const JUMPER = { long: SHAPE.long, wide: SHAPE.wide, tall: SHAPE.tall } as const;

/** Its section, as a superellipse over its waist and another under it, cut flat at the floor: that one's half-height. */
function lowAxis(s: Shape) {
  const a = s.wide / 2;
  return s.waist / Math.pow(1 - Math.pow(Math.min(s.keel / a, 0.999), s.low), 1 / s.low);
}
/** Its half-width so high up. */
export function halfAt(y: number, s: Shape = SHAPE): number {
  const a = s.wide / 2;
  if (y >= s.waist) return a * Math.pow(Math.max(0, 1 - Math.pow((y - s.waist) / (s.tall - s.waist), s.top)), 1 / s.top);
  return a * Math.pow(Math.max(0, 1 - Math.pow((s.waist - y) / lowAxis(s), s.low)), 1 / s.low);
}

/**
 * Its section's right half (its port side, +x), from the middle of its floor round to the middle of its roof: corners some `step` apart along
 * it, each with the way out of it, and how far round it is (m from the floor's middle). Heights in `keep` get a corner of their own.
 */
export function section(s: Shape = SHAPE, step = 0.04, keep: readonly number[] = []): { p: P2; n: P2; s: number }[] {
  const a = s.wide / 2;
  const b = lowAxis(s);
  const fine: P2[] = [];
  for (let k = 0; k <= 200; k++) fine.push([(s.keel * k) / 200, 0]);
  const t0 = Math.asin(Math.pow(Math.min(1, s.waist / b), s.low / 2));
  for (let k = 1; k <= 2000; k++) {
    const t = t0 * (1 - k / 2000);
    fine.push([a * Math.pow(Math.cos(t), 2 / s.low), s.waist - b * Math.pow(Math.sin(t), 2 / s.low)]);
  }
  for (let k = 1; k <= 2000; k++) {
    const t = (k / 2000) * (Math.PI / 2);
    fine.push([a * Math.pow(Math.cos(t), 2 / s.top), s.waist + (s.tall - s.waist) * Math.pow(Math.sin(t), 2 / s.top)]);
  }
  fine[fine.length - 1] = [0, s.tall];
  // (Along it, m; then corners every `step`, and at the heights kept.)
  const along = [0];
  for (let i = 1; i < fine.length; i++) along.push(along[i - 1]! + Math.hypot(fine[i]![0] - fine[i - 1]![0], fine[i]![1] - fine[i - 1]![1]));
  const total = along[along.length - 1]!;
  const marks = new Set<number>();
  const n = Math.max(8, Math.round(total / step));
  for (let k = 0; k <= n; k++) marks.add((total * k) / n);
  for (const y of keep)
    for (let i = 1; i < fine.length; i++) {
      const [p, q] = [fine[i - 1]!, fine[i]!];
      if ((p[1] - y) * (q[1] - y) < 0 || (q[1] === y && p[1] !== y)) marks.add(along[i - 1]! + ((y - p[1]) / (q[1] - p[1])) * (along[i]! - along[i - 1]!));
    }
  const sorted = [...marks].sort((x, y) => x - y).filter((m, i, l) => i === 0 || m - l[i - 1]! > 1e-4);
  const out: { p: P2; n: P2; s: number }[] = [];
  let i = 1;
  for (const m of sorted) {
    while (i < fine.length - 1 && along[i]! < m) i++;
    const t = (m - along[i - 1]!) / (along[i]! - along[i - 1]! || 1);
    out.push({ p: [fine[i - 1]![0] + (fine[i]![0] - fine[i - 1]![0]) * t, fine[i - 1]![1] + (fine[i]![1] - fine[i - 1]![1]) * t], n: [0, 0], s: m });
  }
  // (The way out: square to the chord through its neighbours; straight down on the floor, straight up at the roof's middle.)
  for (let k = 0; k < out.length; k++) {
    const [p, q] = [out[Math.max(0, k - 1)]!.p, out[Math.min(out.length - 1, k + 1)]!.p];
    const [dx, dy] = [q[0] - p[0], q[1] - p[1]];
    const l = Math.hypot(dx, dy) || 1;
    out[k]!.n = out[k]!.p[1] < 1e-9 ? [0, -1] : k === out.length - 1 ? [0, 1] : [dy / l, -dx / l];
  }
  return out;
}

/**
 * Its face, traced on the show's still of the set piece from in front (54), laid flat on the face through the owner's camera
 * (docs/JUMPER_PLAN.md): across (m, its port side +) and up the face from the lip (m). The rim, the skin where the nose is cut, so wide;
 * the face set back in it so far. The windshield's glass and its bronze frame, stepped at its head and its foot; grooves across the face
 * (so wide); the hood standing out over its top; fins down the starboard edge, blocks on the port edge, their faces green.
 */
const RIM = 0.15;
const SUNK = 0.03;
const GLASS: readonly P2[] = [
  [-1.06, 1.3], [-0.92, 1.22], [-0.16, 1.22], [-0.1, 1.11], [0.24, 1.11], [0.3, 1.22], [0.92, 1.22], [1.03, 1.34], [1.02, 2.0], [0.96, 2.25],
  [0.89, 2.45], [0.79, 2.62], [0.62, 2.81], [0.48, 2.85], [0.22, 2.87], [0.18, 2.9], [-0.21, 2.9], [-0.25, 2.84], [-0.46, 2.84], [-0.5, 2.88],
  [-0.6, 2.88], [-0.72, 2.83], [-0.84, 2.74], [-0.93, 2.62], [-0.99, 2.5], [-1.06, 2.27],
];
const FRAME: readonly P2[] = [
  [-1.24, 1.2], [-1.03, 1.01], [-0.7, 1.01], [-0.62, 1.075], [-0.25, 1.075], [-0.12, 0.94], [0.23, 0.94], [0.3, 1.04], [0.97, 1.04], [1.16, 1.24],
  [1.15, 2.1], [1.09, 2.38], [0.98, 2.62], [0.8, 2.84], [0.62, 2.97], [0.42, 3.0], [0.38, 3.04], [-0.58, 3.04], [-0.62, 3.0], [-0.77, 2.95],
  [-0.93, 2.84], [-1.07, 2.68], [-1.17, 2.48], [-1.24, 2.2],
];
const FRAME_UP = 0.045;
const GROOVES: readonly { line: readonly P2[]; wide: number }[] = [
  { line: [[-1.205, 0.86], [-1.145, 0.895], [-0.265, 0.9], [-0.105, 0.77], [0.275, 0.77], [0.355, 0.66], [0.655, 0.66], [0.745, 0.79], [1.165, 0.79], [1.205, 0.7]], wide: 0.09 },
  { line: [[-0.935, 0.38], [-0.785, 0.45], [-0.075, 0.48], [-0.015, 0.53]], wide: 0.06 },
  { line: [[-0.315, 0.245], [-0.285, 0.2], [0.515, 0.2], [0.555, 0.245]], wide: 0.06 },
  { line: [[-1.15, 3.18], [-0.62, 3.18], [-0.55, 3.25]], wide: 0.05 },
  { line: [[0.1, 3.36], [0.72, 3.4]], wide: 0.05 },
];
/** The hood: a band along the face's top from one place across to another, so deep down the face, standing out so far. */
const HOOD = { from: -0.9, to: 1.05, deep: 0.26, out: 0.22, slant: 0.18 };
/** Down the starboard edge two fins, on the port edge two blocks: where up the face, how far in from the edge, how far they stand out. */
const FINS: readonly { side: -1 | 1; v: readonly [number, number]; deep: number; out: number }[] = [
  { side: -1, v: [1.55, 2.25], deep: 0.09, out: 0.2 },
  { side: -1, v: [0.55, 1.42], deep: 0.09, out: 0.24 },
  { side: 1, v: [1.6, 2.1], deep: 0.18, out: 0.15 },
  { side: 1, v: [1.12, 1.52], deep: 0.18, out: 0.12 },
];
const GREEN: V3 = [0.22, 0.29, 0.25];
/**
 * Its sides, the same on both, traced on the show's still from its port side in the sand (63) laid flat through the owner's camera,
 * checked on its starboard side (61): along it from the roof's rear edge (m) and round it from the floor's middle (m; the roof's middle
 * some 5.06 m round). Grooves (dark lines, so wide) and the plates that stand out (so far).
 */
const SIDE_GROOVES: readonly (readonly P2[])[] = [
  [[0.6, 4.02], [4.45, 4.02], [4.75, 3.74]],
  [[1.45, 3.92], [1.72, 3.66], [6.0, 3.7], [6.15, 3.58]],
  [[2.1, 4.45], [3.95, 4.45]],
  [[2.2, 4.45], [2.7, 4.2]],
  [[1.2, 4.25], [1.45, 4.02]],
  [[3.2, 4.85], [4.05, 4.85]],
  [[0.95, 4.68], [1.19, 4.66], [1.74, 4.68], [1.95, 4.65]],
  [[0.6, 3.0], [3.3, 3.0]],
  [[0.6, 3.27], [2.1, 3.27], [2.3, 3.42]],
  [[4.6, 2.73], [5.45, 2.73], [5.75, 2.45], [7.1, 2.43], [7.3, 2.6]],
  [[4.85, 3.02], [6.4, 3.05], [6.6, 2.88]],
  [[4.35, 2.62], [4.2, 2.2], [4.05, 1.3]],
  [[5.8, 1.55], [6.8, 1.55]],
  [[1.0, 2.3], [1.65, 2.33], [1.85, 2.15]],
  [[2.5, 2.05], [3.7, 2.05]],
  [[5.2, 2.05], [6.2, 2.05], [6.4, 2.2]],
  // (Found as dark lines on the same still by the rig outside the repo, those not already placed and long enough.)
  [[3.24, 2.39], [2.84, 2.38]],
  [[1.71, 2.25], [1.85, 2.21], [2.38, 2.25], [2.47, 2.24]],
  [[7.88, 2.12], [7.6, 2.1], [7.51, 2.05]],
  [[5.45, 2.07], [4.94, 2.05]],
  [[3.94, 1.92], [3.5, 1.9]],
  [[3.28, 1.9], [2.56, 1.85]],
  [[8.49, 1.86], [7.67, 1.8]],
  [[6.45, 1.77], [5.48, 1.71], [5.42, 1.73]],
  // (Found so on two of the three clearest stills of its sides at least: 63 and 51 from the port side, 61 from the starboard side.)
  [[2.43, 3.21], [2.77, 3.2]],
  [[4.79, 4.05], [5.5, 4.05]],
  [[3.35, 2.14], [2.73, 2.12]],
  [[1.19, 2.11], [0.85, 2.1]],
  [[3.99, 2.05], [3.59, 2.05]],
];
const SIDE_GROOVE = 0.065;
/**
 * Its rear, the ramp's face, read on the card's view from behind and the show's clip of it flying off (seen from behind): across (m, its
 * port side +) and up the rear from the floor (m). The rim round it as the face's; the door standing out; in it, low in its middle, a
 * pointed panel standing out further, in a tall pointed outline; an arched band over the door under the roof.
 */
const DOOR: readonly P2[] = [[-0.82, 0.25], [0.82, 0.25], [0.82, 2.12], [0.62, 2.32], [-0.62, 2.32], [-0.82, 2.12]];
const HOUSE: readonly P2[] = [[-0.33, 0.3], [0.33, 0.3], [0.33, 0.85], [0, 1.12], [-0.33, 0.85]];
const REAR_GROOVES: readonly (readonly P2[])[] = [
  [[-0.5, 0.25], [-0.5, 1.72], [0, 2.05], [0.5, 1.72], [0.5, 0.25]],
  [[-1.3, 0.25], [1.3, 0.25]],
];
const LINTEL = { from: -0.95, to: 0.95, deep: 0.22, out: 0.04 };
const SIDE_PLATES: readonly { poly: readonly P2[]; up: number }[] = [
  { poly: [[3.3, 3.0], [3.6, 3.32], [4.45, 3.33], [4.85, 3.02], [4.6, 2.72], [3.55, 2.72]], up: 0.035 },
];

/** A polygon with a hole in it as one outline, through a cut from the hole's corner furthest right to the outline's nearest corner. */
function withHole(outer: readonly P2[], hole: readonly P2[]): P2[] {
  const o = area2(outer) > 0 ? [...outer] : [...outer].reverse();
  const h = area2(hole) > 0 ? [...hole].reverse() : [...hole];
  let hi = 0;
  for (let i = 1; i < h.length; i++) if (h[i]![0] > h[hi]![0]) hi = i;
  let oi = 0;
  let best = Infinity;
  for (let i = 0; i < o.length; i++) {
    if (o[i]![0] < h[hi]![0]) continue;
    const d = Math.hypot(o[i]![0] - h[hi]![0], o[i]![1] - h[hi]![1]);
    if (d < best) [best, oi] = [d, i];
  }
  const ring = [...h.slice(hi), ...h.slice(0, hi + 1)];
  return [...o.slice(0, oi + 1), ...ring, ...o.slice(oi)];
}

type Corner = { p: V3; n: V3; l?: P2 };
const FAR: P2 = [500, 500];
class Mesh {
  out: number[] = [];
  /** A convex polygon, wound to be seen from where `facing` points (or its corners' normals). */
  poly(c: readonly Corner[], col: V3, mat: number, how: { facing?: V3; size?: P2; edges?: number } = {}) {
    if (c.length < 3) return;
    const g: V3 = [0, 0, 0];
    for (let i = 0; i < c.length; i++) {
      const [a, b] = [c[i]!.p, c[(i + 1) % c.length]!.p];
      g[0] += (a[1] - b[1]) * (a[2] + b[2]);
      g[1] += (a[2] - b[2]) * (a[0] + b[0]);
      g[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    if (Math.hypot(g[0], g[1], g[2]) < 1e-12) return;
    const want = how.facing ?? c.reduce<V3>((s, q) => add(s, q.n), [0, 0, 0]);
    const cc = dot(g, want) < 0 ? [...c].reverse() : c;
    const [su, sv] = how.size ?? [1000, 1000];
    for (let k = 1; k + 1 < cc.length; k++)
      for (const q of [cc[0]!, cc[k]!, cc[k + 1]!]) {
        const l = q.l ?? FAR;
        this.out.push(...q.p, ...q.n, ...col, l[0], l[1], su, sv, mat, how.edges ?? 0, 0);
      }
  }
  /** A flat one, facing `n`. */
  flat(points: readonly V3[], n: V3, col: V3, mat: number) {
    this.poly(points.map((p) => ({ p, n })), col, mat, { facing: n });
  }
  /** A polygon laid on a surface so far off it, facing out of it (or into it). */
  laid(surf: Surface, poly: readonly P2[], h: number, col: V3, mat: number, inward = false) {
    for (const [i, j, k] of triangles(poly))
      for (const piece of pieces([poly[i]!, poly[j]!, poly[k]!], surf.bends)) {
        const corners = piece.map(([a, b]): Corner => {
          const n = surf.out(a, b);
          return { p: surf.at(a, b, h), n: inward ? mul(n, -1) : n };
        });
        this.poly(corners, col, mat, { facing: corners.reduce<V3>((m, c) => add(m, c.n), [0, 0, 0]) });
      }
  }
  /** A wall along an outline on a surface, from one height off it to another, facing away from the outline's inside (or into it). */
  wall(surf: Surface, poly: readonly P2[], lo: number, hi: number, col: V3, mat: number, inward = false) {
    const ccw = area2(poly) > 0;
    for (let i = 0; i < poly.length; i++) {
      const [a, b] = [poly[i]!, poly[(i + 1) % poly.length]!];
      const quad = [surf.at(a[0], a[1], lo), surf.at(b[0], b[1], lo), surf.at(b[0], b[1], hi), surf.at(a[0], a[1], hi)];
      // (Out of an anticlockwise outline: to the right of each edge; square to the wall as it stands, which may lean.)
      const along = sub(surf.at(b[0], b[1], 0), surf.at(a[0], a[1], 0));
      const rise = sub(surf.at(a[0], a[1], hi), surf.at(a[0], a[1], lo));
      let out = unit(cross(along, surf.out(a[0], a[1])));
      if (!ccw) out = mul(out, -1);
      if (inward) out = mul(out, -1);
      const square = unit(cross(along, rise));
      if (Math.hypot(...rise) > 1e-9) out = dot(square, out) >= 0 ? square : mul(square, -1);
      const tall = Math.abs(hi - lo) || 1;
      this.poly(quad.map((p, k): Corner => ({ p, n: out, l: [0, k < 2 ? 0 : tall] })), col, mat, { facing: out, size: [1, tall], edges: WALL });
    }
  }
  /** A slab: an outline standing on a surface from `lo` to `hi`, its top and its walls. */
  slab(surf: Surface, poly: readonly P2[], lo: number, hi: number, col: V3, mat: number) {
    this.laid(surf, poly, hi, col, mat);
    this.wall(surf, poly, lo, hi, mul(col, 0.86), mat);
  }
  /**
   * A groove: a dark line on a surface, lying on what is so far off it; along its lower side (its far side if it runs up and down) a pale
   * lip, the groove's wall that faces up catching the light, as on the set piece's sunlit stills.
   */
  groove(surf: Surface, line: readonly P2[], wide: number, h: number) {
    for (const quad of ribbon(line, wide / 2)) this.laid(surf, quad, h + 0.003, COLOURS[MAT.gap]!, MAT.gap);
    for (let i = 0; i + 1 < line.length; i++) {
      const [a, b] = [line[i]!, line[i + 1]!];
      const [du, dv] = [b[0] - a[0], b[1] - a[1]];
      const l = Math.hypot(du, dv) || 1;
      // (Square to the line, towards its lower side: lower in b, or further along in a for a line running up and down.)
      let [nu, nv] = [-dv / l, du / l];
      if (Math.abs(dv) < Math.abs(du) ? nv > 0 : nu < 0) [nu, nv] = [-nu, -nv];
      const [o, w] = [wide / 2, Math.min(0.012, wide * 0.25)];
      const lip: P2[] = [
        [a[0] + nu * o, a[1] + nv * o],
        [b[0] + nu * o, b[1] + nv * o],
        [b[0] + nu * (o + w), b[1] + nv * (o + w)],
        [a[0] + nu * (o + w), a[1] + nv * (o + w)],
      ];
      this.laid(surf, lip, h + 0.003, mul(COLOURS[MAT.hull]!, 1.45), MAT.hull);
    }
  }
}

/** Its ends: where the nose's face, the chin and the rear are so high up (z), and the ways out of them. */
export function ends(s: Shape = SHAPE) {
  const front = s.long / 2;
  const rear = -s.long / 2;
  const faceAt = (y: number) => front - ((y - s.lip) * s.noseRun) / (s.tall - s.lip);
  const chinAt = (y: number) => front - ((s.lip - y) * s.chinRun) / Math.max(s.lip, 1e-6);
  const noseAt = (y: number) => (y >= s.lip ? faceAt(y) : chinAt(y));
  const rearAt = (y: number) => rear + ((s.tall - y) * s.rearRun) / s.tall;
  const faceOut = unit([0, s.noseRun, s.tall - s.lip]);
  const chinOut = unit([0, -s.chinRun, s.lip]);
  const rearOut = unit([0, -s.rearRun, -s.tall]);
  return { front, rear, faceAt, chinAt, noseAt, rearAt, faceOut, chinOut, rearOut };
}

export type Jumper = {
  /** Its hull and cabin, and its panes of glass (drawn after, see-through): triangles, STRIDE floats a corner. */
  solid: Float32Array;
  glass: Float32Array;
  /** A sphere that holds it. */
  centre: V3;
  radius: number;
};

/** The puddle jumper, its pods in, on the ground at y = 0, its nose towards +z, its port side +x. */
export function makeJumper(s: Shape = SHAPE): Jumper {
  const solid = new Mesh();
  const glass = new Mesh();
  const HULL = COLOURS[MAT.hull]!;
  const e = ends(s);
  const half = section(s, 0.04, [s.lip]);
  void half;
  // Round the whole section: its port half, then its starboard half back down.
  const ring = [...half, ...half.slice(1, -1).reverse().map((c) => ({ p: [-c.p[0], c.p[1]] as P2, n: [-c.n[0], c.n[1]] as P2, s: 0 }))];
  const N = ring.length;
  // --- The tube, from the rear's cut to the nose's.
  for (let i = 0; i < N; i++) {
    const [a, b] = [ring[i]!, ring[(i + 1) % N]!];
    const at = (c: typeof a, z: number): Corner => ({ p: [c.p[0], c.p[1], z], n: [c.n[0], c.n[1], 0] });
    solid.poly([at(a, e.rearAt(a.p[1])), at(b, e.rearAt(b.p[1])), at(b, e.noseAt(b.p[1])), at(a, e.noseAt(a.p[1]))], HULL, MAT.hull);
  }
  // --- Its ends: the nose's face over the lip, the chin under it, the rear.
  const cap = (keep: (y: number) => boolean, z: (y: number) => number, n: V3, col: V3 = HULL) => {
    const pts = ring.filter((c) => keep(c.p[1])).map((c): V3 => [c.p[0], c.p[1], z(c.p[1])]);
    const mid = mul(pts.reduce<V3>((m, p) => add(m, p), [0, 0, 0]), 1 / pts.length);
    for (let i = 0; i < pts.length; i++) solid.flat([mid, pts[i]!, pts[(i + 1) % pts.length]!], n, col, MAT.hull);
  };
  face(solid, glass, s, ring.map((c) => c.p));
  sides(solid, s, half);
  rear(solid, s, ring.map((c) => c.p));
  cabin(solid, s, half);
  // (The chin under the lip, dark as on the set piece: in the shade of the lip, its plates and slots.)
  cap((y) => y <= s.lip + 1e-9, e.chinAt, e.chinOut, COLOURS[MAT.belly]!);

  const solidF = new Float32Array(solid.out);
  const glassF = new Float32Array(glass.out);
  // (A sphere round it all.)
  let lo: V3 = [Infinity, Infinity, Infinity];
  let hi: V3 = [-Infinity, -Infinity, -Infinity];
  for (let k = 0; k < solidF.length; k += STRIDE) {
    lo = [Math.min(lo[0], solidF[k]!), Math.min(lo[1], solidF[k + 1]!), Math.min(lo[2], solidF[k + 2]!)];
    hi = [Math.max(hi[0], solidF[k]!), Math.max(hi[1], solidF[k + 1]!), Math.max(hi[2], solidF[k + 2]!)];
  }
  const centre = mul(add(lo, hi), 0.5);
  let radius = 0;
  for (let k = 0; k < solidF.length; k += STRIDE) radius = Math.max(radius, Math.hypot(solidF[k]! - centre[0], solidF[k + 1]! - centre[1], solidF[k + 2]! - centre[2]));
  return { solid: solidF, glass: glassF, centre, radius };
}

/** The nose's face: the rim round it, the face set back in it, the windshield and its frame, the grooves, the hood, the fins and blocks. */
function face(solid: Mesh, glass: Mesh, s: Shape, ring: readonly P2[]) {
  const e = ends(s);
  const up = unit([0, s.tall - s.lip, -s.noseRun]);
  const surf: Surface = {
    at: (x, v, h) => [x + e.faceOut[0] * h, s.lip + up[1] * v + e.faceOut[1] * h, e.front + up[2] * v + e.faceOut[2] * h],
    out: () => e.faceOut,
    bends: [],
  };
  const HULL = COLOURS[MAT.hull]!;
  // Its outline: the section over the lip, up the face.
  const outline = ring.filter((p) => p[1] >= s.lip - 1e-9).map(([x, y]): P2 => [x, (y - s.lip) / up[1]]);
  const inner = inset(outline, RIM);
  // The rim, flush with the cut; its inner side down to the face.
  for (let i = 0; i < outline.length; i++) {
    const k = (i + 1) % outline.length;
    solid.laid(surf, [outline[i]!, outline[k]!, inner[k]!, inner[i]!], 0, mul(HULL, 1.04), MAT.hull);
  }
  solid.wall(surf, inner, -SUNK, 0, mul(HULL, 0.8), MAT.hull, true);
  solid.groove(surf, [...inner, inner[0]!], 0.035, -SUNK);
  // The face, the frame's opening cut out of it; the frame standing on it, the glass behind.
  solid.laid(surf, withHole(inner, FRAME), -SUNK, HULL, MAT.hull);
  solid.laid(surf, withHole(FRAME, GLASS), -SUNK + FRAME_UP, COLOURS[MAT.bezel]!, MAT.bezel);
  solid.wall(surf, FRAME, -SUNK, -SUNK + FRAME_UP, mul(COLOURS[MAT.bezel]!, 0.8), MAT.bezel);
  solid.wall(surf, GLASS, -SUNK - 0.12, -SUNK + FRAME_UP, mul(COLOURS[MAT.bezel]!, 0.7), MAT.bezel, true);
  glass.laid(surf, GLASS, -SUNK - 0.05, COLOURS[MAT.glass]!, MAT.glass);
  for (const g of GROOVES) solid.groove(surf, g.line, g.wide, -SUNK);
  // The hood: the rim's top, between its two ends, standing out.
  const over = (p: P2) => p[1] > outline.reduce((m, q) => Math.max(m, q[1]), 0) * 0.6 && p[0] >= HOOD.from && p[0] <= HOOD.to;
  // (Its ends cut aslant, as on the stills: its foot shorter than its top by so much each end.)
  const foot = (p: P2) => over(p) && p[0] >= HOOD.from + HOOD.slant && p[0] <= HOOD.to - HOOD.slant;
  const hood: P2[] = [...outline.filter(over).sort((a, b) => b[0] - a[0]), ...inset(outline, HOOD.deep).filter(foot).sort((a, b) => a[0] - b[0])];
  // (It carries the roof forward over the face: standing out straight ahead, not square to the face, which leans back.)
  const ahead: Surface = { at: (x, v, h) => add(surf.at(x, v, 0), [0, 0, h]), out: () => e.faceOut, bends: [] };
  solid.slab(ahead, hood, 0, HOOD.out, mul(HULL, 0.95), MAT.hull);
  // The fins and blocks: the rim's edge between two heights up the face, standing out.
  for (const f of FINS) {
    const edge = outline.filter(([x, v]) => Math.sign(x) === f.side && v >= f.v[0] && v <= f.v[1]);
    if (edge.length < 2) continue;
    const back = inset(outline, f.deep).filter(([x, v]) => Math.sign(x) === f.side && v >= f.v[0] && v <= f.v[1]);
    const poly: P2[] = [...edge, ...back.reverse()];
    solid.slab(ahead, poly, 0, f.out, GREEN, MAT.hull);
  }
}

/** The rear: the rim round it, the ramp's face set in it, the door, the pointed panel, the chevrons, the arched band. */
function rear(solid: Mesh, s: Shape, ring: readonly P2[]) {
  const e = ends(s);
  const up = unit([0, s.tall, -s.rearRun]);
  const surf: Surface = {
    at: (x, v, h) => [x + e.rearOut[0] * h, up[1] * v + e.rearOut[1] * h, e.rearAt(0) + up[2] * v + e.rearOut[2] * h],
    out: () => e.rearOut,
    bends: [],
  };
  const HULL = COLOURS[MAT.hull]!;
  const outline = ring.map(([x, y]): P2 => [x, y / up[1]]);
  const inner = inset(outline, RIM);
  for (let i = 0; i < outline.length; i++) {
    const k = (i + 1) % outline.length;
    solid.laid(surf, [outline[i]!, outline[k]!, inner[k]!, inner[i]!], 0, mul(HULL, 1.04), MAT.hull);
  }
  solid.wall(surf, inner, -SUNK, 0, mul(HULL, 0.8), MAT.hull, true);
  solid.groove(surf, [...inner, inner[0]!], 0.035, -SUNK);
  solid.laid(surf, inner, -SUNK, mul(HULL, 0.97), MAT.hull);
  solid.slab(surf, DOOR, -SUNK - 0.01, 0, mul(HULL, 1.02), MAT.hull);
  solid.groove(surf, [...DOOR, DOOR[0]!], 0.03, -SUNK);
  solid.slab(surf, HOUSE, -0.01, 0.035, mul(HULL, 1.06), MAT.hull);
  for (const line of REAR_GROOVES) solid.groove(surf, line, 0.04, line === REAR_GROOVES[1] ? -SUNK : 0);
  const over = (p: P2) => p[1] > outline.reduce((m, q) => Math.max(m, q[1]), 0) * 0.6 && p[0] >= LINTEL.from && p[0] <= LINTEL.to;
  const lintel: P2[] = [...inset(outline, RIM).filter(over).sort((a, b) => b[0] - a[0]), ...inset(outline, RIM + LINTEL.deep).filter(over).sort((a, b) => a[0] - b[0])];
  solid.slab(surf, lintel, -SUNK - 0.01, LINTEL.out, mul(HULL, 1.08), MAT.hull);
}

/** Its sides' grooves and plates, laid on the tube round its section, both sides the same. */
function sides(solid: Mesh, s: Shape, half: readonly { p: P2; n: P2; s: number }[]) {
  const e = ends(s);
  const round = (r: number) => {
    let k = 1;
    while (k < half.length - 1 && half[k]!.s < r) k++;
    const [a, b] = [half[k - 1]!, half[k]!];
    const t = Math.max(0, Math.min(1, (r - a.s) / (b.s - a.s || 1)));
    const n = unit([a.n[0] + (b.n[0] - a.n[0]) * t, a.n[1] + (b.n[1] - a.n[1]) * t, 0]);
    return { x: a.p[0] + (b.p[0] - a.p[0]) * t, y: a.p[1] + (b.p[1] - a.p[1]) * t, n };
  };
  const HULL = COLOURS[MAT.hull]!;
  for (const side of [1, -1]) {
    const surf: Surface = {
      at: (u, r, h) => {
        const q = round(r);
        return [side * (q.x + q.n[0] * h), q.y + q.n[1] * h, e.rear + u];
      },
      out: (_u, r) => {
        const q = round(r);
        return [side * q.n[0], q.n[1], 0];
      },
      bends: half.map((c) => c.s),
    };
    for (const line of SIDE_GROOVES) solid.groove(surf, line, SIDE_GROOVE, 0);
    for (const pl of SIDE_PLATES) solid.slab(surf, side > 0 ? pl.poly : [...pl.poly].reverse(), -0.01, pl.up, mul(HULL, 1.05), MAT.hull);
  }
}

/** How thick its skin is round the cabin, m; how high the cabin's floor is. */
const WALL_IN = 0.15;
const FLOOR = 0.35;

/**
 * The cockpit's lit things and where they are, as the set's still through the windshield's opening shows them (36): the dialling keys
 * in rows; small keys; six-sided panels down the walls, blue-violet and pale (aft of the console's front, m; up from the ground, m;
 * across, m); the screens either side of the doorway; how far aft of the console's front the bulkhead stands, m.
 */
const KEYS: V3 = [0.95, 0.9, 0.82];
const PANEL_BLUE: V3 = [0.42, 0.4, 1];
const PANEL_PALE: V3 = [0.86, 0.85, 0.76];
const SCREEN: V3 = [0.74, 0.77, 0.74];
const STARBOARD_PANELS: readonly { aft: number; up: number; r: number; blue: boolean }[] = [
  { aft: 0.75, up: 1.25, r: 0.13, blue: true },
  { aft: 1.15, up: 1.3, r: 0.17, blue: false },
  { aft: 1.6, up: 1.45, r: 0.16, blue: true },
  { aft: 2.0, up: 1.35, r: 0.17, blue: false },
  { aft: 1.9, up: 1.85, r: 0.1, blue: true },
];
const PORT_PANELS: readonly { aft: number; up: number; r: number; blue: boolean }[] = [
  { aft: 0.8, up: 1.3, r: 0.15, blue: false },
  { aft: 1.2, up: 1.25, r: 0.15, blue: true },
  { aft: 1.6, up: 1.4, r: 0.17, blue: false },
  { aft: 2.0, up: 1.45, r: 0.14, blue: true },
  { aft: 1.85, up: 1.88, r: 0.1, blue: true },
];
const BULKHEAD = 2.3;

/**
 * The cabin, seen through the windshield: its walls the skin's inside, its floor; the cockpit as the set's still through the windshield's
 * opening shows it (36): the console under the glass, two seats behind it, lit panels down its walls, a bulkhead behind them with a
 * doorway and two screens. (Its ceiling's lights are left out: they are on the face's inside, which nothing outside can see through the
 * glass.)
 */
function cabin(solid: Mesh, s: Shape, half: readonly { p: P2; n: P2; s: number }[]) {
  const e = ends(s);
  const IN = COLOURS[MAT.cabin]!;
  // (The skin's inside: the section moved in, over the floor; from the rear's inside to the face's.)
  const arch = half.filter((c) => c.p[1] - c.n[1] * WALL_IN >= FLOOR).map((c): P2 => [c.p[0] - c.n[0] * WALL_IN, c.p[1] - c.n[1] * WALL_IN]);
  const pts: P2[] = [[arch[0]![0], FLOOR], ...arch, ...arch.slice(0, -1).reverse().map(([x, y]): P2 => [-x, y]), [-arch[0]![0], FLOOR]];
  const fore = (y: number) => Math.min(e.front + (-WALL_IN - (y - s.lip) * e.faceOut[1]) / e.faceOut[2], e.chinAt(y) - WALL_IN);
  const aft = (y: number) => e.rearAt(y) + WALL_IN * 1.2;
  for (let i = 0; i + 1 < pts.length; i++) {
    const [a, b] = [pts[i]!, pts[i + 1]!];
    const n = unit([-(b[1] - a[1]), b[0] - a[0], 0]);
    const inward: V3 = [-n[0], -n[1], 0];
    solid.flat([[a[0], a[1], aft(a[1])], [b[0], b[1], aft(b[1])], [b[0], b[1], fore(b[1])], [a[0], a[1], fore(a[1])]], dot(inward, [-(a[0] + b[0]) / 2, 1.4 - (a[1] + b[1]) / 2, 0]) > 0 ? inward : mul(inward, -1), IN, MAT.cabin);
  }
  // Its two ends, seen from inside: the rear wall; the face's inside, the window cut out of it.
  const ring = pts.map(([x, y]): V3 => [x, y, aft(y)]);
  const mid = mul(ring.reduce<V3>((m, p) => add(m, p), [0, 0, 0]), 1 / ring.length);
  for (let i = 0; i < ring.length; i++) solid.flat([mid, ring[i]!, ring[(i + 1) % ring.length]!], mul(e.rearOut, -1), mul(IN, 0.9), MAT.cabin);
  const up = unit([0, s.tall - s.lip, -s.noseRun]);
  const surf: Surface = { at: (x, v, h) => [x + e.faceOut[0] * h, s.lip + up[1] * v + e.faceOut[1] * h, e.front + up[2] * v + e.faceOut[2] * h], out: () => e.faceOut, bends: [] };
  const inner = pts.filter(([, y]) => y >= s.lip).map(([x, y]): P2 => [x, (y - s.lip) / up[1]]);
  solid.laid(surf, withHole(inner, GLASS), -WALL_IN, mul(IN, 0.9), MAT.cabin, true);
  // The floor.
  const zf = fore(FLOOR);
  const za = aft(FLOOR);
  const xf = Math.abs(pts[0]![0]);
  solid.flat([[-xf, FLOOR, za], [xf, FLOOR, za], [xf, FLOOR, zf], [-xf, FLOOR, zf]], [0, 1, 0], COLOURS[MAT.floor]!, MAT.floor);
  const box = (lo: V3, hi: V3, col: V3, mat: number) => {
    const c = (x: number, y: number, z: number): V3 => [x ? hi[0] : lo[0], y ? hi[1] : lo[1], z ? hi[2] : lo[2]];
    const faces: [V3[], V3][] = [
      [[c(0, 0, 0), c(0, 0, 1), c(0, 1, 1), c(0, 1, 0)], [-1, 0, 0]], [[c(1, 0, 0), c(1, 1, 0), c(1, 1, 1), c(1, 0, 1)], [1, 0, 0]],
      [[c(0, 1, 0), c(0, 1, 1), c(1, 1, 1), c(1, 1, 0)], [0, 1, 0]], [[c(0, 0, 0), c(1, 0, 0), c(1, 0, 1), c(0, 0, 1)], [0, -1, 0]],
      [[c(0, 0, 0), c(0, 1, 0), c(1, 1, 0), c(1, 0, 0)], [0, 0, -1]], [[c(0, 0, 1), c(1, 0, 1), c(1, 1, 1), c(0, 1, 1)], [0, 0, 1]],
    ];
    for (const [f, n] of faces) solid.flat(f, n, col, mat);
  };
  const DARK = mul(IN, 0.55);
  // The console under the window, the cabin's width: in its middle a raised block, its top the dialling keys lit in rows; small lit
  // keys either side.
  const desk = fore(1.15) - 0.05;
  box([-1.2, FLOOR, desk - 0.55], [1.2, 1.05, desk], mul(IN, 0.8), MAT.cabin);
  box([-0.32, 1.05, desk - 0.5], [0.32, 1.13, desk - 0.06], DARK, MAT.cabin);
  for (let k = 0; k < 5; k++) {
    const z = desk - 0.45 + k * 0.08;
    solid.flat([[-0.27, 1.135, z], [0.27, 1.135, z], [0.27, 1.135, z + 0.05], [-0.27, 1.135, z + 0.05]], [0, 1, 0], KEYS, MAT.lamp);
  }
  for (const side of [-1, 1])
    for (const [k, x] of [0.52, 0.72, 0.92].entries()) {
      const z = desk - 0.36 + (k % 2) * 0.12;
      solid.flat([[side * (x - 0.07), 1.055, z], [side * (x + 0.07), 1.055, z], [side * (x + 0.07), 1.055, z + 0.1], [side * (x - 0.07), 1.055, z + 0.1]], [0, 1, 0], k === 1 ? PANEL_PALE : PANEL_BLUE, MAT.lamp);
    }
  // Two grey seats behind it, their backs high, a headrest and two arms each.
  const SEAT = COLOURS[MAT.seat]!;
  for (const x of [-0.6, 0.6]) {
    const z = desk - 1.2;
    box([x - 0.2, FLOOR, z - 0.45], [x + 0.2, 0.62, z - 0.05], mul(SEAT, 0.6), MAT.seat);
    box([x - 0.27, 0.62, z - 0.5], [x + 0.27, 0.78, z], SEAT, MAT.seat);
    box([x - 0.27, 0.78, z - 0.62], [x + 0.27, 1.45, z - 0.48], SEAT, MAT.seat);
    box([x - 0.15, 1.45, z - 0.6], [x + 0.15, 1.66, z - 0.5], mul(SEAT, 1.1), MAT.seat);
    for (const a of [-1, 1]) box([x + a * 0.27 - (a > 0 ? 0 : 0.07), 0.78, z - 0.5], [x + a * 0.27 + (a > 0 ? 0.07 : 0), 0.96, z - 0.06], mul(SEAT, 0.8), MAT.seat);
  }
  // Down each wall six-sided panels glowing, blue-violet and pale, where the face leaves wall enough over them.
  const across = (y: number) => {
    for (let i = 1; i < arch.length; i++) {
      const [a, b] = [arch[i - 1]!, arch[i]!];
      if ((a[1] - y) * (b[1] - y) <= 0 && a[1] !== b[1]) return a[0] + ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]);
    }
    return arch[0]![0];
  };
  for (const [side, panels] of [[-1, STARBOARD_PANELS], [1, PORT_PANELS]] as const)
    for (const pl of panels) {
      const [z, y, r] = [desk - pl.aft, pl.up, pl.r];
      if (z + r + 0.05 > fore(y + r)) continue;
      const x = side * (Math.min(across(y - r), across(y + r)) - 0.02);
      const hex = (rr: number, dx: number) =>
        Array.from({ length: 6 }, (_, k): V3 => [x - side * dx, y + rr * Math.sin((k * Math.PI) / 3), z + rr * Math.cos((k * Math.PI) / 3)]);
      solid.flat(hex(r + 0.035, 0), [-side, 0, 0], DARK, MAT.cabin);
      solid.flat(hex(r, 0.006), [-side, 0, 0], pl.blue ? PANEL_BLUE : PANEL_PALE, MAT.lamp);
    }
  // Behind the seats a bulkhead across the cabin, a doorway in its middle (the rest of the cabin dark behind it), a lit screen either side.
  const zb = desk - BULKHEAD;
  const wall: Surface = { at: (x, y, h) => [x, y, zb + h], out: () => [0, 0, 1], bends: [] };
  const DOOR_IN = { half: 0.42, top: 2.0 };
  solid.laid(wall, [[DOOR_IN.half, FLOOR], ...pts, [-DOOR_IN.half, FLOOR], [-DOOR_IN.half, DOOR_IN.top], [DOOR_IN.half, DOOR_IN.top]], 0, mul(IN, 0.85), MAT.cabin);
  for (const side of [-1, 1]) {
    const [x0, x1] = [side * 0.58, side * 1.06];
    const frame: P2[] = [[x0, 1.46], [x1, 1.46], [x1, 1.92], [x0, 1.92]];
    const screen: P2[] = [[x0 + side * 0.04, 1.5], [x1 - side * 0.04, 1.5], [x1 - side * 0.04, 1.88], [x0 + side * 0.04, 1.88]];
    solid.laid(wall, side > 0 ? frame : [...frame].reverse(), 0.01, DARK, MAT.cabin);
    solid.laid(wall, side > 0 ? screen : [...screen].reverse(), 0.016, SCREEN, MAT.lamp);
  }
}

/** Where its cabin's lamps are overhead, fore and aft, for glShip.ts's light in it. */
export const LAMPS: readonly V3[] = [[0, SHAPE.tall - 0.45, 1.0], [0, SHAPE.tall - 0.45, -1.8]];
/** The windshield for glShip.ts's tiles round it: the face's foot (the lip's middle), the way up the face, the glass's outline on it. */
export const WINDSHIELD = { origin: [0, SHAPE.lip, SHAPE.long / 2] as V3, up: unit([0, SHAPE.tall - SHAPE.lip, -SHAPE.noseRun]), outline: GLASS as P2[] } as const;
