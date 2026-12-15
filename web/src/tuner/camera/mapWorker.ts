// The planet's map made apart from the page (lod.ts; the owner's request, 2026-12-09): its first level and where its gate stands on it (place.ts), then
// its finer levels' tiles as they are asked for, the most needed first, each as soon as it is made: on the graphics card where it can (glTiles.ts; the
// owner's request, 2026-12-09), on the processor while the card's program compiles or where it cannot. Nothing of it holds the page.
// The page's one card is this worker's: the baked ground's tiles (system/surfaceBake.ts) are made here too, once what is wanted is, and only on the
// card (its own workers make theirs on the processor meanwhile, and take whichever comes first).
import { tileOf, TILE_SIDE, WET, type GlobeMap, type MapPlan, type TileKey } from './globeMap.ts';
import { prepareCard, TileMaker } from './glTiles.ts';
import type { FromMap, ToMap } from './mapClient.ts';
import { coversOf } from './coverMap.ts';
import { MapBounds } from './quadtree.ts';
import { worldMap } from './worldMap.ts';

let made: { run: number; plan: MapPlan; map: GlobeMap; maker: TileMaker | null } | null = null;
let queue: TileKey[] = [];
/** The baked ground's tiles still to make, taken from its end: its workers begin with its first. */
let baking: TileKey[] = [];
let busy = false;
const post = (m: FromMap, transfer: Transferable[] = []) => (self as unknown as Worker).postMessage(m, transfer);

// (The card's program asked for at once: it compiles while the first map is made. The page told whether other workers may have a card too.)
post({ kind: 'card', aside: prepareCard() });

self.onmessage = (e: MessageEvent<ToMap>) => {
  const m = e.data;
  if (m.kind === 'stop') {
    // (Its world let go; itself kept for the next, its card's program with it.)
    [made, queue, baking] = [null, [], []];
    return;
  }
  if (m.kind === 'start') {
    [made, queue, baking] = [null, [], []];
    const { map, plan, placed } = worldMap(m.seed, m.tuning, m.other ?? null);
    made = { run: m.run, map, plan, maker: TileMaker.for(plan, map) };
    // (A copy of its cells goes: the tiles' rain is read from its own.)
    const cells = map.cells.slice();
    post({ kind: 'map', run: m.run, map: { ...map, cells }, placed }, [cells.buffer]);
    // (And its covers, a copy: its own kept here for its tiles.)
    const covers = coversOf(map).slice();
    post({ kind: 'covers', run: m.run, covers }, [covers.buffer]);
    // (And its bounds for the planet terrain (quadtree.ts MapBounds, some 0.1 s): worked out here, not on the page in the beat it goes over to it.)
    const bounds = new MapBounds(map).parts();
    post({ kind: 'bounds', run: m.run, bounds }, bounds.levels.flatMap((l) => [l.low.buffer, l.high.buffer, l.mount.buffer]));
    return work();
  }
  // (An older world's list: passed over.)
  if (m.run !== made?.run) return;
  if (m.kind === 'bake') baking = m.keys;
  else queue = m.keys;
  work();
};

function work() {
  if (busy || !made) return;
  busy = true;
  setTimeout(next, 0);
}
/** Tiles made in a row before a newer list of what is wanted is looked for, ms: a timer's own wait (some 4 ms) is longer than a tile on the card. */
const ROW = 10;
/** How long before the card's program is asked after again, for the baked ground's tiles, ms. */
const ASK = 30;
function next() {
  const until = performance.now() + ROW;
  do {
    if (!made) {
      busy = false;
      return;
    }
    const { run, maker } = made;
    const key = queue.shift();
    if (key) {
      const water = new Float32Array(TILE_SIDE * TILE_SIDE * WET);
      const drawn = maker?.tile(key, water) ?? null;
      const data = drawn ?? tileOf(made.plan, made.map, key, water);
      post({ kind: 'tile', run, key, data, water, card: drawn !== null }, [data.buffer, water.buffer]);
      continue;
    }
    // The baked ground's, on the card alone: none without it, later while its program compiles.
    if (!baking.length || !maker || maker.gone) {
      [baking, busy] = [[], false];
      return;
    }
    if (!maker.ready) {
      // (Not an animation: the card's program asked after again.)
      setTimeout(next, ASK);
      return;
    }
    const water = new Float32Array(TILE_SIDE * TILE_SIDE * WET);
    const baked = baking.pop()!;
    const data = maker.tile(baked, water);
    if (data) post({ kind: 'baked', run, key: baked, data, water }, [data.buffer, water.buffer]);
  } while (performance.now() < until);
  // (Not an animation: between two rows of tiles, a newer list of what is wanted may come.)
  setTimeout(next, 0);
}
