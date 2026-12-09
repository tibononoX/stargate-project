// The planet's map made apart from the page (lod.ts; the owner's request, 2026-12-09): its first level and where its gate stands on it (place.ts), then
// its finer levels' tiles as they are asked for, the most needed first, each as soon as it is made. Nothing of it holds the page.
import { tileOf, TILE_SIDE, WET, type GlobeMap, type MapPlan, type TileKey } from './globeMap.ts';
import type { FromMap, ToMap } from './mapClient.ts';
import { worldMap } from './worldMap.ts';

let made: { plan: MapPlan; map: GlobeMap } | null = null;
let queue: TileKey[] = [];
let busy = false;
const post = (m: FromMap, transfer: Transferable[] = []) => (self as unknown as Worker).postMessage(m, transfer);

self.onmessage = (e: MessageEvent<ToMap>) => {
  const m = e.data;
  if (m.kind === 'start') {
    const { map, plan, placed } = worldMap(m.seed, m.tuning);
    made = { map, plan };
    // (A copy of its cells goes: the tiles' rain is read from its own.)
    const cells = map.cells.slice();
    post({ kind: 'map', map: { ...map, cells }, placed }, [cells.buffer]);
    return work();
  }
  queue = m.keys;
  work();
};

function work() {
  if (busy || !made) return;
  busy = true;
  setTimeout(next, 0);
}
function next() {
  const key = queue.shift();
  if (!key || !made) {
    busy = false;
    return;
  }
  const water = new Float32Array(TILE_SIDE * TILE_SIDE * WET);
  const data = tileOf(made.plan, made.map, key, water);
  post({ kind: 'tile', key, data, water }, [data.buffer, water.buffer]);
  // (Between two tiles, a newer list of what is wanted may come.)
  setTimeout(next, 0);
}
