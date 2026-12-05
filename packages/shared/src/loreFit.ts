// Whether a seed's world fits a canon world (lore.ts): the seed found once for each, kept in loreSeeds.ts, gives the
// world canon shows. What canon says is kept: its land (the biome, under the sea or underground too), whether people
// can breathe there unprotected (the air above the water, for a gate under the sea), its moons and suns where canon
// counts them, a gas giant only where canon puts one in its sky, a black hole for a sun or a world locked to its star
// where canon says so (loreWorlds.ts LORE_SKIES). What canon shows without saying is kept too: a Sun-like star over the
// worlds people live on (their plants green, as on screen; a dimmer one may hold a locked world), an ordinary star over
// the others, one sun in the sky unless canon gives two. Pure.
import { seededPlanet, skyClock } from './environment.js';
import { planetGiant } from './giant.js';
import { survival } from './limits.js';
import type { LorePlanet } from './lore.js';
import { LORE_SKIES } from './loreWorlds.js';
import { seededStars } from './stars.js';
import { starSystem } from './system.js';

/** What a seed's world can miss of a canon one. */
export type LoreMiss = 'biome' | 'air' | 'moons' | 'suns' | 'star' | 'giant' | 'locked';

/** A world the game can show moons for: at most 3 (environment.ts). */
export const MAX_LORE_MOONS = 3;

/** The light of a Sun-like star (K): plants green under it (palette.ts plantColor), the sky as on screen. */
export const SUNLIKE_LIGHT: [number, number] = [5300, 6500];

/** The light a world locked to its star can live by: no Sun-like star holds one close enough (system.ts tidalLock). */
export const LOCKED_LIGHT: [number, number] = [3000, 6500];

/** Whether canon puts a gas giant in the world's sky. */
export const loreGiant = (world: Pick<LorePlanet, 'notes'>) => /gas giant/i.test(world.notes);

/** What the seed's world misses of `world` (none: it fits). */
export function loreMisses(world: Pick<LorePlanet, 'name' | 'biome' | 'hostile' | 'moons' | 'suns' | 'notes'>, seed: number): LoreMiss[] {
  const misses: LoreMiss[] = [];
  const env = seededPlanet(seed);
  if (env.biome !== world.biome) misses.push('biome');
  const sky = LORE_SKIES[world.name] ?? {};
  const stars = seededStars(seed);
  const suns = world.suns ?? 1;
  const twoSuns = stars.layout === 'close pair' || stars.layout === 'triple';
  if (suns >= 2 ? stars.layout !== 'close pair' : twoSuns) misses.push('suns');
  const lit = stars.stars.slice(0, stars.lit);
  const light = stars.light.temperature;
  const range = sky.locked ? LOCKED_LIGHT : SUNLIKE_LIGHT;
  if (sky.star === 'black hole') {
    if (lit.length !== 1 || lit[0]!.kind !== 'black hole') misses.push('star');
  } else if (lit.some((s) => s.kind !== 'main') || (!world.hostile && (light < range[0] || light > range[1]))) misses.push('star');
  if (world.moons !== null && env.moons !== Math.min(MAX_LORE_MOONS, world.moons)) misses.push('moons');
  if ((planetGiant(seed, env) !== null) !== loreGiant(world)) misses.push('giant');
  // Locked with the gate on its night side: its sun forever down there.
  if (sky.locked === 'night' && (env.day.locked === undefined || skyClock(env, seed, 0).sun.altitude >= 0)) misses.push('locked');
  // The air last: the costliest to work out. Under the sea, the air above the water (people come up to it).
  if (misses.length === 0) {
    const problems = survival(env, starSystem(env, seed).planet.gravity).filter((p) => p !== 'underwater');
    if (world.hostile ? problems.length === 0 : problems.length > 0) misses.push('air');
  }
  return misses;
}
