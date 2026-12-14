// A planet's ground baked into its texture apart from the page (surfaceTexture.ts, surfaceWorker.ts; the owner's request, 2026-12-09: "render the
// planet's highest LOD on initial load, then regenerate it on Apply"): its six faces shared among a few workers, each making its faces' tiles of the
// finer level, those along their edges sent on here to the workers of the faces next to them, then its faces' texels; each face shown as it comes.
// Where there is no worker, nothing is baked: its colours stay worked out at each pixel.
// Its tiles come from the graphics card where they can (the owner's request, 2026-12-09: in Floorp as in Chrome): the map's worker's card
// (camera/glTiles.ts, mapClient.ts `bake`), the page's only one where the browser does not compile aside, is asked for them all, each sent on to
// the workers that need it; those make theirs meanwhile (on a card of their own where the browser compiles aside, else on the processor: that
// card's program may still compile, or there may be none), from the other end of the same list, the first to come kept.
// Its workers end with it: each holds the world's map and its faces' tiles, some 200 MB, and a browser keeps the last few pages one has left, for its Back
// button, with all they hold (six planets opened one after the other came to 8 GB, and their tab died: 2026-12-12). A page left before its ground is made
// ends them too, and starts again if one comes back to it.
import { levelSize, TILE, type TileKey } from '../camera/globeMap.ts';
import { cardsAside, type MapClient } from '../camera/mapClient.ts';
import type { Made } from './made.ts';
import { paletteOf } from './surface.ts';
import type { FromBake, ToBake } from './surfaceWorker.ts';
import { Baked, LEVEL, SIDE, tilesFor } from './surfaceTexture.ts';

/** How many workers at most: one a face. */
const MOST = 6;
const idOf = (k: TileKey) => `${k.face}:${k.i}:${k.j}`;

export class SurfaceBake {
  readonly baked: Baked;
  /** How far it is, 0 to 1: its tiles, then its faces. */
  progress = 0;
  onChange: (() => void) | null = null;
  /** How many of its tiles the graphics card made. */
  fed = 0;
  /** How many tiles it is made of. */
  readonly total: number;
  private workers: Worker[] = [];
  private closed = false;
  /** Whether the map's worker's card is asked for its tiles. */
  private asking = false;
  private readonly tiles = new Set<string>();

  /** `client`: the same world's map's worker, whose card makes its tiles where it can. */
  constructor(
    private readonly made: Made,
    private readonly client: Pick<MapClient, 'bake'> | null = null,
    side = SIDE,
    level = LEVEL,
  ) {
    this.baked = new Baked(side, level);
    const T = levelSize(level) / TILE;
    this.total = 6 * T * T;
    if (typeof Worker === 'undefined') return;
    this.start();
    globalThis.addEventListener?.('pagehide', this.left);
    globalThis.addEventListener?.('pageshow', this.back);
  }
  private start() {
    const { made, client } = this;
    const { side, level } = this.baked;
    const T = levelSize(level) / TILE;
    this.tiles.clear();
    this.fed = 0;
    // (Some of the processor's cores, one kept for the page.)
    const n = Math.max(1, Math.min(MOST, (navigator.hardwareConcurrency || 4) - 1));
    const owner = (face: number) => face % n;
    // Who needs each tile along a face's edge: the workers of the faces next to it.
    const needs = new Map<string, Set<number>>();
    for (let f = 0; f < 6; f++)
      for (const key of tilesFor(f, level).others) {
        const id = idOf(key);
        if (!needs.has(id)) needs.set(id, new Set());
        needs.get(id)!.add(owner(f));
      }
    const palette = paletteOf(made);
    const workers: Worker[] = [];
    for (let w = 0; w < n; w++) {
      const worker = new Worker(new URL('./surfaceWorker.ts', import.meta.url), { type: 'module' });
      worker.onmessage = (e: MessageEvent<FromBake>) => {
        // (What one that has ended had still to say.)
        if (this.workers !== workers) return;
        const m = e.data;
        if (m.kind === 'tile') {
          for (const to of needs.get(idOf(m.key)) ?? []) if (to !== w) workers[to]!.postMessage(m satisfies ToBake);
          return;
        }
        if (m.kind === 'made') this.tiles.add(idOf(m.key));
        else [this.baked.faces[m.face], this.baked.years[m.face]] = [m.mips, m.year];
        this.moved();
      };
      workers.push(worker);
    }
    this.workers = workers;
    // The card's tiles, the workers' own list from its end: each to its face's worker and to those of the faces next to it.
    const all = [0, 1, 2, 3, 4, 5].map((f) => tilesFor(f, level).own);
    const edges = 4 * T - 4;
    this.asking = client !== null;
    client?.bake([...all.flatMap((own) => own.slice(0, edges)), ...all.flatMap((own) => own.slice(edges))], (key, data, water) => {
      if (this.workers !== workers) return;
      const id = idOf(key);
      for (const to of new Set([owner(key.face), ...(needs.get(id) ?? [])])) workers[to]!.postMessage({ kind: 'tile', key, data, water } satisfies ToBake);
      if (!this.tiles.has(id)) this.fed++;
      this.tiles.add(id);
      this.moved();
    });
    workers.forEach((worker, w) =>
      worker.postMessage({ kind: 'start', seed: made.seed, tuning: made.tuning, faces: [0, 1, 2, 3, 4, 5].filter((f) => owner(f) === w), side, level, palette, card: cardsAside() } satisfies ToBake),
    );
  }
  private moved() {
    // (All its tiles there: the card asked for no more. All its faces: its workers done.)
    if (this.done) this.end();
    else if (this.tiles.size === this.total) this.enough();
    this.progress = this.done ? 1 : 0.75 * (this.tiles.size / this.total) + 0.25 * (this.baked.count / 6);
    this.onChange?.();
  }
  /** Whether all of it is made. */
  get done(): boolean {
    return this.baked.count === 6;
  }
  private enough() {
    if (this.asking) this.client?.bake([], () => {});
    this.asking = false;
  }
  /** Its workers ended, and all they hold let go. */
  private end() {
    this.enough();
    const ended = this.workers;
    this.workers = [];
    for (const w of ended) w.terminate();
  }
  private readonly left = () => {
    if (!this.done) this.end();
  };
  private readonly back = (e: PageTransitionEvent) => {
    if (e.persisted && !this.done && !this.closed) this.start();
  };
  close(): void {
    this.closed = true;
    this.onChange = null;
    this.end();
    globalThis.removeEventListener?.('pagehide', this.left);
    globalThis.removeEventListener?.('pageshow', this.back);
  }
}
