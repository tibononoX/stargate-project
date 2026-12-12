// Which planet the free camera's world is: its seed, its environment, its body, its gate's address. Pure.
import { planetBody, seededPlanet, type Environment } from '@stargate/shared';
import { gateOfSeed } from './gates.ts';

/** Seed 3000's, or the world asked for (`?seed=`: docs/LAND_UP_CLOSE_PLAN.md phase 0, the owner's D1): read before anything bakes its radius into a shader. */
export const DEFAULT_SEED = 3000;
const asked = typeof location === 'undefined' ? NaN : Number(new URLSearchParams(location.search).get('seed') ?? NaN);
export const SEED = Number.isInteger(asked) && asked >= 0 ? asked : DEFAULT_SEED;
/** The seed's own world, as the game has it: what its map is made from (its biome first, till TERRAIN_RULES section 0's step 7). */
export const SEEDED = seededPlanet(SEED);
export const BODY = planetBody(SEEDED, SEED);
/** Its gate's address and point of origin. */
export const GATE = gateOfSeed(SEED);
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
