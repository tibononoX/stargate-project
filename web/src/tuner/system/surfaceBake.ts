// A planet's ground baked into its texture apart from the page (surfaceTexture.ts, surfaceWorker.ts; the owner's request, 2026-12-09: "render the
// planet's highest LOD on initial load, then regenerate it on Apply"): its six faces shared among a few workers, each making its faces' tiles of the
// finer level, those along their edges sent on here to the workers of the faces next to them, then its faces' texels; each face shown as it comes.
// Where there is no worker, nothing is baked: its colours stay worked out at each pixel.
import { levelSize, TILE, type TileKey } from '../camera/globeMap.ts';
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
  private readonly workers: Worker[] = [];
  private tiles = 0;
  private readonly total: number;

  constructor(made: Made, side = SIDE, level = LEVEL) {
    this.baked = new Baked(side, level);
    const T = levelSize(level) / TILE;
    this.total = 6 * T * T;
    if (typeof Worker === 'undefined') return;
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
    for (let w = 0; w < n; w++) {
      const worker = new Worker(new URL('./surfaceWorker.ts', import.meta.url), { type: 'module' });
      worker.onmessage = (e: MessageEvent<FromBake>) => {
        const m = e.data;
        if (m.kind === 'tile') {
          for (const to of needs.get(idOf(m.key)) ?? []) if (to !== w) this.workers[to]!.postMessage(m satisfies ToBake);
          return;
        }
        if (m.kind === 'made') this.tiles++;
        else this.baked.faces[m.face] = m.mips;
        this.progress = 0.75 * (this.tiles / this.total) + 0.25 * (this.baked.count / 6);
        this.onChange?.();
      };
      this.workers.push(worker);
    }
    this.workers.forEach((worker, w) =>
      worker.postMessage({ kind: 'start', seed: made.seed, tuning: made.tuning, faces: [0, 1, 2, 3, 4, 5].filter((f) => owner(f) === w), side, level, palette } satisfies ToBake),
    );
  }
  /** Whether all of it is made. */
  get done(): boolean {
    return this.baked.count === 6;
  }
  close(): void {
    this.onChange = null;
    for (const w of this.workers) w.terminate();
  }
}
