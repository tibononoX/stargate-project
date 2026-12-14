// The system's other planets in Play in 3D (docs/real-sky-plan/08 phase 1; src/tuner/camera/neighbours.ts, heavens.ts, world.ts, glSky360.ts): each rocky or
// dwarf one a world of our own generation, true to what the star system map says of it; what each reflects, as such planets are measured; each in the sky
// where it is, as bright as its world and its phase make it, drawn as a point or a ball.
import { readFileSync } from 'node:fs';
import { AU_KM, seededPlanet, starSystem, surfaceTemperature, systemBodies, type Environment, type StarSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { airLayers } from '../src/tuner/camera/air.ts';
import { GIANT_ALBEDO, heavensAt, lambertPhase, planetAlbedo } from '../src/tuner/camera/heavens.ts';
import { biomeOf, neighbourLight, neighbourOf, neighboursOf, neighbourSeed, THICK_CLOUDS, type Neighbour } from '../src/tuner/camera/neighbours.ts';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');
const lum = (c: readonly number[]) => 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!;
const DEG = Math.PI / 180;

/** Every other planet of the first 150 worlds' systems. */
const ALL: { seed: number; env: Environment; system: StarSystem; n: Neighbour }[] = [];
for (let seed = 1; seed <= 150; seed++) {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  for (const n of neighboursOf(system, env, seed)) ALL.push({ seed, env, system, n });
}
const ROCKY = ALL.filter((x) => x.n.own);
const mean = (list: readonly (readonly number[])[]) => [0, 1, 2].map((c) => list.reduce((s, v) => s + v[c]!, 0) / list.length);

describe('each other planet, a world of its own', () => {
  it('is the same each time, from a seed of its own, the gate\'s world untouched', () => {
    const { seed, env, system, n } = ROCKY[0]!;
    expect(neighbourOf(system, env, seed, n.index)).toEqual(n);
    // (Its siblings' seeds all apart, none the gate's.)
    for (let s = 1; s <= 40; s++) {
      const e = seededPlanet(s);
      const seeds = starSystem(e, s).planets.map((_, i) => neighbourSeed(s, i));
      expect(new Set([...seeds, s]).size).toBe(seeds.length + 1);
    }
    expect(seededPlanet(seed)).toEqual(env);
  });

  it('is what the star system map says of it: its star, its light, its size, its mass, its air, its warmth, its day and its tilt', () => {
    expect(ROCKY.length).toBeGreaterThan(300);
    for (const { system, n } of ROCKY) {
      const { env, body } = n.own!;
      expect(env.star).toEqual({ temperature: system.star.temperature, insolation: n.planet.insolation });
      expect(env.body).toEqual({ radius: n.planet.radius });
      expect([body.radius, body.radiusKm, body.mass, body.gravity, body.density]).toEqual([n.planet.radius, n.map.radiusKm, n.map.mass, n.map.gravity, n.map.density]);
      if (n.map.atmosphere && n.map.atmosphere.pressure >= 0.003) expect(env.atmosphere).toEqual(n.map.atmosphere);
      else expect(env.atmosphere.pressure).toBe(0);
      // (The same air in the same light: the card's warmth; an airless one's within its albedo's 0.12 against the game's 0.08, a percent of its kelvins.)
      expect(Math.abs(surfaceTemperature(env) - n.map.temperature)).toBeLessThan(0.015 * (n.map.temperature + 273.15) + 0.6);
      expect(env.day.locked !== undefined).toBe(n.map.day === null);
      expect(env.year!.tilt).toBe(n.map.tilt);
      expect(body.scaleHeight > 0).toBe(env.atmosphere.pressure >= 0.003);
    }
  });

  it('takes a biome its air and its warmth fit, life only where its air has oxygen and its warmth suits it', () => {
    const living = ['jungle', 'savanna', 'beach', 'swamp', 'mediterranean', 'plains', 'forest', 'heath', 'taiga', 'tundra'];
    for (const { n } of ROCKY) {
      const { env, body } = n.own!;
      const air = n.map.air;
      if (air === 'none') expect(env.biome).toBe(n.planet.insolation < 0.1 ? 'ice' : 'rocky');
      if (air === 'thick') expect(env.biome).toBe('volcanic');
      if (air === 'hazy') expect(env.biome).toBe('ice');
      if (air === 'thin') expect(['desert', 'rocky']).toContain(env.biome);
      if (living.includes(env.biome)) expect(env.atmosphere.gases.o2).toBeGreaterThanOrEqual(0.1);
      expect(body.life === 'complex').toBe(living.includes(env.biome));
    }
    // (An Earth's air with oxygen, as warm as each: its living biome; warmer than them all a desert, colder ice; without oxygen, rock.)
    const earth = { ...ROCKY[0]!.n.map, air: 'earthlike' as const, atmosphere: { pressure: 1, gases: { n2: 0.78, o2: 0.2, ar: 0.01, co2: 0.0006, h2o: 0.009, ch4: 0, so2: 0 }, dust: 0.03, haze: 0, clouds: 0.45 } };
    expect(biomeOf(earth, 27, 0.01)).toBe('jungle');
    expect(['forest', 'plains', 'heath']).toContain(biomeOf(earth, 10, 0.5));
    expect(biomeOf(earth, -8, 0.5)).toBe('tundra');
    expect(biomeOf(earth, 45, 0.5)).toBe('desert');
    expect(biomeOf(earth, -30, 0.5)).toBe('ice');
    expect(biomeOf({ ...earth, atmosphere: { ...earth.atmosphere, gases: { ...earth.atmosphere.gases, o2: 0, n2: 0.98 } } }, 10, 0.5)).toBe('rocky');
  });

  it('a giant has no ground of ours, and is as bright full as its kind is measured, in its colour', () => {
    const giants = ALL.filter((x) => x.n.planet.kind === 'gas giant' || x.n.planet.kind === 'ice giant');
    expect(giants.length).toBeGreaterThan(50);
    for (const { n } of giants) {
      expect(n.own).toBeNull();
      expect(n.law).toBeNull();
      expect(Object.values(GIANT_ALBEDO).some((a) => Math.abs(lum(n.geometric) - a) < 1e-9)).toBe(true);
    }
  });

  it('reflects as such planets are measured (Mallama, Krobusek and Pavlov 2017, V: Mercury 0.142, Venus 0.689, Mars 0.170 and red)', () => {
    const of = (air: string) => mean(ROCKY.filter((x) => x.n.map.air === air).map((x) => x.n.geometric));
    // (Airless: as a Mercury, its rock's own light, the Moon's law.)
    const bare = of('none');
    expect(lum(bare)).toBeGreaterThan(0.1);
    expect(lum(bare)).toBeLessThan(0.25);
    // (A thin dusty air over a desert: a Mars, red (its R 0.288, B 0.088).)
    const mars = of('thin');
    expect(mars[1]).toBeGreaterThan(0.11);
    expect(mars[1]).toBeLessThan(0.23);
    expect(mars[0]! / mars[2]!).toBeGreaterThan(2);
    // (A thick cloudy air: a Venus, the brightest: its whole reflecting at least what Venus's does over all its light (its Bond albedo 0.76), more in the
    // visible, where it takes less; full, a Lambert ball's two thirds of it.)
    const venus = of('thick');
    expect(lum(venus)).toBeGreaterThan(0.45);
    const venusAll = mean(ROCKY.filter((x) => x.n.map.air === 'thick').map((x) => x.n.reflects));
    expect(lum(venusAll)).toBeGreaterThan(0.74);
    expect(lum(venusAll)).toBeLessThan(0.92);
    expect(lum(venus)).toBeGreaterThan(lum(mars) * 2);
  });

  it("gives a thick air's clouds a Venus's depth: alone, they reflect what Venus does on the whole", () => {
    const { n } = ROCKY.find((x) => x.n.map.air === 'thick')!;
    const air = airLayers({ ...n.own!.env, atmosphere: { ...n.own!.env.atmosphere, pressure: 0 } }, 1000, 6e6);
    const deck = lum(planetAlbedo({ sea: 0, ice: 0, land: [0, 0, 0], clouds: 1, air, cloudDepth: THICK_CLOUDS }));
    expect(deck).toBeGreaterThan(0.7);
    expect(deck).toBeLessThan(0.8);
    // (The Earth's mean clouds unless said: the home planet's light on its moons unchanged.)
    expect(planetAlbedo({ sea: 0, ice: 0, land: [0, 0, 0], clouds: 1, air })).toEqual(planetAlbedo({ sea: 0, ice: 0, land: [0, 0, 0], clouds: 1, air, cloudDepth: 3.7 }));
  });
});

describe('the other planets in the sky', () => {
  it('are where the star system map has them from the gate\'s world, as far, as big, each its sun\'s light', () => {
    for (const seed of [1, 5, 8, 37]) {
      const env = seededPlanet(seed);
      const system = starSystem(env, seed);
      const map = systemBodies(system, env, seed);
      const now = 3.6e9;
      const h = heavensAt(env, seed, now, env.day.latitude, 0.4);
      const places = map.places(now);
      const home = places.get(map.gate.id)!;
      const star = places.get(system.star.id)!;
      expect(h.planets.length).toBe(system.planets.filter((p) => !p.gate).length);
      for (const p of h.planets) {
        const at = places.get(system.planets[p.index]!.id)!;
        const to = at.map((c, i) => c - home[i]!);
        const far = Math.hypot(...to);
        expect(p.far / 1000 / AU_KM).toBeCloseTo(far, 9);
        // (The angle between the sun and it, the same in the land's frame as in the system's.)
        const sunTo = star.map((c, i) => c - home[i]!);
        const cos = to.reduce((s, c, i) => s + c * sunTo[i]!, 0) / far / Math.hypot(...sunTo);
        expect(p.way[0] * h.sun[0] + p.way[1] * h.sun[1] + p.way[2] * h.sun[2]).toBeCloseTo(cos, 6);
        expect(p.radius).toBe(Math.round(system.planets[p.index]!.radius * 6371) * 1000);
        expect(p.light).toBeCloseTo(system.planets[p.index]!.insolation / system.planets.find((q) => q.gate)!.insolation, 9);
        expect(p.before).toBe(far < Math.hypot(...sunTo));
      }
    }
  });

  it('are lit by their phase: full beyond the sun, a crescent between, as bright as their world makes them', () => {
    const { n } = ROCKY.find((x) => x.n.law === null)!;
    const full = neighbourLight(n, 0, 2, 1e-4);
    expect(full[1]).toBeCloseTo(n.geometric[1] * 2 * 1e-8, 15);
    // (A Lambert ball a quarter lit: 1/pi of its full.)
    expect(neighbourLight(n, 90 * DEG, 2, 1e-4)[1] / full[1]).toBeCloseTo(1 / Math.PI, 9);
    const bare = ROCKY.find((x) => x.n.law !== null)!.n;
    const [a, b, c] = [0, 60, 150].map((d) => neighbourLight(bare, d * DEG, 1, 1e-4)[1]);
    expect(a).toBeGreaterThan(b!);
    expect(b).toBeGreaterThan(c!);
    // (Airless, the Moon's law: darker away from full than a Lambert ball.)
    expect(b! / a!).toBeLessThan(lambertPhase(60 * DEG));
  });

  it('make Venus from the Earth as bright as it is seen at its greatest brilliancy (some -4.6 to -4.9)', () => {
    // (Its geometric albedo 0.689, a Lambert ball's law; 0.43 AU off, 118 degrees from full, 1/0.723² of the Earth's light.)
    const venus = { geometric: [0.689, 0.689, 0.689] as const, law: null };
    const light = neighbourLight(venus, 118 * DEG, 1 / 0.723 ** 2, 6052 / (0.43 * AU_KM));
    const magnitude = -26.74 - 2.5 * Math.log10(light[1]);
    expect(magnitude).toBeLessThan(-4);
    expect(magnitude).toBeGreaterThan(-5.2);
  });

  it('spread their light over their disc as a Lambert ball does: all of it on the whole, at every phase', () => {
    // (The sky's disc: its radiance at a point of its face max(0, n·s) over its disc's mean of it, (2/3) pi r² Russell's law; summed over the disc.)
    for (const deg of [0, 60, 120, 170]) {
      const a = deg * DEG;
      const s = [Math.sin(a), 0, Math.cos(a)];
      let sum = 0;
      const N = 400;
      for (let j = 0; j < N; j++)
        for (let i = 0; i < N; i++) {
          const [x, y] = [((i + 0.5) / N) * 2 - 1, ((j + 0.5) / N) * 2 - 1];
          if (x * x + y * y > 1) continue;
          sum += Math.max(0, x * s[0]! + y * s[1]! + Math.sqrt(1 - x * x - y * y) * s[2]!) * (4 / (N * N));
        }
      // (Within the grid's own error at its edge, two percent.)
      expect(Math.abs(sum / ((2 / 3) * Math.PI * lambertPhase(a)) - 1)).toBeLessThan(0.02);
    }
  });

  it('are drawn as a point while under a pixel or two, a ball lit by its sun once bigger, hiding what is behind, one before its sun hiding it', () => {
    const sky = source('glSky360.ts');
    expect(sky).toContain('uniform vec4 u_planets[${PLANETS}];');
    expect(sky).toContain('uniform int u_planetCount;');
    // (As a star's point: its light over the eye's spread; its disc's light from its sun; stars hidden behind it; the sun where it crosses it.)
    expect(sky).toContain('vec3 point_ = light_ * exp(-off_ * off_ / (2.0 * sigma_ * sigma_)) / (6.2831853 * sigma_ * sigma_);');
    expect(sky).toContain('max(0.0, dot(n_, u_planetSun[i].xyz)) / (3.1415927 * r_ * r_ * max(u_planetLight[i].a, 1e-6))');
    expect(sky).toContain('beyond = beyond * (1.0 - disc_) + point_ * (1.0 - shown_) + face_ * disc_;');
    expect(sky).toMatch(/\* \(1\.0 - before\) \* \(1\.0 - planetOver\)/);
    // (Behind the moons and the giant: what they cover hides it too.)
    expect(sky.indexOf('float planetOver = 0.0;')).toBeLessThan(sky.indexOf('beyond *= 1.0 - cover;'));
    expect(source('world.ts')).toContain('planets: planetsOf(clock.heavens),');
  });
});
