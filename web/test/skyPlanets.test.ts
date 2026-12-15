// The system's other planets in Play in 3D (docs/real-sky-plan/08 phases 1 and 2; src/tuner/camera/neighbours.ts, heavens.ts, world.ts, glSky360.ts,
// maps/ground.ts): each rocky or dwarf one a world of our own generation, true to what the star system map says of it; what each reflects, as such planets
// are measured; each in the sky where it is, as bright as its world and its phase make it, drawn as a point or a ball; its map made, its ground baked and
// laid on its disc and on its ball in the system map, its light from it.
import { readFileSync } from 'node:fs';
import { AU_KM, planetGiant, seededPlanet, seededRandom, starSystem, surfaceTemperature, systemBodies, systemMotion, tidalHeat, type Environment, type StarSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { airLayers } from '../src/tuner/camera/air.ts';
import { sunwardOf } from '../src/tuner/camera/climate.ts';
import { CHANNELS, gateOrbit, globeMap, globePlan } from '../src/tuner/camera/globeMap.ts';
import { GIANT_ALBEDO, heavensAt, lambertPhase, planetAlbedo, planetOver, planetshine, type V3 } from '../src/tuner/camera/heavens.ts';
import { ICY } from '../src/tuner/camera/kit.ts';
import { biomeOf, neighbourFrame, neighbourPlace, neighbourSeed } from '../src/tuner/camera/otherWorld.ts';
import { groundLight, groundTurn, neighbourLight, neighbourLightsOf, neighbourOf, neighboursOf, THICK_CLOUDS, turned, type Neighbour } from '../src/tuner/camera/neighbours.ts';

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
    // (Its whole over its disc and round it as its air lays it, by its phase: phase 3, planetAir.ts, test/skyPlanetAir.test.ts.)
    expect(sky).toContain('vec3 whole_ = light_ / (3.1415927 * r_ * r_ * max(a4_.rgb, vec3(1e-12)));');
    expect(sky).toContain('beyond = beyond * (1.0 - disc_) + point_ * (1.0 - shown_) + face_ * disc_ + limb_ * (1.0 - disc_) * shown_;');
    expect(sky).toMatch(/\* \(1\.0 - before\) \* \(1\.0 - planetOver\)/);
    // (Behind the moons and the giant: what they cover hides it too.)
    expect(sky.indexOf('float planetOver = 0.0;')).toBeLessThan(sky.indexOf('beyond *= 1.0 - cover;'));
    expect(source('world.ts')).toContain('planets: planetsFrom(clock.heavens, null),');
  });
});

const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
const cross = (a: readonly number[], b: readonly number[]) => [a[1]! * b[2]! - a[2]! * b[1]!, a[2]! * b[0]! - a[0]! * b[2]!, a[0]! * b[1]! - a[1]! * b[0]!];
const near = (a: readonly number[], b: readonly number[], digits = 9) => [0, 1, 2].forEach((i) => expect(a[i]).toBeCloseTo(b[i]!, digits));
const airless = (n: Neighbour) => n.own!.env.atmosphere.pressure < 0.003;

describe('their ground (phase 2): its map made, its ground baked, laid on its disc and its ball', () => {
  it("makes a gate's world's map as before, what it reads of its system its own", () => {
    const seed = 3000;
    const env = seededPlanet(seed);
    const system = starSystem(env, seed);
    expect(globeMap(env, seed, system.planet, system.star.age, 24, {}, gateOrbit(env, seed)).cells).toEqual(globeMap(env, seed, system.planet, system.star.age, 24).cells);
  }, 60_000);

  it('gives a neighbour\'s map its own year and tides as the system has them (its moons, its sun unless locked to it), and no giant to go round', () => {
    for (const { seed, env, system, n } of ROCKY.slice(0, 80)) {
      const own = n.own!;
      const bodies = systemBodies(system, env, seed);
      const moons = bodies.bodies.filter((b) => b.parent === n.planet.id && b.role === 'moon' && b.world && b.orbit);
      expect(own.orbit.raisers.length).toBe(moons.length + (own.env.day.locked !== undefined ? 0 : 1));
      expect(own.orbit.yearDays).toBe(bodies.byId.get(n.planet.id)!.orbit!.days);
      expect(own.orbit.steadied).toBe(moons.some((m) => m.world!.mass >= 0.01 * own.body.mass));
      // (Its own seed would roll it a giant: it has none.)
      expect(planetGiant(own.seed, own.env)).toBeNull();
      expect(tidalHeat(own.env, own.seed)).toBe(0);
    }
  });

  it('lays an airless world of ice in ice where it is coldest, a share of its own (Callisto to Europa); a dead rock in none; no gate\'s world is one', () => {
    const icy = ROCKY.filter((x) => x.n.own!.env.biome === 'ice' && airless(x.n)).slice(0, 3);
    expect(icy.length).toBe(3);
    for (const { system, n } of icy) {
      const own = n.own!;
      const map = globeMap(own.env, own.seed, own.body, system.star.age, 16, {}, own.orbit);
      const share = ICY.least + (1 - ICY.least) * seededRandom(own.seed, 62)();
      const cells = map.cells.length / CHANNELS;
      let under = 0;
      for (let c = 0; c < cells; c++) if (map.cells[c * CHANNELS + 1]! + map.climate[c * 4]! <= map.kit.caps) under++;
      expect(Math.abs(under / cells - share)).toBeLessThan(0.01);
    }
    const rock = ROCKY.find((x) => x.n.own!.env.biome === 'rocky' && airless(x.n))!;
    expect(globeMap(rock.n.own!.env, rock.n.own!.seed, rock.n.own!.body, rock.system.star.age, 16, {}, rock.n.own!.orbit).kit.caps).toBe(-999);
    for (let seed = 0; seed < 3000; seed++) {
      const env = seededPlanet(seed);
      expect(env.biome === 'ice' && env.atmosphere.pressure < 0.003).toBe(false);
    }
  }, 60_000);

  it('lays its ground on its ball from where one would stand on it: on its equator, its sun overhead there if it is locked to it', () => {
    for (const { n } of ROCKY.slice(0, 40)) {
      const s = n.own!.seed;
      const f = neighbourFrame(s);
      const [m, e, a] = [f.slice(0, 3), f.slice(3, 6), f.slice(6, 9)];
      for (const [u, v, k] of [[m, m, 1], [e, e, 1], [a, a, 1], [m, e, 0], [m, a, 0], [e, a, 0]] as const) expect(dot(u, v)).toBeCloseTo(k, 12);
      // (Right-handed: its east its north crossed with its meridian, as it turns.)
      near(cross(a, m), e, 12);
      near(a, [0, 1, 0], 12);
      near(m, sunwardOf(s), 12);
      expect(neighbourPlace(s)).toEqual({ up: sunwardOf(s), facing: 0, above: 0, latitude: 0 });
    }
  });

  it('turns its ground onto its disc as it turns: its pole, its meridian and its east where its map has them, never mirrored; a locked one\'s day side to its sun', () => {
    let locked = 0;
    for (const seed of [1, 5, 8, 15, 37]) {
      const env = seededPlanet(seed);
      const system = starSystem(env, seed);
      const list = neighboursOf(system, env, seed);
      // (Round a close pair, a locked one faces the pair's middle, between its suns: bodies.ts.)
      const lone = systemMotion(system, env, seed).pair === null;
      for (const now of [3.6e9, 9.1e10]) {
        const h = heavensAt(env, seed, now, env.day.latitude, 0.4);
        // (The gate's land's frame right-handed, as the system's: its right crossed with its up its back.)
        near(cross(h.axes[0], h.axes[1]), h.axes[2]);
        for (const p of h.planets) {
          const n = list.find((x) => x.index === p.index)!;
          if (!n.own) continue;
          const f = neighbourFrame(n.own.seed);
          const q = groundTurn(p.axis, p.meridian, f);
          expect(Math.hypot(...q)).toBeCloseTo(1, 12);
          const flat = p.meridian.map((c, i) => c - p.axis[i]! * dot(p.meridian, p.axis));
          const m = flat.map((c) => c / Math.hypot(...flat)) as unknown as V3;
          near(turned(q, p.axis), [0, 1, 0]);
          near(turned(q, m), f.slice(0, 3));
          near(turned(q, cross(p.axis, m) as unknown as V3), f.slice(3, 6));
          if (n.own.env.day.locked === undefined || !lone) continue;
          locked++;
          // (Its sun over the place under it for good, as far off it as its axis leans.)
          const lean = Math.acos(Math.min(1, dot(turned(q, p.sun), sunwardOf(n.own.seed)))) / DEG;
          expect(lean).toBeLessThanOrEqual((n.own.env.year?.tilt ?? 0) + 2);
        }
      }
    }
    expect(locked).toBeGreaterThan(0);
  });

  it('takes its light from its ground once baked: what it reflects under its air and its clouds, its ground\'s mean kept for its disc', () => {
    const thin = ROCKY.find((x) => x.n.own!.env.biome === 'desert' && x.n.map.air === 'thin')!.n;
    const thick = ROCKY.find((x) => x.n.own!.env.biome === 'volcanic')!.n;
    const bare = ROCKY.find((x) => airless(x.n))!.n;
    const mean: V3 = [0.3, 0.17, 0.08];
    for (const n of [thin, thick, bare]) {
      const lit = groundLight(n, mean);
      expect(lit.mean).toEqual(mean);
      expect(lit.air).toBe(n.air);
      expect(lit.law).toEqual(n.law);
      expect(lit.geometric).toEqual(airless(n) ? lit.reflects : lit.reflects.map((c) => (2 / 3) * c));
    }
    // Airless, its ground all there is; a thin Martian air a little over it; a Venus's deck bright whatever is under it.
    near(groundLight(bare, mean).reflects, mean, 12);
    expect(lum(groundLight(thin, mean).reflects) / lum(mean)).toBeGreaterThan(0.8);
    expect(lum(groundLight(thick, mean).reflects)).toBeGreaterThan(0.45);
    // (The same as the whole's planetAlbedo over that ground; its slope how much more for each more its ground reflects.)
    const own = thin.own!;
    const veil = { air: airLayers(own.env, own.body.scaleHeight * 1000, own.body.radiusKm * 1000), clouds: own.env.atmosphere.clouds };
    near(planetOver(veil, mean).albedo, planetAlbedo({ sea: 0, ice: 0, land: mean, ...veil }), 12);
    const e = 1e-6;
    const [up, down] = [planetOver(veil, mean.map((c) => c + e) as unknown as V3).albedo, planetOver(veil, mean.map((c) => c - e) as unknown as V3).albedo];
    near(planetOver(veil, mean).slope, [0, 1, 2].map((c) => (up[c]! - down[c]!) / (2 * e)), 6);
  });

  it('reads its ground on its disc alone, as fine as a pixel covers of it, its cube\'s faces in the graphics card\'s order (globeMap.ts wayFace)', () => {
    const sky = source('glSky360.ts');
    expect(sky).toContain('        if (a4_.w >= 0.0 || a5_.w > 0.5) {');
    expect(sky.indexOf('if (along_ <= 0.0 || off_ > r_ + 4.0 * px) continue;')).toBeLessThan(sky.indexOf('textureLod(u_planetGrounds'));
    expect(sky).toContain('g_ = textureLod(u_planetGrounds, vec3(at_.xy, a4_.w * 6.0 + at_.z), lod_).rgb;');
    // (Each face's s and t, as wayFace has them: +x (-z, -y), -x (z, -y), +y (x, z), -y (x, -z), +z (x, -y), -z (-x, -y).)
    for (const [sc, tc, a, face] of [['-d.z', '-d.y', 'x', 0], ['d.z', '-d.y', 'x', 1], ['d.x', 'd.z', 'y', 2], ['d.x', '-d.z', 'y', 3], ['d.x', '-d.y', 'z', 4], ['-d.x', '-d.y', 'z', 5]] as const)
      expect(sky).toContain(`vec3(${sc} / a.${a}, ${tc} / a.${a}, 0.0) * vec3(0.5, 0.5, 1.0) + vec3(0.5, 0.5, ${face}.0)`);
    // (Linear, as the land's colours are read: its texels written in sRGB, decoded by the card.)
    expect(sky).toContain('gl.texStorage3D(gl.TEXTURE_2D_ARRAY, GROUND_LEVELS, gl.SRGB8_ALPHA8, NEIGHBOUR_SIDE, NEIGHBOUR_SIDE, 6 * GROUND_SLOTS);');
    expect(source('world.ts')).toContain('return g ? groundLight(n, g.mean) : n;');
  });
});

describe('their light both ways (phase 5)', () => {
  /** Seed 8's red dwarf, its inner neighbours close: every one each half day of two months, with the planet's light on it. */
  const env = seededPlanet(8);
  const system = starSystem(env, 8);
  const all = neighboursOf(system, env, 8);
  const radius = system.planet.radiusKm * 1000;
  const reflected: V3 = [0.3, 0.3, 0.3];
  const moments = Array.from({ length: 120 }, (_, k) => 1.765e12 + k * 43_200_000).map((t) => heavensAt(env, 8, t, env.day.latitude, 0));

  it("light the land as the sky draws them: a tight system's near a red dwarf brighter than a moonless night's own light, as a quarter Moon", () => {
    let best = 0;
    for (const h of moments)
      for (const x of neighbourLightsOf(h, all, reflected, radius)) {
        near(x.light, neighbourLight(x.n, x.alpha, x.p.light, x.wide), 15);
        best = Math.max(best, lum(x.light));
      }
    // (A moonless night's own light some 0.001 lux, 1e-8 of the Sun's (Kyba et al. 2017); a quarter Moon some 1e-7 (its full 2.5e-6, Allen's).)
    expect(best).toBeGreaterThan(1e-7);
    const world = source('world.ts');
    // (A planet with air by its phase as its own air lays its light: docs/real-sky-plan/11 phase 5.)
    expect(world).toContain("for (const { p, light } of neighbourLightsOf(h, neighboursNow(), [0, 0, 0], RADIUS, [0, 0, 0], airPhase)) all.push({ at: p.way, light, kind: 'planet', which: p.index, bright: false });");
    // (In the eye's meter as the giant's disc is; on the land, their way from the planet's middle, as the aurora's: glTrial.ts's last choice.)
    expect(source('glSky360.ts')).toContain("const giant = g.bodyLights.filter((b) => b.kind === 'giant' || b.kind === 'planet').reduce((sum, b) => {");
    expect(source('glTrial.ts')).toContain(": null) ?? ([b.at[0], b.at[1], -b.at[2]] as V3), light: b.light }));");
  });

  it("take the planet's own light on their dark sides as the moons do (planetshine): most when they are between it and its sun", () => {
    let [most, least] = [{ k: 0, beta: 0 }, { k: Infinity, beta: 0 }];
    for (const h of moments)
      for (const x of neighbourLightsOf(h, all, reflected, radius)) {
        const k = planetshine(x.p.way.map((c) => c * x.p.far) as unknown as V3, h.sun, radius);
        near(x.shine, reflected.map((c) => c * k), 15);
        // (Never more than the planet full, as big as it is from there.)
        expect(k).toBeLessThanOrEqual((2 / 3) * (radius / x.p.far) ** 2 + 1e-18);
        const beta = Math.acos(Math.max(-1, Math.min(1, x.p.way[0] * h.sun[0] + x.p.way[1] * h.sun[1] + x.p.way[2] * h.sun[2])));
        const full = k / ((radius / x.p.far) ** 2);
        if (full > most.k) most = { k: full, beta };
        if (full < least.k) least = { k: full, beta };
      }
    // (The planet full from one between it and the sun, new from one beyond.)
    expect(most.beta).toBeLessThan(least.beta);
    const sky = source('glSky360.ts');
    expect(sky).toContain('face_ += u_sun.rgb * a5_.rgb * planetFace(a0_, a1_, a2_, a3_.w, g_, mu_, mu_, -1.0);');
    expect(sky).toContain('...p.shine, p.near ? 1 : 0,');
    expect(source('world.ts')).toContain('= neighbourLightsOf(h, all, planetReflects(), RADIUS, from, airPhase).flatMap(');
  });
});
