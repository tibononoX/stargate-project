// The SGC's keyboard as triangles (lib/keyboard/layout.ts): the case, two ridges along its back, its front edge wavy as on the owner's, the dark
// wells the keys stand in, the keys: each narrower at its top, its edge bevelled (what lights round it). Under it its shadow and the desk. In
// metres, the keys' middle at the middle: x to the right, y up from the desk, z towards whoever types. Its colours and lights are the shader's
// (glKeyboard.ts). Pure.
import { KEY_M, capOutline, type Board, type Cap } from './layout.ts';

type V3 = readonly [number, number, number];

/** What a triangle is part of: the desk, the keyboard's shadow on it, the case, a well, a key's side, its edge, its top; the lamps' plate, a lamp; the cable; a lamp's label. */
export const PART = { desk: 0, shadow: 1, case: 2, well: 3, side: 4, edge: 5, top: 6, plate: 7, lamp: 8, cable: 9, label: 10 } as const;

/** Numbers a corner: its place, its way out, its part, its key's number (a lamp's), where it is on what is printed on it, the print's number, whether it is grey. */
export const BOARD_CORNER = 12;

/** How high the case is, how far a key stands over it, key widths. */
const CASE = 0.62;
const STANDS = 0.42;
/** A key inside its place: at its foot, at its top. */
const FOOT = { side: 0.03, back: 0.03, front: 0.03 } as const;
const TOP = { side: 0.105, back: 0.07, front: 0.13 } as const;
const EDGE = 0.04;
const ROUND = 0.11;

export type BoardMesh = { corners: Float32Array; triangles: Uint16Array };

/** The keys' places to metres, from their middle. */
export const boardPlace = (b: Pick<Board, 'width' | 'depth' | 'margin'>, x: number, y: number, z: number): V3 => {
  // (The case's middle, not the keys'.)
  const middle = (b.depth + b.margin.front - b.margin.back) / 2;
  return [(x - b.width / 2) * KEY_M, y * KEY_M, (z - middle) * KEY_M];
};

/** The case's front edge: how much further out it is, so far along it (0 to 1): a wave, out under each hand. */
const wave = (t: number) => 0.2 * Math.cos(2 * Math.PI * (1.55 * t - 0.32));

/** The case's outline `inset` inside, so far along it: its back and its front, its corners rounded. */
function caseAt(b: Board, t: number, inset: number): { x: number; back: number; front: number } {
  const { side, back, front } = b.margin;
  const [x0, x1] = [-side + inset, b.width + side - inset];
  const x = x0 + (x1 - x0) * t;
  const r = Math.max(0.05, (b.kind === 'pad' ? 0.2 : 0.32) - inset);
  const near = Math.min(x - x0, x1 - x);
  const corner = near < r ? r - Math.sqrt(Math.max(0, r * r - (r - near) ** 2)) : 0;
  return { x, back: -back + inset + corner, front: b.depth + front - inset - corner + (b.kind === 'pad' ? 0 : wave(t)) };
}
/** Along the case: close together at its ends. */
const ALONG = [0, 0.001, 0.003, 0.006, 0.01, 0.016, ...Array.from({ length: 27 }, (_, i) => 0.03 + (0.94 * i) / 26), 0.984, 0.99, 0.994, 0.997, 0.999, 1];

/** The line round the case on the desk and at its top, for laying it out on the screen. */
export const caseOutline = (b: Board): V3[] => ALONG.flatMap((t) => {
  const c = caseAt(b, t, 0);
  return [boardPlace(b, c.x, CASE, c.back), boardPlace(b, c.x, 0, c.front)];
});

/** A key's place as it is clicked: all it takes of the keyboard, at its top, so no click falls between two. */
export const capSpot = (b: Board, cap: Cap): V3[] => capOutline(cap, { side: 0, back: 0, front: 0 }).map(([x, z]) => boardPlace(b, x, CASE + 0.6 * STANDS, z));

/** An outline with its corners rounded (not those that go in): as many points whatever its size. */
function rounded(points: readonly [number, number][], r: number): [number, number][] {
  const n = points.length;
  return points.flatMap(([x, z], i): [number, number][] => {
    const [ax, az] = points[(i + n - 1) % n]!;
    const [bx, bz] = points[(i + 1) % n]!;
    if ((x - ax) * (bz - z) - (z - az) * (bx - x) < 0) return [[x, z]];
    const [ua, ub] = [Math.hypot(ax - x, az - z), Math.hypot(bx - x, bz - z)];
    const [p, q] = [[x + ((ax - x) / ua) * r, z + ((az - z) / ua) * r], [x + ((bx - x) / ub) * r, z + ((bz - z) / ub) * r]] as const;
    const mid = (k: number): [number, number] => [(1 - k) ** 2 * p[0]! + 2 * k * (1 - k) * x + k * k * q[0]!, (1 - k) ** 2 * p[1]! + 2 * k * (1 - k) * z + k * k * q[1]!];
    return [mid(0), mid(0.5), mid(1)];
  });
}

/** The keyboard on its desk; `deskBack`: where that ends behind it, m. What is printed on a key has its number among the keys (prints.ts). */
export function boardMesh(b: Board, deskBack: number): BoardMesh {
  const corners: number[] = [];
  const triangles: number[] = [];
  type Paint = { part: number; key?: number; cell?: number; grey?: boolean };
  const corner = (at: V3, out: V3, p: Paint, u = 0, v = 0) => {
    corners.push(...at, ...out, p.part, p.key ?? -1, u, v, p.cell ?? -1, p.grey ? 1 : 0);
    return corners.length / BOARD_CORNER - 1;
  };
  /** Flat, facing one way. */
  const flat = (points: readonly V3[], p: Paint, uv?: readonly (readonly [number, number])[], up = false) => {
    const [a, c, d] = [points[0]!, points[1]!, points[2]!];
    const [e, f] = [[c[0] - a[0], c[1] - a[1], c[2] - a[2]], [d[0] - a[0], d[1] - a[1], d[2] - a[2]]] as const;
    let out: V3 = [e[1]! * f[2]! - e[2]! * f[1]!, e[2]! * f[0]! - e[0]! * f[2]!, e[0]! * f[1]! - e[1]! * f[0]!];
    const n = Math.hypot(...out) || 1;
    // (Nothing of it faces down.)
    const way = (out[1] < -1e-9 * n ? -1 : 1) / n;
    out = up ? [0, 1, 0] : [out[0] * way, out[1] * way, out[2] * way];
    const first = points.map((at, i) => corner(at, out, p, uv?.[i]?.[0], uv?.[i]?.[1]))[0]!;
    for (let i = 2; i < points.length; i++) triangles.push(first, first + i - 1, first + i);
  };
  const at = (x: number, y: number, z: number) => boardPlace(b, x, y, z);

  // The desk: to where it ends, and wider than any window; under the eye it goes on past the window's foot.
  const desk: V3[] = [[-4, 0, deskBack], [4, 0, deskBack], [4, 0, 0.24], [-4, 0, 0.24]];
  flat(desk, { part: PART.desk }, desk.map(([x, , z]) => [x, z - deskBack]), true);
  // Its shadow, behind it and to its right.
  for (let i = 1; i < ALONG.length; i++) {
    const [p, q] = [caseAt(b, ALONG[i - 1]!, 0), caseAt(b, ALONG[i]!, 0)];
    const cast = (x: number, z: number): V3 => {
      const [mx, , mz] = at(x, 0, z);
      return [mx + 0.3 * KEY_M, 0.0004, mz - 0.22 * KEY_M];
    };
    flat([cast(p.x, p.back), cast(q.x, q.back), cast(q.x, q.front), cast(p.x, p.front)], { part: PART.shadow }, undefined, true);
  }
  // The cable, over the desk's far edge.
  if (b.kind === 'full') {
    const way = Array.from({ length: 13 }, (_, i): [number, number] => [16.6 + 0.9 * Math.sin((i / 12) * 2.6), -b.margin.back - i * 0.42]);
    way.slice(1).forEach(([x, z], i) => {
      const [px, pz] = way[i]!;
      const strip = (from: number, y0: number, to: number, y1: number) => flat([at(px + from, y0, pz), at(x + from, y0, z), at(x + to, y1, z), at(px + to, y1, pz)], { part: PART.cable });
      strip(-0.11, 0.02, -0.05, 0.2);
      strip(-0.05, 0.2, 0.05, 0.2);
      strip(0.05, 0.2, 0.11, 0.02);
    });
  }
  // The case: its sides, its bevelled edge, its top.
  const rings = [[0, 0.02], [0, CASE - 0.16], [0.12, CASE]] as const;
  for (let i = 1; i < ALONG.length; i++)
    for (let k = 1; k < rings.length; k++) {
      const [[i0, y0], [i1, y1]] = [rings[k - 1]!, rings[k]!];
      const [p0, q0, p1, q1] = [caseAt(b, ALONG[i - 1]!, i0), caseAt(b, ALONG[i]!, i0), caseAt(b, ALONG[i - 1]!, i1), caseAt(b, ALONG[i]!, i1)];
      for (const side of ['back', 'front'] as const) {
        const s = side === 'front' ? 1 : -1;
        const points = [at(p0.x, y0, p0[side]), at(q0.x, y0, q0[side]), at(q1.x, y1, q1[side]), at(p1.x, y1, p1[side])];
        flat(s > 0 ? points : [...points].reverse(), { part: PART.case });
      }
    }
  for (const t of [0, 1])
    for (let k = 1; k < rings.length; k++) {
      const [p, q] = [caseAt(b, t, rings[k - 1]![0]), caseAt(b, t, rings[k]![0])];
      const points = [at(p.x, rings[k - 1]![1], p.back), at(p.x, rings[k - 1]![1], p.front), at(q.x, rings[k]![1], q.front), at(q.x, rings[k]![1], q.back)];
      flat(t ? [...points].reverse() : points, { part: PART.case });
    }
  for (let i = 1; i < ALONG.length; i++) {
    const [p, q] = [caseAt(b, ALONG[i - 1]!, 0.12), caseAt(b, ALONG[i]!, 0.12)];
    flat([at(p.x, CASE, p.back), at(q.x, CASE, q.back), at(q.x, CASE, q.front), at(p.x, CASE, p.front)], { part: PART.case }, undefined, true);
  }
  if (b.kind === 'full')
    for (const z of [-2.5, -2]) {
      const [x0, x1] = [-0.15, b.width + 0.15];
      const profile = [[-0.22, 0], [-0.12, 0.16], [0.04, 0.16], [0.22, 0]] as const;
      for (let k = 1; k < profile.length; k++) {
        const [[z0, y0], [z1, y1]] = [profile[k - 1]!, profile[k]!];
        flat([at(x0, CASE + y0 + 0.002, z + z0), at(x0, CASE + y1 + 0.002, z + z1), at(x1, CASE + y1 + 0.002, z + z1), at(x1, CASE + y0 + 0.002, z + z0)], { part: PART.case });
      }
    }
  for (const [x, z, w, d] of b.wells) flat(rounded([[x - 0.07, z - 0.07], [x + w + 0.07, z - 0.07], [x + w + 0.07, z + d + 0.07], [x - 0.07, z + d + 0.07]], 0.1).map(([px, pz]) => at(px, CASE + 0.006, pz)), { part: PART.well }, undefined, true);
  if (b.lamps) {
    const [x, z, w, d] = b.lamps;
    flat([at(x, CASE + 0.006, z), at(x + w, CASE + 0.006, z), at(x + w, CASE + 0.006, z + d), at(x, CASE + 0.006, z + d)], { part: PART.plate }, [[0, 0], [w, 0], [w, d], [0, d]], true);
    for (let i = 0; i < 3; i++) flat([[0.5, 0.2], [0.8, 0.2], [0.8, 0.32], [0.5, 0.32]].map(([dx, dz]) => at(x + dx! + i * 1.2, CASE + 0.012, z + dz!)), { part: PART.lamp, key: i }, undefined, true);
    // (What is printed under each: after the keys' prints.)
    for (let i = 0; i < 3; i++) {
      const [mx, mz] = [x + 0.95 + i * 1.2, z + 0.82];
      flat([[-0.5, -0.4], [0.5, -0.4], [0.5, 0.4], [-0.5, 0.4]].map(([dx, dz]) => at(mx + dx! * 0.9, CASE + 0.012, mz + dz! * 0.36)), { part: PART.label, cell: b.caps.length + i }, [[-0.4, -0.16], [0.4, -0.16], [0.4, 0.16], [-0.4, 0.16]], true);
    }
  }
  // The keys.
  b.caps.forEach((cap, cell) => {
    const paint = { key: cap.key, cell, grey: cap.grey };
    const ring = (inside: typeof FOOT | typeof TOP, more: number, y: number) => rounded(capOutline(cap, { side: inside.side + more, back: inside.back + more, front: inside.front + more }), ROUND - more * 0.5).map(([x, z]) => ({ x, z, p: at(x, y, z) }));
    const foot = ring(FOOT, 0, CASE);
    const rim = ring(TOP, 0, CASE + STANDS - 0.025);
    const top = ring(TOP, EDGE, CASE + STANDS);
    const n = foot.length;
    for (let i = 0; i < n; i++) {
      const j = (i + 1) % n;
      flat([foot[j]!.p, foot[i]!.p, rim[i]!.p, rim[j]!.p], { ...paint, part: PART.side });
      flat([rim[j]!.p, rim[i]!.p, top[i]!.p, top[j]!.p], { ...paint, part: PART.edge }, undefined, true);
    }
    // What is printed on it: in the middle, or for a plain key's words at its left.
    const words = cap.does === null && cap.w > 1 && cap.print[0] !== '—';
    const [mx, mz] = [words ? cap.x + 0.5 : cap.iso ? cap.x + 0.85 : cap.x + cap.w / 2, cap.iso ? cap.z + 0.95 : cap.z + cap.d / 2 - 0.04];
    // (From the corner that goes in, Enter's whole top is seen.)
    const from = cap.iso ? n - 4 : 0;
    const around = [...top.slice(from), ...top.slice(0, from)];
    flat(around.map((t) => t.p), { ...paint, part: PART.top }, around.map((t) => [t.x - mx, t.z - mz]), true);
  });
  return { corners: new Float32Array(corners), triangles: new Uint16Array(triangles) };
}
