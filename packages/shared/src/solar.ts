// Earth and the Solar System as they are (the owner's request, 2026-12-05: the planet info and the star system shown for
// the current planet; Earth's world is not a seed's). Earth is the game's home, its gate at Stargate Command: its
// landscape is never drawn (the alarm), so it never had a world of its own, and the one its seed would give (a heath
// round a white dwarf) is not Earth. Its figures here are the real ones, rounded: NASA's planetary fact sheets. Pure.
import { ATMOSPHERE_PRESETS, type Environment } from './environment.js';
import type { Star } from './stars.js';
import type { PlanetBody, StarSystem, SystemPlanet } from './system.js';

/** Earth where its gate stands: under Cheyenne Mountain (Colorado, 38.7° N), a granite massif among pine woods. */
export const EARTH_ENVIRONMENT: Environment = {
  biome: 'forest',
  rock: 'granite',
  variant: 'mixed',
  detail: 0.6,
  sky: 'atmosphere',
  atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere,
  star: { temperature: 5772, insolation: 1 },
  day: { minutes: 1440, offset: 0, latitude: 38.7 },
  moons: 1,
  mount: 'buried',
  world: 'chosen',
};

/** Earth's year, hours, and its axis's tilt, degrees: the real ones (a game year is 8 hours to 5 weeks). */
export const EARTH_YEAR = { hours: 8766, tilt: 23.4 };

export const SUN: Star = {
  id: 'sun',
  kind: 'main',
  spectral: 'G',
  temperature: 5772,
  mass: 1,
  luminosity: 1,
  radius: 1,
  age: 4.6,
  activity: 1,
  violence: 1,
  // Its eleven-year cycle, at the game's pace (a star's cycle is 30 to 600 real hours).
  cycleHours: 132,
  cycleOffset: 0,
};

export const EARTH_BODY: PlanetBody = {
  id: 'earth',
  radius: 1,
  radiusKm: 6371,
  mass: 1,
  density: 5.51,
  gravity: 1,
  escape: 11.19,
  iron: 0.32,
  core: 'molten',
  magnetic: 1,
  tectonics: true,
  scaleHeight: 8.5,
  habitability: 1,
  life: 'complex',
  oval: { equatorward: 64, poleward: 74 },
};

/** The eight planets and Pluto: distance (AU), radius (Earth's), moons; the light each gets is the Sun's at that distance. */
const PLANETS: [string, SystemPlanet['kind'], number, number, number][] = [
  ['Mercury', 'rocky', 0.387, 0.383, 0],
  ['Venus', 'rocky', 0.723, 0.949, 0],
  ['Earth', 'rocky', 1, 1, 1],
  ['Mars', 'rocky', 1.524, 0.532, 2],
  ['Jupiter', 'gas giant', 5.203, 11.21, 95],
  ['Saturn', 'gas giant', 9.537, 9.45, 146],
  ['Uranus', 'ice giant', 19.19, 4.01, 28],
  ['Neptune', 'ice giant', 30.07, 3.88, 16],
  ['Pluto', 'dwarf', 39.48, 0.187, 5],
];

/** The Solar System, as the star system map and the planet info read a system (shared system.ts StarSystem). */
export const SOLAR_SYSTEM: StarSystem = {
  id: 'system-sol',
  stars: [SUN],
  layout: 'single',
  separation: 0,
  star: SUN,
  orbit: { distance: 1, periodDays: 365.25, starlight: 1, tides: 0, yearHours: EARTH_YEAR.hours, locked: false },
  giant: null,
  planets: PLANETS.map(([name, kind, distance, radius, moons]) => ({
    id: name.toLowerCase(),
    name,
    kind,
    distance,
    insolation: Number((1 / distance ** 2).toPrecision(3)),
    radius,
    moons,
    gate: name === 'Earth',
    ringed: name === 'Saturn',
  })),
  planet: EARTH_BODY,
};
