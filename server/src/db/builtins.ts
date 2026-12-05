// The three built-in planets, as legacy/backend/planets.sql seeds them (public data), Abydos and Tollan the canon
// worlds (shared loreWorlds.ts) with their canon seeds and their land's colours. Production gets them from the import
// (then db/lore.ts gives them their seeds); a fresh development or test database gets them from `seedBuiltinPlanets`.
import { LORE_SEEDS, biomeColors, seededPlanet } from '@stargate/shared';
import type { NewPlanet, Repositories } from './repositories.js';

/** A canon world's seed and its land's colours. */
const canon = (lore: string) => {
  const seed = LORE_SEEDS[lore]![0]!;
  const land = biomeColors(seededPlanet(seed), seed);
  return { seed, frontColor: land.front, midColor: land.mid, lore };
};

const SAND_FRONT = 'linear-gradient(0deg, rgb(201, 168, 92) 0%, rgba(255, 209, 136, 1) 40%)';
const SAND_MID = 'linear-gradient(0deg, rgb(255, 235, 199) 0%, rgb(255, 193, 136) 50%)';
export const BLUE_SKY = 'linear-gradient(0deg, rgba(211,242,255,1) 0%, rgba(136,199,255,1) 100%)';

export const BUILTIN_PLANETS: readonly (NewPlanet & { id: number })[] = [
  {
    id: 1,
    name: 'Earth',
    seed: 0,
    frontColor: SAND_FRONT,
    midColor: SAND_MID,
    skyColor: BLUE_SKY,
    gateAddress: 'bZEjKc',
    pooGlyphId: 1,
    dialMode: 'earth',
    ownerId: null,
    hasIris: true,
    alarm: true,
  },
  {
    id: 2,
    name: 'Abydos',
    ...canon('Abydos'),
    skyColor: BLUE_SKY,
    gateAddress: 'aGOfLd',
    pooGlyphId: 40,
    dialMode: 'dhd',
    ownerId: null,
  },
  {
    id: 3,
    name: 'Tollan',
    ...canon('Tollan (planet)'),
    skyColor: 'linear-gradient(0deg, rgba(218,213,223,1) 0%, rgba(186,223,255,1) 100%)',
    gateAddress: 'FgakKR',
    pooGlyphId: 2,
    dialMode: 'dhd',
    ownerId: null,
  },
];

/** Adds the built-in planets to an empty database. Returns how many were added (0 if any planet exists). */
export function seedBuiltinPlanets(repos: Repositories): number {
  if (repos.planets.count() > 0) return 0;
  repos.transaction(() => {
    for (const planet of BUILTIN_PLANETS) repos.planets.create(planet);
  });
  return BUILTIN_PLANETS.length;
}
