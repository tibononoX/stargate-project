// What a seed is: its world, its system, its bodies, its gate, its year, its weather at a few moments. A line a seed.
import {
  climate, globeLand, gustFactor, holdRadius, localTemperature, nextEclipse, raisersOf, seasonAt, seasonalTemperature, seededPlanet, seededRandom, skyClock, skyOf, spaceWeather, starSystem,
  stormPower, sunDeclination, surfaceTemperature, systemBodies, tidalHeat, tidalLock, weatherAt, windAt, yearOf, yearPhase,
} from '@stargate/shared';
import { gateOfSeed } from '../../../../web/src/tuner/camera/gates.ts';
import type { Out } from './out.ts';

/** The eight worlds kept (web/test/terrainStored.test.ts), one of each inner life, and those the benches look at. */
export const STORED = [3000, 114, 41, 6, 86, 161, 107, 66];
/** Moments, ms: the pictures' own; some days and a half on; a year and more on. */
export const MOMENTS = [1_765_000_000_000, 1_765_321_987_654, 1_801_234_567_890];

export function facts(out: Out, many: number): void {
  const put = out.lines('facts');
  const seeds = [...new Set([...STORED, ...Array.from({ length: many }, (_, k) => k + 1)])].slice(0, Math.max(many, STORED.length));
  for (const seed of seeds) put(factsOf(seed));
}

function factsOf(seed: number) {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  const body = system.planet;
  const bodies = systemBodies(system, env, seed);
  return {
    seed, env, system,
    gate: gateOfSeed(seed),
    land: globeLand(env, seed, body, system.star.age),
    raisers: raisersOf(env, seed),
    tides: { lock: tidalLock(env, seed), heat: tidalHeat(env, seed), hold: holdRadius(env, seed) },
    year: yearOf(env, seed),
    warmth: surfaceTemperature(env),
    climate: climate(env, seed),
    storms: stormPower(env, seed),
    bodies,
    moments: MOMENTS.map((now) => {
      const weather = weatherAt(env, seed, now);
      return {
        now, weather,
        clock: skyClock(env, seed, now),
        phase: yearPhase(env, seed, now),
        season: seasonAt(env, seed, yearPhase(env, seed, now)),
        declination: sunDeclination(env, seed, now),
        mean: seasonalTemperature(env, seed, now),
        warmth: localTemperature(env, seed, now),
        wind: windAt(env, seed, now, weather),
        gust: gustFactor(seed, now, 0.4),
        space: spaceWeather(system, seed, now),
        eclipse: nextEclipse(bodies, now),
        sky: [...bodies.byId.keys()].map((id) => [id, skyOf(bodies, id, now)]),
      };
    }),
  };
}

/** What all draw by: streams of each salt, and the sums every rule makes, as this machine's JavaScript answers them. */
export function sums(out: Out): void {
  // (A row a stream: its seed, its salt, its first sixteen numbers.)
  const streams = [0, 1, 3000, 4_294_967_295, 123_456_789].flatMap((seed) => [0, 1, 7, 1000].flatMap((salt) => {
    const next = seededRandom(seed, salt);
    return [seed, salt, ...Array.from({ length: 16 }, () => next())];
  }));
  out.raw('streams', new Float64Array(streams));
  const rand = seededRandom(20_261_217);
  const spread = Float64Array.from({ length: 1024 }, (_, k) => (k % 4 === 0 ? (rand() - 0.5) * 1e4 : k % 4 === 1 ? rand() : (rand() - 0.5) * 2 * 10 ** (4 * rand() - 2)));
  out.raw('sums/x', spread);
  const of = (name: string, f: (x: number, y: number) => number) => out.raw(`sums/${name}`, spread.map((x, k) => f(x, spread[(k + 1) % spread.length]!)));
  for (const name of ['sin', 'cos', 'tan', 'exp', 'cbrt', 'atan', 'tanh', 'sinh', 'cosh', 'log1p', 'expm1'] as const) of(name, (x) => Math[name](x));
  for (const name of ['log', 'log2', 'log10', 'sqrt'] as const) of(name, (x) => Math[name](Math.abs(x)));
  for (const name of ['asin', 'acos'] as const) of(name, (x) => Math[name](Math.sin(x)));
  of('atan2', Math.atan2);
  of('hypot', Math.hypot);
  of('pow', (x, y) => Math.pow(Math.abs(x), y));
}
