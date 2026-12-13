// The jumper's relief (jumper.ts): outlines drawn on one of its surfaces (its tube unrolled, its face, its rear, its floor), each a plate
// standing out from it by so much with its top edge bevelled, or a groove: a dark line laid on it. A surface maps its own two numbers
// (along and across it, m) and a height off it to a place and a way out; a curved one says where it bends, so that what is laid on it
// is cut there and follows it. Pure.

export type V3 = [number, number, number];
export type P2 = [number, number];

/** A surface: where its point (a, b) is, `h` m off it, and the way out of it there; the values of `b` where it bends (none: flat). */
export type Surface = { at: (a: number, b: number, h: number) => V3; out: (a: number, b: number) => V3; bends: readonly number[] };

/** Twice a polygon's area, positive anticlockwise. */
export function area2(p: readonly P2[]): number {
  let s = 0;
  for (let i = 0; i < p.length; i++) {
    const [a, b] = [p[i]!, p[(i + 1) % p.length]!];
    s += a[0] * b[1] - b[0] * a[1];
  }
  return s;
}

/** A simple polygon cut into triangles (ear by ear), as index triples into it. */
export function triangles(poly: readonly P2[]): [number, number, number][] {
  const n = poly.length;
  if (n < 3) return [];
  const ccw = area2(poly) > 0;
  const left = Array.from({ length: n }, (_, i) => (ccw ? i : n - 1 - i));
  const out: [number, number, number][] = [];
  const cross = (o: P2, a: P2, b: P2) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
  const inTri = (p: P2, a: P2, b: P2, c: P2) => cross(a, b, p) >= -1e-12 && cross(b, c, p) >= -1e-12 && cross(c, a, p) >= -1e-12;
  let guard = 0;
  while (left.length > 3 && guard++ < 10 * n) {
    let cut = false;
    for (let i = 0; i < left.length; i++) {
      const [ia, ib, ic] = [left[(i + left.length - 1) % left.length]!, left[i]!, left[(i + 1) % left.length]!];
      const [a, b, c] = [poly[ia]!, poly[ib]!, poly[ic]!];
      if (cross(a, b, c) <= 1e-14) continue;
      let ear = true;
      for (const k of left) {
        if (k === ia || k === ib || k === ic) continue;
        const p = poly[k]!;
        if ((p[0] === a[0] && p[1] === a[1]) || (p[0] === b[0] && p[1] === b[1]) || (p[0] === c[0] && p[1] === c[1])) continue;
        if (inTri(p, a, b, c)) {
          ear = false;
          break;
        }
      }
      if (!ear) continue;
      out.push([ia, ib, ic]);
      left.splice(i, 1);
      cut = true;
      break;
    }
    // (Nothing left to cut cleanly: what is left goes as a fan.)
    if (!cut) break;
  }
  for (let k = 1; k + 1 < left.length; k++) out.push([left[0]!, left[k]!, left[k + 1]!]);
  return out;
}

/** A polygon moved in (`by` > 0) or out by so much, each corner along the line that halves it (mitred, kept within reason). */
export function inset(poly: readonly P2[], by: number): P2[] {
  const n = poly.length;
  const sign = area2(poly) > 0 ? 1 : -1;
  const out = poly.map((p, i): P2 => {
    const [a, b] = [poly[(i + n - 1) % n]!, poly[(i + 1) % n]!];
    const e1 = norm([p[0] - a[0], p[1] - a[1]]);
    const e2 = norm([b[0] - p[0], b[1] - p[1]]);
    // (Inward of each edge: left of it, for an anticlockwise polygon.)
    const n1: P2 = [-e1[1] * sign, e1[0] * sign];
    const n2: P2 = [-e2[1] * sign, e2[0] * sign];
    const m = norm([n1[0] + n2[0], n1[1] + n2[1]]);
    const k = Math.min(4, 1 / Math.max(0.25, m[0] * n1[0] + m[1] * n1[1]));
    return [p[0] + m[0] * by * k, p[1] + m[1] * by * k];
  });
  // (Where a corner is sharper than the inset is deep, the short edges by it come out turned back on themselves, a loop: each run of them
  // (and of edges already closed up to nothing) is closed up to the point where the nearest whole inset edges either side of it meet, again
  // until none turns back. As many corners as the outline had, some now the same.)
  const at = (i: number) => ((i % n) + n) % n;
  const turned = (i: number) => {
    const [a, b, c, d] = [poly[at(i)]!, poly[at(i + 1)]!, out[at(i)]!, out[at(i + 1)]!];
    return (d[0] - c[0]) * (b[0] - a[0]) + (d[1] - c[1]) * (b[1] - a[1]) < -1e-12;
  };
  const gone = (i: number) => {
    const [c, d] = [out[at(i)]!, out[at(i + 1)]!];
    return Math.hypot(d[0] - c[0], d[1] - c[1]) < 1e-9;
  };
  const line = (i: number) => {
    const [a, b] = [poly[at(i)]!, poly[at(i + 1)]!];
    const e = norm([b[0] - a[0], b[1] - a[1]]);
    return { p: [a[0] - e[1] * sign * by, a[1] + e[0] * sign * by] as P2, d: e };
  };
  for (let pass = 0; pass < n; pass++) {
    let i = 0;
    while (i < n && !turned(i)) i++;
    if (i === n) break;
    let [lo, hi] = [i, i];
    while (hi - lo < n - 3 && (turned(lo - 1) || gone(lo - 1))) lo--;
    while (hi - lo < n - 3 && (turned(hi + 1) || gone(hi + 1))) hi++;
    const [u, w] = [line(lo - 1), line(hi + 1)];
    const den = u.d[0] * w.d[1] - u.d[1] * w.d[0];
    if (Math.abs(den) < 1e-9) break;
    const t = ((w.p[0] - u.p[0]) * w.d[1] - (w.p[1] - u.p[1]) * w.d[0]) / den;
    const meet: P2 = [u.p[0] + u.d[0] * t, u.p[1] + u.d[1] * t];
    for (let k = lo; k <= hi + 1; k++) out[at(k)] = meet;
  }
  return out;
}
const norm = (v: P2): P2 => {
  const l = Math.hypot(v[0], v[1]) || 1;
  return [v[0] / l, v[1] / l];
};

/** An outline without the corners that change nothing of it: the same as the one before, or in line with both their neighbours. */
export function plain(poly: readonly P2[]): P2[] {
  const out = poly.filter((p, i) => Math.hypot(p[0] - poly.at(i - 1)![0], p[1] - poly.at(i - 1)![1]) > 1e-6);
  return out.filter((p, i) => {
    const [a, b] = [out.at(i - 1)!, out[(i + 1) % out.length]!];
    return Math.abs((p[0] - a[0]) * (b[1] - a[1]) - (p[1] - a[1]) * (b[0] - a[0])) > 1e-6 * Math.hypot(b[0] - a[0], b[1] - a[1]);
  });
}

/** A convex polygon (or a line, two points) cut along a line: the part where `side` is over 0 (a straight line's own sign either side). */
export function keepSide(poly: readonly P2[], side: (p: P2) => number): P2[] {
  const out: P2[] = [];
  const n = poly.length;
  for (let i = 0; i < (n === 2 ? 1 : n); i++) {
    const [a, b] = [poly[i]!, poly[(i + 1) % n]!];
    const [da, db] = [side(a), side(b)];
    if (da >= 0) out.push(a);
    if ((da < 0 && db > 0) || (da > 0 && db < 0)) {
      const t = da / (da - db);
      out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
    }
    if (n === 2 && db >= 0) out.push(b);
  }
  return out.length < Math.min(3, n) ? [] : out;
}

/**
 * Convex polygons side by side cut into squares so big, all on one grid, so that what changes across them has corners to change at: each
 * square they fill, whole; what they hold of the others, in pieces.
 */
export function cells(polys: readonly (readonly P2[])[], size: number): P2[][] {
  const found = new Map<string, { i: number; j: number; area: number; pieces: P2[][] }>();
  const span = (k: 0 | 1, of: readonly P2[]) => [Math.floor(Math.min(...of.map((p) => p[k])) / size), Math.ceil(Math.max(...of.map((p) => p[k])) / size)] as const;
  const cut = (k: 0 | 1, of: readonly P2[], i: number) => keepSide(keepSide(of, (p) => p[k] - i * size), (p) => (i + 1) * size - p[k]);
  for (const poly of polys) {
    const [a0, a1] = span(0, poly);
    for (let i = a0; i < a1; i++) {
      const strip = cut(0, poly, i);
      if (strip.length < 3) continue;
      const [b0, b1] = span(1, strip);
      for (let j = b0; j < b1; j++) {
        const piece = cut(1, strip, j);
        const area = Math.abs(area2(piece)) / 2;
        if (piece.length < 3 || area < 1e-11) continue;
        const cell = found.get(`${i},${j}`) ?? { i, j, area: 0, pieces: [] };
        cell.area += area;
        cell.pieces.push(piece);
        found.set(`${i},${j}`, cell);
      }
    }
  }
  return [...found.values()].flatMap(({ i, j, area, pieces }) =>
    area > size * size * (1 - 1e-6) ? [[[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]].map(([a, b]): P2 => [a! * size, b! * size])] : pieces,
  );
}

/**
 * The pieces `cells` cut in one cell (so wide) as fewer triangles: the shape they make together, through the corners they had (all on its edge: the
 * outline's, where that and the triangles it was cut in cross the cell's edges, the cell's corners, each a place `lit` is worked out at), but those along
 * a cell's edge where it is what the two either side of it on that edge give, to within `EVEN`; the same place covered. Null where that is not one or more
 * plain shapes side by side (a hole in it, two touching at a corner): then the pieces as they are.
 */
export function joined(pieces: readonly (readonly P2[])[], size: number, lit: (p: P2) => number): P2[][] | null {
  if (pieces.length < 2) return null;
  const key = (p: P2) => `${Math.round(p[0] * 1e9)},${Math.round(p[1] * 1e9)}`;
  const edges = new Map<string, { from: P2; to: P2; to_: string }[]>();
  const back = new Map<string, number>();
  let area = 0;
  for (const raw of pieces) {
    const a = area2(raw);
    const piece = a < 0 ? [...raw].reverse() : raw;
    area += Math.abs(a) / 2;
    for (let i = 0; i < piece.length; i++) {
      const [p, q] = [piece[i]!, piece[(i + 1) % piece.length]!];
      const [kp, kq] = [key(p), key(q)];
      if (kp === kq) continue;
      // (An edge two pieces share, gone both ways: within the shape.)
      const twin = `${kq}>${kp}`;
      if ((back.get(twin) ?? 0) > 0) {
        back.set(twin, back.get(twin)! - 1);
        const list = edges.get(kq)!;
        list.splice(list.findIndex((e) => e.to_ === kp), 1);
        continue;
      }
      back.set(`${kp}>${kq}`, (back.get(`${kp}>${kq}`) ?? 0) + 1);
      edges.set(kp, [...(edges.get(kp) ?? []), { from: p, to: q, to_: kq }]);
    }
  }
  if ([...edges.values()].some((l) => l.length > 1)) return null;
  // (Its edges round, each shape's.)
  const on = (p: P2, k: 0 | 1) => Math.abs(p[k] - Math.round(p[k] / size) * size) < 1e-12;
  const out: P2[][] = [];
  const left = new Map([...edges].filter(([, l]) => l.length === 1));
  while (left.size) {
    const [start] = left.keys();
    const loop: P2[] = [];
    let at = start!;
    for (let guard = 0; guard < 10000; guard++) {
      const e = left.get(at);
      if (!e) return null;
      left.delete(at);
      loop.push(e[0]!.from);
      at = e[0]!.to_;
      if (at === start) break;
    }
    const kept = loop.filter((p, i) => {
      const [u, w] = [loop[(i + loop.length - 1) % loop.length]!, loop[(i + 1) % loop.length]!];
      return !([0, 1] as const).some((k) => {
        if (!on(p, k) || Math.abs(u[k] - p[k]) > 1e-12 || Math.abs(w[k] - p[k]) > 1e-12) return false;
        const j = 1 - k;
        const t = (p[j]! - u[j]!) / (w[j]! - u[j]!);
        return t > 0 && t < 1 && Math.abs(lit(p) - (lit(u) * (1 - t) + lit(w) * t)) < EVEN;
      });
    });
    if (at !== start || area2(kept) <= 0) return null;
    out.push(kept);
  }
  const tris = out.flatMap((loop) => triangles(loop).map((t) => t.map((i) => loop[i]!)));
  const covered = tris.reduce((m, t) => m + Math.abs(area2(t)) / 2, 0);
  return Math.abs(covered - area) < 1e-9 * Math.max(1, size * size) && tris.length < pieces.reduce((m, p) => m + p.length - 2, 0) ? tris : null;
}

/** How far the light at a corner left out (`joined`) may be from what is drawn there without it (of its 0 to 1): far under a step of the screen's colours. */
export const EVEN = 0.001;

/** A convex polygon cut to `lo <= b <= hi`. */
function band(poly: readonly P2[], lo: number, hi: number): P2[] {
  let out = [...poly];
  for (const [k, edge] of [
    [1, lo],
    [-1, hi],
  ] as const) {
    const next: P2[] = [];
    for (let i = 0; i < out.length; i++) {
      const [a, b] = [out[i]!, out[(i + 1) % out.length]!];
      const [da, db] = [k * (a[1] - edge), k * (b[1] - edge)];
      if (da >= 0) next.push(a);
      if ((da < 0 && db > 0) || (da > 0 && db < 0)) {
        const t = da / (da - db);
        next.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
      }
    }
    out = next;
    if (out.length < 3) return [];
  }
  return out;
}

/** A triangle (a, b on the surface) cut where the surface bends: the convex pieces between its bends. */
export function pieces(tri: readonly P2[], bends: readonly number[]): P2[][] {
  const lo = Math.min(...tri.map((p) => p[1]));
  const hi = Math.max(...tri.map((p) => p[1]));
  const cuts = bends.filter((b) => b > lo && b < hi);
  if (cuts.length === 0) return [[...tri]];
  const edges = [lo, ...cuts, hi];
  const out: P2[][] = [];
  for (let k = 0; k + 1 < edges.length; k++) {
    const p = band(tri, edges[k]!, edges[k + 1]!);
    if (p.length >= 3) out.push(p);
  }
  return out;
}

/** A line on the surface from one point to another, cut where the surface bends. */
export function along(a: P2, b: P2, bends: readonly number[]): P2[] {
  const out: P2[] = [a];
  const [lo, hi] = [Math.min(a[1], b[1]), Math.max(a[1], b[1])];
  const cuts = bends.filter((x) => x > lo + 1e-9 && x < hi - 1e-9).sort((x, y) => (b[1] > a[1] ? x - y : y - x));
  for (const c of cuts) {
    const t = (c - a[1]) / (b[1] - a[1]);
    out.push([a[0] + (b[0] - a[0]) * t, c]);
  }
  out.push(b);
  return out;
}

/** A polyline's band so wide either side, as quads (mitred at its corners): for a groove. */
export function ribbon(line: readonly P2[], wide: number): P2[][] {
  const n = line.length;
  const side = (i: number): P2 => {
    const [p, a, b] = [line[i]!, line[Math.max(0, i - 1)]!, line[Math.min(n - 1, i + 1)]!];
    const e1 = norm(i > 0 ? [p[0] - a[0], p[1] - a[1]] : [b[0] - p[0], b[1] - p[1]]);
    const e2 = norm(i < n - 1 ? [b[0] - p[0], b[1] - p[1]] : [p[0] - a[0], p[1] - a[1]]);
    const m = norm([-(e1[1] + e2[1]), e1[0] + e2[0]]);
    const k = Math.min(3, 1 / Math.max(0.3, m[0] * -e1[1] + m[1] * e1[0]));
    return [m[0] * wide * k, m[1] * wide * k];
  };
  const quads: P2[][] = [];
  for (let i = 0; i + 1 < n; i++) {
    const [a, b] = [line[i]!, line[i + 1]!];
    const [sa, sb] = [side(i), side(i + 1)];
    quads.push([
      [a[0] - sa[0], a[1] - sa[1]],
      [b[0] - sb[0], b[1] - sb[1]],
      [b[0] + sb[0], b[1] + sb[1]],
      [a[0] + sa[0], a[1] + sa[1]],
    ]);
  }
  return quads;
}
