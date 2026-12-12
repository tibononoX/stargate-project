// A planet's ground baked apart from the page (surfaceTexture.ts, surfaceBake.ts; the owner's request, 2026-12-09): its map made again here, then its
// faces' tiles of the finer level, those along their edges first, each sent on (the workers of the faces next to them read a few cells across); once the
// tiles along the next faces' edges have come too, each face's texels and their smaller copies, each sent as soon as it is made. Nothing of it holds the page.
// Its tiles are made here: on a graphics card of its own where the browser compiles its program aside (glTiles.ts), on the processor elsewhere and
// while that program compiles; the page also sends those the map's worker's card made first (surfaceBake.ts: the page's only card where the browser
// does not compile aside: Floorp), so between its own it lets in what has come, and never makes one it has.
import { mapAt, tileOf, TILE_SIDE, WET, type GlobeMap, type MapPlan, type TileKey } from '../camera/globeMap.ts';
import { TileMaker } from '../camera/glTiles.ts';
import type { Tuning } from '../camera/tuning.ts';
import { worldMap } from '../camera/worldMap.ts';
import type { Palette } from './surface.ts';
import { bakeFace, FaceGrids, mipsOf, tilesFor, yearMips, yearTexels, type YearTexels } from './surfaceTexture.ts';

export type ToBake =
  | { kind: 'start'; seed: number; tuning: Tuning; faces: number[]; side: number; level: number; palette: Palette; card: boolean }
  | { kind: 'tile'; key: TileKey; data: Float32Array; water: Float32Array };
export type FromBake = { kind: 'tile'; key: TileKey; data: Float32Array; water: Float32Array } | { kind: 'made'; key: TileKey } | { kind: 'face'; face: number; mips: Uint8ClampedArray[]; year: YearTexels[] };

const post = (m: FromBake, transfer: Transferable[] = []) => (self as unknown as Worker).postMessage(m, transfer);
const idOf = (k: TileKey) => `${k.face}:${k.i}:${k.j}`;

let job: { map: GlobeMap; plan: MapPlan; grids: FaceGrids; start: Extract<ToBake, { kind: 'start' }>; waiting: Map<number, Set<string>> } | null = null;
/** How long its own tiles are made in a row before what has come is let in, ms (a tile on the processor is longer; one on a card far shorter than a timer's wait). */
const LET_IN = 30;
/** Tiles from the other workers, or the card's, that came before this one's map was made. */
const early: Extract<ToBake, { kind: 'tile' }>[] = [];

self.onmessage = (e: MessageEvent<ToBake>) => {
  const m = e.data;
  if (m.kind === 'tile') {
    if (!job) return void early.push(m);
    return got(m.key, m.data, m.water);
  }
  void start(m);
};

async function start(m: Extract<ToBake, { kind: 'start' }>) {
  const { map, plan } = worldMap(m.seed, m.tuning);
  const grids = new FaceGrids(m.level);
  const maker = m.card ? TileMaker.for(plan, map, false) : null;
  // What each of its faces still waits for: its own tiles and those along the next faces' edges.
  const waiting = new Map(m.faces.map((f) => [f, new Set([...tilesFor(f, m.level).own, ...tilesFor(f, m.level).others].map(idOf))] as const));
  job = { map, plan, grids, start: m, waiting };
  for (const t of early.splice(0)) got(t.key, t.data, t.water);
  // Its faces' tiles, all their edges' first: the other workers wait for those.
  const all = m.faces.map((f) => tilesFor(f, m.level).own);
  const T = Math.sqrt(all[0]?.length ?? 0);
  const edges = 4 * T - 4;
  let letIn = performance.now();
  for (const key of [...all.flatMap((own) => own.slice(0, edges)), ...all.flatMap((own) => own.slice(edges))]) {
    if (performance.now() - letIn > LET_IN) {
      // (Not an animation: what the page has sent meanwhile, the map's worker's card's tiles, let in.)
      await new Promise((done) => setTimeout(done, 0));
      letIn = performance.now();
    }
    if (grids.holds(key)) continue;
    const water = new Float32Array(TILE_SIDE * TILE_SIDE * WET);
    const data = maker?.tile(key, water) ?? tileOf(plan, map, key, water);
    got(key, data, water);
    post({ kind: 'made', key });
    if (key.i === 0 || key.j === 0 || key.i === T - 1 || key.j === T - 1) post({ kind: 'tile', key, data, water }, [data.buffer, water.buffer]);
  }
}

/** A tile come or made (the first of each alone): into its faces' numbers; any face that has all it needs, baked. */
function got(key: TileKey, data: Float32Array, water: Float32Array) {
  const j = job!;
  if (j.grids.holds(key)) return;
  j.grids.add(key, data, water);
  const id = idOf(key);
  for (const [face, left] of j.waiting) {
    if (!left.delete(id) || left.size) continue;
    j.waiting.delete(face);
    const { side, palette } = j.start;
    const year = yearTexels(side);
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
      year,
    );
    const [mips, years] = [mipsOf(texels, side), yearMips(year, side)];
    post({ kind: 'face', face, mips, year: years }, [...mips.map((t) => t.buffer), ...years.flatMap((y) => [y.chill.buffer, y.plants.buffer])]);
  }
}
