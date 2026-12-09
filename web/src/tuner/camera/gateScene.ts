// What the gate's 2D scene shows ahead of it (lib/terrain.ts buildTerrain: its ranges, as a computer's screen has it, 1920 by 1080), for placing it on its
// planet's map (globeMap.ts placeGate); kept apart, so that the map's worker (mapWorker.ts) never loads the 2D scene's code.
import { surfaceTemperature, type Environment, type PlanetBody } from '@stargate/shared';
import { buildTerrain } from '../../lib/terrain.ts';
import { crestsOf, placeGate, type GatePlace, type GlobeMap, type SceneRange } from './globeMap.ts';

export function sceneOf(env: Environment, seed: number, body: PlanetBody): SceneRange[] {
  return buildTerrain({ seed, environment: env, width: 1920, height: 1080, viewportWidth: 1920, temperature: surfaceTemperature(env), gravity: body.gravity }).ranges.map(({ form, distance, elevation }) => ({ form, distance, elevation }));
}
/** A world's gate on its map, placed by its 2D scene; its ranges' crests counted as `crests` m each share of mountains. */
export function gateOn(map: GlobeMap, env: Environment, seed: number, body: PlanetBody): { scene: SceneRange[]; place: GatePlace; crests: number } {
  const scene = sceneOf(env, seed, body);
  return { scene, place: placeGate(map, env, scene, crestsOf(map)), crests: crestsOf(map) };
}
