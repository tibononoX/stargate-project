// The page's side of the map's worker (mapWorker.ts): its first level asked for, then the tiles its levels need (lod.ts), each handed over as it comes. Where
// there is no worker, the same made on the page, a tile a beat. A world's numbers set by hand (tuning.ts: the 3D planet viewer's) go with its seed.
// Its worker is kept from one world to the next (`spare`): with it the graphics card's canvas and its compiled program (glTiles.ts), which Firefox
// would compile again for each new worker; each world its own run, what an older one still sends passed over. That card is the page's only one: the
// baked ground's tiles are asked of it too (`bake`), and a page may make its worker ahead of its first world (`prepareMap`), its program compiling
// meanwhile.
import { tileOf, TILE_SIDE, WET, type GlobeMap, type MapPlan, type TileKey } from './globeMap.ts';
import { keepCovers } from './coverMap.ts';
import { keepBounds, type BoundsParts } from './quadtree.ts';
import type { Placed } from './place.ts';
import type { Tuning } from './tuning.ts';
import { worldMap, type Body } from './worldMap.ts';

export type ToMap = { kind: 'start'; run: number; seed: number; tuning?: Tuning; other?: Body | null } | { kind: 'want'; run: number; keys: TileKey[] } | { kind: 'bake'; run: number; keys: TileKey[] } | { kind: 'stop' };

export type FromMap =
  | { kind: 'card'; aside: boolean }
  | { kind: 'map'; run: number; map: GlobeMap; placed: Placed }
  | { kind: 'covers'; run: number; covers: Int8Array }
  | { kind: 'bounds'; run: number; bounds: BoundsParts }
  | { kind: 'tile'; run: number; key: TileKey; data: Float32Array; water: Float32Array; card: boolean }
  | { kind: 'baked'; run: number; key: TileKey; data: Float32Array; water: Float32Array };

type Tile = (key: TileKey, data: Float32Array, water: Float32Array) => void;
let workers = 0;
const all = new Set<Worker>();
let aside = false;
const newWorker = () => {
  workers++;
  const worker = new Worker(new URL('./mapWorker.ts', import.meta.url), { type: 'module' });
  all.add(worker);
  worker.addEventListener('message', (e: MessageEvent<FromMap>) => {
    if (e.data.kind === 'card') aside = e.data.aside;
  });
  return worker;
};
/**
 * Whether other workers may have a graphics card of their own (glTiles.ts): only once the map's worker has said the browser compiles programs aside.
 * Elsewhere (Firefox) even asking for a canvas would wait for that worker's program to compile: they are sent its tiles instead (`bake`).
 */
export const cardsAside = (): boolean => aside;

/** Every map of the page let go for good, their workers ended: the page's own world left for another, in a page of its own (voyage.ts). */
export function endMaps(): void {
  for (const w of all) w.terminate();
  all.clear();
}

/** The last world's worker, kept for the next; how many worlds have been asked for. */
let spare: Worker | null = null;
let runs = 0;
/** The map's worker made ahead of the first world (nothing once there has been one): its card's program (some seconds to compile in Firefox) asked for at once. */
export function prepareMap(): void {
  if (typeof Worker !== 'undefined' && !workers) spare = newWorker();
}

export class MapClient {
  /** Its first level, and where its gate stands on it. */
  readonly ready: Promise<{ map: GlobeMap; placed: Placed }>;
  /** Each tile, as it comes: its land, its water. */
  onTile: Tile | null = null;
  /** Whether its last tile was made on the graphics card: null before the first, and where there is no worker. */
  card: boolean | null = null;
  private onBaked: Tile | null = null;
  private worker: Worker | null = null;
  private readonly run = ++runs;
  private inPlace: { plan: MapPlan; map: GlobeMap; queue: TileKey[]; timer: number } | null = null;

  /** `other`: another planet of the seed's system than its gate's, and where one comes down on it (worldMap.ts). */
  constructor(seed: number, tuning: Tuning = {}, other: Body | null = null) {
    if (typeof Worker !== 'undefined') {
      const worker = spare ?? newWorker();
      spare = null;
      this.worker = worker;
      let got: GlobeMap | null = null;
      this.ready = new Promise((resolve) => {
        worker.onmessage = (e: MessageEvent<FromMap>) => {
          const m = e.data;
          if (m.kind === 'card' || m.run !== this.run) return;
          if (m.kind === 'map') return resolve({ map: (got = m.map), placed: m.placed });
          if (m.kind === 'covers') return void (got && keepCovers(got, m.covers));
          if (m.kind === 'bounds') return void (got && keepBounds(got, m.bounds));
          this.card = m.kind === 'baked' || m.card;
          (m.kind === 'baked' ? this.onBaked : this.onTile)?.(m.key, m.data, m.water);
        };
      });
      worker.postMessage({ kind: 'start', run: this.run, seed, tuning, other } satisfies ToMap);
      return;
    }
    const { map, plan, placed } = worldMap(seed, tuning, other);
    this.inPlace = { plan, map, queue: [], timer: 0 };
    this.ready = Promise.resolve({ map, placed });
  }

  /** The tiles wanted now, the most needed first (those already there left out by whoever asks): in place of those asked for before. */
  want(keys: TileKey[]): void {
    if (this.worker) return this.worker.postMessage({ kind: 'want', run: this.run, keys } satisfies ToMap);
    const p = this.inPlace!;
    p.queue = keys;
    if (p.timer) return;
    const next = () => {
      const key = p.queue.shift();
      p.timer = 0;
      if (!key) return;
      const water = new Float32Array(TILE_SIDE * TILE_SIDE * WET);
      this.onTile?.(key, tileOf(p.plan, p.map, key, water), water);
      // (Not an animation: a tile made, then the page's turn again.)
      p.timer = setTimeout(next, 0) as unknown as number;
    };
    p.timer = setTimeout(next, 0) as unknown as number;
  }

  /**
   * Tiles for the baked ground (system/surfaceBake.ts), from the page's one card: made after what is wanted, from the list's end, each given to `each`
   * as it comes; none where there is no card (or no worker), nor while its program compiles: whoever asks makes its own meanwhile.
   */
  bake(keys: TileKey[], each: Tile): void {
    this.onBaked = each;
    this.worker?.postMessage({ kind: 'bake', run: this.run, keys } satisfies ToMap);
  }

  close(): void {
    this.onBaked = null;
    if (this.worker) {
      // (Its worker told to drop its world, and kept for the next one: one spare, an older one let go.)
      this.worker.onmessage = null;
      this.worker.postMessage({ kind: 'stop' } satisfies ToMap);
      spare?.terminate();
      spare = this.worker;
      this.worker = null;
    }
    if (this.inPlace?.timer) clearTimeout(this.inPlace.timer);
  }
}
