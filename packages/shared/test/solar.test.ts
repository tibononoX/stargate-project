// Earth and the Solar System as they are (solar.ts): the planet info and the star system panel's for Earth.
import { describe, expect, it } from 'vitest';
import { EARTH_ENVIRONMENT, SOLAR_SYSTEM, environmentSchema, survival } from '../src/index.js';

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
});
