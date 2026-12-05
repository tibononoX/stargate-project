// A planet's year (calendar.ts; the owner's decisions of 2026-12-05): its own length from 8 hours to 5 weeks, its
// tilt, the sun's height through the year at the gate's latitude, the warmth following, the seasons, a gas giant's
// moon on its giant's year.
import { describe, expect, it } from 'vitest';
import {
  BIOMES,
  SEASONAL_BIOMES,
  YEAR_HOURS,
  dailySunlight,
  deriveEnvironment,
  planetGiant,
  seasonNow,
  seasonTemperature,
  seasonalTemperature,
  seededWorld,
  skyClock,
  sunDeclination,
  surfaceTemperature,
  tidalHeat,
  yearOf,
  yearPhase,
  type Biome,
  type Environment,
} from '../src/index.js';

const COLORS = { front: 'linear-gradient(0deg, rgb(60, 110, 50) 0%, rgb(70, 120, 60) 40%)', mid: 'linear-gradient(0deg, rgb(50, 100, 40) 0%, rgb(60, 110, 50) 50%)', sky: '#87ceeb' };
const world = (biome: Biome, seed: number, patch: Partial<Environment> = {}): Environment => ({ ...deriveEnvironment(seed, COLORS), biome, ...seededWorld(seed, biome), ...patch });
const HOUR = 3_600_000;

describe('the year', () => {
  it("is each planet's own: from 8 hours to 5 weeks, never under four of its days, every length in between", () => {
    const hours = [];
    for (let seed = 1; seed <= 400; seed++) {
      const env = world(BIOMES[seed % BIOMES.length]!, seed, { giant: 'none', world: 'chosen' });
      const y = yearOf(env, seed);
      expect(y.hours).toBeGreaterThanOrEqual(Math.max(YEAR_HOURS[0], (4 * env.day.minutes) / 60) - 0.01);
      expect(y.hours).toBeLessThanOrEqual(YEAR_HOURS[1]);
      expect(y.tilt).toBeGreaterThanOrEqual(0);
      expect(y.tilt).toBeLessThanOrEqual(90);
      if (SEASONAL_BIOMES.includes(env.biome)) expect(y.tilt).toBeGreaterThanOrEqual(12);
      hours.push(y.hours);
    }
    // Short years (under a day) and long ones (over three weeks) both happen.
    expect(hours.some((h) => h < 24)).toBe(true);
    expect(hours.some((h) => h > 21 * 24)).toBe(true);
    expect(yearOf(world('forest', 9, { year: { hours: 12, tilt: 40, offset: 0.5 } }), 9)).toEqual({ hours: 12, tilt: 40, offset: 0.5 });
  });

  it("swings the sun's declination between plus and minus the tilt, so its noon height at the gate climbs and sinks", () => {
    const env = world('plains', 3, { day: { minutes: 60, offset: 0, latitude: 45 }, year: { hours: 240, tilt: 23.4, offset: 0 } });
    expect(sunDeclination(env, 3, 0)).toBeCloseTo(0, 6);
    expect(sunDeclination(env, 3, 60 * HOUR)).toBeCloseTo(23.4, 3);
    expect(sunDeclination(env, 3, 180 * HOUR)).toBeCloseTo(-23.4, 3);
    // Noon (phase 0.5 of its day) at the solstices: 90 − 45 ± 23.4 degrees.
    const noon = (hours: number) => { const day = 60 * 60_000; const t = Math.round((hours * HOUR) / day) * day + day / 2; return skyClock(env, 3, t).sun.altitude; };
    expect(noon(60)).toBeCloseTo(68.4, 0);
    expect(noon(180)).toBeCloseTo(21.6, 0);
  });

  it('gives polar days and nights where the latitude and the tilt make them', () => {
    expect(dailySunlight(80, 20)).toBeGreaterThan(dailySunlight(0, 0) * 0.9);
    expect(dailySunlight(80, -20)).toBe(0);
    expect(dailySunlight(-80, -20)).toBeGreaterThan(0);
  });

  it('warms the summer and cools the winter, an eighth of a year behind the sun, the south half a year off', () => {
    const north = world('taiga', 4, { day: { minutes: 30, offset: 0, latitude: 55 }, year: { hours: 100, tilt: 25, offset: 0 } });
    const mean = surfaceTemperature(north);
    const t = (env: Environment, phase: number) => seasonalTemperature(env, 4, phase * 100 * HOUR);
    expect(t(north, 0.37)).toBeGreaterThan(mean + 8);
    expect(t(north, 0.87)).toBeLessThan(mean - 8);
    // The warmest point comes after the solstice, not on it.
    expect(t(north, 0.37)).toBeGreaterThan(t(north, 0.25));
    const south = { ...north, day: { ...north.day, latitude: -55 } };
    expect(t(south, 0.87)).toBeGreaterThan(mean + 8);
    expect(seasonNow(south, 4, 0.37 * 100 * HOUR)).toBe('winter');
    // A sea-bound jungle swings far less than the taiga, a thick air almost not at all.
    const jungle = { ...north, biome: 'jungle' as const };
    expect(Math.abs(t(jungle, 0.37) - mean)).toBeLessThan(Math.abs(t(north, 0.37) - mean) / 2);
    const venus = { ...north, atmosphere: { ...north.atmosphere, pressure: 90 } };
    expect(Math.abs(t(venus, 0.37) - surfaceTemperature(venus))).toBeLessThan(1);
  });

  it("holds the land's temperature still through a season (the scene is built for its middle)", () => {
    const env = world('forest', 6, { day: { minutes: 30, offset: 0, latitude: 48 }, year: { hours: 100, tilt: 25, offset: 0 } });
    let changes = 0;
    let last = seasonTemperature(env, 6, 0);
    for (let h = 0.5; h < 100; h += 0.5) {
      const t = seasonTemperature(env, 6, h * HOUR);
      if (Math.abs(t - last) > 1e-9) changes++;
      last = t;
    }
    // Four seasons, four changes a year (spring's middle and autumn's are as warm as each other, both at an equinox).
    expect(changes).toBe(4);
  });

  it('has no seasons on an upright planet', () => {
    const env = world('forest', 7, { year: { hours: 100, tilt: 1, offset: 0 } });
    expect(seasonNow(env, 7, 50 * HOUR)).toBeNull();
  });

  it("runs every player's year alike, from the server's time", () => {
    const env = world('savanna', 8);
    expect(yearPhase(env, 8, 1_800_000_000_000)).toBe(yearPhase({ ...env }, 8, 1_800_000_000_000));
    // The savanna's rains come while the sun is high, its dry season the rest.
    const seasons = new Set<string | null>();
    const y = yearOf(env, 8);
    for (let i = 0; i < 40; i++) seasons.add(seasonNow(env, 8, (i / 40) * y.hours * HOUR));
    expect([...seasons].sort()).toEqual(['dry', 'wet']);
  });
});

describe("a gas giant's moon", () => {
  const moon = (() => {
    for (let seed = 1; seed < 5000; seed++) {
      const env = world('forest', seed);
      if (planetGiant(seed, env)) return { env, seed };
    }
    throw new Error('no moon');
  })();

  it("goes round its star with its giant: the giant's year (the longer half), its tilt, an ice giant's extreme", () => {
    const giant = planetGiant(moon.seed, moon.env)!;
    const y = yearOf(moon.env, moon.seed);
    expect(y.hours).toBeGreaterThanOrEqual(48);
    expect(y.tilt).toBeCloseTo(Math.min(90, Math.abs(giant.tilt) * (giant.kind === 'ice' ? 1.5 : 1)), 0);
    const ice = { ...moon.env, world: 'chosen' as const, giant: { kind: 'ice' as const, tilt: 60 } };
    expect(yearOf(ice, moon.seed).tilt).toBe(90);
  });

  it('is kneaded by its tides the closer it orbits; a planet of its own is not', () => {
    const close = { ...moon.env, world: 'chosen' as const, giant: { size: 400 } };
    const far = { ...moon.env, world: 'chosen' as const, giant: { size: 60 } };
    expect(tidalHeat(close, moon.seed)).toBeGreaterThan(tidalHeat(far, moon.seed));
    expect(tidalHeat({ ...moon.env, world: 'chosen', giant: 'none' }, moon.seed)).toBe(0);
  });
});
