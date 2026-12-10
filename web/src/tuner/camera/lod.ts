// The planet's map at every level of detail (the owner's request, 2026-12-09: "can we get higher resolutions, aka LOD levels? The current one would be one of
// the low LODs"): its first level for the whole of it (globeMap.ts), and round where one is, its finer levels, tile by tile (`tileOf`, made in a worker:
// mapWorker.ts), each blended over the last within its reach. A tile's numbers are the same whichever tiles are there: the land under one's feet never
// changes once made. The shaders read them by the same rule (globeGlsl.ts mapAt), from the same tiles (glSky360.ts): one land. Pure.
import { CHANNELS, LEVELS, TILE, TILE_SIDE, cellKm, faceWay, levelSize, mapAt, tileId, wayFace, type GlobeMap, type TileKey, type V3 } from './globeMap.ts';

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
const chord = (a: V3, b: V3) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
/** Where a way lies on a face of the cube seen from its middle (globeMap.ts faceWay's, back; outside it beyond its edges), or null where it faces away. */
function onFace(face: number, d: V3): [number, number] | null {
  const [x, y, z] = d;
  const [ma, sc, tc] = ([[x, -z, -y], [-x, z, -y], [y, x, z], [-y, x, -z], [z, x, -y], [-z, -x, -y]] as const)[face]!;
  return ma < 0.2 ? null : [(sc / ma + 1) / 2, (tc / ma + 1) / 2];
}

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

  /**
   * Every tile that reaches into each level's reach round the focus (where it counts at all: `NONE` of it), the finest and nearest first; none of
   * a level seen from too high. (Every one: a few ways round it asked, tiles between them were left out, the coarser level showing through them, its
   * edges straight.)
   */
  wanted(): TileKey[] {
    const out: TileKey[] = [];
    const f = this.focus;
    for (let l = LEVELS; l >= 1; l--) {
      if (this.seen[l - 1]! <= 0) continue;
      const r = NONE * this.reach[l - 1]!;
      const T = levelSize(l) / TILE;
      const near: (TileKey & { off: number })[] = [];
      for (let face = 0; face < 6; face++) {
        const on = onFace(face, f);
        // (A face turned away from it: none of its tiles within a reach that small.)
        if (!on && r < 0.35) continue;
        const [s, t] = on ?? [0.5, 0.5];
        // (An angle is at most as much as (1 + a²) / 2 of a face's s or t, at its coordinate a.)
        const w = on ? (r * (1 + Math.max((2 * s - 1) ** 2, (2 * t - 1) ** 2))) / 2 + 1 / T : 1;
        const [i0, i1] = [Math.max(0, Math.floor((s - w) * T)), Math.min(T - 1, Math.floor((s + w) * T))];
        const [j0, j1] = [Math.max(0, Math.floor((t - w) * T)), Math.min(T - 1, Math.floor((t + w) * T))];
        for (let i = i0; i <= i1; i++)
          for (let j = j0; j <= j1; j++) {
            const middle = faceWay(face, (i + 0.5) / T, (j + 0.5) / T);
            const half = Math.max(chord(middle, faceWay(face, i / T, j / T)), chord(middle, faceWay(face, (i + 1) / T, (j + 1) / T)), chord(middle, faceWay(face, (i + 1) / T, j / T)), chord(middle, faceWay(face, i / T, (j + 1) / T)));
            const off = chord(middle, f);
            if (off - half < r) near.push({ level: l, face, i, j, off });
          }
      }
      near.sort((a, b) => a.off - b.off);
      for (const { level, face, i, j } of near) out.push({ level, face, i, j });
    }
    return out;
  }

  /** Which tile of a level the way q is in, and where in it (its own cells, from its first, the one more all round). */
  keyAt(level: number, q: V3): TileKey & { x: number; y: number } {
    const [face, s, t] = wayFace(q);
    const G = levelSize(level);
    const [x, y] = [s * G - 0.5, t * G - 0.5];
    const [i, j] = [Math.max(0, Math.min(G / TILE - 1, Math.floor(x / TILE))), Math.max(0, Math.min(G / TILE - 1, Math.floor(y / TILE)))];
    return { level, face, i, j, x: x - i * TILE + 1, y: y - j * TILE + 1 };
  }

  /** A tile made: kept, in a slot of its own (the one least wanted of late given up for it, if they are all taken). False: not wanted any more. */
  add(key: TileKey, data: Float32Array, now: number, water: Float32Array | null = null): boolean {
    const id = tileId(key);
    if (this.held.has(id)) return false;
    // (`now` -Infinity: shown at once, no fade; asked, as every tile, at its last beat. Asked at -Infinity, once its slots were all taken none came again.)
    const asked = Number.isFinite(now) ? now : this.beat;
    let slot = this.slots.indexOf(null);
    if (slot < 0) {
      let oldest: Held | null = null;
      for (const h of this.held.values()) if (!oldest || h.asked < oldest.asked) oldest = h;
      if (oldest!.asked >= asked - 1) return false;
      this.drop(oldest!);
      slot = oldest!.slot;
    }
    const h: Held = { key, data, water, slot, since: now, fade: 0, asked };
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

  /** The map's numbers the way q (as its map has it: read aside already), each finer level over the last; `water`: its water's (globeMap.ts `WET`), where its tiles have theirs. */
  at(q: V3, out = new Float32Array(CHANNELS), water = false): Float32Array {
    // (Each level that counts there, its tile and how much, from the first finer one on; its face and place on it worked out once.)
    let face = -1;
    let [fs, ft] = [0, 0];
    let [count, from] = [0, 0];
    for (let l = 1; l <= LEVELS; l++) {
      const w = this.weight(l, q);
      if (w <= 0) break;
      if (face < 0) [face, fs, ft] = wayFace(q);
      const G = levelSize(l);
      // (To its face's very edge: a tile's cells one more all round are the next face's there.)
      const [gx, gy] = [fs * G - 0.5, ft * G - 0.5];
      const [ti, tj] = [Math.max(0, Math.min(G / TILE - 1, Math.floor(gx / TILE))), Math.max(0, Math.min(G / TILE - 1, Math.floor(gy / TILE)))];
      const h = this.held.get(((l * 6 + face) * 1024 + ti) * 1024 + tj);
      count = l;
      this.tilesAt[l] = h && h.fade > 0 && (!water || h.water) ? h : null;
      this.weights[l] = this.tilesAt[l] ? w * h!.fade : 0;
      this.xs[l] = gx - ti * TILE + 1;
      this.ys[l] = gy - tj * TILE + 1;
      // (A level that wholly covers it hides all the coarser ones: read from it on.)
      if (this.weights[l]! >= 1) from = l;
    }
    if (!from) mapAt(water ? this.base.wet : this.base.cells, this.base.size, q, out);
    for (let l = Math.max(1, from); l <= count; l++) {
      const h = this.tilesAt[l];
      if (!h) continue;
      const k = l === from ? 1 : this.weights[l]!;
      const [x, y] = [this.xs[l]!, this.ys[l]!];
      const [i, j] = [Math.min(TILE, Math.floor(x)), Math.min(TILE, Math.floor(y))];
      const [u, v] = [x - i, y - j];
      const a = (j * TILE_SIDE + i) * CHANNELS;
      const b = a + CHANNELS;
      const c = a + TILE_SIDE * CHANNELS;
      const e = c + CHANNELS;
      const t = water ? h.water! : h.data;
      for (let n = 0; n < CHANNELS; n++) {
        const here = (t[a + n]! * (1 - u) + t[b + n]! * u) * (1 - v) + (t[c + n]! * (1 - u) + t[e + n]! * u) * v;
        out[n] = k >= 1 ? here : out[n]! + (here - out[n]!) * k;
      }
    }
    return out;
  }
  /**
   * How much of what its levels make the way q comes from those finer than `level` (0: the first map), 0 to 1, as `at` weighs them: where it is 0,
   * they add nothing there (the 3D planet viewer's baked ground, system/surface.ts, shows where they have nothing more than it).
   */
  finerThan(q: V3, level: number): number {
    let face = -1;
    let [fs, ft] = [0, 0];
    let left = 1;
    for (let l = 1; l <= LEVELS; l++) {
      const w = this.weight(l, q);
      if (w <= 0) break;
      if (l <= level) continue;
      if (face < 0) [face, fs, ft] = wayFace(q);
      const G = levelSize(l);
      const [ti, tj] = [Math.max(0, Math.min(G / TILE - 1, Math.floor((fs * G - 0.5) / TILE))), Math.max(0, Math.min(G / TILE - 1, Math.floor((ft * G - 0.5) / TILE)))];
      const h = this.held.get(((l * 6 + face) * 1024 + ti) * 1024 + tj);
      if (h && h.fade > 0) left *= 1 - Math.min(1, w * h.fade);
    }
    return 1 - left;
  }
  // (What its reading works out at each level, kept to read again without making anything.)
  private tilesAt: (Held | null)[] = new Array(LEVELS + 1).fill(null);
  private weights = new Float32Array(LEVELS + 1);
  private xs = new Float32Array(LEVELS + 1);
  private ys = new Float32Array(LEVELS + 1);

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
  /** How many of the tiles it last asked for have not come yet. */
  get missing(): number {
    let k = 0;
    for (const key of this.asked) if (!this.held.has(tileId(key))) k++;
    return k;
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
