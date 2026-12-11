// A planet's year (the owner's decisions of 2026-12-05): each planet goes round its star in its own time, from
// about 8 hours to about 5 weeks of real time, its axis tilted by its own angle. Through the year the sun's
// declination swings between plus and minus the tilt, so at the gate's latitude its daily path climbs in summer
// and sinks in winter (polar days and nights where the latitude and the tilt make them); the warmth follows the
// sunlight a while later; and the seasonal biomes (forest, taiga, tundra, savanna) go through their seasons, their
// look the season's. A gas giant's moon goes round its star with its giant: its year and its seasons are the
// giant's (it orbits in the giant's equatorial plane, so the giant's tilt is its own). Like the sky clock, all of
// it is a function of the seed, the environment and the server's time: every player sees the same year. Pure.
import { seededRandom, surfaceTemperature, VARIANT_SEASONS, VARIANTS, type Biome, type Environment, type Season, type Variant } from './environment.js';
import { planetGiant } from './giant.js';

/** A year: its length in real hours, the axis's tilt (degrees), and where in its year the planet was at the epoch (0 to 1). */
export type Year = { hours: number; tilt: number; offset: number };

/** The year's limits, real hours: the owner's 8 hours to 5 weeks, the editor's a little wider. */
export const YEAR_HOURS: [number, number] = [8, 840];

/** The biomes whose looks are their seasons: the year chooses their look, never a pick. */
export const SEASONAL_BIOMES: readonly Biome[] = ['forest', 'taiga', 'tundra', 'savanna'];

export const isSeasonal = (biome: Biome) => SEASONAL_BIOMES.includes(biome);

/** How warm a season is to each biome (°C for the sunlight's swing between solstices): inland climates swing wide, wet or sea-bound ones little. */
const SWING: Record<Biome, number> = {
  forest: 20, jungle: 6, plains: 24, ice: 20, beach: 8, volcanic: 12, rocky: 22, crystal: 15, desert: 22, swamp: 12, savanna: 9,
  taiga: 28, tundra: 26, mediterranean: 15, fungal: 12, frond: 9, lantern: 12, heath: 12, saltflat: 22, geothermal: 15, floaters: 12, spires: 16,
  // The sea damps the seasons; underground they hardly reach.
  undersea: 4, cavern: 2, icecave: 2,
};

/** The share of a year the warmth lags behind the sunlight (an eighth: Earth's six weeks or so). */
export const LAG = 0.12;

/** A year by the seed: its length (log-even between 8 h and 5 weeks), its tilt (most between 10° and 35°, some little, a few far over), its start. */
function rolledYear(env: Environment, seed: number): Year {
  const random = seededRandom(seed, 76);
  const [lo, hi] = YEAR_HOURS;
  let hours = Math.exp(Math.log(lo) + random() * (Math.log(hi) - Math.log(lo)));
  const roll = random();
  let tilt = roll < 0.12 ? random() * 8 : roll < 0.85 ? 10 + random() * 25 : 35 + random() * 35;
  // Never fewer than four of its days in a year, and seasons where the biome is made of them.
  hours = Math.max(hours, (4 * env.day.minutes) / 60);
  if (isSeasonal(env.biome)) tilt = Math.max(tilt, 12);
  // Tidally locked (system.ts): its tides have stood its axis upright too: no seasons.
  if (env.day.locked !== undefined) tilt = 0;
  return { hours: round(hours, 0.01), tilt: round(tilt, 0.1), offset: round(random(), 0.001) };
}

const round = (v: number, step: number) => Number((Math.round(v / step) * step).toFixed(6));

/**
 * The planet's year: the one set by hand (the full editor, the viewer), else its giant's if it is a gas giant's moon
 * (the giant's tilt, an ice giant's extreme), else its own by the seed.
 */
export function yearOf(env: Environment, seed: number): Year {
  if (env.year) return env.year;
  const giant = planetGiant(seed, env);
  if (!giant) return rolledYear(env, seed);
  const random = seededRandom(seed, 77);
  const [lo, hi] = YEAR_HOURS;
  // Far from its star, a giant's year is long: the longer half of the range.
  const hours = Math.max(Math.exp(Math.log(48) + random() * (Math.log(hi) - Math.log(48))), (4 * env.day.minutes) / 60);
  const tilt = Math.min(90, Math.abs(giant.tilt) * (giant.kind === 'ice' ? 1.5 : 1));
  return { hours: round(Math.max(lo, hours), 0.01), tilt: round(tilt, 0.1), offset: round(random(), 0.001) };
}

/** Where the planet is in its year at `now` (server time, ms): 0 the northern spring equinox, 0.25 its summer solstice. */
export function yearPhase(env: Environment, seed: number, now: number): number {
  const year = yearOf(env, seed);
  const t = now / (year.hours * 3_600_000) + year.offset;
  return t - Math.floor(t);
}

/** The sun's declination (degrees) at `phase` of a year whose axis is tilted `tilt` degrees. */
export const declinationAt = (tilt: number, phase: number) => tilt * Math.sin(2 * Math.PI * phase);

/** The sun's declination at `now`: how far north of the planet's equator it shines, so how high it climbs at the gate. */
export function sunDeclination(env: Environment, seed: number, now: number): number {
  return declinationAt(yearOf(env, seed).tilt, yearPhase(env, seed, now));
}

const RAD = Math.PI / 180;

/**
 * The day's mean sunlight at a latitude for a declination (degrees), as a share of the sunlight straight overhead:
 * how high the sun climbs and how long it stays up (none in a polar night, all day in a polar summer).
 */
export function dailySunlight(latitude: number, declination: number): number {
  const phi = latitude * RAD;
  const delta = declination * RAD;
  const x = -Math.tan(phi) * Math.tan(delta);
  const h0 = x >= 1 ? 0 : x <= -1 ? Math.PI : Math.acos(x);
  return Math.max(0, (h0 * Math.sin(phi) * Math.sin(delta) + Math.cos(phi) * Math.cos(delta) * Math.sin(h0)) / Math.PI);
}

/** The year's mean of `dailySunlight` at a latitude, for a tilt. */
function meanSunlight(latitude: number, tilt: number): number {
  let sum = 0;
  for (let i = 0; i < 48; i++) sum += dailySunlight(latitude, declinationAt(tilt, (i + 0.5) / 48));
  return sum / 48;
}

/** How much the air damps the seasons: a thick one carries the warmth round (Venus has none), a thin one none. */
function damping(env: Environment): number {
  const p = env.atmosphere.pressure;
  return p < 0.05 ? 1.3 : 1 / (1 + Math.max(0, p - 1) / 2);
}

/**
 * How much warmer than its year's mean the gate is at `phase` of its year (°C): the sunlight's departure from its
 * mean, an eighth of a year earlier, times the biome's swing, damped by the air.
 */
export function seasonalAnomaly(env: Environment, seed: number, phase: number): number {
  const { tilt } = yearOf(env, seed);
  const latitude = env.day.latitude;
  const mean = meanSunlight(latitude, tilt);
  const now = dailySunlight(latitude, declinationAt(tilt, phase - LAG));
  const anomaly = (SWING[env.biome] * damping(env) * (now - mean)) / Math.max(0.08, mean);
  return Math.max(-35, Math.min(35, anomaly));
}

/** The temperature at `now` through the year (°C): the planet's mean, warmer in its summer, colder in its winter. Without `now`, the year's mean. */
export function seasonalTemperature(env: Environment, seed: number, now?: number): number {
  const mean = surfaceTemperature(env);
  return now === undefined ? mean : mean + seasonalAnomaly(env, seed, yearPhase(env, seed, now));
}

/** A tilt too small to make seasons, degrees. */
const NO_SEASONS = 3;

/**
 * The season at the gate at `phase` of the year, or null on a planet with no seasons (its axis upright). Spring,
 * summer, autumn, winter in quarters round the warmth's peak (the north's and the south's half a year apart); the
 * savanna's rainy season while the sun is high (the rains follow the sun), its dry season the rest.
 */
export function seasonAt(env: Environment, seed: number, phase: number): Season | null {
  const { tilt } = yearOf(env, seed);
  if (tilt < NO_SEASONS) return null;
  const latitude = env.day.latitude;
  if (env.biome === 'savanna') return dailySunlight(latitude, declinationAt(tilt, phase - 0.04)) >= meanSunlight(latitude, tilt) ? 'wet' : 'dry';
  // The warmth's own angle through the year, its peak (the summer solstice, lagged) at a quarter turn.
  const u = 2 * Math.PI * (phase - LAG) + (latitude < 0 ? Math.PI : 0);
  const a = Math.atan2(Math.sin(u), Math.cos(u));
  return a >= -Math.PI / 4 && a < Math.PI / 4 ? 'spring' : a >= Math.PI / 4 && a < (3 * Math.PI) / 4 ? 'summer' : a >= -(3 * Math.PI) / 4 && a < -Math.PI / 4 ? 'winter' : 'autumn';
}

/** The season at `now`. */
export const seasonNow = (env: Environment, seed: number, now: number) => seasonAt(env, seed, yearPhase(env, seed, now));

/** How long one season takes to turn into the next, ms: three of the planet's days, a fifth of the season at most. */
export function turnMs(env: Environment, seed: number): number {
  const season = (yearOf(env, seed).hours * 3_600_000) / (env.biome === 'savanna' ? 2 : 4);
  return Math.min(3 * env.day.minutes * 60_000, season / 5);
}

export type SeasonTurn = { from: Season | null; to: Season | null; share: number };

/**
 * The season at `now`, or the two of them while one turns into the next, round the moment it changes (`share`: how
 * much of it has turned, 0 to 1): the land's look, its lying snow and the weather's odds go from one to the other with
 * it. Outside a turn `from` and `to` are the same, `share` 0.
 */
export function seasonTurn(env: Environment, seed: number, now: number): SeasonTurn {
  const half = turnMs(env, seed) / 2;
  const from = seasonNow(env, seed, now - half);
  const to = seasonNow(env, seed, now + half);
  if (from === to) return { from, to, share: 0 };
  // The moment it changes, between the two.
  let before = now - half;
  let after = now + half;
  for (let i = 0; i < 24; i++) {
    const m = (before + after) / 2;
    if (seasonNow(env, seed, m) === from) before = m;
    else after = m;
  }
  const x = Math.min(1, Math.max(0, (now - after) / (2 * half) + 0.5));
  return { from, to, share: x * x * (3 - 2 * x) };
}

/** The look of a seasonal biome in a season (its classic one with none). */
export function seasonVariant(biome: Biome, season: Season | null): Variant {
  const list: readonly Variant[] = VARIANTS[biome];
  return (season && list.find((v) => VARIANT_SEASONS[v] === season)) || list[0]!;
}

/**
 * The environment as it looks at `now`: a seasonal biome in its season's look (no pick: the year chooses), every
 * other one as it is.
 */
export function withSeason(env: Environment, seed: number, now: number): Environment {
  if (!isSeasonal(env.biome)) return env;
  const variant = seasonVariant(env.biome, seasonNow(env, seed, now));
  return env.variant === variant ? env : { ...env, variant };
}

/**
 * The temperature the land is drawn for at `now` (what can grow, the snow line): its season's middle, so it holds
 * still through a season instead of changing every moment.
 */
export function seasonTemperature(env: Environment, seed: number, now: number): number {
  const south = env.day.latitude < 0 ? Math.PI : 0;
  const u = 2 * Math.PI * (yearPhase(env, seed, now) - LAG) + south;
  // The middle of the quarter the warmth's angle is in (seasonAt's quarters), back to a phase of the year.
  const middle = Math.round(u / (Math.PI / 2)) * (Math.PI / 2);
  return surfaceTemperature(env) + seasonalAnomaly(env, seed, (middle - south) / (2 * Math.PI) + LAG);
}

/**
 * How much the giant's tides heat a moon's insides, 0 to 1 (none for a planet of its own): by how near it is and how
 * eccentric its orbit (what its sister moons force on it, by seed: a stream of its own, 2041). A near, eccentric orbit
 * kneads it hard: 0.8 and over is Io's (geology.ts `IO_TIDES`: lava everywhere; environment.ts `seededPlanet` makes such
 * a world a volcanic hell, never a living one); a far one hardly. More volcanoes, vents, steam and ash where it shows
 * (the weather's).
 */
export function tidalHeat(env: Environment, seed: number): number {
  return giantTides(planetGiant(seed, env), seed);
}

/** `tidalHeat` for a giant's orbit (none: 0). */
export function giantTides(giant: { orbit: 'far' | 'close' | 'very close' } | null, seed: number): number {
  if (!giant) return 0;
  const eccentric = seededRandom(seed, 2041)();
  const heat = giant.orbit === 'very close' ? 0.3 + 0.7 * eccentric ** 2 : giant.orbit === 'close' ? 0.1 + 0.35 * eccentric : 0.02 + 0.08 * eccentric;
  return Math.round(heat * 1000) / 1000;
}

/** The year's `offset` that makes it `phase` of the year at `now`: the full editor's time of year, the year going on from there. */
export function offsetForYearPhase(hours: number, phase: number, now: number): number {
  const x = phase - now / (hours * 3_600_000);
  return Math.round((x - Math.floor(x)) * 1e6) / 1e6;
}

export const SEASON_LABELS: Record<Season, string> = { spring: 'Spring', summer: 'Summer', autumn: 'Autumn', winter: 'Winter', dry: 'The dry season', wet: 'The rainy season' };

/** A year's length in words: hours under two days, days under three weeks, weeks beyond. */
export function yearLength(hours: number): string {
  if (hours < 48) return `${Math.round(hours * 10) / 10} h`;
  const days = hours / 24;
  return days < 21 ? `${Math.round(days * 10) / 10} days` : `${Math.round((days / 7) * 10) / 10} weeks`;
}
