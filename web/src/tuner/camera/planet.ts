// Which planet the free camera's world is: its seed, its environment, its body. Pure.
import { planetBody, seededPlanet, type Environment } from '@stargate/shared';

export const SEED = 3000;
/** The seed's own world, as the game has it: what its map is made from (its biome first, till TERRAIN_RULES section 0's step 7). */
export const SEEDED = seededPlanet(SEED);
export const BODY = planetBody(SEEDED, SEED);
/**
 * Its world where its gate stands (place.ts, docs/TERRAIN_PLAN.md phase 6): the seed's own till its planet is made, then its latitude and its biome its
 * gate's place's (`placeWorld`); what is worked out from it told (`onPlaced`).
 */
export let ENV: Environment = SEEDED;
const told: (() => void)[] = [];
export function placeWorld(env: Environment): void {
  ENV = env;
  for (const f of told) f();
}
export const onPlaced = (f: () => void) => void told.push(f);
