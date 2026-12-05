// Tidally locked worlds (system.ts tidalLock, environment.ts lockedPlace, the sky clock): close to their star long
// enough, their spin stopped; the sun stands still in the gate's sky, the stars turn once a year, no seasons.
import { describe, expect, it } from 'vitest';
import { lockedPlace, planetGiant, seasonAt, seededPlanet, seededStars, skyClock, starSystem, tidalLock, yearOf, type Environment } from '../src/index.js';

const HOUR = 3_600_000;

describe('which worlds are tidally locked', () => {
  it('locks some worlds close round red dwarfs and dim stars, none round a Sun-like star at its usual distance', () => {
    let locked = 0;
    let sunLike = 0;
    for (let s = 1; s <= 1500; s++) {
      const env = seededPlanet(s);
      if (env.day.locked === undefined) continue;
      locked++;
      const star = seededStars(s).stars[0]!;
      if (star.kind === 'main' && ['F', 'G', 'K'].includes(star.spectral)) sunLike++;
    }
    expect(locked).toBeGreaterThan(50);
    expect(locked).toBeLessThan(300);
    expect(sunLike).toBe(0);
    // A red dwarf's world (seed 132) is locked; a Sun-like star's (seed 7) turns.
    expect(seededPlanet(132).day.locked).toBeDefined();
    expect(seededPlanet(7).day.locked).toBeUndefined();
    expect(tidalLock(seededPlanet(7), 7).years).toBeGreaterThan(1e12);
  });

  it("never locks a gas giant's moon to its star, nor a world round a close pair", () => {
    for (let s = 1; s <= 1500; s++) {
      const env = seededPlanet(s);
      if (planetGiant(s, env) || seededStars(s).lit > 1) expect(env.day.locked).toBeUndefined();
    }
  });

  it('says so in its star system', () => {
    expect(starSystem(seededPlanet(132), 132).orbit.locked).toBe(true);
    expect(starSystem(seededPlanet(7), 7).orbit.locked).toBe(false);
  });
});

describe('the sky of a locked world', () => {
  const env = seededPlanet(132);

  it('keeps its sun still and its hour fixed, while its stars turn once a year', () => {
    const a = skyClock(env, 132, 0);
    const b = skyClock(env, 132, 5 * HOUR);
    expect(b.sun.altitude).toBeCloseTo(a.sun.altitude, 9);
    expect(b.sun.across).toBeCloseTo(a.sun.across, 9);
    expect(b.hour).toBe(a.hour);
    expect(a.hour).toBeCloseTo(12 + env.day.locked! / 15, 9);
    const year = yearOf(env, 132).hours * HOUR;
    expect(skyClock(env, 132, year / 4).starRotation).not.toBeCloseTo(a.starRotation, 3);
    expect(Math.abs(skyClock(env, 132, year).starRotation - a.starRotation) % 360).toBeCloseTo(0, 6);
  });

  it('has no seasons', () => {
    expect(yearOf(env, 132).tilt).toBe(0);
    expect(seasonAt(env, 132, 0.3)).toBeNull();
  });

  it('keeps its moons going round', () => {
    const moony: Environment = { ...env, moons: 2 };
    expect(skyClock(moony, 132, 3 * HOUR).moons[0]!.altitude).not.toBeCloseTo(skyClock(moony, 132, 0).moons[0]!.altitude, 3);
  });
});

describe('where on a locked world the gate stands', () => {
  const sunAt = (longitude: number, latitude: number) => (Math.asin(Math.cos((latitude * Math.PI) / 180) * Math.cos((longitude * Math.PI) / 180)) * 180) / Math.PI;

  it('is mostly in the twilight band, sometimes in the day, the deep night only where nothing needs the sun', () => {
    const heights = (biome: Parameters<typeof lockedPlace>[1]) => Array.from({ length: 600 }, (_, i) => sunAt(lockedPlace(i + 1, biome, 20), 20));
    const plants = heights('forest');
    expect(Math.min(...plants)).toBeGreaterThanOrEqual(-6.01);
    const twilight = (list: number[]) => list.filter((a) => a > -10 && a < 18).length / list.length;
    expect(twilight(plants)).toBeGreaterThan(0.6);
    const bare = heights('rocky');
    expect(twilight(bare)).toBeGreaterThan(0.5);
    expect(bare.filter((a) => a < -10).length).toBeGreaterThan(60);
  });
});
