// Polygons cut into triangles once (ear clipping), for the land on the graphics card (lib/glLand.ts): drawn every
// frame from a buffer that never changes. A shape's subpaths are each cut on their own; where they overlap, the
// renderer's depth test lets each pixel be painted once per shape, which is SVG's nonzero rule for a union. A hole
// (a subpath inside another, turning the other way) is joined to its outer ring by a bridge first. Pure, tested.

/** Twice the signed area of a ring of flat x, y points (positive: clockwise on the screen, y down). */
export function ringArea(p: ArrayLike<number>): number {
  let a = 0;
  const n = p.length;
  for (let i = 0, j = n - 2; i < n; j = i, i += 2) a += (p[j]! - p[i]!) * (p[i + 1]! + p[j + 1]!);
  return a;
}

type Node = { i: number; x: number; y: number; prev: Node; next: Node; gone?: boolean };

const cross = (a: Node, b: Node, c: Node) => (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);

/** Whether p is inside the triangle abc (taken with a positive turn), edges included. */
function inside(a: Node, b: Node, c: Node, p: Node): boolean {
  return (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x) >= 0 && (c.x - b.x) * (p.y - b.y) - (c.y - b.y) * (p.x - b.x) >= 0 && (a.x - c.x) * (p.y - c.y) - (a.y - c.y) * (p.x - c.x) >= 0;
}

const same = (a: Node, b: Node) => a.x === b.x && a.y === b.y;

function segmentsCross(p1: Node, q1: Node, p2: Node, q2: Node): boolean {
  const o = (a: Node, b: Node, c: Node) => Math.sign(cross(a, b, c));
  const o1 = o(p1, q1, p2);
  const o2 = o(p1, q1, q2);
  const o3 = o(p2, q2, p1);
  const o4 = o(p2, q2, q1);
  return o1 !== o2 && o3 !== o4 && o1 !== 0 && o2 !== 0 && o3 !== 0 && o4 !== 0;
}

/** A ring as a linked list, turned to a positive area, with repeated and straight-through points left out. */
function ring(p: ArrayLike<number>, positive: boolean): Node | null {
  const n = p.length / 2;
  if (n < 3) return null;
  const forward = ringArea(p) > 0 === positive;
  let first: Node | null = null;
  let last: Node | null = null;
  for (let k = 0; k < n; k++) {
    const i = forward ? k : n - 1 - k;
    const node = { i, x: p[2 * i]!, y: p[2 * i + 1]! } as Node;
    if (last && same(last, node)) continue;
    if (!first) {
      first = node;
      node.prev = node;
      node.next = node;
    } else {
      node.prev = last!;
      node.next = first;
      last!.next = node;
      first.prev = node;
    }
    last = node;
  }
  if (first && last && last !== first && same(last, first)) remove(last);
  return first ? clean(first) : null;
}

function remove(n: Node): void {
  n.prev.next = n.next;
  n.next.prev = n.prev;
  n.gone = true;
}

/** Leaves out points that repeat their neighbour or lie straight between their neighbours. */
function clean(start: Node): Node | null {
  let p = start;
  let end = start;
  let again: boolean;
  do {
    again = false;
    if (p.next === p || p.next === p.prev) return null;
    if (same(p, p.next) || cross(p.prev, p, p.next) === 0) {
      remove(p);
      p = end = p.prev;
      again = true;
    } else p = p.next;
  } while (again || p !== end);
  return p.next === p || p.next === p.prev ? null : p;
}

/** Where an edge crosses the one after next, the corner between them is cut off; the ring left, and whether any was. */
function cure(start: Node, emit: (a: Node, b: Node, c: Node) => void): { start: Node; cured: boolean } {
  let p = start;
  let cured = false;
  do {
    const a = p.prev;
    const b = p.next.next;
    if (a !== b && !same(a, b) && segmentsCross(a, p, p.next, b)) {
      emit(a, p, b);
      remove(p.next);
      remove(p);
      p = start = b;
      cured = true;
    }
    p = p.next;
  } while (p !== start && p.next !== p);
  return { start: p, cured };
}

function isEar(ear: Node): boolean {
  const a = ear.prev;
  const b = ear;
  const c = ear.next;
  if (cross(a, b, c) <= 0) return false;
  const minX = Math.min(a.x, b.x, c.x);
  const maxX = Math.max(a.x, b.x, c.x);
  const minY = Math.min(a.y, b.y, c.y);
  const maxY = Math.max(a.y, b.y, c.y);
  for (let p = c.next; p !== a; p = p.next) {
    if (p.x < minX || p.x > maxX || p.y < minY || p.y > maxY) continue;
    if (same(p, a) || same(p, b) || same(p, c)) continue;
    if (inside(a, b, c, p) && cross(p.prev, p, p.next) <= 0) return false;
  }
  return true;
}

/** Cuts the ring into triangles, written to `out` as flat x, y. */
function clip(start: Node, out: number[]): void {
  let ear: Node = start;
  let stop: Node = start;
  let pass = 0;
  const emit = (a: Node, b: Node, c: Node) => out.push(a.x, a.y, b.x, b.y, c.x, c.y);
  let guard = 0;
  while (ear.prev !== ear.next && guard++ < 1e7) {
    const next = ear.next;
    if (isEar(ear)) {
      emit(ear.prev, ear, next);
      remove(ear);
      ear = stop = next;
      pass = 0;
      continue;
    }
    ear = next;
    if (ear !== stop) continue;
    // A whole turn without an ear: the ring crosses itself, or is a sliver.
    if (pass === 0) {
      const cured = cure(ear, emit);
      ear = stop = cured.start;
      pass = cured.cured ? 0 : 1;
      continue;
    }
    // Still none: cut the most convex corner even if another point lies in it (it may cover a little outside
    // a ring that crosses itself; the shape is never left with a gap).
    let best: Node | null = null;
    let bestTurn = 0;
    let p = ear;
    do {
      const turn = cross(p.prev, p, p.next);
      if (turn > bestTurn) {
        bestTurn = turn;
        best = p;
      }
      p = p.next;
    } while (p !== ear);
    if (!best) {
      // Nothing turns the right way at all: fan what is left.
      const a = ear;
      for (let q = a.next; q.next !== a; q = q.next) emit(a, q, q.next);
      return;
    }
    emit(best.prev, best, best.next);
    remove(best);
    ear = best.next;
    stop = ear;
    pass = 0;
  }
}

/** Joins a hole to its outer ring by a bridge from the hole's rightmost point to a point of the ring it can see. */
function bridge(outer: Node, hole: Node): void {
  let right = hole;
  for (let p = hole.next; p !== hole; p = p.next) if (p.x > right.x || (p.x === right.x && p.y < right.y)) right = p;
  // The nearest edge of the outer ring to the right of that point, on its level.
  let best: Node | null = null;
  let bestX = Infinity;
  let p = outer;
  do {
    const q = p.next;
    if ((p.y <= right.y && q.y >= right.y) || (q.y <= right.y && p.y >= right.y)) {
      if (p.y !== q.y) {
        const x = p.x + ((right.y - p.y) * (q.x - p.x)) / (q.y - p.y);
        if (x >= right.x && x < bestX) {
          bestX = x;
          best = p.x > q.x ? p : q;
        }
      }
    }
    p = q;
  } while (p !== outer);
  if (!best) {
    // No edge to the right (a hole outside its ring): join it to the nearest point.
    let d = Infinity;
    p = outer;
    do {
      const dd = (p.x - right.x) ** 2 + (p.y - right.y) ** 2;
      if (dd < d) {
        d = dd;
        best = p;
      }
      p = p.next;
    } while (p !== outer);
  }
  const m = best!;
  // outer ... m -> right (hole, all the way round) -> right' -> m' -> ... outer
  const m2 = { ...m } as Node;
  const r2 = { ...right } as Node;
  const mNext = m.next;
  const rPrev = right.prev;
  m.next = right;
  right.prev = m;
  r2.next = m2;
  m2.prev = r2;
  rPrev.next = r2;
  r2.prev = rPrev;
  m2.next = mNext;
  mNext.prev = m2;
}

/**
 * Triangles filling the subpaths of one shape (flat x, y rings), as SVG's nonzero rule fills them: rings turning
 * the shape's main way are filled, a ring turning the other way inside one of them is a hole in it.
 */
export function triangulate(rings: ArrayLike<number>[]): number[] {
  const out: number[] = [];
  const kept = rings.filter((r) => r.length >= 6);
  if (kept.length === 0) return out;
  // The shape's main way: the larger total area's.
  const areas = kept.map(ringArea);
  const sum = areas.reduce((a, b) => a + b, 0);
  const way = sum >= 0 ? 1 : -1;
  const outers: { ring: ArrayLike<number>; box: [number, number, number, number]; holes: ArrayLike<number>[] }[] = [];
  const holes: ArrayLike<number>[] = [];
  kept.forEach((r, k) => (Math.sign(areas[k]!) === way || kept.length === 1 ? outers.push({ ring: r, box: box(r), holes: [] }) : holes.push(r)));
  // A hole goes in the smallest outer ring holding its first point; one in none is filled as a ring of its own
  // (winding the other way, it still counts as filled for nonzero where no outer ring is).
  for (const h of holes) {
    const x = h[0]!;
    const y = h[1]!;
    let owner: (typeof outers)[number] | null = null;
    let ownerArea = Infinity;
    for (const o of outers) {
      if (x < o.box[0] || x > o.box[2] || y < o.box[1] || y > o.box[3]) continue;
      if (!pointInRing(o.ring, x, y)) continue;
      const a = Math.abs(ringArea(o.ring));
      if (a < ownerArea) {
        ownerArea = a;
        owner = o;
      }
    }
    if (owner) owner.holes.push(h);
    else outers.push({ ring: h, box: box(h), holes: [] });
  }
  for (const o of outers) {
    const start = ring(o.ring, true);
    if (!start) continue;
    // Holes from the rightmost first, each turned the other way.
    const inner = o.holes
      .map((h) => ring(h, false))
      .filter((h): h is Node => h !== null)
      .sort((a, b) => maxX(b) - maxX(a));
    for (const h of inner) bridge(start, h);
    clip(start, out);
  }
  return out;
}

function maxX(n: Node): number {
  let m = n.x;
  for (let p = n.next; p !== n; p = p.next) m = Math.max(m, p.x);
  return m;
}

function box(r: ArrayLike<number>): [number, number, number, number] {
  let x0 = Infinity;
  let y0 = Infinity;
  let x1 = -Infinity;
  let y1 = -Infinity;
  for (let k = 0; k + 1 < r.length; k += 2) {
    x0 = Math.min(x0, r[k]!);
    x1 = Math.max(x1, r[k]!);
    y0 = Math.min(y0, r[k + 1]!);
    y1 = Math.max(y1, r[k + 1]!);
  }
  return [x0, y0, x1, y1];
}

/** Whether (x, y) is inside the ring (even-odd crossing test). */
export function pointInRing(r: ArrayLike<number>, x: number, y: number): boolean {
  let c = false;
  const n = r.length;
  for (let i = 0, j = n - 2; i < n; j = i, i += 2) {
    const xi = r[i]!;
    const yi = r[i + 1]!;
    const xj = r[j]!;
    const yj = r[j + 1]!;
    if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) c = !c;
  }
  return c;
}

/** The area the triangles cover (flat x, y), for tests. */
export function trianglesArea(t: ArrayLike<number>): number {
  let a = 0;
  for (let k = 0; k + 5 < t.length; k += 6) a += Math.abs((t[k + 2]! - t[k]!) * (t[k + 5]! - t[k + 1]!) - (t[k + 3]! - t[k + 1]!) * (t[k + 4]! - t[k]!)) / 2;
  return a;
}
