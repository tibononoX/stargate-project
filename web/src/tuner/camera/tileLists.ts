// A finer level's tile made on the graphics card (glTiles.ts, tileGlsl.ts; the owner's request, 2026-12-09: "Port to the graphics card now"): what the
// processor still makes of it, once a tile, packed for the card: the short lists its cells are worked out from (globeMap.ts tileSetup: the very ones the
// processor's own loop reads). Its rivers' pieces round each first level's cell its cells may be in, its streams' round each finer cell (valleys.ts:
// their trees are followed here, one cell after the other; the card only measures each of its cells against them), its volcanoes, its mouths and fans
// laid out (shapes.ts). Four numbers a texel, as the card's texture has them. Pure.
import { faceWay, TILE, TILE_SIDE, tileSetup, type GlobeMap, type MapPlan, type TileKey, type TileSetup, type V3 } from './globeMap.ts';
import { DISTRICT_SCALES, LAKE_HOLDS, type Laid } from './shapes.ts';
import { sideAt, spotAt, streamsNear, TRIBUTARIES, type Piece } from './valleys.ts';
import { KINDS, type Volcano } from './volcanoes.ts';

/** Texels a piece of a river, a volcano, a mouth or a fan takes. */
export const PIECE_TEXELS = 4;
export const VOLCANO_TEXELS = 3;
export const LAID_TEXELS = 6;
/** Its kinds as the card has them: a fan, then each mouth's. */
export const LAID_KINDS = ['fan', 'wave', 'river', 'tide', 'estuary'] as const;
/** How many rectangles of cells each level's lists are looked up in, at most: its own face's, and those of the faces a tile at its face's edge reaches. */
export const RECTS = 3;
/** Its rivers' levels: the first level's rivers, then each level of streams. */
export const RIVER_LEVELS = 1 + TRIBUTARIES;

/** A rectangle of a level's cells on a face (from (i0, j0), w by h), and where its cells' entries begin among the texels: each (where its list begins, how many pieces). */
export type Rect = { face: number; i0: number; j0: number; w: number; h: number; at: number };
/** A tile's lists: its texels; each river level's rectangles; where its volcanoes, its fans and its mouths begin and how many. */
export type TileLists = { texels: Float32Array; used: number; rects: Rect[][]; volcanoes: [at: number, count: number]; fans: [at: number, count: number]; mouths: [at: number, count: number]; setup: TileSetup };

class Texels {
  data = new Float32Array(4 * 4096);
  used = 0;
  /** Room for so many texels more: where they begin. */
  take(count: number): number {
    const at = this.used;
    this.used += count;
    if (this.used * 4 > this.data.length) {
      const bigger = new Float32Array(Math.max(this.data.length * 2, this.used * 4));
      bigger.set(this.data);
      this.data = bigger;
    }
    return at;
  }
  set(at: number, a: number, b: number, c: number, d: number) {
    const o = at * 4;
    [this.data[o], this.data[o + 1], this.data[o + 2], this.data[o + 3]] = [a, b, c, d];
  }
}

/** A face's cells' mean side over its narrowest, at its corners (π/2 over 2√2/3). */
const NARROW = 1.67;
function putPieces(t: Texels, pieces: readonly Piece[]): number {
  const at = t.take(pieces.length * PIECE_TEXELS);
  pieces.forEach((k, n) => {
    const o = at + n * PIECE_TEXELS;
    t.set(o, k.a[0], k.a[1], k.a[2], k.bedA);
    t.set(o + 1, k.b[0], k.b[1], k.b[2], k.bedB);
    t.set(o + 2, k.side, k.floor, k.reach, k.wide);
    // (One that begins there: 16 more; that ends there: 32; whose meanders show: 64, their wavelength by its width, valleys.ts MEANDER; then its river's number; by which side it comes into another; how much of its width it begins with, in 31 steps. That other.)
    t.set(o + 3, k.pattern + (k.head ? 16 : 0) + (k.last ? 32 : 0) + (k.wave > 0 ? 64 : 0) + 128 * k.stem + (k.joins > 0 ? 262_144 : 0) + 524_288 * Math.round(31 * (k.head ? (k.fed ?? 0) : 0)), k.phase, k.into, k.step);
  });
  return at;
}
function putVolcanoes(t: Texels, list: readonly Volcano[]): [number, number] {
  const at = t.take(list.length * VOLCANO_TEXELS);
  list.forEach((v, n) => {
    const o = at + n * VOLCANO_TEXELS;
    t.set(o, v.at[0], v.at[1], v.at[2], v.wide);
    t.set(o + 1, v.high, KINDS.indexOf(v.kind), v.state === 'extinct' ? 1 : 0, v.crater);
    t.set(o + 2, v.deep, 0, 0, 0);
  });
  return [at, list.length];
}
function putLaid(t: Texels, list: readonly Laid[]): [number, number] {
  const at = t.take(list.length * LAID_TEXELS);
  list.forEach((l, n) => {
    const o = at + n * LAID_TEXELS;
    const f = l.fingers;
    t.set(o, l.at[0], l.at[1], l.at[2], LAID_KINDS.indexOf(l.kind));
    t.set(o + 1, l.way[0], l.way[1], l.way[2], l.radius);
    t.set(o + 2, l.across[0], l.across[1], l.across[2], l.bed);
    t.set(o + 3, l.slope, l.dry ? 1 : 0, l.wide, l.cell);
    t.set(o + 4, f.length, f[0] ?? 0, f[1] ?? 0, f[2] ?? 0);
    t.set(o + 5, f[3] ?? 0, f[4] ?? 0, 0, 0);
  });
  return [at, list.length];
}

/** The lists of a tile (`setup`: its own, if already made). */
export function tileLists(plan: MapPlan, base: GlobeMap, key: TileKey, setup: TileSetup = tileSetup(plan, base, key)): TileLists {
  const { G, cutter, volcanoes, fans, mouths, twigs, streams, piecesOf } = setup;
  const t = new Texels();
  const levels = Math.min(TRIBUTARIES, key.level - 1);
  // Which cells of each river level its own cells may be in, once wandered aside (valleys.ts Cutter.warp), by face: a rectangle each, one cell more all
  // round (the card's numbers are not the processor's to the last bit: a cell at a rectangle's very edge may be read as the next).
  const boxes: Map<number, [number, number, number, number]>[] = Array.from({ length: RIVER_LEVELS }, () => new Map());
  const grow = (level: number, face: number, i: number, j: number) => {
    const b = boxes[level]!.get(face);
    if (!b) boxes[level]!.set(face, [i, j, i, j]);
    else [b[0], b[1], b[2], b[3]] = [Math.min(b[0], i), Math.min(b[1], j), Math.max(b[2], i), Math.max(b[3], j)];
  };
  // (A tile within its face: its edge's cells alone, what they reach bounds what its inner cells reach. One at its face's edge: all of them, those
  // wandered across it too.)
  const T = G / TILE;
  const inner = key.i > 0 && key.j > 0 && key.i < T - 1 && key.j < T - 1;
  for (let b = 0; b < TILE_SIDE; b++)
    for (let a = 0; a < TILE_SIDE; a += inner && b > 0 && b < TILE_SIDE - 1 ? TILE_SIDE - 1 : 1) {
      const wd = cutter.warp(faceWay(key.face, (key.i * TILE - 1 + a + 0.5) / G, (key.j * TILE - 1 + b + 0.5) / G));
      for (let l = 0; l <= levels; l++) {
        const p = spotAt(cutter, l, wd);
        grow(l, p.face, p.i, p.j);
      }
    }
  // (And those a lake district's lake's middle may be in, off its edge: its level is its ground's there, shapes.ts districtLake. A face's cells are as narrow
  // as 0.6 of their mean at its corners: `NARROW`.)
  const ponds = plan.shapes.lakeShare.some((v) => v > 0) ? NARROW * 0.3 * DISTRICT_SCALES[0] * (1.3 + LAKE_HOLDS[0]) + NARROW * LAKE_HOLDS[1] * setup.box : 0;
  const rects: Rect[][] = [];
  for (let l = 0; l < RIVER_LEVELS; l++) {
    const side = sideAt(cutter, l);
    const more = 1 + Math.ceil((ponds * side) / setup.faceSide);
    // (The most of a face first: a tile at a cube's corner reaches three faces, never more.)
    const found = [...boxes[l]!].map(([face, b]) => ({ face, i0: Math.max(0, b[0] - more), j0: Math.max(0, b[1] - more), i1: Math.min(side - 1, b[2] + more), j1: Math.min(side - 1, b[3] + more) }));
    found.sort((x, y) => (y.i1 - y.i0 + 1) * (y.j1 - y.j0 + 1) - (x.i1 - x.i0 + 1) * (x.j1 - x.j0 + 1));
    rects.push(
      found.slice(0, RECTS).map((r) => {
        const [w, h] = [r.i1 - r.i0 + 1, r.j1 - r.j0 + 1];
        const at = t.take(w * h);
        for (let j = 0; j < h; j++)
          for (let i = 0; i < w; i++) {
            const pieces = l === 0 ? piecesOf((r.face * side + r.j0 + j) * side + r.i0 + i) : streamsNear(cutter, l, faceWay(r.face, (r.i0 + i + 0.5) / side, (r.j0 + j + 0.5) / side), twigs, streams[l - 1]!);
            t.set(at + j * w + i, pieces.length ? putPieces(t, pieces) : 0, pieces.length, 0, 0);
          }
        return { face: r.face, i0: r.i0, j0: r.j0, w, h, at };
      }),
    );
  }
  const [v, f, m] = [putVolcanoes(t, volcanoes), putLaid(t, fans), putLaid(t, mouths)];
  return { texels: t.data, used: t.used, rects, volcanoes: v, fans: f, mouths: m, setup };
}

/** (For tests and the comparison: a way's cell of a river level, as the lists look it up.) */
export const levelCell = (lists: TileLists, level: number, d: V3) => spotAt(lists.setup.cutter, level, d);
