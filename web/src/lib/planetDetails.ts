// The planet details panel (features/PlanetDetails.tsx, the owner's request): what the planet is made of and
// what its sky does, in words and numbers, from its environment (the same one the landscape is drawn from).
// Pure, so it is tested.
import {
  BIOME_LABELS,
  GASES,
  GAS_LABELS,
  ROCK_LABELS,
  WEATHER_LABELS,
  GIANT_LABELS,
  GIANT_ORBIT_LABELS,
  planetGiant,
  giantCycle,
  normalizedGases,
  planetEnvironment,
  rockOf,
  skyClock,
  surfaceTemperature,
  weatherAt,
  type Environment,
  type GasGiant,
} from '@stargate/shared';
import type { Planet } from './api.ts';
import { planetClock } from './state.ts';

export type DetailRow = { label: string; value: string };
export type DetailSection = { title: string; rows: DetailRow[] };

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

/** A real duration in minutes: "45 min", "2 h", "1 h 30 min", "24 h". */
export function duration(minutes: number): string {
  const m = Math.round(minutes);
  const h = Math.floor(m / 60);
  const rest = m % 60;
  if (h === 0) return `${rest} min`;
  return rest ? `${h} h ${rest} min` : `${h} h`;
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

/** Every section of the panel, for a planet at a moment (`now`, server time). */
export function planetDetails(planet: Planet, now: number): DetailSection[] {
  const env = planetEnvironment({ seed: planet.seed, colors: planet.colors, environment: planet.environment ?? null });
  const sections: DetailSection[] = [];
  const temperature = Math.round(surfaceTemperature(env));
  const overview: DetailRow[] = [
    { label: 'Biome', value: BIOME_LABELS[env.biome] },
    { label: 'Bedrock', value: ROCK_LABELS[rockOf(env, planet.seed)] },
    { label: 'Mean temperature', value: `${temperature} °C` },
  ];
  // Earth's gate is underground (the SGC): no sky, no weather, no hour.
  if (!planet.alarm) {
    overview.push(
      { label: 'Weather now', value: WEATHER_LABELS[weatherAt(env, planet.seed, now).kind] },
      { label: 'Local time', value: planetClock(skyClock(env, planet.seed, now).hour) },
    );
  }
  overview.push(
    { label: 'Length of a day', value: `${duration(env.day.minutes)} (real time)` },
    { label: 'Latitude of the gate', value: latitude(env.day.latitude) },
    { label: 'Moons', value: env.moons === 0 ? 'None' : String(env.moons) },
  );
  const giant = planetGiant(planet.seed, env);
  if (giant) {
    overview.push({ label: 'Orbits', value: `${GIANT_LABELS[giant.kind]}, ${GIANT_ORBIT_LABELS[giant.orbit]}` });
    overview.push({ label: 'The giant in the sky', value: giantMotion(giant, env.day.minutes) });
  }
  sections.push({ title: 'Overview', rows: overview });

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
  sections.push({
    title: 'Star',
    rows: [
      { label: 'Class', value: starClass(kelvin) },
      { label: 'Temperature', value: `${kelvin} K` },
      { label: 'Light received', value: `${+env.star.insolation.toFixed(2)} × Earth's` },
    ],
  });

  sections.push({
    title: 'Stargate',
    rows: [
      { label: 'Dialling', value: planet.dialMode === 'earth' ? 'Dialling computer (the ring turns)' : 'DHD' },
      { label: 'Iris', value: planet.hasIris ? 'Yes' : 'No' },
      { label: 'Stands', value: env.mount === 'buried' ? 'In the ground' : 'On a platform with steps' },
    ],
  });
  return sections;
}
