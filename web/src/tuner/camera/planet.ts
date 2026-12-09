// Which planet the free camera's world is: its seed, its environment, its body. Pure.
import { planetBody, seededPlanet } from '@stargate/shared';

export const SEED = 3000;
export const ENV = seededPlanet(SEED);
export const BODY = planetBody(ENV, SEED);
