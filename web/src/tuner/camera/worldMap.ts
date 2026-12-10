// A world's 3D map made whole, for the map's worker (mapWorker.ts) and in place where there is none (mapClient.ts): kept apart from the client, so that
// the worker's code never names the worker.
import { starSystem } from '@stargate/shared';
import { FACE, globePlan, type GlobeMap, type MapPlan } from './globeMap.ts';
import { dangersOf, drawnOf, placeGate, type Placed } from './place.ts';
import { tunedWorld, type Tuning } from './tuning.ts';

/** A world's first level, what it was made of and where its gate stands: from its seed and what is set by hand over it (tuning.ts). */
export function worldMap(seed: number, tuning: Tuning = {}): { map: GlobeMap; plan: MapPlan; placed: Placed } {
  const { env, body, age } = tunedWorld(seed, tuning);
  const { map, plan } = globePlan(env, seed, body, age, FACE, tuning);
  return { map, plan, placed: placeGate(map, env, seed, body.gravity, dangersOf(env, starSystem(env, seed)), drawnOf(map), plan) };
}
