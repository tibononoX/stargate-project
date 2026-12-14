// What the puddle jumper's parts are built up with (jumper.ts its hull, ramp.ts its ramp, cabin.ts its cabin): a mesh, polygon by polygon, each
// corner: place, normal, colour, then where it is in its own frame and how big that is (m, for glShip.ts's shading of walls), its material, its
// edges, a number of its own. Its materials and their colours. Pure.
import { detail } from './detail.ts';
import { along, area2, cells, inset, joined, pieces, ribbon, triangles, type P2, type Surface, type V3 } from './relief.ts';

export const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
export const mul = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];
export const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const unit = (a: V3): V3 => mul(a, 1 / (Math.hypot(a[0], a[1], a[2]) || 1));

/** Floats a corner. */
export const STRIDE = 16;
/**
 * Triangles as they are drawn: each corner once (the same in every float as another, it is that one), and which corners each triangle is; those with no
 * area left out (two corners the same, or all three on a line). Nothing drawn changes: the graphics card has some three times fewer corners to work out.
 */
export function indexed(data: Float32Array): { corners: Float32Array; triangles: Uint32Array } {
  const bits = new Uint32Array(data.buffer, data.byteOffset, data.length);
  const count = data.length / STRIDE;
  const seen = new Map<number, number[]>();
  const index = new Uint32Array(count);
  const kept: number[] = [];
  for (let k = 0; k < count; k++) {
    let h = 2166136261;
    for (let i = 0; i < STRIDE; i++) h = Math.imul(h ^ bits[k * STRIDE + i]!, 16777619);
    const same = seen.get(h);
    const match = same?.find((j) => {
      for (let i = 0; i < STRIDE; i++) if (bits[kept[j]! * STRIDE + i] !== bits[k * STRIDE + i]) return false;
      return true;
    });
    if (match !== undefined) index[k] = match;
    else {
      index[k] = kept.length;
      if (same) same.push(kept.length);
      else seen.set(h, [kept.length]);
      kept.push(k);
    }
  }
  const corners = new Float32Array(kept.length * STRIDE);
  kept.forEach((k, j) => corners.set(data.subarray(k * STRIDE, (k + 1) * STRIDE), j * STRIDE));
  const out: number[] = [];
  for (let t = 0; t < count; t += 3) {
    const [a, b, c] = [index[t]!, index[t + 1]!, index[t + 2]!];
    if (a === b || b === c || a === c) continue;
    const p = (i: number, k: number) => corners[i * STRIDE + k]!;
    const [ux, uy, uz, vx, vy, vz] = [p(b, 0) - p(a, 0), p(b, 1) - p(a, 1), p(b, 2) - p(a, 2), p(c, 0) - p(a, 0), p(c, 1) - p(a, 1), p(c, 2) - p(a, 2)];
    if (Math.hypot(uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx) < 1e-12) continue;
    out.push(a, b, c);
  }
  return { corners, triangles: Uint32Array.from(out) };
}
/**
 * Materials, as glShip.ts paints them: `deck` the ramp's inner side (the hull's paint, shut in or out in the day), `leaf` its edge (the hull's while it is
 * shut, as the deck once it opens), `rubber` a mat full of holes; `rim` a plate's edge, its paint rubbed off along it (`worn`), `rough` the hull's paint over
 * a hammered ground (the floors of what is sunk in it), `tile` the windshield's glyphs; `grille` a lamp behind a sheet full of holes; `head` the headlight in
 * the nose's slot, which glows when it is on. (What is lit by the
 * cabin's lamps, its walls, its seats, its floor, keeps where others are in their own frame how much of the light of those near by reaches it: room.ts.)
 */
export const MAT = {
  hull: 0, gap: 1, bezel: 2, glass: 3, cabin: 4, lamp: 5, seat: 6, engine: 7, belly: 8, beacon: 9, floor: 10, deck: 11, rubber: 12, leaf: 13, rim: 14, rough: 15, tile: 16, grille: 17,
  head: 18,
  /** The top of one of its dimmers (controls.ts DIMMERS): its pointer drawn turned as it is set (glShip.ts u_dials). */
  dial: 19,
} as const;
export const COLOURS: Record<number, V3> = {
  // (The set piece's olive grey, a little brown, as the clips in the forest show it in a plain daylight.)
  [MAT.hull]: [0.325, 0.312, 0.266],
  [MAT.gap]: [0.1, 0.11, 0.09],
  // (The windshield's frame: the hull's own paint, a little browner; the glyphs on it a dull gold.)
  [MAT.bezel]: [0.315, 0.295, 0.245],
  [MAT.tile]: [0.47, 0.41, 0.3],
  [MAT.glass]: [0.1, 0.11, 0.08],
  // (A grey a little brown, as the owner's video of the set's inside has it: its warm lamps make it gold.)
  [MAT.cabin]: [0.32, 0.3, 0.276],
  [MAT.lamp]: [1, 0.93, 0.62],
  [MAT.seat]: [0.4, 0.4, 0.39],
  [MAT.engine]: [0.86, 0.94, 1],
  [MAT.head]: [1, 0.97, 0.88],
  [MAT.belly]: [0.14, 0.15, 0.15],
  [MAT.beacon]: [1, 0.16, 0.1],
  [MAT.floor]: [0.2, 0.2, 0.19],
  [MAT.deck]: [0.325, 0.312, 0.266],
  [MAT.rubber]: [0.16, 0.155, 0.155],
  [MAT.leaf]: [0.325, 0.312, 0.266],
};
/** A corner's edges for glShip.ts: none here but walls (`WALL`, darker to their foot); its cell marks are kept for its shader. */
export const EDGE = { none: 0, foot: 1, rim: 2, seam: 3 } as const;
export const SPLIT = 1024;
export const CORNERS = 4096;
export const WALL = -1;
/** How far in from a plate's edge its paint is rubbed, at most (m). */
export const WORN = 0.014;

/** A polygon with a hole in it as one outline, through a cut from the hole's corner furthest right to the outline's nearest corner. */
export function withHole(outer: readonly P2[], hole: readonly P2[]): P2[] {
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
/** The same with several: from the one reaching furthest right on, so that no cut runs through another hole. */
export function withHoles(outer: readonly P2[], holes: readonly (readonly P2[])[]): P2[] {
  const right = (h: readonly P2[]) => Math.max(...h.map((p) => p[0]));
  return [...holes].sort((a, b) => right(b) - right(a)).reduce<P2[]>((o, h) => withHole(o, h), [...outer]);
}

/** A corner: its place, its normal, where it is in its own frame, how much of the day's light reaches it (all of it if not said). */
export type Corner = { p: V3; n: V3; l?: P2; lit?: number };
/** How much of the day's light reaches a place on a surface, 0 to 1. */
export type Light = (a: number, b: number) => number;
/** How many times further apart the day's light is worked out at each level of detail. */
const CELLS = [1, 2, 3, 4];
/** At each level of detail, what is no bigger than this across (a rod: no thicker) is left out, m: under a pixel from as far as that level serves. */
const SMALLEST = [0, 0.02, 0.05, 0.2];
const tiny = (size: number) => size < SMALLEST[detail()]!;
const FAR: P2 = [500, 500];
export class Mesh {
  out: number[] = [];
  /** Whether its corners pick up light of their own where they are (room.ts `Inside`, its lamps'): then `shaded` keeps every cell, each a place it is worked out. */
  readonly ownLight: boolean = false;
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
        this.out.push(...q.p, ...q.n, ...(q.lit === undefined ? col : mul(col, q.lit)), l[0], l[1], su, sv, mat, how.edges ?? 0, 0);
      }
  }
  /** A flat one, facing `n`. */
  flat(points: readonly V3[], n: V3, col: V3, mat: number) {
    this.poly(points.map((p) => ({ p, n })), col, mat, { facing: n });
  }
  /** A polygon laid on a surface so far off it, facing out of it (or into it); `own`: where a place on the surface is in its own frame, if it says. */
  laid(surf: Surface, poly: readonly P2[], h: number, col: V3, mat: number, inward = false, own?: (a: number, b: number) => P2) {
    for (const [i, j, k] of triangles(poly))
      for (const piece of pieces([poly[i]!, poly[j]!, poly[k]!], surf.bends)) {
        const corners = piece.map(([a, b]): Corner => {
          const n = surf.out(a, b);
          return { p: surf.at(a, b, h), n: inward ? mul(n, -1) : n, l: own?.(a, b) };
        });
        this.poly(corners, col, mat, { facing: corners.reduce<V3>((m, c) => add(m, c.n), [0, 0, 0]) });
      }
  }
  /** The same, facing out of the surface, as the day's light falls on it (worked out every so far, m; further apart at a coarser level: detail.ts). */
  shaded(surf: Surface, poly: readonly P2[], h: number, col: V3, mat: number, light: Light, every = 0.1) {
    const size = every * CELLS[detail()]!;
    const put = (piece: readonly P2[]) => {
      const corners = piece.map(([a, b]): Corner => ({ p: surf.at(a, b, h), n: surf.out(a, b), lit: light(a, b) }));
      this.poly(corners, col, mat, { facing: corners[0]!.n });
    };
    const all = cells(triangles(poly).map((t) => t.map((i) => poly[i]!)), size);
    // (Where the surface bends, the cells follow it: as they are.)
    const points = all.flat();
    const [p0, n0] = [surf.at(points[0]![0], points[0]![1], h), surf.out(points[0]![0], points[0]![1])];
    const flat = points.every(([a, b]) => {
      const [p, n] = [surf.at(a, b, h), surf.out(a, b)];
      return Math.abs(dot(sub(p, p0), n0)) < 1e-7 && Math.hypot(n[0] - n0[0], n[1] - n0[1], n[2] - n0[2]) < 1e-9;
    });
    if (!flat || this.ownLight) {
      for (const piece of all) put(piece);
      return;
    }
    // (Flat, the light the same all over it: the face whole, as it is laid.)
    const lights = points.map(([a, b]) => light(a, b));
    if (Math.max(...lights) - Math.min(...lights) < 1e-9) {
      for (const t of triangles(poly)) put(t.map((i) => poly[i]!));
      return;
    }
    // (Flat: the pieces cut in each cell as one shape, through the corners the light is worked out at on the cells' edges, the outline's and its own.)
    const byCell = new Map<string, P2[][]>();
    for (const piece of all) {
      const [cx, cy] = piece.reduce<P2>((m, q) => [m[0] + q[0] / piece.length, m[1] + q[1] / piece.length], [0, 0]);
      const k = `${Math.floor(cx / size)},${Math.floor(cy / size)}`;
      byCell.set(k, [...(byCell.get(k) ?? []), piece]);
    }
    for (const pieces of byCell.values()) for (const piece of joined(pieces, size, ([a, b]) => light(a, b)) ?? pieces) put(piece);
  }
  /**
   * A wall along an outline on a surface, from one height off it to another, facing away from the outline's inside (or into it); only
   * along the edges `keep` says (each by its first corner).
   */
  wall(surf: Surface, poly: readonly P2[], lo: number, hi: number, col: V3, mat: number, inward = false, keep: (i: number) => boolean = () => true) {
    const right = area2(poly) > 0 !== inward;
    for (let i = 0; i < poly.length; i++) {
      if (!keep(i)) continue;
      const line = along(poly[i]!, poly[(i + 1) % poly.length]!, surf.bends);
      for (let k = 0; k + 1 < line.length; k++) this.rise(surf, [line[k]!, line[k + 1]!], [line[k]!, line[k + 1]!], lo, hi, right, col, mat);
    }
  }
  /**
   * A plate's edge, rubbed: along an outline on a surface (a hole's: round it), just off what lies so far off that, a strip that says how far in from the
   * edge each place of it is, the plate's own colour, for glShip.ts to rub pale; only along the edges `keep` says (each by its first corner), only what
   * `cut` leaves of each piece of it.
   */
  worn(surf: Surface, poly: readonly P2[], h: number, col: V3, how: { light?: Light; hole?: boolean; keep?: (i: number) => boolean; cut?: (piece: P2[]) => P2[] } = {}) {
    // (Thinner than a pixel from as far as the coarser levels serve.)
    if (detail() >= 2) return;
    const inner = inset(poly, how.hole ? -WORN : WORN);
    poly.forEach((a, i) => {
      const j = (i + 1) % poly.length;
      const [b, c, d] = [poly[j]!, inner[j]!, inner[i]!];
      const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
      if (l < 1e-6 || (how.keep && !how.keep(i))) return;
      const off = (p: P2): P2 => [Math.abs((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])) / l, 0];
      // (In pieces as short as the day's light changes along it.)
      const n = how.light ? Math.ceil(l / 0.2) : 1;
      const on = (p: P2, q: P2, t: number): P2 => [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
      for (let k = 0; k < n; k++) {
        const quad = [on(a, b, k / n), on(a, b, (k + 1) / n), on(d, c, (k + 1) / n), on(d, c, k / n)];
        for (const half of [[0, 1, 2], [0, 2, 3]])
          for (const whole of pieces(half.map((q) => quad[q]!), surf.bends)) {
            const piece = how.cut ? how.cut(whole) : whole;
            const corners = piece.map((p): Corner => ({ p: surf.at(p[0], p[1], h + 0.002), n: surf.out(p[0], p[1]), l: off(p), lit: how.light?.(p[0], p[1]) }));
            this.poly(corners, col, MAT.rim, { facing: corners.reduce<V3>((m, q) => add(m, q.n), [0, 0, 0]) });
          }
      }
    });
  }
  /** A slab: an outline standing on a surface from `lo` to `hi`, its top (as the day's light falls on it, if said), its edge worn if it is the hull's, its walls. */
  slab(surf: Surface, poly: readonly P2[], lo: number, hi: number, col: V3, mat: number, light?: Light) {
    const [us, vs] = [poly.map((p) => p[0]), poly.map((p) => p[1])];
    if (tiny(Math.max(Math.max(...us) - Math.min(...us), Math.max(...vs) - Math.min(...vs)))) return;
    if (light) this.shaded(surf, poly, hi, col, mat, light, 0.16);
    else this.laid(surf, poly, hi, col, mat);
    if (mat === MAT.hull) this.worn(surf, poly, hi, col, { light });
    this.wall(surf, poly, lo, hi, mul(col, 0.86), mat);
  }
  /**
   * A wall along a line on a surface, from one height off it to another, facing the line's right (or its left): the line at its foot and at
   * its top (the same, but where the hull's end cuts it at a slant).
   */
  rise(surf: Surface, [a, b]: readonly [P2, P2], [c, d]: readonly [P2, P2], lo: number, hi: number, right: boolean, col: V3, mat: number) {
    const quad = [surf.at(a[0], a[1], lo), surf.at(b[0], b[1], lo), surf.at(d[0], d[1], hi), surf.at(c[0], c[1], hi)];
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
    if (l < 1e-9) return;
    // (The way it faces, in the surface's own two numbers, then in space.)
    const o: P2 = right ? [(b[1] - a[1]) / l, -(b[0] - a[0]) / l] : [-(b[1] - a[1]) / l, (b[0] - a[0]) / l];
    const [u, r] = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
    const out = sub(surf.at(u + o[0] * 1e-3, r + o[1] * 1e-3, 0), surf.at(u - o[0] * 1e-3, r - o[1] * 1e-3, 0));
    const square = unit(cross(sub(quad[1]!, quad[0]!), sub(quad[3]!, quad[0]!)));
    const n = dot(square, out) >= 0 ? square : mul(square, -1);
    const tall = Math.abs(hi - lo) || 1;
    this.poly(quad.map((p, k): Corner => ({ p, n, l: [0, k < 2 ? 0 : tall] })), col, mat, { facing: n, size: [1, tall], edges: WALL });
  }
  /** A box from one corner to the other. */
  box(a: V3, b: V3, col: V3, mat: number) {
    if (tiny(Math.max(Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1]), Math.abs(b[2] - a[2])))) return;
    const [lo, hi] = [a.map((v, i) => Math.min(v, b[i]!)), a.map((v, i) => Math.max(v, b[i]!))] as [V3, V3];
    for (const axis of [0, 1, 2])
      for (const way of [-1, 1]) {
        const [u, v] = [(axis + 1) % 3, (axis + 2) % 3];
        const n: V3 = [0, 0, 0];
        n[axis] = way;
        const at = (p: number, q: number): V3 => {
          const c: V3 = [0, 0, 0];
          [c[axis], c[u], c[v]] = [way > 0 ? hi[axis]! : lo[axis]!, p ? hi[u]! : lo[u]!, q ? hi[v]! : lo[v]!];
          return c;
        };
        this.flat([at(0, 0), at(1, 0), at(1, 1), at(0, 1)], n, col, mat);
      }
  }
  /** A rod from one end to the other, so thick: eight faces round it, its ends closed. */
  rod(a: V3, b: V3, r: number, col: V3, mat: number) {
    if (tiny(2 * r)) return;
    const n = 8;
    const way = unit(sub(b, a));
    const right = unit(cross(Math.abs(way[1]) > 0.99 ? [1, 0, 0] : [0, 1, 0], way));
    const up = cross(way, right);
    const ring = (k: number) => add(mul(right, Math.cos((2 * Math.PI * k) / n)), mul(up, Math.sin((2 * Math.PI * k) / n)));
    for (let k = 0; k < n; k++) {
      const [p, q] = [ring(k), ring(k + 1)];
      const at = (c: V3, end: V3): Corner => ({ p: add(end, mul(c, r)), n: c });
      this.poly([at(p, a), at(q, a), at(q, b), at(p, b)], col, mat);
    }
    for (const [end, dir] of [[a, -1], [b, 1]] as const) this.flat(Array.from({ length: n }, (_, k) => add(end, mul(ring(k), r))), mul(way, dir), mul(col, 0.85), mat);
  }
  /**
   * A groove: a dark line on a surface, lying on what is so far off it; along its lower side (its far side if it runs up and down) a pale
   * lip, the groove's wall that faces up catching the light, as on the set piece's sunlit stills.
   */
  groove(surf: Surface, line: readonly P2[], wide: number, h: number, light: Light = () => 1) {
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
      this.laid(surf, lip, h + 0.003, mul(COLOURS[MAT.hull]!, 1.45 * light((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)), MAT.hull);
    }
  }
}
