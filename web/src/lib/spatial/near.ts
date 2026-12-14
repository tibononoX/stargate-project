// The soundscape as heard where the ear is in a 3D world (docs/SOUND_PLAN.md part 06, "The planet's sound from the land round the ear"; the owner,
// 2026-12-11): the planet's own sound world, but what lives, grows and lies on the ground the land's there (the 2D sound world of the biome its cover
// is painted after: its life, its plants, its ground and what that ground does), its water the land's own (the sea's shore, as far as it is and from
// its side), what the whole planet does (its aurora, its tremors) the planet's. Pure.
import type { Feature } from '../ambience/ground.ts';
import type { SoundWorld } from '../ambience/world.ts';

/** The water a biome's 2D scene stands by (its swamp's or bog's pools, its beach's surf, the sea over it): in a 3D world the land's own instead. */
const WATERY = new Set<string>(['lapping', 'bubbles', 'shrimp']);
export const watery = (f: Feature) => f.kind === 'surf' || f.kind === 'sea' || (f.kind === 'texture' && WATERY.has(f.texture.id));
/** What the whole planet does, wherever one is on it. */
export const planetWide = (f: Feature) => f.kind === 'aurora' || f.kind === 'tremors';
/** No surf is heard from farther than this (m). */
export const SURF_REACH = 800;

/**
 * The sound world where the ear is: `planet`'s (its air, its land, its sky), with `there`'s life, plants, ground and what its ground does (`there`:
 * the 2D sound world of the land's cover under the ear), its water `shore`'s (the sea's nearest shore: how far, m, and from which side, -1 left to
 * 1 right; none: none near), the swell's period `swell` s. Only in the open air: under the sea, in a cave, in a room, the planet's as it is.
 */
export function worldNear(planet: SoundWorld, there: SoundWorld, shore: { far: number; side: number } | null, swell: number): SoundWorld {
  if (planet.kind !== 'open' || there.kind !== 'open') return planet;
  const surf: Feature[] = shore && shore.far < SURF_REACH ? [{ kind: 'surf', seed: planet.seed, period: swell, cliffs: false, far: shore.far, side: shore.side }] : [];
  return {
    ...planet,
    biome: there.biome,
    variant: there.variant,
    ground: there.ground,
    cover: there.cover,
    life: there.life,
    grains: there.grains,
    features: [...there.features.filter((f) => !watery(f) && !planetWide(f)), ...planet.features.filter(planetWide), ...surf],
  };
}
