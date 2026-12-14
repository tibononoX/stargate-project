// A world's 3D map made whole, for the map's worker (mapWorker.ts) and in place where there is none (mapClient.ts): kept apart from the client, so that
// the worker's code never names the worker.
import { starSystem } from '@stargate/shared';
import { FACE, globePlan, type GlobeMap, type MapPlan, type V3 } from './globeMap.ts';
import { systemOfPlanet, worldOfMoon, worldOfPlanet } from './otherWorld.ts';
import { dangersOf, drawnOf, placeAt, placeGate, type Placed } from './place.ts';
import { tunedWorld, type Tuning } from './tuning.ts';

/**
 * Which world of a seed's system: another planet than its gate's (`body`, its place in the system's planets: docs/real-sky-plan/10 phase 8) or a moon (its
 * id: docs/real-sky-plan/11 phase 5), and where one comes down on it (`at`, a way on its map; none, a place drawn as a gate's is).
 */
export type Body = { body: number | string; at: V3 | null };
/** A world's first level, what it was made of and where its gate stands: from its seed and what is set by hand over it (tuning.ts); or another planet's. */
export function worldMap(seed: number, tuning: Tuning = {}, other: Body | null = null): { map: GlobeMap; plan: MapPlan; placed: Placed } {
  const own = other && (typeof other.body === 'string' ? worldOfMoon(seed, other.body) : worldOfPlanet(seed, other.body));
  if (other && own) {
    const system = starSystem(tunedWorld(seed, {}).env, seed);
    const { map, plan } = globePlan(own.env, own.seed, own.body, system.star.age, FACE, tuning, own.orbit);
    const dangers = dangersOf(own.env, systemOfPlanet(system, own));
    const placed = other.at ? placeAt(map, own.env, own.body.gravity, dangers, drawnOf(map), other.at) : placeGate(map, own.env, own.seed, own.body.gravity, dangers, drawnOf(map), plan);
    return { map, plan, placed };
  }
  const { env, body, age } = tunedWorld(seed, tuning);
  const { map, plan } = globePlan(env, seed, body, age, FACE, tuning);
  return { map, plan, placed: placeGate(map, env, seed, body.gravity, dangersOf(env, starSystem(env, seed)), drawnOf(map), plan) };
}
