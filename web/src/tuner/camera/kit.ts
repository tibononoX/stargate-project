// What a world can have, worked out once from its facts (docs/biomes-plan/02, "A world's kit"; phase 1): liquid water, plants, alien life. Play in 3D's
// own: the 2D game reads the shared `planetBody`'s life, by its gate's biome, which is not changed for this (CLAUDE.md: the 2D game is a separate game).
import { ALIEN_BIOMES, hasWater, type Environment, type PlanetBody } from '@stargate/shared';

export type Kit = {
  /** Liquid water: seas, lakes, rivers, rain, snow and ice. A world of lava from pole to pole has its water as steam (geology.ts `seaShare`). */
  water: boolean;
  /** Plants on its land: grass, shrubs and trees. */
  plants: boolean;
  /** Its life of no Earth's (the five alien families, the biomes plan's part 04): drawn as the Earth's till its phase 10. */
  alien: boolean;
};
/**
 * So much oxygen in its air, and liquid water, and it has plants (the owner's decision B1, 2026-12-12, "Air and water decide": only something living keeps
 * that much there; two thirds of the worlds without complex life have it). Not on a crystal world, whose microbes are its life.
 */
export const OXYGEN_FOR_PLANTS = 0.1;
/** Its kit; `life`: its life as set by hand (the planet viewer's numbers), over what its facts say. */
export function kitOf(env: Environment, body: Pick<PlanetBody, 'life' | 'regime'>, life?: PlanetBody['life']): Kit {
  const water = hasWater(env) && body.regime !== 'heatpipe';
  const grows = life !== undefined ? life === 'complex' : env.biome !== 'crystal' && (body.life === 'complex' || env.atmosphere.gases.o2 >= OXYGEN_FOR_PLANTS);
  return { water, plants: water && grows, alien: (ALIEN_BIOMES as readonly string[]).includes(env.biome) };
}
