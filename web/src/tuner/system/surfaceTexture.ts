// A planet's ground as one texture (the owner's requests, 2026-12-09: "the visual we'll slap onto planets in space, before the actual LOD kicks in with
// elevation"; then "render the planet's highest LOD on initial load, then regenerate it on Apply. Once we have the best LOD we can extrapolate the
// smallest ones"): a cube of `SIDE` texels a face, each its ground's colour (surface.ts) from its map's finer level `LEVEL` everywhere (globeMap.ts
// tileOf: every one of its tiles, so that where its finer levels take over nothing jumps; a finer one everywhere would be 16 times more each), read
// aside as the 3D world reads them; its edges as wide as a texel, by how fast what makes them changes from one texel to the next; then each smaller copy
// of it (its mips) from the one before, four texels in one, in linear light: what is shown further off. Made apart from the page (surfaceWorker.ts,
// surfaceBake.ts). Pure.
import { aside, CHANNELS, cellAround, faceWay, levelSize, TILE, TILE_SIDE, wayFace, WET, type TileKey, type V3 } from '../camera/globeMap.ts';
import { KEPT } from './season.ts';
import { F, FIELDS, fieldsAt, paint, type C3, type Palette, type Widths } from './surface.ts';

/** Its texels a face's side (on an Earth some 10 km); the finer level read everywhere (cells of some 26 km on an Earth); its smallest copy's side. */
export const SIDE = 1024;
export const LEVEL = 1;
export const SMALLEST = 8;

/** How big a texel of a face of `side` is at (a, b) on it (each -1 to 1), radians: a cube's texels shrink towards its corners. */
export function texelOf(side: number, a: number, b: number): number {
  return ((2 / side) * ((1 + a * a) * (1 + b * b)) ** 0.25) / (1 + a * a + b * b);
}

/** A finer level's numbers over the faces it has tiles on: its land and its water, one more cell all round each face (its tiles' own borders, the next faces'). */
export class FaceGrids {
  readonly G: number;
  private readonly T: number;
  private readonly land: (Float32Array | null)[] = new Array(6).fill(null);
  private readonly water: (Float32Array | null)[] = new Array(6).fill(null);
  private readonly held: (Uint8Array | null)[] = new Array(6).fill(null);

  constructor(level: number) {
    this.G = levelSize(level);
    this.T = this.G / TILE;
  }
  add(key: TileKey, data: Float32Array, water: Float32Array): void {
    const W = this.G + 2;
    const land = (this.land[key.face] ??= new Float32Array(W * W * CHANNELS));
    const wet = (this.water[key.face] ??= new Float32Array(W * W * WET));
    (this.held[key.face] ??= new Uint8Array(this.T * this.T))[key.j * this.T + key.i] = 1;
    // (A tile's cells one more all round: the cell (a, b) of tile (i, j) is the face's (i TILE - 1 + a, j TILE - 1 + b), one more for its border.)
    for (let b = 0; b < TILE_SIDE; b++) {
      const [from, to] = [b * TILE_SIDE, (key.j * TILE + b) * W + key.i * TILE];
      land.set(data.subarray(from * CHANNELS, (from + TILE_SIDE) * CHANNELS), to * CHANNELS);
      wet.set(water.subarray(from * WET, (from + TILE_SIDE) * WET), to * WET);
    }
  }
  /** Whether a tile has come. */
  holds(key: TileKey): boolean {
    return this.held[key.face]?.[key.j * this.T + key.i] === 1;
  }
  /** Whether the tile of the cell the way q is in has come. */
  has(q: V3): boolean {
    const [face, s, t] = wayFace(q);
    const held = this.held[face];
    if (!held) return false;
    const tile = (v: number) => Math.min(this.T - 1, Math.max(0, Math.floor((v * this.G) / TILE)));
    return held[tile(t) * this.T + tile(s)] === 1;
  }
  /** Its land and its water the way q, between its cells: false where their tile has not come. */
  read(q: V3, m: Float32Array, w: Float32Array): boolean {
    if (!this.has(q)) return false;
    const [face, s, t] = wayFace(q);
    const [land, wet] = [this.land[face]!, this.water[face]!];
    const G = this.G;
    const W = G + 2;
    // (The cell i's middle is at (i + 0.5) / G: one further in, past its border.)
    const [x, y] = [s * G + 0.5, t * G + 0.5];
    const [i, j] = [Math.min(G, Math.max(0, Math.floor(x))), Math.min(G, Math.max(0, Math.floor(y)))];
    const [u, v] = [Math.min(1, Math.max(0, x - i)), Math.min(1, Math.max(0, y - j))];
    const [a, b, c, e] = [j * W + i, j * W + i + 1, (j + 1) * W + i, (j + 1) * W + i + 1];
    for (let n = 0; n < CHANNELS; n++) m[n] = (land[a * CHANNELS + n]! * (1 - u) + land[b * CHANNELS + n]! * u) * (1 - v) + (land[c * CHANNELS + n]! * (1 - u) + land[e * CHANNELS + n]! * u) * v;
    for (let n = 0; n < WET; n++) w[n] = (wet[a * WET + n]! * (1 - u) + wet[b * WET + n]! * u) * (1 - v) + (wet[c * WET + n]! * (1 - u) + wet[e * WET + n]! * u) * v;
    return true;
  }
}

/** The tiles of a level a face needs: its own, its edges' first, then those along the edges of each face next to it (its map is read aside, a few cells across them). */
export function tilesFor(face: number, level: number): { own: TileKey[]; others: TileKey[] } {
  const T = levelSize(level) / TILE;
  const own: TileKey[] = [];
  // (Its edges' first: the faces next to it wait for them.)
  for (let j = 0; j < T; j++) for (let i = 0; i < T; i++) if (i === 0 || j === 0 || i === T - 1 || j === T - 1) own.push({ level, face, i, j });
  for (let j = 1; j < T - 1; j++) for (let i = 1; i < T - 1; i++) own.push({ level, face, i, j });
  const others: TileKey[] = [];
  for (let g = 0; g < 6; g++) {
    if (g === face) continue;
    // (Which of its edges is next to this face: a step past each edge's middle lands on the face across it.)
    for (const [s, t, side] of [[-0.01, 0.5, 'left'], [1.01, 0.5, 'right'], [0.5, -0.01, 'top'], [0.5, 1.01, 'bottom']] as const) {
      if (wayFace(faceWay(g, s, t))[0] !== face) continue;
      for (let n = 0; n < T; n++) others.push({ level, face: g, i: side === 'left' ? 0 : side === 'right' ? T - 1 : n, j: side === 'top' ? 0 : side === 'bottom' ? T - 1 : n });
    }
  }
  return { own, others };
}

/**
 * A face's texels (RGBA), each its ground's colour (surface.ts) from `read` (its land and its water the way q, the map's, read aside) and `climate`
 * (the way d), its edges as wide as a texel. Row by row, three rows of what it is kept: each texel's edges by the four next to it. `year`: what its
 * seasons are made from, filled with it (season.ts `KEPT`).
 */
type Numbers = Float32Array<ArrayBuffer>;
export function bakeFace(
  face: number,
  side: number,
  p: Palette,
  read: (q: V3, m: Numbers, w: Numbers) => void,
  climate: (d: V3, k: Numbers) => void,
  year: YearTexels | null = null,
  heights: Float32Array | null = null,
): Uint8ClampedArray {
  const W = side + 2;
  const rows = [0, 1, 2].map(() => new Float32Array(W * FIELDS));
  const [m, w, k] = [new Float32Array(CHANNELS), new Float32Array(WET), new Float32Array(CHANNELS)];
  const out = new Uint8ClampedArray(side * side * 4);
  const radiusKm = p.radius / 1000;
  const pxOf = (i: number, j: number) => p.radius * texelOf(side, (2 * (i + 0.5)) / side - 1, (2 * (j + 0.5)) / side - 1);
  // What each texel is, one more all round (past its face's edges, the next face's ground: what its edges there are told by).
  const fill = (row: Float32Array, j: number) => {
    for (let i = -1; i <= side; i++) {
      const d = faceWay(face, (i + 0.5) / side, (j + 0.5) / side);
      read(aside(d, radiusKm), m, w);
      climate(d, k);
      fieldsAt(d, m, w, k, pxOf(i, j), p, row, (i + 1) * FIELDS);
    }
  };
  const widths: Widths = { sea: 0, lake: 0, steep: 0, summer: 0 };
  const c: C3 = [0, 0, 0];
  const kept = year ? new Float32Array(KEPT) : null;
  for (let r = 0; r <= side + 1; r++) {
    fill(rows[r % 3]!, r - 1);
    if (r < 2) continue;
    // The row before: its texels' colours, their edges as wide as how fast what makes them changes to the texels round them.
    const [above, here, below] = [rows[(r - 2) % 3]!, rows[(r - 1) % 3]!, rows[r % 3]!];
    const j = r - 2;
    for (let i = 0; i < side; i++) {
      const o = (i + 1) * FIELDS;
      const [l, rt] = [o - FIELDS, o + FIELDS];
      const [hx, hy] = [here[rt + F.high]! - here[l + F.high]!, below[o + F.high]! - above[o + F.high]!];
      const [nx, ny] = [here[rt + F.ny]! - here[l + F.ny]!, below[o + F.ny]! - above[o + F.ny]!];
      widths.sea = 0.25 * Math.hypot(hx, hy);
      widths.lake = 0.25 * Math.hypot(here[rt + F.mx]! - here[l + F.mx]!, below[o + F.mx]! - above[o + F.mx]!);
      widths.steep = 0.25 * Math.hypot(0.00012 * hx - nx, 0.00012 * hy - ny);
      widths.summer = 0.25 * Math.hypot(here[rt + F.summer]! - here[l + F.summer]!, below[o + F.summer]! - above[o + F.summer]!);
      paint(here, o, pxOf(i, j), p, c, widths, kept);
      const at = (j * side + i) * 4;
      for (let n = 0; n < 3; n++) out[at + n] = Math.round(255 * Math.min(1, Math.max(0, c[n]!)));
      out[at + 3] = 255;
      // (Each texel's height over its sea, m, when asked: Play in 3D's sky lights a near planet's relief by it, camera/maps/groundWorker.ts.)
      if (heights) heights[j * side + i] = here[o + F.high]!;
      if (!year) continue;
      year.chill[j * side + i] = kept![0]!;
      for (let n = 0; n < 4; n++) year.plants[at + n] = Math.round(255 * kept![1 + n]!);
    }
  }
  return out;
}

/** What a face's seasons are made from, a texel (season.ts `KEPT`): how warm its year is there as its snow has it, °C; how much of it each of its four
 * changing plants covers (0 to 255). */
export type YearTexels = { chill: Float32Array<ArrayBuffer>; plants: Uint8ClampedArray<ArrayBuffer> };
export const yearTexels = (side: number): YearTexels => ({ chill: new Float32Array(side * side), plants: new Uint8ClampedArray(side * side * 4) });
/** It and each smaller copy of it, four texels' mean in one, as `mipsOf`'s. */
export function yearMips(face: YearTexels, side: number): YearTexels[] {
  const out = [face];
  for (let n = side; n > SMALLEST; n >>= 1) {
    const a = out[out.length - 1]!;
    const h = n >> 1;
    const b = yearTexels(h);
    for (let j = 0; j < h; j++)
      for (let i = 0; i < h; i++) {
        const [p0, p1, o] = [2 * j * n + 2 * i, (2 * j + 1) * n + 2 * i, j * h + i];
        b.chill[o] = (a.chill[p0]! + a.chill[p0 + 1]! + a.chill[p1]! + a.chill[p1 + 1]!) / 4;
        for (let c = 0; c < 4; c++) b.plants[o * 4 + c] = (a.plants[p0 * 4 + c]! + a.plants[p0 * 4 + 4 + c]! + a.plants[p1 * 4 + c]! + a.plants[p1 * 4 + 4 + c]!) / 4;
      }
    out.push(b);
  }
  return out;
}

/** Linear light from a byte (as sRGB), and back. */
const LINEAR = Float32Array.from({ length: 256 }, (_, v) => (v / 255) ** 2.2);
const byteOf = (l: number) => Math.round(255 * Math.min(1, Math.max(0, l)) ** (1 / 2.2));

/** A face and each smaller copy of it, down to `SMALLEST` texels a side: four texels in one, in linear light. */
export function mipsOf(face: Uint8ClampedArray, side: number): Uint8ClampedArray[] {
  const out = [face];
  for (let n = side; n > SMALLEST; n >>= 1) {
    const a = out[out.length - 1]!;
    const h = n >> 1;
    const b = new Uint8ClampedArray(h * h * 4);
    for (let j = 0; j < h; j++)
      for (let i = 0; i < h; i++) {
        const [p0, p1] = [(2 * j * n + 2 * i) * 4, ((2 * j + 1) * n + 2 * i) * 4];
        const o = (j * h + i) * 4;
        for (let c = 0; c < 3; c++) b[o + c] = byteOf((LINEAR[a[p0 + c]!]! + LINEAR[a[p0 + 4 + c]!]! + LINEAR[a[p1 + c]!]! + LINEAR[a[p1 + 4 + c]!]!) / 4);
        // (What the face holds there besides its colour, as the colours, the four texels' mean: none but 255 on a surface's own.)
        b[o + 3] = Math.round((a[p0 + 3]! + a[p0 + 7]! + a[p1 + 3]! + a[p1 + 7]!) / 4);
      }
    out.push(b);
  }
  return out;
}

/** A planet's baked ground: each face's texels and their smaller copies, as they come. */
export class Baked {
  readonly faces: (Uint8ClampedArray[] | null)[] = new Array(6).fill(null);
  /** What each one's seasons are made from, and its smaller copies. */
  readonly years: (YearTexels[] | null)[] = new Array(6).fill(null);
  private readonly acc = new Float32Array(3);
  private readonly two = new Float32Array(3);

  constructor(
    readonly side = SIDE,
    readonly level = LEVEL,
  ) {}
  /** How many of its faces have come. */
  get count(): number {
    return this.faces.filter(Boolean).length;
  }
  /** Whether the face the way d is on has come. */
  has(d: V3): boolean {
    return this.faces[wayFace(d)[0]] !== null;
  }
  /** How big its finest texels are the way d, radians. */
  texelAt(d: V3): number {
    const [, s, t] = wayFace(d);
    return texelOf(this.side, 2 * s - 1, 2 * t - 1);
  }
  /**
   * Its colour the way d (0 to 255 into `out` at `o`), seen over `seen` radians: between its texels, and between its two copies nearest a texel a
   * pixel; across a face's edge, the next face's. False where its face has not come.
   */
  sample(d: V3, out: Uint8ClampedArray, o: number, seen: number): boolean {
    const [face, s, t] = wayFace(d);
    const mips = this.faces[face];
    if (!mips) return false;
    const level = Math.min(mips.length - 1, Math.max(0, Math.log2(seen / texelOf(this.side, 2 * s - 1, 2 * t - 1))));
    const l0 = Math.floor(level);
    this.bilinear(face, l0, s, t, this.acc);
    const f = level - l0;
    if (f > 0 && l0 + 1 < mips.length) {
      this.bilinear(face, l0 + 1, s, t, this.two);
      for (let c = 0; c < 3; c++) this.acc[c] = this.acc[c]! + (this.two[c]! - this.acc[c]!) * f;
    }
    for (let c = 0; c < 3; c++) out[o + c] = this.acc[c]!;
    return true;
  }
  /** What its season is made from the way d (season.ts `KEPT`), into `out`, seen over `seen` radians (its nearest copy's texels): how much its warmth
   * changes from one of them to the next there, °C. */
  yearAt(d: V3, seen: number, out: Float32Array): number {
    out.fill(0);
    const [face, s, t] = wayFace(d);
    const mips = this.years[face];
    if (!mips) return 0;
    const level = Math.round(Math.min(mips.length - 1, Math.max(0, Math.log2(seen / texelOf(this.side, 2 * s - 1, 2 * t - 1)))));
    let [least, most] = [Infinity, -Infinity];
    this.texelsRound(face, level, s, t, (g, at, k) => {
      const { chill, plants } = (this.years[g] ?? mips)[level]!;
      [least, most] = [Math.min(least, chill[at]!), Math.max(most, chill[at]!)];
      out[0] = out[0]! + chill[at]! * k;
      for (let c = 0; c < 4; c++) out[1 + c] = out[1 + c]! + (plants[at * 4 + c]! / 255) * k;
    });
    return most - least;
  }
  private bilinear(face: number, level: number, s: number, t: number, out: Float32Array) {
    out.fill(0);
    this.texelsRound(face, level, s, t, (g, at, k) => {
      const texels = this.faces[g]![level]!;
      for (let c = 0; c < 3; c++) out[c] = out[c]! + texels[at * 4 + c]! * k;
    });
  }
  /** The four texels of a copy round a place of a face: each one's face and number there, its share. */
  private texelsRound(face: number, level: number, s: number, t: number, each: (face: number, at: number, share: number) => void) {
    const N = this.side >> level;
    const [x, y] = [s * N - 0.5, t * N - 0.5];
    const [i, j] = [Math.floor(x), Math.floor(y)];
    const [u, v] = [x - i, y - j];
    for (let n = 0; n < 4; n++) {
      const [ii, jj] = [i + (n & 1), j + (n >> 1)];
      const k = (n & 1 ? u : 1 - u) * (n >> 1 ? v : 1 - v);
      if (k === 0) continue;
      // (Across its face's edge, the next face's texel; this face's nearest where that face has not come.)
      let [g, at] = [face, 0];
      if (ii >= 0 && jj >= 0 && ii < N && jj < N) at = jj * N + ii;
      else {
        const cell = cellAround(face, ii, jj, N);
        g = Math.floor(cell / (N * N));
        at = cell - g * N * N;
        if (!this.faces[g]) [g, at] = [face, Math.min(N - 1, Math.max(0, jj)) * N + Math.min(N - 1, Math.max(0, ii))];
      }
      each(g, at, k);
    }
  }
}
