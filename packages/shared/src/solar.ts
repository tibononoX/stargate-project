// Earth and the Solar System as they are (the owner's request, 2026-12-05: the planet info and the star system shown for
// the current planet; Earth's world is not a seed's; 2026-12-06: "make earth system realistic", in the scene viewer too).
// Earth is the game's home, its gate at Stargate Command: its landscape is never drawn in the game (the alarm), so it
// never had a world of its own, and the one its seed would give (a heath round a white dwarf) is not Earth. Its figures
// here are the real ones, rounded: NASA's planetary fact sheets. `world: 'earth'` makes its sky the real one: its sun,
// its Moon and its planets on their own orbits (ephemeris.ts), the hour and the season Cheyenne Mountain's, all of it
// run at the game's pace (`EARTH_PACE`). Pure; nothing of the game's other files is needed to make it, so any may read it.
import type { Rgb } from './color.js';
import type { Environment } from './environment.js';
import { EARTH_PACE } from './ephemeris.js';
import type { BodyAir } from './sky.js';
import type { Star } from './stars.js';
import type { PlanetBody, StarSystem, SystemPlanet } from './system.js';

/** Earth where its gate stands: under Cheyenne Mountain (Colorado, 38.7° N), a granite massif among pine woods. */
export const EARTH_ENVIRONMENT: Environment = {
  biome: 'forest',
  rock: 'granite',
  detail: 0.6,
  sky: 'atmosphere',
  // (environment.ts's Earth-like air.)
  atmosphere: { pressure: 1, gases: { n2: 0.78, o2: 0.209, ar: 0.0093, co2: 0.0004, ch4: 0.0000018, h2o: 0.01, so2: 0 }, dust: 0.03, haze: 0, clouds: 0.4 },
  star: { temperature: 5772, insolation: 1 },
  // Its day and its year at the game's pace: its local time 104.85 degrees west, its year from the spring equinox (20 March
  // 2026, 14:46 UTC), as ephemeris.ts `solarTime` has them.
  day: { minutes: 1440 / EARTH_PACE, offset: 0.70875, latitude: 38.7 },
  year: { hours: 8766 / EARTH_PACE, tilt: 23.44, offset: 0.82515 },
  moons: 1,
  giant: 'none',
  mount: 'buried',
  world: 'earth',
};

/** Earth's year in the game, real hours, and its axis's tilt, degrees. */
export const EARTH_YEAR = { hours: 8766 / EARTH_PACE, tilt: 23.4 };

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
  regime: 'plates',
  magnetic: 1,
  tectonics: true,
  dayHours: 23.93,
  retrograde: false,
  scaleHeight: 8.5,
  habitability: 1,
  life: 'complex',
  oval: { equatorward: 64, poleward: 74 },
};

const look = (air: BodyAir, hex: string, albedo: number): { air: BodyAir; color: Rgb; albedo: number } => {
  const n = parseInt(hex, 16);
  return { air, color: { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 }, albedo };
};
/** What each looks like from afar: its air, its colour, how much of the sunlight it sends back. */
export const SOLAR_LOOKS: Record<string, { air: BodyAir; color: Rgb; albedo: number }> = {
  mercury: look('none', '9b8f86', 0.14),
  venus: look('thick', 'ead9b0', 0.69),
  earth: look('earthlike', '4f78a8', 0.43),
  moon: look('none', '9c9890', 0.12),
  mars: look('thin', 'c1703f', 0.17),
  jupiter: look('giant', 'd8b88e', 0.54),
  saturn: look('giant', 'e3cf9a', 0.5),
  uranus: look('ice giant', 'b4dde2', 0.49),
  neptune: look('ice giant', '5f8fd8', 0.44),
  pluto: look('none', 'cdb49a', 0.52),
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
  orbit: { distance: 1, periodDays: 365.25, starlight: 1, tides: 0, yearHours: EARTH_YEAR.hours, tilt: EARTH_YEAR.tilt, locked: false },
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
