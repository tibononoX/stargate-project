import { describe, expect, it } from 'vitest';
import { ATMOSPHERE_PRESETS, BIOMES, ROCHE_MARGIN, mainSequence, planetBody, rocheLimit, seededPlanet, seededWorld, spaceWeather, starSystem, starWinds, type Environment } from '../src/index.js';

const world = (biome: Environment['biome'], seed: number): Environment => ({ biome, detail: 0.6, mount: 'ramp', ...seededWorld(seed, biome) });
const earth = (patch: Partial<Environment> = {}): Environment => ({
  ...world('forest', 3),
  atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere,
  star: { temperature: 5778, insolation: 1 },
  ...patch,
});

describe('the star', () => {
  it('is a main-sequence star of its colour: the Sun at 5778 K, a red dwarf small and dim, an F star big and bright', () => {
    const sun = mainSequence(5778);
    expect(sun.mass).toBeCloseTo(1, 2);
    expect(sun.luminosity).toBeCloseTo(1, 2);
    expect(sun.spectral).toBe('G');
    const m = mainSequence(3200);
    expect(m.spectral).toBe('M');
    expect(m.luminosity).toBeLessThan(0.05);
    expect(mainSequence(7000).luminosity).toBeGreaterThan(2);
  });

  it("puts the planet where its starlight comes from: Earth's light from the Sun, 1 AU; from a red dwarf, far closer", () => {
    expect(starSystem(earth(), 3).orbit.distance).toBeCloseTo(1, 2);
    expect(starSystem(earth(), 3).orbit.periodDays).toBeCloseTo(365, -1);
    expect(starSystem(earth({ star: { temperature: 3200, insolation: 1 } }), 3).orbit.distance).toBeLessThan(0.2);
  });
});

describe("the planet's body", () => {
  it('has a size within what its air allows, and a coherent mass, gravity and escape velocity', () => {
    for (const biome of BIOMES) {
      for (let seed = 1; seed <= 12; seed++) {
        const b = planetBody(world(biome, seed), seed);
        expect(b.radius, biome).toBeGreaterThan(0.1);
        expect(b.radius, biome).toBeLessThanOrEqual(2.2);
        expect(b.mass).toBeCloseTo((b.density / 5.51) * b.radius ** 3, 1);
        expect(b.gravity).toBeCloseTo(b.mass / b.radius ** 2, 1);
        expect(b.escape).toBeCloseTo(11.19 * Math.sqrt(b.mass / b.radius), 1);
      }
    }
    // Airless worlds are small; Earth-like airs are held by Earth-like worlds.
    const airless = { ...world('rocky', 5), atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere };
    expect(planetBody(airless, 5).radius).toBeLessThan(0.65);
    const b = planetBody(earth(), 3);
    expect(b.radius).toBeGreaterThan(0.69);
    expect(b.radius).toBeLessThan(1.61);
  });

  it('is big enough to hold its own air (Jeans escape), a cold Titan holding nitrogen as a small world', () => {
    const titan = { ...world('ice', 4), atmosphere: ATMOSPHERE_PRESETS.titan.atmosphere };
    const t = planetBody(titan, 4);
    expect(t.escape).toBeGreaterThan(1.5);
    // A warm, oxygen-rich air needs an Earth-like world.
    expect(planetBody(earth(), 9).escape).toBeGreaterThan(6);
  });

  it('takes a radius set by hand, the rest following from it', () => {
    const small = planetBody(earth({ body: { radius: 0.5 } }), 3);
    const big = planetBody(earth({ body: { radius: 1.8 } }), 3);
    expect(small.radius).toBe(0.5);
    expect(big.gravity).toBeGreaterThan(small.gravity * 3);
    expect(big.radiusKm).toBe(Math.round(1.8 * 6371));
  });

  it("puts the auroral oval by the field: Earth's about 64°, a weak field's towards the equator, none without a field", () => {
    const ovals: { b: number; lat: number; wind: number }[] = [];
    for (let seed = 1; seed <= 60; seed++) {
      const s = starSystem(earth(), seed);
      if (s.planet.oval) ovals.push({ b: s.planet.magnetic, lat: s.planet.oval.equatorward, wind: s.star.activity });
      else expect(s.planet.magnetic).toBeLessThan(0.05);
    }
    expect(ovals.length).toBeGreaterThan(30);
    for (const o of ovals) {
      expect(o.lat).toBeGreaterThan(20);
      expect(o.lat).toBeLessThan(80);
    }
    // At a fixed star's wind, the stronger the field, the nearer the pole.
    const sorted = [...ovals].filter((o) => Math.abs(o.wind - ovals[0]!.wind) < 1e9).sort((a, b) => a.b / a.wind ** 0.5 - b.b / b.wind ** 0.5);
    expect(sorted[0]!.lat).toBeLessThan(sorted[sorted.length - 1]!.lat);
  });

  it('is habitable where water is liquid, the air thick enough and the gravity bearable; life by its biome', () => {
    expect(planetBody(earth(), 3).habitability).toBeGreaterThan(0.3);
    expect(planetBody({ ...world('rocky', 5), atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere }, 5).habitability).toBe(0);
    expect(planetBody(earth(), 3).life).toBe('complex');
    expect(planetBody(world('rocky', 5), 5).life).toBe('none');
    // A tundra's year is below freezing on average, but its summers thaw: its plants live there, so it is habitable.
    for (let seed = 1; seed <= 40; seed++) {
      const body = planetBody(world('tundra', seed), seed);
      expect(body.life).toBe('complex');
      expect(body.habitability).toBeGreaterThan(0.05);
    }
  });
});

describe("the planet's orbit and its star's tides", () => {
  it('gives the Roche limit of a body round a star: an Earth round a 0.06-Sun brown dwarf, 0.0028 AU', () => {
    expect(rocheLimit(0.06, 5.5)).toBeCloseTo(0.00282, 4);
    // A denser body may come nearer; a heavier star tears from farther.
    expect(rocheLimit(0.06, 8)).toBeLessThan(rocheLimit(0.06, 5.5));
    expect(rocheLimit(1, 5.5)).toBeGreaterThan(rocheLimit(0.06, 5.5));
  });

  it("never sets a world within its star's tearing tides: one too close for its light is set back, its warmth kept", () => {
    let moved = 0;
    for (let seed = 1; seed <= 6000; seed++) {
      const env = seededPlanet(seed);
      const s = starSystem(env, seed);
      // (Its brightest sun's mass alone: a close pair's limit is farther still.)
      expect(s.orbit.distance, `seed ${seed}`).toBeGreaterThanOrEqual(ROCHE_MARGIN * rocheLimit(s.star.mass, s.planet.density) * 0.995);
      for (const p of s.planets.filter((q) => !q.gate)) expect(p.distance).toBeGreaterThanOrEqual(rocheLimit(s.star.mass, 5.5) * 0.995);
      if (s.orbit.tides > 0) {
        moved++;
        // Less light than its warmth needs; the tides give the rest, its world (its warmth) unchanged.
        expect(s.orbit.starlight).toBeLessThan(env.star.insolation);
        expect(s.orbit.starlight / env.star.insolation).toBeCloseTo(1 - s.orbit.tides, 2);
      } else expect(s.orbit.starlight / env.star.insolation).toBeCloseTo(1, 2);
    }
    // Round dim brown dwarfs and cool white dwarfs: about one world in a hundred.
    expect(moved).toBeGreaterThan(20);
    expect(moved).toBeLessThan(150);
  });

  it('warms a world round a dim brown dwarf mostly by tides', () => {
    const seed = Array.from({ length: 20000 }, (_, i) => i + 1).find((n) => starSystem(seededPlanet(n), n).star.spectral === 'Y')!;
    const s = starSystem(seededPlanet(seed), seed);
    expect(s.orbit.tides).toBeGreaterThan(0.5);
    // Earth's own orbit: its light, no tides.
    const earthLike = starSystem({ ...world('plains', 3), star: { temperature: 5778, insolation: 1 } }, 3);
    expect(earthLike.orbit.tides).toBe(0);
  });
});

describe('the space weather (aurora storms)', () => {
  const sample = (env: Environment, seed: number) => {
    const sys = starSystem(env, seed);
    let storm = 0;
    let great = 0;
    const N = 12_000;
    for (let i = 0; i < N; i++) {
      const v = spaceWeather(sys, seed, 1.8e12 + i * 900_000);
      if (v > 0.45) storm++;
      if (v > 0.8) great++;
    }
    return { storm: storm / N, great: great / N, sys };
  };

  it('is mostly quiet, storms now and then, great ones rare, the same for everyone', () => {
    const { storm, great, sys } = sample(earth(), 3);
    expect(storm).toBeGreaterThan(0.002);
    expect(storm).toBeLessThan(0.15);
    expect(great).toBeLessThan(storm / 3);
    expect(spaceWeather(sys, 3, 1.8e12 + 5e6)).toBe(spaceWeather(sys, 3, 1.8e12 + 5e6));
  });

  it("storms more often round a red dwarf than round the Sun (on the average of many stars)", () => {
    let sunlike = 0;
    let red = 0;
    for (let seed = 1; seed <= 12; seed++) {
      sunlike += sample(earth(), seed).storm;
      red += sample(earth({ star: { temperature: 3300, insolation: 1 } }), seed).storm;
    }
    expect(red).toBeGreaterThan(sunlike * 1.5);
  });

  it("storms by the strongest of the stars' winds: a close pair's more active star, its oval pushed in by both", () => {
    const seed = Array.from({ length: 4000 }, (_, i) => i + 1).find((s) => { const sys = starSystem(seededPlanet(s), s); return sys.layout === 'close pair' && sys.planet.oval !== null; })!;
    const sys = starSystem(seededPlanet(seed), seed);
    const winds = starWinds(sys);
    expect(winds).toHaveLength(2);
    expect(winds[0]!.wind).toBeGreaterThanOrEqual(winds[1]!.wind);
    // The companion stirred up: the storms follow it; quietened, the planet's star's own.
    const other = sys.stars.find((s) => s !== sys.star)!;
    const withOther = (activity: number) => ({ ...sys, stars: sys.stars.map((s) => (s === other ? { ...other, activity } : s)) });
    const stormy = withOther(sys.star.activity * 20);
    expect(starWinds(stormy)[0]!.star.id).toBe(other.id);
    const count = (system: typeof sys) => Array.from({ length: 6000 }, (_, i) => spaceWeather(system, seed, 1.8e12 + i * 900_000)).filter((v) => v > 0.45).length;
    expect(count(stormy)).toBeGreaterThan(count(withOther(0)));
    expect(count(withOther(0))).toBe(count({ ...sys, stars: sys.stars.filter((s) => s !== other), layout: 'single' }));
    // A lone star: its own wind alone.
    const lone = starSystem(earth(), 3);
    expect(starWinds(lone)).toEqual([{ star: lone.star, wind: lone.star.activity / lone.orbit.distance ** 2 }]);
  });

  it('changes smoothly: no jump from one second to the next', () => {
    const sys = starSystem(earth(), 3);
    for (let t = 0; t < 2 * 86_400_000; t += 60_000) expect(Math.abs(spaceWeather(sys, 3, 1.8e12 + t + 1000) - spaceWeather(sys, 3, 1.8e12 + t))).toBeLessThan(0.01);
  });
});
