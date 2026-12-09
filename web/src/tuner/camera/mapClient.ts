// The page's side of the map's worker (mapWorker.ts): its first level asked for, then the tiles its levels need (lod.ts), each handed over as it comes. Where
// there is no worker, the same made on the page, a tile a beat.
import { seededPlanet, starSystem } from '@stargate/shared';
import { crestsOf, globePlan, placeGate, tileOf, TILE_SIDE, WET, type GatePlace, type GlobeMap, type MapPlan, type SceneRange, type TileKey } from './globeMap.ts';

export type ToMap = { kind: 'start'; seed: number; scene: SceneRange[] | null } | { kind: 'want'; keys: TileKey[] };
export type FromMap = { kind: 'map'; map: GlobeMap; place: GatePlace | null } | { kind: 'tile'; key: TileKey; data: Float32Array; water: Float32Array };

export class MapClient {
  /** Its first level, and where its gate stands on it (when its 2D scene was given). */
  readonly ready: Promise<{ map: GlobeMap; place: GatePlace | null }>;
  /** Each tile, as it comes: its land, its water. */
  onTile: ((key: TileKey, data: Float32Array, water: Float32Array) => void) | null = null;
  private worker: Worker | null = null;
  private inPlace: { plan: MapPlan; map: GlobeMap; queue: TileKey[]; timer: number } | null = null;

  constructor(seed: number, scene: SceneRange[] | null) {
    if (typeof Worker !== 'undefined') {
      const worker = new Worker(new URL('./mapWorker.ts', import.meta.url), { type: 'module' });
      this.worker = worker;
      this.ready = new Promise((resolve) => {
        worker.onmessage = (e: MessageEvent<FromMap>) => {
          const m = e.data;
          if (m.kind === 'map') resolve({ map: m.map, place: m.place });
          else this.onTile?.(m.key, m.data, m.water);
        };
      });
      worker.postMessage({ kind: 'start', seed, scene } satisfies ToMap);
      return;
    }
    const env = seededPlanet(seed);
    const system = starSystem(env, seed);
    const { map, plan } = globePlan(env, seed, system.planet, system.star.age);
    this.inPlace = { plan, map, queue: [], timer: 0 };
    this.ready = Promise.resolve({ map, place: scene ? placeGate(map, env, scene, crestsOf(map)) : null });
  }

  /** The tiles wanted now, the most needed first (those already there left out by whoever asks): in place of those asked for before. */
  want(keys: TileKey[]): void {
    if (this.worker) return this.worker.postMessage({ kind: 'want', keys } satisfies ToMap);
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

  close(): void {
    this.worker?.terminate();
    if (this.inPlace?.timer) clearTimeout(this.inPlace.timer);
  }
}
