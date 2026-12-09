// The planet's map at every level of detail (the owner's request, 2026-12-09: "can we get higher resolutions, aka LOD levels? The current one would be one of
// the low LODs"): its first level for the whole of it (globeMap.ts), and round where one is, its finer levels, tile by tile (`tileOf`, made in a worker:
// mapWorker.ts), each blended over the last within its reach. A tile's numbers are the same whichever tiles are there: the land under one's feet never
// changes once made. The shaders read them by the same rule (globeGlsl.ts mapAt), from the same tiles (glSky360.ts): one land. Pure.
import { CHANNELS, LEVELS, TILE, TILE_SIDE, cellKm, levelSize, mapAt, tileId, wayFace, type GlobeMap, type TileKey, type V3 } from './globeMap.ts';

/** How far round its focus a level reaches, in its cells: all of it within some half of that, none past most of it. */
export const REACH = 40;
export const FULL = 0.55;
export const NONE = 0.85;
/** How many tiles the graphics card holds at once. */
export const SLOTS = 48;
/** A tile fades in over so long, ms. */
export const FADE = 600;
/** Seen from so many times a level's reach over the ground, it is gone into the coarser one (its cells smaller than a pixel by then). */
export const SEEN = [3, 6] as const;

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const unit = (v: V3): V3 => {
  const n = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / n, v[1] / n, v[2] / n];
};

/** A tile held: its key, its numbers, its slot on the graphics card, when it came, how far faded in, when it was last wanted. */
/** A tile held: its land, its water as the graphics card draws it (globeMap.ts tileOf; none: dry), its slot, since when, how far faded in, last asked. */
export type LodTile = { key: TileKey; data: Float32Array; water: Float32Array | null; slot: number; since: number; fade: number; asked: number };
type Held = LodTile;

/** The levels' reach round the focus, in radii of the planet (1 to LEVELS): so many of their cells. */
export const reachOf = (radiusKm: number, cells = REACH) => Array.from({ length: LEVELS }, (_, l) => (cells * cellKm(l + 1, radiusKm)) / radiusKm);

export class Lod {
  readonly base: GlobeMap;
  readonly reach: number[];
  /** Where it is finest, as its map has it; how high the eye is over the ground there, m. */
  focus: V3 = [0, 1, 0];
  high = 0;
  /** Each level's weight, as seen from so high (1 to LEVELS). */
  readonly seen: number[] = new Array(LEVELS).fill(1);
  /** Each slot's tile and how far faded in, for the graphics card. */
  readonly slots: (Held | null)[];
  readonly fades: Float32Array;
  /** Changed each time a tile has come in whole or gone: what was worked out from it may be made again. */
  version = 0;
  private held = new Map<number, Held>();
  private asked: TileKey[] = [];
  private askedAt: (V3 | null)[] = new Array(LEVELS).fill(null);
  private beat = 0;
  /** Asked for the tiles it needs, the most needed first. */
  onWant: ((keys: TileKey[]) => void) | null = null;

  /** Without its finer levels (`levels` false): the first alone, to compare. */
  readonly levels: boolean;
  /** `reach`: how far each level reaches, in its cells; `slots`: how many tiles it holds (the graphics card's: `SLOTS`). */
  constructor(base: GlobeMap, levels = true, { reach = REACH, slots = SLOTS }: { reach?: number; slots?: number } = {}) {
    this.base = base;
    this.reach = reachOf(base.radiusKm, reach);
    this.levels = levels;
    this.slots = new Array(slots).fill(null);
    this.fades = new Float32Array(slots);
    if (!levels) this.seen.fill(0);
  }

  /** Its focus moved there (a way of the map), the eye so high: the tiles it then needs asked for. */
  follow(focus: V3, high: number, now: number): void {
    this.focus = focus;
    this.high = high;
    if (!this.levels) return;
    // (A level that comes into sight, or goes, changes what is wanted.)
    let moved = false;
    for (let l = 0; l < LEVELS; l++) {
      const seen = 1 - smooth(SEEN[0] * this.reach[l]!, SEEN[1] * this.reach[l]!, high / (this.base.radiusKm * 1000));
      if (seen > 0 !== this.seen[l]! > 0) moved = true;
      this.seen[l] = seen;
    }
    for (let l = 0; l < LEVELS; l++) {
      const was = this.askedAt[l];
      if (!was || Math.hypot(focus[0] - was[0], focus[1] - was[1], focus[2] - was[2]) > this.reach[l]! / 10) moved = true;
    }
    if (moved) {
      this.askedAt.fill(focus);
      this.asked = this.wanted();
      this.onWant?.(this.asked.filter((k) => !this.held.has(tileId(k))));
      // (What is no longer wanted is let go once there are too many.)
      const keep = new Set(this.asked.map(tileId));
      for (const [id, h] of this.held) h.asked = keep.has(id) ? now : h.asked;
    }
    this.tick(now);
  }

  /** How far each tile has faded in, now. */
  tick(now: number): void {
    this.beat = now;
    for (const h of this.held.values()) {
      const fade = Math.min(1, (now - h.since) / FADE);
      if (fade >= 1 && h.fade < 1) this.version++;
      h.fade = fade;
      this.fades[h.slot] = fade;
    }
  }

  /** The tiles that touch each level's reach round the focus, the finest and nearest first; none of a level seen from too high. */
  wanted(): TileKey[] {
    const out: TileKey[] = [];
    const seen = new Set<number>();
    const f = this.focus;
    const side: V3 = Math.abs(f[1]) < 0.9 ? unit([f[2], 0, -f[0]]) : [1, 0, 0];
    const other: V3 = [f[1] * side[2] - f[2] * side[1], f[2] * side[0] - f[0] * side[2], f[0] * side[1] - f[1] * side[0]];
    for (let l = LEVELS; l >= 1; l--) {
      if (this.seen[l - 1]! <= 0) continue;
      const r = this.reach[l - 1]!;
      for (const [k, rings] of [[0, 1], [0.5, 8], [1, 16]] as const)
        for (let n = 0; n < rings; n++) {
          const a = (n / rings) * 2 * Math.PI;
          const d = unit([f[0] + (side[0] * Math.cos(a) + other[0] * Math.sin(a)) * r * k, f[1] + (side[1] * Math.cos(a) + other[1] * Math.sin(a)) * r * k, f[2] + (side[2] * Math.cos(a) + other[2] * Math.sin(a)) * r * k]);
          const key = this.keyAt(l, d);
          const id = tileId(key);
          if (seen.has(id)) continue;
          seen.add(id);
          out.push(key);
        }
    }
    return out;
  }

  /** Which tile of a level the way q is in, and where in it (its own cells, from its first, the one more all round). */
  keyAt(level: number, q: V3): TileKey & { x: number; y: number } {
    const [face, s, t] = wayFace(q);
    const G = levelSize(level);
    const [x, y] = [Math.min(G - 1, Math.max(0, s * G - 0.5)), Math.min(G - 1, Math.max(0, t * G - 0.5))];
    const [i, j] = [Math.min(G / TILE - 1, Math.floor(x / TILE)), Math.min(G / TILE - 1, Math.floor(y / TILE))];
    return { level, face, i, j, x: x - i * TILE + 1, y: y - j * TILE + 1 };
  }

  /** A tile made: kept, in a slot of its own (the one least wanted of late given up for it, if they are all taken). False: not wanted any more. */
  add(key: TileKey, data: Float32Array, now: number, water: Float32Array | null = null): boolean {
    const id = tileId(key);
    if (this.held.has(id)) return false;
    let slot = this.slots.indexOf(null);
    if (slot < 0) {
      const oldest = [...this.held.values()].sort((a, b) => a.asked - b.asked)[0]!;
      if (oldest.asked >= now - 1) return false;
      this.drop(oldest);
      slot = oldest.slot;
    }
    const h: Held = { key, data, water, slot, since: now, fade: 0, asked: now };
    this.held.set(id, h);
    this.slots[slot] = h;
    this.fades[slot] = 0;
    return true;
  }
  private drop(h: Held) {
    this.held.delete(tileId(h.key));
    this.slots[h.slot] = null;
    this.fades[h.slot] = 0;
    this.version++;
  }

  /** How much a level counts the way q (1 to LEVELS), but for its tile being there. */
  weight(level: number, q: V3): number {
    const f = this.focus;
    const off = Math.hypot(q[0] - f[0], q[1] - f[1], q[2] - f[2]);
    const r = this.reach[level - 1]!;
    return (1 - smooth(FULL * r, NONE * r, off)) * this.seen[level - 1]!;
  }

  /** The map's numbers the way q (as its map has it: read aside already), each finer level over the last. */
  at(q: V3, out = new Float32Array(CHANNELS)): Float32Array {
    mapAt(this.base.cells, this.base.size, q, out);
    for (let l = 1; l <= LEVELS; l++) {
      const w = this.weight(l, q);
      if (w <= 0) break;
      const key = this.keyAt(l, q);
      const h = this.held.get(tileId(key));
      if (!h || h.fade <= 0) continue;
      const k = w * h.fade;
      const [i, j] = [Math.min(TILE, Math.floor(key.x)), Math.min(TILE, Math.floor(key.y))];
      const [u, v] = [key.x - i, key.y - j];
      const a = (j * TILE_SIDE + i) * CHANNELS;
      const b = a + CHANNELS;
      const c = a + TILE_SIDE * CHANNELS;
      const e = c + CHANNELS;
      const t = h.data;
      for (let n = 0; n < CHANNELS; n++) {
        const here = (t[a + n]! * (1 - u) + t[b + n]! * u) * (1 - v) + (t[c + n]! * (1 - u) + t[e + n]! * u) * v;
        out[n] = out[n]! + (here - out[n]!) * k;
      }
    }
    return out;
  }

  /** Whether all the levels that count the way q have their tile there, wholly faded in: what is made there will not change. */
  ready(q: V3): boolean {
    for (let l = 1; l <= LEVELS; l++) {
      if (this.weight(l, q) <= 0) return true;
      const h = this.held.get(tileId(this.keyAt(l, q)));
      if (!h || h.fade < 1) return false;
    }
    return true;
  }

  /** The tiles it holds. */
  get count(): number {
    return this.held.size;
  }
  /** The finest level that counts the way q, its tile there: for the viewer's words. */
  finest(q: V3): number {
    let finest = 0;
    for (let l = 1; l <= LEVELS; l++) {
      if (this.weight(l, q) <= 0) break;
      if (this.held.get(tileId(this.keyAt(l, q)))) finest = l;
    }
    return finest;
  }
  /** (For the tests: now, its last beat.) */
  get now(): number {
    return this.beat;
  }
}
