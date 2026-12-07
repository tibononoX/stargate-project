// Sculpting the game's own characters by code (docs/CHARACTER_PLAN.md; not part of the build: web/scripts/people.ts writes
// them out as .glb files, which is all the game knows). A shape is a field, how far a place is from its surface, m (inside:
// under 0); shapes melt into one another, are cut, laid over one another as cloth over a body; then meshed (surface nets),
// put exactly on the surface, simplified where it is flat. Pure.
import { add, clamp, cross, dot, ease, length, mix, scale, sub, turn, undo, unit, type Quat, type V3 } from '../../lib/character/rig/math.ts';

export type Field = (x: number, y: number, z: number) => number;

// ------------------------------------------------------------------------------------------ shapes

export const ball = (at: V3, r: number): Field => (x, y, z) => Math.hypot(x - at[0], y - at[1], z - at[2]) - r;
export const egg = (at: V3, r: V3): Field => {
  const least = Math.min(...r);
  return (x, y, z) => {
    const a = (x - at[0]) / r[0];
    const b = (y - at[1]) / r[1];
    const c = (z - at[2]) / r[2];
    const k0 = Math.hypot(a, b, c);
    const k1 = Math.hypot(a / r[0], b / r[1], c / r[2]);
    return k1 < 1e-6 ? -least : (k0 * (k0 - 1)) / k1;
  };
};
/** From one ball to another, and everything between. */
export function cone(a: V3, b: V3, ra: number, rb = ra): Field {
  const ba = sub(b, a);
  const l2 = dot(ba, ba);
  return (x, y, z) => {
    const pa: V3 = [x - a[0], y - a[1], z - a[2]];
    const t = clamp(dot(pa, ba) / l2, 0, 1);
    return Math.hypot(pa[0] - ba[0] * t, pa[1] - ba[1] * t, pa[2] - ba[2] * t) - mix(ra, rb, t);
  };
}
/** Along several places. */
export const chain = (points: readonly (readonly [number, number, number, number])[], k = 0.006): Field => melt(k, ...points.slice(1).map((p, i) => cone([points[i]![0], points[i]![1], points[i]![2]], [p[0], p[1], p[2]], points[i]![3], p[3])));
export const box = (at: V3, half: V3, round: number): Field => (x, y, z) => {
  const a = Math.abs(x - at[0]) - half[0] + round;
  const b = Math.abs(y - at[1]) - half[1] + round;
  const c = Math.abs(z - at[2]) - half[2] + round;
  return Math.hypot(Math.max(a, 0), Math.max(b, 0), Math.max(c, 0)) + Math.min(Math.max(a, b, c), 0) - round;
};
/** Everything on the near side of a plane through `at` (`out`: the way out of it). */
export const half = (at: V3, out: V3): Field => {
  const n = unit(out);
  const d = dot(at, n);
  return (x, y, z) => x * n[0] + y * n[1] + z * n[2] - d;
};

/** A section of a loft: its height, its middle (x, z), how far it goes aside, ahead, behind; `n` 2 round, more: squarer. */
export type Section = readonly [y: number, side: number, ahead: number, behind: number, n?: number, cx?: number, cz?: number];
/** A row of numbers through which values run smoothly, by the first. */
export function along(rows: readonly (readonly (number | undefined)[])[], at: number, column: number, missing = 0): number {
  const n = rows.length;
  const v = (i: number) => rows[i]![column] ?? missing;
  const up = rows[n - 1]![0]! > rows[0]![0]!;
  if (up ? at <= rows[0]![0]! : at >= rows[0]![0]!) return v(0);
  if (up ? at >= rows[n - 1]![0]! : at <= rows[n - 1]![0]!) return v(n - 1);
  let i = 1;
  while (up ? rows[i]![0]! < at : rows[i]![0]! > at) i++;
  const t0 = rows[i - 1]![0]!;
  const t1 = rows[i]![0]!;
  const slope = (j: number) => {
    const a = Math.max(0, j - 1);
    const b = Math.min(n - 1, j + 1);
    return (v(b) - v(a)) / (rows[b]![0]! - rows[a]![0]!);
  };
  const h = t1 - t0;
  const s = (at - t0) / h;
  const s2 = s * s;
  const s3 = s2 * s;
  return (2 * s3 - 3 * s2 + 1) * v(i - 1) + (s3 - 2 * s2 + s) * h * slope(i - 1) + (3 * s2 - 2 * s3) * v(i) + (s3 - s2) * h * slope(i);
}
/** Upright, its sections running smoothly into one another; its ends flat, rounded by `round`. */
export function loft(rows: readonly Section[], round = 0.01): Field {
  const ys = rows.map((r) => r[0]);
  const lo = Math.min(...ys);
  const hi = Math.max(...ys);
  // (Looked up, not worked out, at each place: there are a great many.)
  const STEPS = 400;
  const table = Array.from({ length: STEPS + 1 }, (_, i) => {
    const y = lo + ((hi - lo) * i) / STEPS;
    return [along(rows, y, 1), along(rows, y, 2), along(rows, y, 3), along(rows, y, 4, 2), along(rows, y, 5), along(rows, y, 6)] as const;
  });
  return (x, y, z) => {
    const t = clamp(((y - lo) / (hi - lo)) * STEPS, 0, STEPS);
    const i = Math.min(STEPS - 1, Math.floor(t));
    const f = t - i;
    const [a, b] = [table[i]!, table[i + 1]!];
    const at = (c: 0 | 1 | 2 | 3 | 4 | 5) => a[c] + (b[c] - a[c]) * f;
    const dx = x - at(4);
    const dz = z - at(5);
    const rx = at(0);
    const rz = dz > 0 ? at(1) : at(2);
    const n = at(3);
    const u = Math.abs(dx) / rx;
    const v = Math.abs(dz) / rz;
    const k = n === 2 ? Math.hypot(u, v) : (u ** n + v ** n) ** (1 / n);
    const r = Math.hypot(dx, dz);
    // How far out the surface is this way.
    const side = k < 1e-5 ? -Math.min(rx, rz) : r * (1 - 1 / k) * (0.55 + 0.45 * (Math.min(rx, rz) / Math.max(rx, rz)));
    const end = Math.max(lo - y, y - hi);
    const p = Math.max(side + round, 0);
    const q = Math.max(end + round, 0);
    return Math.hypot(p, q) + Math.min(Math.max(side, end) + round, 0) - round;
  };
}

// ------------------------------------------------------------------------------------------ shapes together

const least = (a: number, b: number, k: number) => {
  const h = Math.max(k - Math.abs(a - b), 0) / k;
  return Math.min(a, b) - h * h * k * 0.25;
};
/** The furthest of them, its corners rounded over `k` (a mesh makes a saw of an edge sharper than its cells). */
export const furthest = (k: number, ...d: number[]) => d.reduce((a, b) => -least(-a, -b, k));
/** Together, melted into one another over `k` m. */
export const melt = (k: number, ...fields: Field[]): Field => (x, y, z) => {
  let d = fields[0]!(x, y, z);
  for (let i = 1; i < fields.length; i++) d = k > 0 ? least(d, fields[i]!(x, y, z), k) : Math.min(d, fields[i]!(x, y, z));
  return d;
};
/** The first less the others, its new edges rounded over `k`. */
export const less = (k: number, from: Field, ...cuts: Field[]): Field => (x, y, z) => {
  let d = from(x, y, z);
  for (const c of cuts) d = -least(-d, c(x, y, z), k);
  return d;
};
/** What is in all of them. */
export const common = (k: number, ...fields: Field[]): Field => (x, y, z) => {
  let d = fields[0]!(x, y, z);
  for (let i = 1; i < fields.length; i++) d = -least(-d, -fields[i]!(x, y, z), k);
  return d;
};
export const swell = (f: Field, by: number): Field => (x, y, z) => f(x, y, z) - by;
/** Pushed out (or in) by what `by` says at each place: folds, seams. */
export const pushed = (f: Field, by: Field): Field => (x, y, z) => {
  const d = f(x, y, z);
  return d > 0.06 || d < -0.06 ? d : d - by(x, y, z);
};
/** The same on both sides, from his left. */
export const both = (f: Field): Field => (x, y, z) => f(Math.abs(x), y, z);
/** Turned about a place, and moved. */
export function put(f: Field, t: Quat, about: V3, by: V3 = [0, 0, 0]): Field {
  const back = undo(t);
  return (x, y, z) => {
    const p = add(turn(back, [x - about[0] - by[0], y - about[1] - by[1], z - about[2] - by[2]]), about);
    return f(p[0], p[1], p[2]);
  };
}

/** A fold: a soft ridge through `a`, `b` (a little bowed), `wide` m across and `high` m. */
export function fold(a: V3, b: V3, wide: number, high: number, bow: V3 = [0, 0, 0]): Field {
  const mid = add(scale(add(a, b), 0.5), bow);
  const d1 = cone(a, mid, 0);
  const d2 = cone(mid, b, 0);
  const l = length(sub(b, a));
  return (x, y, z) => {
    const d = Math.min(d1(x, y, z), d2(x, y, z)) / wide;
    if (d >= 1) return 0;
    // (Thinning out towards its ends.)
    const ends = Math.min(Math.hypot(x - a[0], y - a[1], z - a[2]), Math.hypot(x - b[0], y - b[1], z - b[2])) / l;
    return high * (1 - d * d) ** 2 * ease(0.25 + ends * 3);
  };
}
export const sum = (...fields: Field[]): Field => (x, y, z) => {
  let d = 0;
  for (const f of fields) d += f(x, y, z);
  return d;
};

// ------------------------------------------------------------------------------------------ meshes

export type Shell = { at: V3[]; out: V3[]; triangles: number[] };

export function outward(f: Field, p: V3, e = 0.0012): V3 {
  return unit([f(p[0] + e, p[1], p[2]) - f(p[0] - e, p[1], p[2]), f(p[0], p[1] + e, p[2]) - f(p[0], p[1] - e, p[2]), f(p[0], p[1], p[2] + e) - f(p[0], p[1], p[2] - e)]);
}
function onto(f: Field, p: V3, cell: number): V3 {
  let q = p;
  for (let i = 0; i < 6; i++) {
    const e = 0.0008;
    const d = f(q[0], q[1], q[2]);
    if (Math.abs(d) < 2e-5) break;
    const g: V3 = [(f(q[0] + e, q[1], q[2]) - f(q[0] - e, q[1], q[2])) / (2 * e), (f(q[0], q[1] + e, q[2]) - f(q[0], q[1] - e, q[2])) / (2 * e), (f(q[0], q[1], q[2] + e) - f(q[0], q[1], q[2] - e)) / (2 * e)];
    const g2 = Math.max(0.05, dot(g, g));
    q = add(q, g, -clamp(d / g2, -cell * 0.5, cell * 0.5));
  }
  return length(sub(q, p)) > cell * 1.2 ? p : q;
}

/** A field's surface inside a box, in cells of `cell` m: surface nets, then put on the surface. */
export function mesh(f: Field, lo: V3, hi: V3, cell: number): Shell {
  const n = [0, 1, 2].map((i) => Math.ceil((hi[i]! - lo[i]!) / cell) + 2) as [number, number, number];
  const at = (i: number, j: number, k: number): V3 => [lo[0] + (i - 0.5) * cell, lo[1] + (j - 0.5) * cell, lo[2] + (k - 0.5) * cell];
  const values = new Float32Array(n[0] * n[1] * n[2]);
  const id = (i: number, j: number, k: number) => i + n[0] * (j + n[1] * k);
  // Far from the surface the field is worked out every fourth place only.
  for (let k = 0; k < n[2]; k += 4)
    for (let j = 0; j < n[1]; j += 4)
      for (let i = 0; i < n[0]; i += 4) {
        const c = at(i + 1.5, j + 1.5, k + 1.5);
        const d = f(c[0], c[1], c[2]);
        const far = Math.abs(d) > cell * 9 + 0.02;
        for (let c2 = k; c2 < Math.min(n[2], k + 4); c2++)
          for (let b2 = j; b2 < Math.min(n[1], j + 4); b2++)
            for (let a2 = i; a2 < Math.min(n[0], i + 4); a2++) {
              const p = at(a2, b2, c2);
              values[id(a2, b2, c2)] = far ? d : f(p[0], p[1], p[2]);
            }
      }
  const points: V3[] = [];
  const of = new Int32Array(values.length).fill(-1);
  for (let k = 0; k < n[2] - 1; k++)
    for (let j = 0; j < n[1] - 1; j++)
      for (let i = 0; i < n[0] - 1; i++) {
        let crossings = 0;
        const s = [0, 0, 0];
        const corner = (c: number) => values[id(i + (c & 1), j + ((c >> 1) & 1), k + ((c >> 2) & 1))]!;
        for (let a = 0; a < 8; a++)
          for (const bit of [1, 2, 4]) {
            if (a & bit) continue;
            const [u, v] = [corner(a), corner(a | bit)];
            if (u < 0 === v < 0) continue;
            const t = u / (u - v);
            crossings++;
            s[0]! += (a & 1) + (bit === 1 ? t : 0);
            s[1]! += ((a >> 1) & 1) + (bit === 2 ? t : 0);
            s[2]! += ((a >> 2) & 1) + (bit === 4 ? t : 0);
          }
        if (!crossings) continue;
        of[id(i, j, k)] = points.length;
        points.push(at(i + s[0]! / crossings, j + s[1]! / crossings, k + s[2]! / crossings));
      }
  const triangles: number[] = [];
  const quad = (a: number, b: number, c: number, d: number, flip: boolean) => {
    if (a < 0 || b < 0 || c < 0 || d < 0) return;
    // (Cut along its shorter way across.)
    const short = length(sub(points[a]!, points[c]!)) <= length(sub(points[b]!, points[d]!));
    const t = short ? [a, b, c, a, c, d] : [b, c, d, b, d, a];
    if (flip) t.reverse();
    triangles.push(...t);
  };
  for (let k = 1; k < n[2] - 1; k++)
    for (let j = 1; j < n[1] - 1; j++)
      for (let i = 1; i < n[0] - 1; i++) {
        const v = values[id(i, j, k)]! < 0;
        if (v !== values[id(i + 1, j, k)]! < 0) quad(of[id(i, j - 1, k - 1)]!, of[id(i, j, k - 1)]!, of[id(i, j, k)]!, of[id(i, j - 1, k)]!, !v);
        if (v !== values[id(i, j + 1, k)]! < 0) quad(of[id(i - 1, j, k - 1)]!, of[id(i - 1, j, k)]!, of[id(i, j, k)]!, of[id(i, j, k - 1)]!, !v);
        if (v !== values[id(i, j, k + 1)]! < 0) quad(of[id(i - 1, j - 1, k)]!, of[id(i, j - 1, k)]!, of[id(i, j, k)]!, of[id(i - 1, j, k)]!, !v);
      }
  const put = points.map((p) => onto(f, p, cell));
  return { at: put, out: put.map((p) => outward(f, p)), triangles };
}

/** Its ways out evened with their neighbours', `times` over: a crisp tone needs a smooth surface, not a lumpy one. */
/** A value at each corner, evened with its neighbours'. */
export function calmed(values: readonly number[], triangles: readonly number[], times: number): number[] {
  let v = [...values];
  for (let n = 0; n < times; n++) {
    const sums = v.map((x) => x * 2);
    const count = v.map(() => 2);
    for (let i = 0; i < triangles.length; i += 3)
      for (let a = 0; a < 3; a++)
        for (let b = 0; b < 3; b++) {
          if (a === b) continue;
          sums[triangles[i + a]!]! += v[triangles[i + b]!]! * 0.5;
          count[triangles[i + a]!]! += 0.5;
        }
    v = sums.map((x, i) => x / count[i]!);
  }
  return v;
}
export function evened(s: Shell, times: number): Shell {
  let out = s.out;
  for (let n = 0; n < times; n++) {
    const sums = out.map((o) => [o[0] * 2, o[1] * 2, o[2] * 2] as [number, number, number]);
    for (let i = 0; i < s.triangles.length; i += 3) {
      const t = [s.triangles[i]!, s.triangles[i + 1]!, s.triangles[i + 2]!];
      for (const a of t) for (const b of t) if (a !== b && dot(out[a]!, out[b]!) > 0.3) for (let k = 0; k < 3; k++) sums[a]![k]! += out[b]![k]! * 0.5;
    }
    out = sums.map((o) => unit(o));
  }
  return { ...s, out };
}

/** A round flat badge lying at `at`, `r` m across its middle, its way out `out`. */
export function badge(at: V3, out: V3, r: number, sides = 28): Shell {
  const n = unit(out);
  const x = unit(cross(Math.abs(n[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0], n));
  const y = cross(n, x);
  const s: Shell = { at: [at], out: [n], triangles: [] };
  for (let i = 0; i < sides; i++) {
    const a = (i / sides) * Math.PI * 2;
    s.at.push(add(add(at, x, Math.cos(a) * r), y, Math.sin(a) * r));
    s.out.push(n);
    s.triangles.push(0, i + 1, ((i + 1) % sides) + 1);
  }
  return s;
}

/** A box with bevelled edges, as few triangles as it takes: `half` its half sizes, `bevel` m; turned, then moved to `at`. */
export function block(at: V3, size: V3, bevel: number, t: Quat = [0, 0, 0, 1], taper = 0): Shell {
  const s: Shell = { at: [], out: [], triangles: [] };
  const b = Math.min(bevel, ...size.map((v) => v * 0.98));
  const inner = size.map((v) => v - b) as unknown as V3;
  // Each corner of the box three times, once on each face it is on; faces, edges and corners between them.
  const index = new Map<string, number>();
  const corner = (sx: number, sy: number, sz: number, axis: 0 | 1 | 2) => {
    const key = [sx, sy, sz, axis].join();
    const had = index.get(key);
    if (had !== undefined) return had;
    const p = [sx * inner[0], sy * inner[1], sz * inner[2]];
    p[axis]! += [sx, sy, sz][axis]! * b;
    // (Narrower towards its foot by `taper`.)
    const k = 1 + (taper * p[1]!) / size[1];
    p[0]! *= k;
    p[2]! *= k;
    const n = [0, 0, 0];
    n[axis] = [sx, sy, sz][axis]!;
    s.at.push(add(turn(t, p as unknown as V3), at));
    s.out.push(turn(t, n as unknown as V3));
    index.set(key, s.at.length - 1);
    return s.at.length - 1;
  };
  const face = (c: number[]) => {
    // (Seen from outside, whichever way round it was given.)
    const [p, q, r] = [s.at[c[0]!]!, s.at[c[1]!]!, s.at[c[2]!]!];
    const n = cross(sub(q, p), sub(r, p));
    const o = c.reduce<V3>((a, i) => add(a, s.out[i]!), [0, 0, 0]);
    const l = dot(n, o) < 0 ? [...c].reverse() : c;
    for (let i = 2; i < l.length; i++) s.triangles.push(l[0]!, l[i - 1]!, l[i]!);
  };
  const PM = [-1, 1];
  for (const v of PM) {
    face([corner(v, -1, -1, 0), corner(v, 1, -1, 0), corner(v, 1, 1, 0), corner(v, -1, 1, 0)]);
    face([corner(-1, v, -1, 1), corner(1, v, -1, 1), corner(1, v, 1, 1), corner(-1, v, 1, 1)]);
    face([corner(-1, -1, v, 2), corner(1, -1, v, 2), corner(1, 1, v, 2), corner(-1, 1, v, 2)]);
    for (const w of PM) {
      face([corner(v, w, -1, 0), corner(v, w, 1, 0), corner(v, w, 1, 1), corner(v, w, -1, 1)]);
      face([corner(v, -1, w, 0), corner(v, 1, w, 0), corner(v, 1, w, 2), corner(v, -1, w, 2)]);
      face([corner(-1, v, w, 1), corner(1, v, w, 1), corner(1, v, w, 2), corner(-1, v, w, 2)]);
      for (const u of PM) face([corner(v, w, u, 0), corner(v, w, u, 1), corner(v, w, u, 2)]);
    }
  }
  return s;
}
/** The same on his right. */
export function flipped(s: Shell): Shell {
  const m = ([x, y, z]: V3): V3 => [-x, y, z];
  const triangles: number[] = [];
  for (let i = 0; i < s.triangles.length; i += 3) triangles.push(s.triangles[i]!, s.triangles[i + 2]!, s.triangles[i + 1]!);
  return { at: s.at.map(m), out: s.out.map(m), triangles };
}

/**
 * A surface cut where its paint changes colour (`paint` under 0: the second one), so that the line between them is as
 * crisp on a few big triangles as on many small ones. `edges`: the paint at each corner, 0 along the line.
 */
export function cutAlong(s: Shell, paint: (at: V3, out: V3) => number): Shell & { edges: number[] } {
  const at = [...s.at];
  const out = [...s.out];
  const edges = at.map((p, i) => paint(p, out[i]!));
  const between = (a: number, b: number, k: number): [V3, V3] => [add(at[a]!, sub(at[b]!, at[a]!), k), unit(add(scale(out[a]!, 1 - k), out[b]!, k))];
  /** How far from a to b the line is; null: not between them. */
  const crossed = (a: number, b: number): number | null => {
    if (edges[a]! * edges[b]! >= 0) return null;
    let [lo, hi] = [0, 1];
    for (let i = 0; i < 14; i++) {
      const k = (lo + hi) / 2;
      if (paint(...between(a, b, k)) * edges[a]! > 0) lo = k;
      else hi = k;
    }
    return (lo + hi) / 2;
  };
  // (A corner nearly on it is on it: no slivers.)
  for (let i = 0; i < s.triangles.length; i++) {
    const [a, b] = [s.triangles[i]!, s.triangles[i % 3 === 2 ? i - 2 : i + 1]!];
    const k = crossed(a, b);
    if (k !== null && (k < 0.06 || k > 0.94)) edges[k < 0.5 ? a : b] = 0;
  }
  const cuts = new Map<string, number>();
  const cut = (a: number, b: number): number | null => {
    const [p, q] = a < b ? [a, b] : [b, a];
    const key = `${p},${q}`;
    const had = cuts.get(key);
    if (had !== undefined) return had;
    const k = crossed(p, q);
    if (k === null) return null;
    const [place, way] = between(p, q, k);
    out.push(way);
    edges.push(0);
    cuts.set(key, at.push(place) - 1);
    return at.length - 1;
  };
  const triangles: number[] = [];
  for (let i = 0; i < s.triangles.length; i += 3) {
    // Round the triangle, the cuts among its corners: where the line comes in and where it goes out.
    const round: number[] = [];
    for (let k = 0; k < 3; k++) {
      const [a, b] = [s.triangles[i + k]!, s.triangles[i + ((k + 1) % 3)]!];
      const c = cut(a, b);
      round.push(a);
      if (c !== null) round.push(c);
    }
    const [on, off] = [round.findIndex((c) => edges[c] === 0), round.length - 1 - [...round].reverse().findIndex((c) => edges[c] === 0)];
    if (round.length === 3) triangles.push(...round);
    else for (const side of [round.slice(on, off + 1), [...round.slice(off), ...round.slice(0, on + 1)]]) for (let k = 2; k < side.length; k++) triangles.push(side[0]!, side[k - 1]!, side[k]!);
  }
  return { at, out, triangles, edges };
}

/**
 * Fewer triangles, `share` of them, where they matter least (Garland and Heckbert's quadrics); `keep` says how much a
 * place matters (more: kept longer).
 */
export function simplified(s: Shell, share: number, keep: (p: V3) => number = () => 1): Shell {
  const at = s.at.map((p) => p);
  const n = at.length;
  const q = Array.from({ length: n }, () => new Float64Array(10));
  const faces = new Map<number, [number, number, number]>();
  const around: Set<number>[] = Array.from({ length: n }, () => new Set());
  for (let i = 0; i < s.triangles.length; i += 3) {
    const t: [number, number, number] = [s.triangles[i]!, s.triangles[i + 1]!, s.triangles[i + 2]!];
    if (t[0] === t[1] || t[1] === t[2] || t[0] === t[2]) continue;
    faces.set(i / 3, t);
    const c = cross(sub(at[t[1]]!, at[t[0]]!), sub(at[t[2]]!, at[t[0]]!));
    const area = length(c);
    const [a, b, d] = unit(c);
    const e = -dot([a, b, d], at[t[0]]!);
    for (const v of t) {
      around[v]!.add(i / 3);
      const w = area * keep(at[v]!);
      [a * a, a * b, a * d, a * e, b * b, b * d, b * e, d * d, d * e, e * e].forEach((x, j) => (q[v]![j]! += x * w));
    }
  }
  const cost = (u: number, v: number, p: V3) => {
    const m = q[u]!.map((x, i) => x + q[v]![i]!);
    const [x, y, z] = p;
    return m[0]! * x * x + 2 * m[1]! * x * y + 2 * m[2]! * x * z + 2 * m[3]! * x + m[4]! * y * y + 2 * m[5]! * y * z + 2 * m[6]! * y + m[7]! * z * z + 2 * m[8]! * z + m[9]!;
  };
  type Edge = { u: number; v: number; to: V3; cost: number; stamp: number };
  const heap: Edge[] = [];
  const stamps = new Int32Array(n);
  const push = (e: Edge) => {
    let i = heap.push(e) - 1;
    while (i > 0) {
      const p = (i - 1) >> 1;
      if (heap[p]!.cost <= heap[i]!.cost) break;
      [heap[p], heap[i]] = [heap[i]!, heap[p]!];
      i = p;
    }
  };
  const pop = () => {
    const top = heap[0]!;
    const last = heap.pop()!;
    if (heap.length) {
      heap[0] = last;
      for (let i = 0; ; ) {
        let m = i;
        for (const c of [2 * i + 1, 2 * i + 2]) if (c < heap.length && heap[c]!.cost < heap[m]!.cost) m = c;
        if (m === i) break;
        [heap[m], heap[i]] = [heap[i]!, heap[m]!];
        i = m;
      }
    }
    return top;
  };
  const edge = (u: number, v: number) => {
    let best: Edge | null = null;
    // (Long thin triangles count as worse.)
    const l2 = dot(sub(at[u]!, at[v]!), sub(at[u]!, at[v]!));
    for (const to of [scale(add(at[u]!, at[v]!), 0.5), at[u]!, at[v]!]) {
      const c = Math.max(0, cost(u, v, to)) + 1e-7 * l2;
      if (!best || c < best.cost) best = { u, v, to, cost: c, stamp: stamps[u]! + stamps[v]! };
    }
    push(best!);
  };
  for (const t of faces.values()) for (const [a, b] of [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]] as const) if (a < b) edge(a, b);
  const goal = faces.size * share;
  while (faces.size > goal && heap.length) {
    const e = pop();
    if (!around[e.u]!.size || !around[e.v]!.size || e.stamp !== stamps[e.u]! + stamps[e.v]!) continue;
    // No triangle turns over, and the surface stays whole.
    const shared = [...around[e.u]!].filter((f) => around[e.v]!.has(f));
    if (shared.length !== 2) continue;
    const ring = (v: number) => new Set([...around[v]!].flatMap((f) => faces.get(f)!));
    const ru = ring(e.u);
    let common = 0;
    for (const v of ring(e.v)) if (ru.has(v) && v !== e.u && v !== e.v) common++;
    if (common !== 2) continue;
    let bad = false;
    for (const v of [e.u, e.v])
      for (const f of around[v]!) {
        if (shared.includes(f)) continue;
        const t = faces.get(f)!;
        const now = t.map((i) => (i === e.u || i === e.v ? e.to : at[i]!));
        const before = cross(sub(at[t[1]]!, at[t[0]]!), sub(at[t[2]]!, at[t[0]]!));
        const after = cross(sub(now[1]!, now[0]!), sub(now[2]!, now[0]!));
        if (dot(unit(before), unit(after)) < 0.35) bad = true;
      }
    if (bad) continue;
    at[e.u] = e.to;
    q[e.v]!.forEach((x, i) => (q[e.u]![i]! += x));
    for (const f of shared) {
      for (const v of faces.get(f)!) around[v]!.delete(f);
      faces.delete(f);
    }
    for (const f of around[e.v]!) {
      const t = faces.get(f)!;
      t[t.indexOf(e.v)] = e.u;
      around[e.u]!.add(f);
    }
    around[e.v]!.clear();
    stamps[e.u]!++;
    for (const v of ring(e.u)) if (v !== e.u) edge(Math.min(v, e.u), Math.max(v, e.u));
  }
  const to = new Map<number, number>();
  const out: Shell = { at: [], out: [], triangles: [] };
  for (const t of faces.values())
    for (const v of t) {
      let i = to.get(v);
      if (i === undefined) {
        to.set(v, (i = out.at.length));
        out.at.push(at[v]!);
        out.out.push(s.out[v]!);
      }
      out.triangles.push(i);
    }
  return out;
}
