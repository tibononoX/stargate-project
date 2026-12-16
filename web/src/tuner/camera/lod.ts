// The planet's map at every level of detail (the owner's request, 2026-12-09: "can we get higher resolutions, aka LOD levels? The current one would be one of
// the low LODs"): its first level for the whole of it (globeMap.ts), and round where one is, its finer levels, tile by tile (`tileOf`, made in a worker:
// mapWorker.ts), each blended over the last within its reach. A tile's numbers are the same whichever tiles are there: the land under one's feet never
// changes once made. The shaders read them by the same rule (globeGlsl.ts mapAt), from the same tiles (glSky360.ts): one land. Pure.
import { CHANNELS, LEVELS, TILE_WATER, WET, TILE, TILE_SIDE, cellKm, faceWay, levelSize, mapAt, tileId, wayFace, type GlobeMap, type TileKey, type V3 } from './globeMap.ts';

import { CALM, KNOWN, NO_WATER_HERE, RIVER, RIVER_NUMBERS, RIVERS_AT, RIVERS_MET, RIVERS_NEAR, UNKNOWN_OFF, WATER_NUMBERS, type WaterHere } from './nearWater.ts';
import { bedFrom, riverFrom, RIVERS_KEPT, wideFrom } from './valleys.ts';

/** How far round its focus a level reaches, in its cells: all of it within some half of that, none past most of it. */
export const REACH = 40;
export const FULL = 0.55;
export const NONE = 0.85;
/**
 * How many tiles the graphics card holds at once: a multiple of 4 (globeGlsl.ts packs their fades in fours), and no more than half the layers every card has in a
 * texture, 256 (their water's are SLOTS layers on: glSky360.ts). Where more of them are within its levels' reach, its levels reach less far (`fit`).
 */
export const SLOTS = 128;
/** So many of its slots kept for the tiles wanted besides its own (`also`): the planet terrain's pieces', which are made from 14 at most (terrain.ts tilesRead). */
export const BESIDES = 24;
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
const [STEMS, INTOS] = [new Uint16Array(RIVERS_MET), new Int32Array(RIVERS_MET)];
/** What each met has there (nearWater.ts WaterHere's six), as much of it as is left past the one it runs into, which of them that is; the nearest's order. */
const ONES = Array.from({ length: RIVERS_MET }, () => new Float32Array(RIVER_NUMBERS));
const ENDS = new Float64Array(RIVERS_MET);
const INTO = new Int32Array(RIVERS_MET);
const RANKS = new Float64Array(RIVERS_NEAR);
/** Which of those met each kept is. */
const KEPT = new Int32Array(RIVERS_NEAR);
/** A tile held: its land, its water as the graphics card draws it (globeMap.ts tileOf; none: dry), its slot, since when, how far faded in, last asked. */
export type LodTile = { key: TileKey; data: Float32Array; water: Float32Array | null; slot: number; since: number; fade: number; asked: number };
type Held = LodTile;

/** The levels' reach round the focus, in radii of the planet (1 to LEVELS): so many of their cells. */
export const reachOf = (radiusKm: number, cells = REACH) => Array.from({ length: LEVELS }, (_, l) => (cells * cellKm(l + 1, radiusKm)) / radiusKm);
/**
 * Every tile of a level that ways round these (read aside already) may be read from: each face's tiles over the box they make on it, a cell more all round
 * (between two cells one reads both; a patch's footprint is a little bent). One left out of a few samples, at a corner, and its reading fell to the coarser
 * level there alone: a spike or a pit of some hundreds of metres (the owner's video, 2026-12-10).
 */
export function tilesUnder(level: number, ways: readonly V3[]): TileKey[] {
  const out: TileKey[] = [];
  const G = levelSize(level);
  const T = G / TILE;
  const boxes = new Map<number, [number, number, number, number]>();
  for (const q of ways) {
    const [face, s, t] = wayFace(q);
    const [x, y] = [s * G - 0.5, t * G - 0.5];
    const box = boxes.get(face);
    if (!box) boxes.set(face, [x, x, y, y]);
    else [box[0], box[1], box[2], box[3]] = [Math.min(box[0], x), Math.max(box[1], x), Math.min(box[2], y), Math.max(box[3], y)];
  }
  const clamp = (v: number) => Math.max(0, Math.min(T - 1, v));
  for (const [face, [x0, x1, y0, y1]] of boxes)
    for (let i = clamp(Math.floor((x0 - 1) / TILE)); i <= clamp(Math.floor((x1 + 1) / TILE)); i++)
      for (let j = clamp(Math.floor((y0 - 1) / TILE)); j <= clamp(Math.floor((y1 + 1) / TILE)); j++) out.push({ level, face, i, j });
  return out;
}

export class Lod {
  readonly base: GlobeMap;
  /**
   * How far each level reaches now, in radii of the planet: as far as it is set to (`most`: `setReach`), or as far as its slots hold its tiles (`fit`); `own`:
   * at their own reach, which sets from how high each is seen.
   */
  readonly reach: number[];
  private readonly most: number[];
  private readonly own: readonly number[];
  /** The tiles wanted at the last ask, by how much each is needed (its place in it). */
  private need = new Map<number, number>();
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
    this.most = [...this.reach];
    this.own = reachOf(base.radiusKm, REACH);
    this.levels = levels;
    this.slots = new Array(slots).fill(null);
    this.fades = new Float32Array(slots);
    if (!levels) this.seen.fill(0);
  }

  /**
   * Its focus moved there (a way of the map), the eye so high: the tiles it then needs asked for. `fromEye`: the focus is the eye itself, over the
   * ground (radii from the planet's middle), each level as far round it as it reaches, whatever its height (the planet terrain's).
   */
  follow(focus: V3, high: number, now: number, fromEye = false): void {
    this.focus = focus;
    this.high = high;
    if (!this.levels) return;
    // (A level that comes into sight, or goes, changes what is wanted.)
    let moved = false;
    for (let l = 0; l < LEVELS; l++) {
      // (By its cells, not by how far it is set to reach: gone once they are smaller than a pixel. From the eye itself (the planet terrain's, its
      // focus where the eye is, over the ground: docs/PLANET_TERRAIN_PLAN.md phase 4), never by its height: its reach, from up there, is enough.)
      const seen = fromEye ? 1 : 1 - smooth(SEEN[0] * this.own[l]!, SEEN[1] * this.own[l]!, high / (this.base.radiusKm * 1000));
      if (seen > 0 !== this.seen[l]! > 0) moved = true;
      this.seen[l] = seen;
    }
    for (let l = 0; l < LEVELS; l++) {
      const was = this.askedAt[l];
      if (!was || Math.hypot(focus[0] - was[0], focus[1] - was[1], focus[2] - was[2]) > this.reach[l]! / 10) moved = true;
    }
    if (moved) {
      this.askedAt.fill(focus);
      this.fit();
      this.asked = this.wanted();
      this.ask(now);
    }
    this.tick(now);
  }

  /**
   * How far its levels reach here: as far as they are set to, where its slots hold all the tiles within that (but those kept for others: `BESIDES`); else as far
   * as they hold them, every level by the same share less, so that each still gives way to the coarser as softly as ever; never under their own reach (45
   * tiles at most). The map's cells are half as wide by its cube's edges as in a face's middle, less at its corners: at the planet terrain's reach (four times
   * their own: glTerrain.ts reachFor) a third of the planet wanted more tiles than there are slots, to 223. The coarsest level's, asked for last, found none,
   * and the terrain, whose pieces are made from the coarsest to the finest, waited for them for ever (2026-12-12).
   */
  private fit(): void {
    const room = Math.max(0, this.slots.length - BESIDES);
    const from = this.within(this.most).map((t) => t.from).sort((a, b) => a - b);
    // (Less far than where the first tile too many comes in, by a hair.)
    const share = from.length > room ? from[room]! * (1 - 1e-9) : 1;
    const next = this.most.map((r, l) => Math.min(r, Math.max(this.own[l]!, share * r)));
    if (next.every((r, l) => r === this.reach[l])) return;
    next.forEach((r, l) => (this.reach[l] = r));
    this.version++;
  }

  /** Tiles wanted besides its own, after them: those the planet terrain's nodes wait for (glTerrain.ts), past its reach. */
  private extra = new Map<number, TileKey>();
  /**
   * Asked for those tiles too, after its own (docs/PLANET_TERRAIN_PLAN.md phase 3: a node left waiting for its tiles had its parent drawn in its
   * place, whose edge met its finer neighbours' badly: specks of sky through the land): all that those waiting read, the first's first, those it holds too,
   * kept till they are told no more; as many of them past its own as it has slots for (`BESIDES`). Nothing changes if they are the same as last time.
   */
  also(keys: readonly TileKey[], now: number): void {
    const own = new Set(this.asked.map(tileId));
    const next = new Map<number, TileKey>();
    for (const k of keys) {
      if (next.size >= BESIDES) break;
      if (!own.has(tileId(k))) next.set(tileId(k), k);
    }
    if (next.size === this.extra.size && [...next.keys()].every((id) => this.extra.has(id))) return;
    this.extra = next;
    this.ask(now);
  }
  /** What it wants, by how much (its own first, then the others), asked for: what it lacks of them; what it holds of them kept. There is a slot for each. */
  private ask(now: number) {
    const all = [...this.asked, ...this.extra.values()];
    this.need = new Map();
    for (const k of all) if (!this.need.has(tileId(k))) this.need.set(tileId(k), this.need.size);
    this.onWant?.(this.lacking(all));
    // (What is no longer wanted is let go once there are too many.)
    for (const [id, h] of this.held) h.asked = this.need.has(id) ? now : h.asked;
  }

  /**
   * How far its levels reach, times their own (detail.ts `levels`), where its slots hold their tiles that far (`fit`): what is wanted asked for again at once, the
   * far land made again from them. Within its finest level's full reach (some 10 km at their own, 5 at half) the land is its finest level's alone whatever it
   * is: what stands there never changes.
   */
  setReach(times: number): void {
    const next = reachOf(this.base.radiusKm, REACH * times);
    if (next.every((r, l) => r === this.most[l])) return;
    next.forEach((r, l) => ([this.most[l], this.reach[l]] = [r, r]));
    this.askedAt.fill(null);
    this.version++;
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
    return this.within(this.reach).map(({ level, face, i, j }) => ({ level, face, i, j }));
  }
  /** Those tiles for levels that reach so far, each with how far off it is, and from what share of its level's reach it is wanted (0 or less: the focus in it). */
  private within(reach: readonly number[]): (TileKey & { off: number; from: number })[] {
    const out: (TileKey & { off: number; from: number })[] = [];
    const f = this.focus;
    // (Its way, the focus lifted from the ground or not (`follow`, from the eye): the faces and their windows are found from the way, as on the ground. From the
    // lifted focus itself, far off, a face it hardly faced was taken as faced, its window all of it: the finest levels' every tile, some 40 ms a beat, the
    // jumper flown fast a few hundred radii off a planet; a tile within its reach of the focus is within it of its way too.)
    const lift = Math.hypot(f[0], f[1], f[2]) || 1;
    const way: V3 = [f[0] / lift, f[1] / lift, f[2] / lift];
    for (let l = LEVELS; l >= 1; l--) {
      if (this.seen[l - 1]! <= 0) continue;
      const r = NONE * reach[l - 1]!;
      const T = levelSize(l) / TILE;
      const near: typeof out = [];
      for (let face = 0; face < 6; face++) {
        const on = onFace(face, way);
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
            if (off - half < r) near.push({ level: l, face, i, j, off, from: (off - half) / r });
          }
      }
      out.push(...near.sort((a, b) => a.off - b.off));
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

  /**
   * A tile made: kept, in a slot of its own; if they are all taken, one no longer wanted given up for it (the one wanted longest ago), else one wanted
   * less than it is (the least). False: none could be given up for it. (Before 2026-12-10 one still wanted could go for one that came later, and the
   * land there waited till one had moved on: `ready`.)
   */
  add(key: TileKey, data: Float32Array, now: number, water: Float32Array | null = null): boolean {
    const id = tileId(key);
    if (this.held.has(id)) return false;
    // (`now` -Infinity: shown at once, no fade; asked, as every tile, at its last beat. Asked at -Infinity, once its slots were all taken none came again.)
    const asked = Number.isFinite(now) ? now : this.beat;
    let slot = this.slots.indexOf(null);
    if (slot < 0) {
      const mine = this.need.get(id) ?? Infinity;
      let gone: Held | null = null;
      let least = -1;
      for (const h of this.held.values()) {
        const need = this.need.get(tileId(h.key));
        if (need === undefined) {
          if (least < Infinity || h.asked < gone!.asked) [gone, least] = [h, Infinity];
        } else if (least < Infinity && need > least && need > mine) [gone, least] = [h, need];
      }
      if (!gone) return false;
      this.drop(gone);
      slot = gone.slot;
    }
    const h: Held = { key, data, water, slot, since: now, fade: 0, asked };
    this.held.set(id, h);
    this.slots[slot] = h;
    this.fades[slot] = 0;
    // (What is read whole changes as it comes, faded in or not: lod.ts whole, land.ts groundAt.)
    this.version++;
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

  /**
   * The map's numbers at a place given as the finest level's cells on a face (terrain.ts mapCellOf), as the planet terrain's height maker reads them
   * (terrainGlsl.ts mapThere): the finest level up to `level` that holds its tile there (faded in or not), whole, between its cells; the first map where
   * none (`q`: the way, read aside). The land walked on (land.ts groundAt) is read so: the land drawn.
   */
  whole(face: number, x4: number, y4: number, level: number, q: V3, out = new Float32Array(CHANNELS)): Float32Array {
    this.wholeLevel = 0;
    for (let l = Math.min(level, this.levels ? LEVELS : 0); l >= 1; l--) {
      const k = 4 ** (LEVELS - l);
      const [x, y] = [(x4 + 0.5) / k - 0.5, (y4 + 0.5) / k - 0.5];
      const T = levelSize(l) / TILE;
      const [ti, tj] = [Math.max(0, Math.min(T - 1, Math.floor(x / TILE))), Math.max(0, Math.min(T - 1, Math.floor(y / TILE)))];
      const h = this.held.get(((l * 6 + face) * 1024 + ti) * 1024 + tj);
      if (!h) continue;
      const [ax, ay] = [x - ti * TILE + 1, y - tj * TILE + 1];
      const [i, j] = [Math.min(TILE, Math.floor(ax)), Math.min(TILE, Math.floor(ay))];
      const [u, v] = [ax - i, ay - j];
      const a = (j * TILE_SIDE + i) * CHANNELS;
      const [b, c] = [a + CHANNELS, a + TILE_SIDE * CHANNELS];
      const e = c + CHANNELS;
      for (let n = 0; n < CHANNELS; n++) out[n] = (h.data[a + n]! * (1 - u) + h.data[b + n]! * u) * (1 - v) + (h.data[c + n]! * (1 - u) + h.data[e + n]! * u) * v;
      this.wholeLevel = l;
      return out;
    }
    return mapAt(this.base.cells, this.base.size, q, out);
  }
  /**
   * Its water at the same place, read the same way (nearWater.ts `WaterHere`; terrainGlsl.ts waterThere): `NO_WATER_HERE` itself where there is none near
   * (no tile there, or none of it). Its rivers smoothed over the nine cells round the place (a quadratic B-spline: a straight line kept, no kink at a cell's edge),
   * each by its number (nearWater.ts KNOWN).
   */
  waterWhole(face: number, x4: number, y4: number, level: number, out: WaterHere = new Float32Array(WATER_NUMBERS)): WaterHere {
    for (let l = Math.min(level, this.levels ? LEVELS : 0); l >= 1; l--) {
      const k = 4 ** (LEVELS - l);
      const [x, y] = [(x4 + 0.5) / k - 0.5, (y4 + 0.5) / k - 0.5];
      const T = levelSize(l) / TILE;
      const [ti, tj] = [Math.max(0, Math.min(T - 1, Math.floor(x / TILE))), Math.max(0, Math.min(T - 1, Math.floor(y / TILE)))];
      const h = this.held.get(((l * 6 + face) * 1024 + ti) * 1024 + tj);
      if (!h) continue;
      const t = h.water;
      if (!t || t.length < TILE_WATER) return NO_WATER_HERE;
      const [ax, ay] = [x - ti * TILE + 1, y - tj * TILE + 1];
      const [i, j] = [Math.min(TILE, Math.floor(ax)), Math.min(TILE, Math.floor(ay))];
      const [u, v] = [ax - i, ay - j];
      const a = (j * TILE_SIDE + i) * WET;
      const c = a + TILE_SIDE * WET;
      for (let n = 0; n < WET; n++) out[n] = (t[a + n]! * (1 - u) + t[a + WET + n]! * u) * (1 - v) + (t[c + n]! * (1 - u) + t[c + WET + n]! * u) * v;
      const [mi, mj] = [Math.min(TILE, Math.max(1, i + (u >= 0.5 ? 1 : 0))), Math.min(TILE, Math.max(1, j + (v >= 0.5 ? 1 : 0)))];
      const [s, r] = [ax - mi, ay - mj];
      const wx = [0.5 * (0.5 - s) ** 2, 0.75 - s * s, 0.5 * (0.5 + s) ** 2];
      const wy = [0.5 * (0.5 - r) ** 2, 0.75 - r * r, 0.5 * (0.5 + r) ** 2];
      out.fill(0, WET);
      // Its nine cells' rivers, each once, by its number: which, and which it runs into.
      const each = TILE_SIDE * TILE_SIDE * WET;
      const cell = (p: number, q: number, k: number) => (k + 1) * each + ((mj + q - 1) * TILE_SIDE + mi + p - 1) * WET;
      const [stems, intos] = [STEMS.fill(0), INTOS.fill(0)];
      let n = 0;
      for (let q = 0; q < 3; q++)
        for (let p = 0; p < 3; p++)
          for (let k = 0; k < RIVERS_KEPT; k++) {
            const c = cell(p, q, k);
            if (k === 0) out[CALM] = out[CALM]! + wx[p]! * wy[q]! * bedFrom(t[c + 2]!)[1];
            const [stem, into, joins] = riverFrom(t[c + 3]!);
            if (!stem) continue;
            let at = stems.indexOf(stem);
            if (at < 0 || at >= n) {
              if (n >= RIVERS_MET) continue;
              [at, stems[n], intos[n]] = [n, stem, 0];
              n++;
            }
            // (By its mouth, the one it runs into, and by which side: told by the cells there alone.)
            if (into) intos[at] = joins * into;
          }
      // Each's own numbers over the cells that know of it.
      for (let m = 0; m < n; m++) {
        const one = ONES[m]!.fill(0);
        let known = 0;
        for (let q = 0; q < 3; q++)
          for (let p = 0; p < 3; p++)
            for (let k = 0; k < RIVERS_KEPT; k++) {
              const from = cell(p, q, k);
              const [stem, , , threads] = riverFrom(t[from + 3]!);
              if (stem !== stems[m]) continue;
              const by = wx[p]! * wy[q]!;
              const [wide, full] = wideFrom(t[from + 1]!);
              known += by;
              [t[from]!, wide, bedFrom(t[from + 2]!)[0], full, threads].forEach((v, e) => (one[e] = one[e]! + by * v));
            }
        for (let e = 0; e < 5; e++) one[e] = one[e]! / known;
        const there = Math.min(1, known / KNOWN);
        one[3] = one[3]! * there * there * (3 - 2 * there);
        ENDS[m] = 1;
      }
      // Each that runs into another here: past it, its valley no more (its water: nearWater.ts keepOf).
      for (let m = 0; m < n; m++) {
        const to = intos[m] ? stems.findIndex((stem, e) => e < n && e !== m && stem % 1024 === Math.abs(intos[m]!)) : -1;
        INTO[m] = to;
        if (to < 0) continue;
        const past = Math.min(1, Math.max(0, (-Math.sign(intos[m]!) * ONES[to]![0]!) / RIVER.plain[0]));
        ENDS[m] = 1 - ONES[to]![3]! * past * past * (3 - 2 * past);
      }
      // The nearest alone, in their order.
      RANKS.fill(Infinity);
      KEPT.fill(-1);
      for (let m = 0; m < n; m++) {
        const one = ONES[m]!;
        one[3] = one[3]! * ENDS[m]!;
        const rank = Math.abs(one[0]!) - one[1]! + (1 - one[3]!) * UNKNOWN_OFF;
        let k = RIVERS_NEAR;
        while (k > 0 && rank < RANKS[k - 1]!) k--;
        for (let j = RIVERS_NEAR - 1; j > k; j--) [RANKS[j], KEPT[j]] = [RANKS[j - 1]!, KEPT[j - 1]!];
        if (k < RIVERS_NEAR) [RANKS[k], KEPT[k]] = [rank, m];
      }
      for (let k = 0; k < RIVERS_NEAR; k++) {
        const m = KEPT[k]!;
        if (m < 0) break;
        out.set(ONES[m]!, RIVERS_AT[k]!);
        const to = INTO[m]! < 0 ? -1 : KEPT.indexOf(INTO[m]!);
        if (to >= 0) out[RIVERS_AT[k]! + 5] = Math.sign(intos[m]!) * (to + 1);
      }
      return out[0]! < -1000 && !n && !out[2] && !out[3] && out[CALM]! > 0.9999 ? NO_WATER_HERE : out;
    }
    return NO_WATER_HERE;
  }
  /** The level `whole` last read (0: the first map). */
  wholeLevel = 0;

  /** Whether it holds the tile of a level the way q is in (faded in or not): the planet terrain's patches are made from it alone (terrain.ts). */
  holds(level: number, q: V3): boolean {
    return this.held.has(tileId(this.keyAt(level, q)));
  }
  /** Whether it holds all these tiles (faded in or not): those a patch of the planet terrain is made from (`tilesUnder`). */
  holdsAll(keys: readonly TileKey[]): boolean {
    return keys.every((k) => this.held.has(tileId(k)));
  }
  /** Those of these tiles it lacks, each once. */
  lacking(keys: readonly TileKey[]): TileKey[] {
    const told = new Set<number>();
    return keys.filter((k) => {
      const id = tileId(k);
      if (this.held.has(id) || told.has(id)) return false;
      return told.add(id);
    });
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
