// The planet's land as one surface from orbit to the ground (docs/PLANET_TERRAIN_PLAN.md, phase 1; the owner's request, 2026-12-10, "in a similar way as
// Elite Dangerous does"): a quadtree on each face of the map's cube (globeMap.ts faceWay), 3 by 3 roots a face, every node the same grid of 32 by 32
// quads, a node split into four once the eye is near enough (CDLOD, Strugar 2009), each morphing into its parent over the last part of its range so
// that the coarser and the finer meet exactly: no cracks, nothing popping. In the map's frame (onMap: the gate's land turned; never `aside`'s warp,
// which is only how the map is read), in metres from the planet's middle. Worked out here for what the graphics card will draw (phase 2), and for
// the tests: in doubles, nothing of it per vertex on the processor but in the tests. Pure.
import { CHANNELS, FACE, faceWay, wayFace, type GlobeMap, type V3 } from './globeMap.ts';

/** Roots a face's side; quads a node's side; the finest depth (its vertices some 2.4 m apart at a face's middle on the trial's planet, half that towards its corners: the first level's cell halved 16 times; the ground walked on, land.ts groundAt). */
export const ROOTS = 3;
export const GRID = 32;
export const LEAF = 16;
/** A node: its face, its depth, its place among the `across(depth)` of its face's side (i along the face's s, j along its t). */
export type Node = { readonly face: number; readonly depth: number; readonly i: number; readonly j: number };
/** Nodes a face's side at a depth. */
export const across = (depth: number) => ROOTS * 2 ** depth;
/** A node's side at its face's middle (its widest), m, on a planet so big. */
export const nodeSide = (depth: number, radius: number) => (2 * radius) / across(depth);

/**
 * How far it is drawn in detail (the owner's sliders, phase 8: detail.ts): `K`, the LOD distance, a node split once the eye is nearer than K times
 * its side; `finest`, the finest ground within so far at least, m; `morph`, the share of a range over which a node becomes its parent (more where K
 * is so low that its neighbours would not meet: `rangesOf`).
 */
export type TerrainLod = { K: number; finest: number; morph: number };
export const TERRAIN_DEFAULTS: TerrainLod = { K: 4, finest: 200, morph: 0.3 };

/** Where on its face a vertex of a node's grid is (a, b: 0 to GRID), exactly: a node and its children share theirs, bit for bit. */
export function gridAt(n: Node, a: number, b: number): [s: number, t: number] {
  const whole = GRID * across(n.depth);
  return [(n.i * GRID + a) / whole, (n.j * GRID + b) / whole];
}
/** The way to a vertex of a node's grid. */
export const wayAt = (n: Node, a: number, b: number): V3 => faceWay(n.face, ...gridAt(n, a, b));

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const len = (v: V3) => Math.hypot(v[0], v[1], v[2]);
const scaled = (v: V3, k: number): V3 => [v[0] * k, v[1] * k, v[2] * k];

/** A node's sphere on a sphere of radius `r`: its middle's point, and how far its farthest point is from it (its corners and its edges' middles). */
export function sphereOf(n: Node, r: number): { c: V3; r: number } {
  const c = scaled(wayAt(n, GRID / 2, GRID / 2), r);
  let most = 0;
  for (const [a, b] of [[0, 0], [GRID, 0], [0, GRID], [GRID, GRID], [GRID / 2, 0], [0, GRID / 2], [GRID, GRID / 2], [GRID / 2, GRID]] as const) most = Math.max(most, len(sub(scaled(wayAt(n, a, b), r), c)));
  // (Its surface between them bulges out from the sphere's chords: no farther than this from its middle, a hundredth more.)
  return { c, r: most * 1.01 };
}

const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
/**
 * How near a node comes to the eye, m, its land on the sphere of radius `r`: exactly (its edges are great circles, the gnomonic grid's lines): the
 * eye's own way if that is on it, else the nearest point of its edges.
 */
export function nearest(n: Node, eye: V3, r: number): number {
  const far = len(eye);
  const e = scaled(eye, 1 / far);
  const corners = [wayAt(n, 0, 0), wayAt(n, GRID, 0), wayAt(n, GRID, GRID), wayAt(n, 0, GRID)];
  const middle = wayAt(n, GRID / 2, GRID / 2);
  let inside = dot(e, middle) > 0;
  let best = -1;
  for (let k = 0; k < 4 && (inside || true); k++) {
    const [p, q] = [corners[k]!, corners[(k + 1) % 4]!];
    const nk = cross(p, q);
    if (Math.sign(dot(e, nk)) !== Math.sign(dot(middle, nk)) && dot(e, nk) !== 0) inside = false;
    // (The nearest point of this edge: the eye's way laid on its great circle, if it falls between its ends, else an end.)
    const nn = len(nk);
    const c = sub(e, scaled(nk, dot(e, nk) / (nn * nn)));
    const cl = len(c);
    const on = cl > 1e-12 && dot(cross(p, c), nk) >= 0 && dot(cross(c, q), nk) >= 0;
    best = Math.max(best, on ? cl : dot(e, p), dot(e, q));
  }
  const cos = inside ? 1 : Math.min(1, best);
  return Math.sqrt(Math.max(0, far * far + r * r - 2 * far * r * cos));
}

/**
 * As fine as the ground need be within `finest` m of one (TerrainLod), a node's side, m: its points 2.5 m apart. (The finest depth's is 64 on an Earth; on a moon of
 * 370 km, 4: asked for within 200 m too, it took several times the pieces there is room for, and its land was never all made, however long one stayed: 2026-12-15.)
 */
export const FINE_SIDE = 80;
/** The first depth so fine: its own finest on a world as big as the Earth, fewer on a small one, whose finer ones are drawn by `K` alone. */
export const fineDepth = (radius: number): number => {
  let d = 0;
  while (d < LEAF && nodeSide(d, radius) > FINE_SIDE) d++;
  return d;
};
/**
 * Each depth's range (m: drawn at that depth or finer within it, coarser past it; the roots' everywhere) and where its morph begins, as a share of it.
 * Both of a range's terms double a level, so neighbours are one level apart at most. Where a node of the next depth reaches the end of its range, its
 * parent there must still be its own self (its morph not begun): so a morph begins no sooner than half its range plus the next depth's nodes' size
 * (`spread`), whatever `morph` asks.
 */
export function rangesOf(radius: number, lod: TerrainLod = TERRAIN_DEFAULTS): { range: number[]; start: number[] } {
  const fine = fineDepth(radius);
  const range = Array.from({ length: LEAF + 1 }, (_, d) => (d === 0 ? Infinity : Math.max(lod.K * nodeSide(d, radius), d <= fine ? lod.finest * 2 ** (fine - d) : 0)));
  const start = range.map((r, d) => {
    if (d === LEAF || !Number.isFinite(r)) return 1 - lod.morph;
    // (The widest node of the next depth, at its face's middle.)
    const next = sphereOf({ face: 0, depth: d + 1, i: Math.floor(across(d + 1) / 2), j: Math.floor(across(d + 1) / 2) }, radius).r;
    return Math.min(0.98, Math.max(1 - lod.morph, 0.5 + (1.05 * next) / range[d + 1]!));
  });
  return { range, start };
}
/** The same, in detail less far: to a share of its distances (K's and `finest`'s). */
export const nearer = (lod: TerrainLod, share: number): TerrainLod => ({ ...lod, K: lod.K * share, finest: lod.finest * share });
/** How far apart the points of what is drawn may be, for each metre off the eye: a piece gives way to one half as fine K times its side off. */
export const apartOf = (lod: TerrainLod = TERRAIN_DEFAULTS) => 2 / (lod.K * GRID);
/**
 * To what share of its distances (`nearer`) it is drawn in detail next, so that its pieces have room (glTerrain.ts holds so many): from the share now and how this
 * beat went, of `room` pieces held `used` gone through, `waiting` more not made, `full` if one was for want of room. Less at once, by about as much as is
 * wanting; more again, a hundredth a beat, once all are made and a fifth of the room is free. (The cube's nodes are half as wide by its edges as in a face's
 * middle, less at its corners, so many more are as near: from the ground in a view, at K 4, some 790 in a face's middle, 1,700 by an edge, 2,130 at a corner,
 * of 1,024 held. The ones left without were the finest, the ground at one's feet: holes, 2026-12-12.) Never under a K of 0.9: lower, nodes two levels apart
 * would meet even at a corner (by an edge under 1, in a face's middle under 1.4, where fewer are needed: 256 pieces, the fewest held, take Low's to 1.8 there, 1 at a corner).
 */
export function shareFor(share: number, K: number, { room, used, waiting, full }: { room: number; used: number; waiting: number; full: boolean }): number {
  if (full) return Math.max(Math.min(share, 0.9 / K), share * (room / (1.02 * room + waiting)) ** 0.6);
  return share < 1 && waiting === 0 && used < 0.8 * room ? Math.min(1, share * 1.01) : share;
}
/** How far a vertex of a node of this depth has become its parent, 0 to 1, at so far from the eye (the vertex on the sphere at `hRef`). */
export function morphOf(dist: number, depth: number, ranges: { range: number[]; start: number[] }): number {
  const r = ranges.range[depth]!;
  if (!Number.isFinite(r)) return 0;
  const from = ranges.start[depth]! * r;
  return Math.min(1, Math.max(0, (dist - from) / (r - from)));
}

/** A node drawn: which of its four quarters (bits 1, 2, 4, 8: i low j low, i high j low, i low j high, i high j high); its children draw the rest. */
export type Drawn = { node: Node; quarters: number };
/** What may hide a node: its real heights there (m over the sphere `radius` the land is measured from), and the eye's sides. */
export type Culling = {
  /** Its lowest and highest ground, m over the planet's sphere (`radius`). */
  heights(n: Node): readonly [number, number];
  /** The lowest ground anywhere, m: under it the planet is solid, and hides what is behind it. */
  lowest: number;
  /** The eye's sides, in the map's frame (a point is inside where a·x + b·y + c·z + d >= 0); none: all round. */
  planes?: readonly (readonly [number, number, number, number])[];
};
export const childOf = (n: Node, q: number): Node => ({ face: n.face, depth: n.depth + 1, i: 2 * n.i + (q & 1), j: 2 * n.j + (q >> 1) });
export const roots = (): Node[] => Array.from({ length: 6 * ROOTS * ROOTS }, (_, k) => ({ face: Math.floor(k / (ROOTS * ROOTS)), depth: 0, i: k % ROOTS, j: Math.floor(k / ROOTS) % ROOTS }));

/** Whether a node is wholly hidden: behind the planet from the eye, or past one of the eye's sides. */
export function hidden(n: Node, eye: V3, radius: number, cull: Culling): boolean {
  const [low, high] = cull.heights(n);
  // (Its land between its lowest and its highest: a sphere round its middle, halfway up, holding both.)
  const s = sphereOf(n, radius + (low + high) / 2);
  const reach = Math.hypot(s.r, (high - low) / 2) * 1.01 + (high - low) * (s.r / radius);
  const solid = radius + cull.lowest;
  const far = len(eye);
  if (far > solid) {
    // (Past the horizon of the solid planet, seen from the eye, as far as its highest ground could still be seen over it.)
    const sees = Math.sqrt(far * far - solid * solid) + Math.sqrt(Math.max(0, (radius + high) ** 2 - solid * solid));
    if (len(sub(eye, s.c)) - reach > sees) return true;
  }
  if (cull.planes) for (const p of cull.planes) if (p[0] * s.c[0] + p[1] * s.c[1] + p[2] * s.c[2] + p[3] < -reach) return true;
  return false;
}

/**
 * The nodes to draw for an eye (the map's frame, m from the planet's middle), the land measured from a sphere of `radius`, its ground under the eye
 * `hRef` m over it (what a vertex's distance is measured to, by the processor and the graphics card alike), the nearest levels the finest. What is
 * hidden is left out. Each node's quarters not drawn by its children are drawn by it.
 */
/**
 * What the drawing has (glTerrain.ts): whether a node's patch is made (one that is not is drawn by its parent meanwhile, and asked for: `missing`, with
 * how near it is), and each node gone through, its patch kept.
 */
export type Care = { ready(n: Node): boolean; used(n: Node): void; missing(n: Node, near: number): void };
export function selected(eye: V3, radius: number, hRef: number, ranges: { range: number[]; start: number[] }, cull: Culling | null = null, care: Care | null = null): Drawn[] {
  const out: Drawn[] = [];
  const at = radius + hRef;
  // (True: drawn by it or its children, or hidden; false: past its range, or not made yet: what it comes from draws it, however much coarser than what is
  // asked there. Its edge may then not meet finer land's beside it, a line here and there till it is made. Left out where two levels were wanting, as it
  // was, flying fast down to a moon left black squares some tens of km wide, the sky through the land: the owner's video, 2026-12-15.)
  const visit = (n: Node): boolean => {
    const near = nearest(n, eye, at);
    // (Past its own range: its parent draws it.)
    if (near > ranges.range[n.depth]!) return false;
    if (cull && hidden(n, eye, radius, cull)) return true;
    if (care && !care.ready(n)) {
      care.missing(n, near);
      return false;
    }
    care?.used(n);
    if (n.depth === LEAF || near > ranges.range[n.depth + 1]!) {
      out.push({ node: n, quarters: 15 });
      return true;
    }
    let quarters = 0;
    for (let q = 0; q < 4; q++) if (!visit(childOf(n, q))) quarters |= 1 << q;
    if (quarters) out.push({ node: n, quarters });
    return true;
  };
  for (const r of roots()) visit(r);
  return out;
}

/**
 * A vertex of a node's grid as the graphics card will draw it (for the tests; phase 2's vertex shader does the same): its own point at its depth's
 * heights, or, as far as it has become its parent, the parent's surface there: its own point at the parent's heights where the parent has a vertex,
 * else the middle of the two of the parent's that bracket it, along the parent's edge or its main diagonal (the same whichever way the faces run).
 * `heightAt(depth, way)`: the land's height there, m over the sphere `radius`, as a node of that depth has it.
 */
export function vertexAt(n: Node, a: number, b: number, eye: V3, radius: number, hRef: number, ranges: { range: number[]; start: number[] }, heightAt: (depth: number, d: V3) => number): V3 {
  const d = wayAt(n, a, b);
  const own = scaled(d, radius + heightAt(n.depth, d));
  const k = n.depth === 0 ? 0 : morphOf(len(sub(scaled(d, radius + hRef), eye)), n.depth, ranges);
  if (k === 0) return own;
  const up = n.depth - 1;
  const point = (x: number, y: number): V3 => {
    const w = wayAt(n, x, y);
    return scaled(w, radius + heightAt(up, w));
  };
  let coarse: V3;
  if (a % 2 === 0 && b % 2 === 0) coarse = point(a, b);
  else {
    const [p, q] = a % 2 === 1 && b % 2 === 1 ? [point(a - 1, b - 1), point(a + 1, b + 1)] : a % 2 === 1 ? [point(a - 1, b), point(a + 1, b)] : [point(a, b - 1), point(a, b + 1)];
    coarse = scaled([p[0] + q[0], p[1] + q[1], p[2] + q[2]], 0.5);
  }
  return [own[0] + (coarse[0] - own[0]) * k, own[1] + (coarse[1] - own[1]) * k, own[2] + (coarse[2] - own[2]) * k];
}

/** The node of a depth a way is in (and where in it, 0 to GRID), its face's. */
export function nodeAt(d: V3, depth: number): { node: Node; a: number; b: number } {
  const [face, s, t] = wayFace(d);
  const N = across(depth);
  const [x, y] = [Math.min(N * GRID - 1e-9, s * N * GRID), Math.min(N * GRID - 1e-9, t * N * GRID)];
  const [i, j] = [Math.floor(x / GRID), Math.floor(y / GRID)];
  return { node: { face, depth, i, j }, a: x - i * GRID, b: y - j * GRID };
}

/** A map's bounds as numbers alone (MapBounds `parts`): its levels' lowest, highest and most mountainous, node by node. */
export type BoundsParts = { levels: { low: Float32Array; high: Float32Array; mount: Float32Array }[]; deepest: number; lowest: number; highest: number };
const BOUNDS = new WeakMap<GlobeMap, MapBounds>();
/** A map's bounds: as its worker worked them out (`keepBounds`), else made now, once a map. */
export function boundsOf(map: GlobeMap): MapBounds {
  let b = BOUNDS.get(map);
  if (!b) BOUNDS.set(map, (b = new MapBounds(map)));
  return b;
}
/** A map's bounds as its worker worked them out (mapClient.ts: docs/ONE_SYSTEM_PLAN.md phase 3), kept for it unless they already are. */
export const keepBounds = (map: GlobeMap, parts: BoundsParts): void => void (BOUNDS.has(map) || BOUNDS.set(map, new MapBounds(parts)));
/** Whether a map's bounds are there (made on the page, or kept from its worker). */
export const boundsHeld = (map: GlobeMap): boolean => BOUNDS.has(map);

/**
 * The land's lowest and highest over the map's first level, node by node down to a cell a node (depth 5: `across` 96), each with its neighbours' (the
 * map is read between its cells, and read aside by up to a cell: `aside`), m over its sea; deeper nodes take their ancestor's. What the relief adds
 * over the map (its finer levels, its rolling land, its hills, ranges and bumps) is `lift`'s: the culling's heights are these plus that.
 */
export class MapBounds {
  private readonly levels: BoundsParts['levels'];
  readonly deepest: number;
  readonly lowest: number;
  readonly highest: number;

  /** From its map, or from the numbers its map's worker worked out (`parts`). */
  constructor(map: GlobeMap | BoundsParts) {
    if ('deepest' in map) {
      [this.levels, this.deepest, this.lowest, this.highest] = [map.levels, map.deepest, map.lowest, map.highest];
      return;
    }
    this.levels = [];
    const S = map.size;
    if (S % ROOTS !== 0 || (S / ROOTS) & (S / ROOTS - 1)) throw new Error(`a map of ${S} cells a side is not ${ROOTS} times a power of two`);
    this.deepest = Math.log2(S / ROOTS);
    const cell = (f: number, i: number, j: number, c: number) => map.cells[((f * S + Math.min(S - 1, Math.max(0, j))) * S + Math.min(S - 1, Math.max(0, i))) * CHANNELS + c]!;
    // (The finest: each cell with the two round it every way, as far as its face goes: past its edges, the face's own edge cells, and the next face's
    // read by the way of each edge cell's neighbour.)
    const finest = { low: new Float32Array(6 * S * S), high: new Float32Array(6 * S * S), mount: new Float32Array(6 * S * S) };
    for (let f = 0; f < 6; f++)
      for (let j = 0; j < S; j++)
        for (let i = 0; i < S; i++) {
          let [lo, hi, mo] = [Infinity, -Infinity, 0];
          for (let dj = -2; dj <= 2; dj++)
            for (let di = -2; di <= 2; di++) {
              const [x, y] = [i + di, j + dj];
              const inside = x >= 0 && x < S && y >= 0 && y < S;
              const [g, gx, gy] = inside ? [f, x, y] : this.across(f, x, y, S);
              const h = cell(g, gx, gy, 0);
              [lo, hi, mo] = [Math.min(lo, h), Math.max(hi, h), Math.max(mo, cell(g, gx, gy, 3))];
            }
          const k = (f * S + j) * S + i;
          [finest.low[k], finest.high[k], finest.mount[k]] = [lo, hi, mo];
        }
    this.levels[this.deepest] = finest;
    for (let d = this.deepest - 1; d >= 0; d--) {
      const N = across(d);
      const below = this.levels[d + 1]!;
      const level = { low: new Float32Array(6 * N * N), high: new Float32Array(6 * N * N), mount: new Float32Array(6 * N * N) };
      for (let f = 0; f < 6; f++)
        for (let j = 0; j < N; j++)
          for (let i = 0; i < N; i++) {
            const k = (f * N + j) * N + i;
            const kids = [0, 1, 2, 3].map((q) => (f * 2 * N + 2 * j + (q >> 1)) * 2 * N + 2 * i + (q & 1));
            level.low[k] = Math.min(...kids.map((c) => below.low[c]!));
            level.high[k] = Math.max(...kids.map((c) => below.high[c]!));
            level.mount[k] = Math.max(...kids.map((c) => below.mount[c]!));
          }
      this.levels[d] = level;
    }
    this.lowest = Math.min(...this.levels[0]!.low);
    this.highest = Math.max(...this.levels[0]!.high);
  }

  /** Its numbers alone, to be sent (mapWorker.ts) and made again (`new MapBounds(parts)`). */
  parts(): BoundsParts {
    return { levels: this.levels, deepest: this.deepest, lowest: this.lowest, highest: this.highest };
  }

  /** A cell past a face's edge (x or y outside 0 to S - 1): the cell of the face it is on, by the way to its middle. */
  private across(f: number, x: number, y: number, S: number): [number, number, number] {
    const [g, s, t] = wayFace(faceWay(f, (x + 0.5) / S, (y + 0.5) / S));
    return [g, Math.min(S - 1, Math.floor(s * S)), Math.min(S - 1, Math.floor(t * S))];
  }

  /** The map's lowest and highest under a node (m over its sea), and how mountainous it is there at most (its map's fourth channel). */
  of(n: Node): { low: number; high: number; mount: number } {
    const d = Math.min(n.depth, this.deepest);
    const shift = n.depth - d;
    const [i, j] = [n.i >> shift, n.j >> shift];
    const N = across(d);
    const k = (n.face * N + j) * N + i;
    const l = this.levels[d]!;
    return { low: l.low[k]!, high: l.high[k]!, mount: l.mount[k]! };
  }
}
