// The planet details panel (features/PlanetDetails.tsx, the owner's request): what the planet is made of and
// what its sky does, in words and numbers, from its environment (the same one the landscape is drawn from): first its
// description (a canon world's from the series, then every world's in plain words: lib/planetStory.ts), the land and the day (a locked world's still sun, the year and its seasons, under the sea or
// underground), the world itself and whether people can live there, the air, the star system, the gate.
// Pure, so it is tested.
import {
  BIOME_LABELS,
  EARTH_ENVIRONMENT,
  EARTH_YEAR,
  SOLAR_SYSTEM,
  GASES,
  GAS_LABELS,
  ROCK_LABELS,
  SEASON_LABELS,
  SURVIVAL_MESSAGES,
  VARIANT_LABELS,
  WEATHER_LABELS,
  GIANT_LABELS,
  GIANT_ORBIT_LABELS,
  gateTemperature,
  isSeasonal,
  layoutName,
  planetGiant,
  giantCycle,
  normalizedGases,
  planetEnvironment,
  rockOf,
  seasonNow,
  skyClock,
  starName,
  starSystem,
  surfaceTemperature,
  survival,
  variantOf,
  weatherAt,
  yearLength,
  yearOf,
  type Environment,
  type GasGiant,
  type StarSystem,
} from '@stargate/shared';
import type { Planet } from './api.ts';
import { describePlanet, duration } from './planetStory.ts';
import { caveCloseness, realmOf } from './realms.ts';
import { planetClock } from './state.ts';

export { duration };

export type DetailRow = { label: string; value: string };
/** A section: its rows, and paragraphs before them (the description). */
export type DetailSection = { title: string; rows: DetailRow[]; text?: string[] };

/** A tidally locked world's day (none): where its sun stands for good, at the gate. */
export function lockedDay(altitude: number): string {
  const where =
    altitude >= 15 ? 'on its day side, the sun high for good' : altitude >= -2 ? 'in its twilight band, the sun forever low' : altitude >= -18 ? 'just past its twilight, the sun forever set' : 'deep in its endless night';
  return `None: tidally locked, ${where}`;
}

/** Distances in the star system, as people read them. */
const au = (d: number) => `${d < 0.1 ? d.toFixed(3) : d.toFixed(2)} AU`;

/** A share as a percentage: "78 %", "0.93 %", "0.04 %", "< 0.01 %". */
export function percent(x: number): string {
  const p = x * 100;
  if (p >= 10) return `${Math.round(p)} %`;
  if (p >= 1) return `${+p.toFixed(1)} %`;
  if (p >= 0.01) return `${+p.toFixed(2)} %`;
  return '< 0.01 %';
}

/** A pressure in bar, as people read it: "1 bar", "0.006 bar", "92 bar", "none". */
export function pressure(bar: number): string {
  if (bar <= 0) return 'None (vacuum)';
  if (bar >= 10) return `${Math.round(bar)} bar`;
  if (bar >= 0.1) return `${+bar.toFixed(2)} bar`;
  return `${+bar.toPrecision(2)} bar`;
}

/**
 * How the planet's gas giant moves in its sky: hanging still and swaying (tidally locked), or rising and
 * setting, coming back after a cycle a little longer than the day (real time, from the day's length).
 */
export function giantMotion(giant: GasGiant, dayMinutes: number): string {
  const cycle = giantCycle(giant);
  if (cycle === null) return 'Hangs in the sky (tidally locked), swaying a little each day';
  return `Rises and sets, back every ${duration(cycle * dayMinutes)} (real time)`;
}

/** The star's spectral class by its temperature (Harvard classes). */
export function starClass(kelvin: number): string {
  const [letter, name] =
    kelvin >= 10000
      ? ['B', 'blue-white star']
      : kelvin >= 7500
        ? ['A', 'white star']
        : kelvin >= 6000
          ? ['F', 'yellow-white star']
          : kelvin >= 5200
            ? ['G', 'yellow star, like the Sun']
            : kelvin >= 3700
              ? ['K', 'orange star']
              : ['M', 'red dwarf'];
  return `${letter}: ${name}`;
}

/** How much of something there is (dust, haze, clouds), in words. */
export function amount(x: number): string {
  if (x < 0.02) return 'None';
  if (x < 0.2) return `Little (${percent(x)})`;
  if (x < 0.5) return `Some (${percent(x)})`;
  if (x < 0.8) return `Much (${percent(x)})`;
  return `Thick (${percent(x)})`;
}

/** The latitude as on a map: "23° N", "0°", "45° S". */
export function latitude(degrees: number): string {
  const d = Math.round(Math.abs(degrees));
  return d === 0 ? '0° (equator)' : `${d}° ${degrees > 0 ? 'N' : 'S'}`;
}

/** The air's gases, most first, the ones there is any of. */
export function composition(env: Environment): DetailRow[] {
  if (env.atmosphere.pressure <= 0) return [];
  const x = normalizedGases(env.atmosphere);
  return GASES.filter((g) => x[g] > 0)
    .sort((a, b) => x[b] - x[a])
    .map((g) => ({ label: GAS_LABELS[g], value: percent(x[g]) }));
}

/**
 * A planet's world and star system: Earth's the real ones (shared solar.ts: its gate is at Stargate Command and its
 * land never drawn, so it has no world of its own), any other's from its environment.
 */
export function worldOf(planet: Planet): { env: Environment; system: StarSystem } {
  if (planet.alarm) return { env: EARTH_ENVIRONMENT, system: SOLAR_SYSTEM };
  const env = planetEnvironment({ seed: planet.seed, colors: planet.colors, environment: planet.environment ?? null });
  return { env, system: starSystem(env, planet.seed) };
}

/** Earth's overview: the real one. */
function earthOverview(): DetailRow[] {
  return [
    { label: 'Where the gate stands', value: 'Deep under Cheyenne Mountain (Colorado), at Stargate Command' },
    { label: 'Mean temperature', value: '15 °C' },
    { label: 'Length of a day', value: '24 h' },
    { label: 'A year', value: `365.25 days, its axis tilted ${Math.round(EARTH_YEAR.tilt)}°` },
    { label: 'Latitude of the gate', value: latitude(EARTH_ENVIRONMENT.day.latitude) },
    { label: 'Moons', value: '1' },
  ];
}

/** Every section of the panel, for a planet at a moment (`now`, server time). */
export function planetDetails(planet: Planet, now: number): DetailSection[] {
  const { env, system } = worldOf(planet);
  const sections: DetailSection[] = [];
  // Before the figures, the planet in words: a canon world's description from the series first (and, its gate gone,
  // why), then what it is like, in plain words.
  sections.push({
    title: 'About',
    text: [...(planet.about ? [planet.about] : []), ...describePlanet(planet, now)],
    rows: planet.goneWhy ? [{ label: 'Its gate', value: `Gone. ${planet.goneWhy}` }] : [],
  });
  sections.push({ title: 'Overview', rows: planet.alarm ? earthOverview() : overview(planet, env, now) });
  sections.push(...worldSections(env, system, planet));
  return sections;
}

/** The overview of a planet other than Earth: its land, its warmth, its sky's hour and weather, its day and year. */
function overview(planet: Planet, env: Environment, now: number): DetailRow[] {
  const temperature = Math.round(surfaceTemperature(env));
  const season = seasonNow(env, planet.seed, now);
  const realm = realmOf(env);
  const overview: DetailRow[] = [
    { label: 'Biome', value: BIOME_LABELS[env.biome] },
    { label: 'Its look', value: isSeasonal(env.biome) ? (season ? SEASON_LABELS[season] : 'No seasons') : VARIANT_LABELS[variantOf(env, planet.seed)] },
    ...(realm
      ? [{ label: 'Where the gate stands', value: realm === 'undersea' ? 'On the sea floor, under the water' : caveCloseness(env, planet.seed) > 0 ? 'In a tight chamber underground' : 'In a wide hall underground' }]
      : []),
    { label: 'Bedrock', value: ROCK_LABELS[rockOf(env, planet.seed)] },
    { label: 'Mean temperature', value: `${temperature} °C` },
    { label: 'Warmth at the gate', value: `${Math.round(gateTemperature(env))} °C (its latitude${env.day.locked !== undefined ? ', its place towards the sun' : ''})` },
  ];
  const clock = skyClock(env, planet.seed, now);
  overview.push(
    { label: realm ? 'Weather above' : 'Weather now', value: WEATHER_LABELS[weatherAt(env, planet.seed, now).kind] },
    { label: 'Local time', value: planetClock(clock.hour) },
  );
  const year = yearOf(env, planet.seed);
  overview.push(
    { label: 'Length of a day', value: env.day.locked !== undefined ? lockedDay(clock.sun.altitude) : `${duration(env.day.minutes)} (real time)` },
    { label: 'A year', value: `${yearLength(year.hours)} (real time), its axis tilted ${Math.round(year.tilt)}°` },
    { label: 'Latitude of the gate', value: latitude(env.day.latitude) },
    { label: 'Moons', value: env.moons === 0 ? 'None' : String(env.moons) },
  );
  const giant = planetGiant(planet.seed, env);
  if (giant) {
    overview.push({ label: 'Orbits', value: `${GIANT_LABELS[giant.kind]}, ${GIANT_ORBIT_LABELS[giant.orbit]}` });
    overview.push({ label: 'The giant in the sky', value: giantMotion(giant, env.day.minutes) });
  }
  return overview;
}

/** The world itself and whether people can live there unprotected, its air, its star system, its gate. */
function worldSections(env: Environment, system: StarSystem, planet: Planet): DetailSection[] {
  const sections: DetailSection[] = [];
  const body = system.planet;
  const problems = survival(env, body.gravity);
  sections.push({
    title: 'The world',
    rows: [
      { label: 'Size', value: `× ${body.radius.toFixed(2)} Earth (${body.radiusKm.toLocaleString('en')} km in radius)` },
      { label: 'Gravity', value: `${body.gravity.toFixed(2)} g` },
      { label: 'Core', value: `${body.core === 'molten' ? 'Molten' : 'Frozen'}${body.tectonics ? ', its crust in moving plates' : ''}` },
      { label: 'Magnetic field', value: body.magnetic >= 0.05 ? `× ${body.magnetic.toFixed(2)} Earth's` : 'None to speak of' },
      {
        label: 'Aurorae',
        value: system.giant ? "Its giant's, at any latitude" : body.oval ? `${Math.round(body.oval.equatorward)}° to ${Math.round(body.oval.poleward)}° from its equator` : 'None: no field to guide them',
      },
      { label: 'Life', value: `${body.life === 'complex' ? 'Plants and more' : body.life === 'microbial' ? 'Microbes only' : 'None'} (habitable at ${Math.round(body.habitability * 100)} %)` },
      { label: 'People', value: problems.length === 0 ? 'Can live here unprotected' : `Need a suit: ${problems.map((p) => SURVIVAL_MESSAGES[p]).join(', ')}` },
    ],
  });

  const air = env.atmosphere;
  sections.push({
    title: 'Atmosphere',
    rows: [
      { label: 'Pressure', value: pressure(air.pressure) },
      ...composition(env),
      ...(air.pressure > 0
        ? [
            { label: 'Dust', value: amount(air.dust) },
            { label: 'Haze', value: amount(air.haze) },
            { label: 'Cloud cover', value: amount(air.clouds) },
          ]
        : []),
    ],
  });

  // Rounded as shown, and classed from the same number (so "5200 K" is never called a K star).
  const kelvin = Math.round(env.star.temperature / 100) * 100;
  const sun = system.star;
  sections.push({
    title: 'Star system',
    rows: [
      {
        label: system.stars.length > 1 ? 'Stars' : 'Star',
        value: system === SOLAR_SYSTEM ? 'The Sun, a G yellow star' : `${system.stars.map(starName).join(', ')}${system.stars.length > 1 ? `: ${layoutName(system.layout, system.separation)}` : ''}`,
      },
      { label: 'Class', value: starClass(kelvin) },
      { label: 'Temperature', value: `${kelvin} K` },
      { label: 'Its sun', value: `${sun.mass.toFixed(2)} Suns, ${+sun.luminosity.toPrecision(2)} × the Sun's light, ${sun.age.toFixed(1)} billion years old` },
      { label: 'Light received', value: `${+env.star.insolation.toFixed(2)} × Earth's` },
      { label: 'Orbit', value: `${au(system.orbit.distance)} from ${system.layout === 'close pair' || system.layout === 'triple' ? 'its pair of stars' : 'its star'}, ${Math.round(system.orbit.periodDays).toLocaleString('en')} days round` },
      {
        label: 'Planets',
        value: system === SOLAR_SYSTEM ? 'Eight, and the dwarf Pluto' : `${system.planets.length}, the gate's world among them${system.giant ? ' (a moon of one)' : ''}`,
      },
    ],
  });

  sections.push({
    title: 'Stargate',
    rows: [
      { label: 'Dialling', value: planet.dialMode === 'earth' ? 'Dialling computer (the ring turns)' : 'DHD' },
      { label: 'Iris', value: planet.hasIris ? 'Yes' : 'No' },
      { label: 'Stands', value: planet.alarm ? 'In the gate room, at the foot of its ramp' : env.mount === 'buried' ? 'In the ground' : 'On a platform with steps' },
    ],
  });
  return sections;
}
