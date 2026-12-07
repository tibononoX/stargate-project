import { describe, expect, it } from 'vitest';
import { ATMOSPHERE_PRESETS, holdRadius, normalizedGases, planetBody, saturation, seededPlanet, seededWorld, surfaceTemperature, withinLimits, worldLimits, type Environment } from '../src/index.js';

const earth = (patch: Partial<Environment> = {}): Environment => ({
  biome: 'forest',
  detail: 0.6,
  mount: 'ramp',
  ...seededWorld(3, 'forest'),
  atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere,
  star: { temperature: 5778, insolation: 1 },
  world: 'chosen',
  ...patch,
});
const withGas = (env: Environment, gases: Partial<Environment['atmosphere']['gases']>): Environment => ({ ...env, atmosphere: { ...env.atmosphere, gases: { ...env.atmosphere.gases, ...gases } } });

describe('saturation', () => {
  it("is each gas's real boiling and frost points", () => {
    // Water: 6.1 hPa at 0 °C, about 1 bar at 100 °C; ice's lower below.
    expect(saturation('h2o', 273.15)).toBeCloseTo(0.0061, 4);
    expect(saturation('h2o', 373.15)).toBeGreaterThan(0.95);
    expect(saturation('h2o', 373.15)).toBeLessThan(1.1);
    expect(saturation('h2o', 253.15)).toBeLessThan(0.0013);
    // Dry ice at 195 K, nitrogen at 77 K, methane at 112 K: about 1 bar each.
    expect(saturation('co2', 194.7)).toBeCloseTo(1, 0);
    expect(saturation('n2', 77.4)).toBeCloseTo(1.013, 3);
    expect(saturation('ch4', 111.7)).toBeCloseTo(1.013, 3);
    // Titan's methane: a few tenths of a bar at 94 K. Above its critical point a gas never condenses.
    expect(saturation('ch4', 94)).toBeGreaterThan(0.1);
    expect(saturation('ch4', 94)).toBeLessThan(0.3);
    expect(saturation('n2', 300)).toBe(Infinity);
  });
});

describe("a world's limits", () => {
  it('leaves a possible world as it is: Earth, Mars, Titan, Venus', () => {
    for (const preset of ['earth', 'mars', 'venus', 'archean'] as const) {
      const env = earth({ atmosphere: ATMOSPHERE_PRESETS[preset].atmosphere });
      expect(withinLimits(env, 3), preset).toBe(env);
    }
    // Titan as cold as Titan.
    const titan = earth({ atmosphere: ATMOSPHERE_PRESETS.titan.atmosphere, star: { temperature: 5778, insolation: 0.011 } });
    expect(surfaceTemperature(titan)).toBeLessThan(-150);
    expect(withinLimits(titan, 3)).toBe(titan);
  });

  it("holds the water vapour to what the warmth allows, the rest of the air making up its share, the pressure kept", () => {
    const cold = withGas(earth({ star: { temperature: 5778, insolation: 0.3 } }), { h2o: 0.02 });
    expect(surfaceTemperature(cold)).toBeLessThan(5);
    const held = withinLimits(cold, 3);
    const x = normalizedGases(held.atmosphere);
    // What its warmest part (its equator) holds, our rough warmth's slack in it.
    const kelvin = surfaceTemperature(held) + 15 + 273.15;
    expect(x.h2o).toBeLessThan(normalizedGases(cold.atmosphere).h2o / 100);
    expect(x.h2o * held.atmosphere.pressure).toBeLessThanOrEqual(saturation('h2o', kelvin) * 1.6);
    expect(withinLimits(held, 3)).toBe(held);
    expect(held.atmosphere.pressure).toBe(cold.atmosphere.pressure);
    // Nitrogen and oxygen keep their proportions.
    const before = normalizedGases(cold.atmosphere);
    expect(x.n2 / x.o2).toBeCloseTo(before.n2 / before.o2, 2);
    expect(worldLimits(held, 3).gases.h2o).toBeLessThan(0.05);
  });

  it('leaves every world as its seed made it, and does not cool one for a change that has nothing to do with its warmth', () => {
    for (let seed = 1; seed <= 1500; seed++) {
      const own = seededPlanet(seed);
      expect(withinLimits(own, seed), String(seed)).toBe(own);
    }
    // (A swamp that froze over at the first slider moved: the owner's bug, 2026-12-07.)
    const swamp: Environment = { ...seededPlanet(141), world: 'chosen' };
    const moved = { ...swamp, day: { ...swamp.day, latitude: 10 }, atmosphere: { ...swamp.atmosphere, dust: 0.7 } };
    expect(withinLimits(moved, 141)).toBe(moved);
  });

  it('cools a wet world no faster than its sun is dimmed, until it freezes over; held once, it stays as it is', () => {
    const swamp: Environment = { ...seededPlanet(141), world: 'chosen' };
    const dimmed = (share: number): Environment => ({ ...swamp, star: { ...swamp.star, insolation: swamp.star.insolation * share } });
    for (const share of [0.98, 0.95, 0.9]) expect(surfaceTemperature(withinLimits(dimmed(share), 141))).toBeCloseTo(surfaceTemperature(dimmed(share)), 5);
    let last = Infinity;
    for (let share = 1; share > 0.15; share -= 0.02) {
      const held = withinLimits(dimmed(share), 141);
      expect(surfaceTemperature(held)).toBeLessThan(last);
      last = surfaceTemperature(held);
      expect(withinLimits(held, 141), String(share)).toBe(held);
    }
    expect(last).toBeLessThan(-90);
  });

  it('thins an air too cold to stay airborne to what does (a Pluto)', () => {
    const pluto = earth({ atmosphere: { pressure: 1, gases: { n2: 0.99, o2: 0, ar: 0, co2: 0, ch4: 0.01, h2o: 0, so2: 0 }, dust: 0.2, haze: 0.2, clouds: 0.3 }, star: { temperature: 5778, insolation: 0.0006 } });
    const held = withinLimits(pluto, 3);
    expect(held.atmosphere.pressure).toBeLessThan(0.1);
    expect(worldLimits(pluto, 3).pressure).toBeLessThan(1);
  });

  it('clears clouds, haze and dust from an airless world', () => {
    const moon = earth({ atmosphere: { ...ATMOSPHERE_PRESETS.airless.atmosphere, clouds: 0.5, dust: 0.4, haze: 0.2 } });
    const held = withinLimits(moon, 3);
    expect(held.atmosphere.clouds).toBe(0);
    expect(held.atmosphere.dust).toBe(0);
    expect(held.atmosphere.haze).toBe(0);
    expect(worldLimits(moon, 3).airborne).toBe(false);
  });

  it('grows a radius set by hand until it holds its air, and leaves one big enough', () => {
    const tiny = earth({ body: { radius: 0.12 } });
    const least = holdRadius(tiny, 3);
    expect(least).toBeGreaterThan(0.12);
    const held = withinLimits(tiny, 3);
    expect(held.body!.radius).toBeGreaterThanOrEqual(least);
    expect(held.body!.radius).toBeLessThan(least + 0.011);
    expect(planetBody(held, 3).escape).toBeGreaterThan(planetBody(tiny, 3).escape);
    const big = earth({ body: { radius: 1.3 } });
    expect(withinLimits(big, 3)).toBe(big);
    expect(worldLimits(big, 3).radius[0]).toBeCloseTo(least, 6);
    // Airless: any size.
    expect(holdRadius(earth({ atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere }), 3)).toBe(0);
  });

  it("keeps a radius set by hand: the seed's draws stay the same (its iron, its field)", () => {
    const seeded = planetBody(earth(), 7);
    const set = planetBody(earth({ body: { radius: seeded.radius } }), 7);
    expect(set.iron).toBe(seeded.iron);
    expect(set.magnetic).toBeCloseTo(seeded.magnetic, 2);
  });
});
