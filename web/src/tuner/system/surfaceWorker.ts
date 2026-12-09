// A planet's ground baked apart from the page (surfaceTexture.ts, surfaceBake.ts; the owner's request, 2026-12-09): its map made again here, then its
// faces' tiles of the finer level, those along their edges first, each sent on (the workers of the faces next to them read a few cells across); once the
// tiles along the next faces' edges have come too, each face's texels and their smaller copies, each sent as soon as it is made. Nothing of it holds the page.
import { mapAt, tileOf, TILE_SIDE, WET, type GlobeMap, type MapPlan, type TileKey } from '../camera/globeMap.ts';
import { TileMaker } from '../camera/glTiles.ts';
import type { Tuning } from '../camera/tuning.ts';
import { worldMap } from '../camera/worldMap.ts';
import type { Palette } from './surface.ts';
import { bakeFace, FaceGrids, mipsOf, tilesFor } from './surfaceTexture.ts';

export type ToBake =
  | { kind: 'start'; seed: number; tuning: Tuning; faces: number[]; side: number; level: number; palette: Palette }
  | { kind: 'tile'; key: TileKey; data: Float32Array; water: Float32Array };
export type FromBake = { kind: 'tile'; key: TileKey; data: Float32Array; water: Float32Array } | { kind: 'made' } | { kind: 'face'; face: number; mips: Uint8ClampedArray[] };

const post = (m: FromBake, transfer: Transferable[] = []) => (self as unknown as Worker).postMessage(m, transfer);
const idOf = (k: TileKey) => `${k.face}:${k.i}:${k.j}`;

let job: { map: GlobeMap; plan: MapPlan; grids: FaceGrids; start: Extract<ToBake, { kind: 'start' }>; waiting: Map<number, Set<string>> } | null = null;
/** Tiles from the other workers that came before this one's map was made. */
const early: Extract<ToBake, { kind: 'tile' }>[] = [];

self.onmessage = (e: MessageEvent<ToBake>) => {
  const m = e.data;
  if (m.kind === 'tile') {
    if (!job) return void early.push(m);
    return got(m.key, m.data, m.water);
  }
  const { map, plan } = worldMap(m.seed, m.tuning);
  const grids = new FaceGrids(m.level);
  // (Its tiles on the graphics card where it can: the processor's while the card's program compiles.)
  const maker = TileMaker.for(plan, map);
  // What each of its faces still waits for: its own tiles and those along the next faces' edges.
  const waiting = new Map(m.faces.map((f) => [f, new Set([...tilesFor(f, m.level).own, ...tilesFor(f, m.level).others].map(idOf))] as const));
  job = { map, plan, grids, start: m, waiting };
  for (const t of early.splice(0)) got(t.key, t.data, t.water);
  // Its faces' tiles, all their edges' first: the other workers wait for those.
  const all = m.faces.map((f) => tilesFor(f, m.level).own);
  const T = Math.sqrt(all[0]?.length ?? 0);
  const edges = 4 * T - 4;
  for (const key of [...all.flatMap((own) => own.slice(0, edges)), ...all.flatMap((own) => own.slice(edges))]) {
    const water = new Float32Array(TILE_SIDE * TILE_SIDE * WET);
    const data = maker?.tile(key, water) ?? tileOf(plan, map, key, water);
    got(key, data, water);
    post({ kind: 'made' });
    if (key.i === 0 || key.j === 0 || key.i === T - 1 || key.j === T - 1) post({ kind: 'tile', key, data, water }, [data.buffer, water.buffer]);
  }
};

/** A tile come or made: into its faces' numbers; any face that has all it needs, baked. */
function got(key: TileKey, data: Float32Array, water: Float32Array) {
  const j = job!;
  j.grids.add(key, data, water);
  const id = idOf(key);
  for (const [face, left] of j.waiting) {
    if (!left.delete(id) || left.size) continue;
    j.waiting.delete(face);
    const { side, palette } = j.start;
    const texels = bakeFace(
      face,
      side,
      palette,
      (q, m, w) => {
        // (Where a tile has not come, the first level's: never so far as its edges' tiles reach.)
        if (j.grids.read(q, m, w)) return;
        mapAt(j.map.cells, j.map.size, q, m);
        mapAt(j.map.wet, j.map.size, q, w);
      },
      (d, k) => mapAt(j.map.climate, j.map.size, d, k),
    );
    const mips = mipsOf(texels, side);
    post({ kind: 'face', face, mips }, mips.map((t) => t.buffer));
  }
}
