// Earth and the Solar System as they are (solar.ts, ephemeris.ts): the planet info's and the star system map's, and the sky
// over Cheyenne Mountain in the scene viewer, all of it at the game's pace.
import { describe, expect, it } from 'vitest';
import {
  EARTH_ENVIRONMENT,
  EARTH_PACE,
  SOLAR_SYSTEM,
  environmentSchema,
  gasGiant,
  planetGiant,
  resolveEnvironment,
  seededPlanet,
  seasonNow,
  skyClock,
  solarTime,
  starSystem,
  sunDeclination,
  survival,
  systemSky,
  yearOf,
} from '../src/index.js';

const NOW = 1_796_500_000_000;
const MINUTE = 60_000;
/** When the game's Solar System is at a real date. */
const when = (date: number) => (date - solarTime(0)) / EARTH_PACE;

describe('Earth and the Solar System', () => {
  it("give Earth a world that is a valid environment, Earth's air and the Sun's light, where people live unprotected", () => {
    expect(environmentSchema.parse(EARTH_ENVIRONMENT)).toEqual(EARTH_ENVIRONMENT);
    expect(EARTH_ENVIRONMENT.star).toEqual({ temperature: 5772, insolation: 1 });
    expect(survival(EARTH_ENVIRONMENT, SOLAR_SYSTEM.planet.gravity)).toEqual([]);
  });

  it('lay out the eight planets and Pluto from the Sun out, Earth the gate world, Saturn ringed', () => {
    const names = SOLAR_SYSTEM.planets.map((p) => p.name);
    expect(names).toEqual(['Mercury', 'Venus', 'Earth', 'Mars', 'Jupiter', 'Saturn', 'Uranus', 'Neptune', 'Pluto']);
    const distances = SOLAR_SYSTEM.planets.map((p) => p.distance);
    expect([...distances].sort((a, b) => a - b)).toEqual(distances);
    expect(SOLAR_SYSTEM.planets.filter((p) => p.gate).map((p) => p.name)).toEqual(['Earth']);
    expect(SOLAR_SYSTEM.planets.filter((p) => p.ringed).map((p) => p.name)).toEqual(['Saturn']);
    expect(SOLAR_SYSTEM.planets.find((p) => p.name === 'Earth')!.insolation).toBe(1);
    expect(SOLAR_SYSTEM.orbit).toMatchObject({ distance: 1, periodDays: 365.25 });
  });

  it('are kept whatever the seed: never its star, its giant or its moons', () => {
    const giants = Array.from({ length: 300 }, (_, i) => i + 1).filter((seed) => gasGiant(seed));
    expect(giants.length).toBeGreaterThan(10);
    for (const seed of giants) {
      expect(resolveEnvironment(EARTH_ENVIRONMENT, seed)).toBe(EARTH_ENVIRONMENT);
      expect(starSystem(EARTH_ENVIRONMENT, seed)).toBe(SOLAR_SYSTEM);
      expect(planetGiant(seed, EARTH_ENVIRONMENT)).toBeNull();
      expect(skyClock(EARTH_ENVIRONMENT, seed, NOW)).toEqual(skyClock(EARTH_ENVIRONMENT, 1, NOW));
    }
  });
});

describe("Earth's sky", () => {
  it("has days, months and years as long as the other planets', not real ones (the owner's request)", () => {
    const others = Array.from({ length: 3000 }, (_, i) => i + 1).map((seed) => ({ day: seededPlanet(seed).day.minutes, year: yearOf(seededPlanet(seed), seed).hours }));
    const within = (value: number, all: number[]) => {
      expect(value).toBeGreaterThan(Math.min(...all));
      expect(value).toBeLessThan(Math.max(...all));
    };
    expect(EARTH_ENVIRONMENT.day.minutes).toBe(24);
    expect(yearOf(EARTH_ENVIRONMENT, 1).hours / 24).toBeCloseTo(6.1, 1);
    expect(SOLAR_SYSTEM.orbit.yearHours).toBe(yearOf(EARTH_ENVIRONMENT, 1).hours);
    within(EARTH_ENVIRONMENT.day.minutes, others.map((o) => o.day));
    within(yearOf(EARTH_ENVIRONMENT, 1).hours, others.map((o) => o.year));
    // The sun goes round in 24 minutes: opposite after 12, back after 24; the stars a little faster.
    const at = (minutes: number) => skyClock(EARTH_ENVIRONMENT, 1, NOW + minutes * MINUTE);
    const apart = (a: number, b: number) => Math.abs(a - b - Math.round(a - b));
    expect(apart(at(12).phase, at(0).phase)).toBeCloseTo(0.5, 2);
    expect(apart(at(24).phase, at(0).phase)).toBeLessThan(0.001);
    expect(apart(at(24).starRotation / 360, at(0).starRotation / 360)).toBeCloseTo(1 / 365.25, 4);
    // The Moon from full to full in half a day: 29.5 of its days.
    const full = (from: number) => {
      let best = from;
      for (let t = from; t < from + 12 * 60 * MINUTE; t += MINUTE) if (skyClock(EARTH_ENVIRONMENT, 1, t).moons[0]!.illumination > skyClock(EARTH_ENVIRONMENT, 1, best).moons[0]!.illumination) best = t;
      return best;
    };
    const first = full(NOW);
    expect((full(first + 60 * MINUTE) - first) / MINUTE / 60).toBeCloseTo(11.8, 0);
  });

  it('agrees with its calendar: the hour by its day, the season by the height of its sun', () => {
    const hours = yearOf(EARTH_ENVIRONMENT, 1).hours;
    const seasons = new Set<string | null>();
    const ahead: number[] = [];
    for (let k = 0; k < 97; k++) {
      const t = NOW + (k / 97) * hours * 3_600_000;
      const noon = t + ((((0.5 - skyClock(EARTH_ENVIRONMENT, 1, t).phase) % 1) + 1) % 1) * EARTH_ENVIRONMENT.day.minutes * MINUTE;
      const { hour, sun } = skyClock(EARTH_ENVIRONMENT, 1, noon);
      expect(hour).toBeCloseTo(12, 5);
      // The sun is up to a quarter of an hour ahead of the clock or behind it through the year, as it really is.
      const declination = sunDeclination(EARTH_ENVIRONMENT, 1, noon);
      ahead.push((Math.asin(sun.across / Math.cos((declination * Math.PI) / 180)) / (2 * Math.PI)) * 1440);
      // (Its oval orbit makes its northern summer some days longer than its winter: the calendar's are as long.)
      expect(Math.abs(sun.altitude - (90 - EARTH_ENVIRONMENT.day.latitude + declination))).toBeLessThan(1.8);
      seasons.add(seasonNow(EARTH_ENVIRONMENT, 1, t));
    }
    expect(seasons.size).toBe(4);
    expect(Math.min(...ahead)).toBeCloseTo(-14, 0);
    expect(Math.max(...ahead)).toBeCloseTo(16.4, 0);
  });

  it('has the planets where and as bright as they are: Venus never far from the Sun, Mars red and bright only when near', () => {
    const range = new Map<string, [number, number]>();
    for (let k = 0; k < 900; k++) {
      const t = when(Date.UTC(2020, 0, 1) + k * 5 * 86_400_000);
      const sky = systemSky(SOLAR_SYSTEM, EARTH_ENVIRONMENT, 1, t);
      expect(sky.sunSize).toBeGreaterThan(0.98);
      expect(sky.sunSize).toBeLessThan(1.02);
      expect(sky.others.map((o) => o.id)).toEqual(['mercury', 'venus', 'mars', 'jupiter', 'saturn', 'uranus', 'neptune', 'pluto']);
      for (const o of sky.others) {
        const had = range.get(o.id) ?? [Infinity, -Infinity];
        range.set(o.id, [Math.min(had[0], o.magnitude), Math.max(had[1], o.magnitude)]);
      }
    }
    // (Their brightest, as astronomers have them, within some tenths.)
    const brightest: Record<string, number> = { venus: -4.6, mars: -2.5, jupiter: -2.9, saturn: 0.4, uranus: 5.6, neptune: 7.8, pluto: 14.4 };
    for (const [id, m] of Object.entries(brightest)) expect(Math.abs(range.get(id)![0] - m), `${id} ${range.get(id)![0]}`).toBeLessThan(0.7);
    expect(range.get('mars')![1]).toBeGreaterThan(1.2);
  });
});
