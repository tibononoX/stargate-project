// The pyramid (docs/PLANET_PLAN.md, phase 2): the seed's stars, its planets, the gate's world round them.
import { describe, expect, it } from 'vitest';
import {
  EDDINGTON,
  LORE_SEEDS,
  ATMOSPHERE_PRESETS,
  UNIVERSE_AGE,
  chosenStars,
  detached,
  environmentSchema,
  mainClass,
  mainLifetime,
  mainSequence,
  planetBody,
  seededPlanet,
  seededStars,
  starSystem,
  EARTH_ENVIRONMENT,
  SUN,
  gateCover,
  gateSurvival,
  gateTemperature,
  needsSuit,
  starDangers,
  survival,
  systemBodies,
  type Gas,
  type RadiationCover,
  type Star,
  type StarLayout,
  whiteDwarfRadius,
  type Environment,
} from '../src/index.js';

const SEEDS = Array.from({ length: 2500 }, (_, i) => i * 7919 + 13);
const share = <T>(list: T[], test: (v: T) => boolean) => list.filter(test).length / list.length;

describe("the seed's stars", () => {
  const all = SEEDS.map((seed) => seededStars(seed));

  it('are mostly long-lived main-sequence stars, G and K the commonest; the odd ones rare, every kind there', () => {
    const own = all.map((s) => s.stars.find((x) => x.kind !== 'main') ?? s.stars[0]!);
    expect(share(own, (s) => s.kind === 'main')).toBeGreaterThan(0.82);
    expect(share(own, (s) => s.spectral === 'G' || s.spectral === 'K')).toBeGreaterThan(0.4);
    for (const kind of ['black hole', 'pulsar', 'magnetar', 'neutron star', 'white dwarf', 'brown dwarf', 'giant', 'supergiant', 'wolf-rayet'] as const) {
      const k = share(own, (s) => s.kind === kind);
      expect(k, kind).toBeGreaterThan(0);
      expect(k, kind).toBeLessThan(0.05);
    }
    for (const spectral of ['O', 'B', 'A', 'F', 'M', 'L', 'T', 'D'] as const) expect(own.some((s) => s.spectral === spectral), spectral).toBe(true);
  });

  it('come alone most often, else in pairs close or wide, now and then three', () => {
    expect(share(all, (s) => s.layout === 'single')).toBeGreaterThan(0.5);
    for (const layout of ['close pair', 'wide pair', 'triple'] as const) expect(share(all, (s) => s.layout === layout), layout).toBeGreaterThan(0.02);
    for (const s of all) {
      expect(s.stars.length).toBe(s.layout === 'single' ? 1 : s.layout === 'triple' ? 3 : 2);
      expect(s.lit).toBe(s.layout === 'close pair' || s.layout === 'triple' ? 2 : 1);
    }
  });

  it('give the planet a light the scene can draw, from what lights it; a quiet dead star lights nothing', () => {
    for (const s of all) {
      expect(s.light.temperature).toBeGreaterThanOrEqual(2000);
      expect(s.light.temperature).toBeLessThanOrEqual(15000);
      expect(s.light.luminosity).toBeGreaterThan(0);
      for (const star of s.stars) for (const v of [star.mass, star.radius, star.age, star.activity]) expect(Number.isFinite(v) && v > 0, star.kind).toBe(true);
      // A quiet black hole or a neutron star: the planet circles a companion, the dead star far off.
      const dead = s.stars.find((x) => (x.kind === 'black hole' && !x.disc) || x.kind === 'neutron star');
      if (dead) {
        expect(s.stars[0]!.kind).toBe('main');
        expect(s.layout).toBe('wide pair');
      }
    }
  });

  it('are the same for the same seed', () => {
    expect(seededStars(4242)).toEqual(seededStars(4242));
  });

  it("follow their kind's physics: their light their surface's, under their Eddington limit, of an age their kind can be", () => {
    // (The owner's request, 2026-12-06: no kind with a temperature, size, light or age real physics forbids.)
    const stars = [...all, ...Array.from({ length: 4000 }, (_, i) => seededStars(i * 104729 + 7))].flatMap((s) => s.stars);
    const seen = new Set<string>();
    for (const s of stars) {
      const tag = `${s.kind} ${s.id} ${s.spectral} ${s.temperature} K, ${s.mass} Suns, ${s.radius} R, ${s.luminosity} L, ${s.age} Gyr`;
      seen.add(s.kind);
      expect(s.age, tag).toBeLessThanOrEqual(UNIVERSE_AGE);
      expect(s.luminosity, tag).toBeLessThanOrEqual(EDDINGTON * s.mass);
      // Stefan-Boltzmann (a black hole's disc aside).
      if (s.kind !== 'black hole') expect(Math.abs(Math.log(s.luminosity / (s.radius ** 2 * (s.temperature / 5778) ** 4))), tag).toBeLessThan(0.05);
      if (s.kind === 'main') {
        expect(s.age, tag).toBeLessThanOrEqual(mainLifetime(s.mass));
        expect(s.spectral, tag).toBe(mainClass(s.temperature));
      }
      // A giant has lived out its main sequence (none under 0.9 Suns has, yet); a cool one is big and bright.
      if (s.kind === 'giant') {
        expect(s.mass, tag).toBeGreaterThanOrEqual(0.9);
        expect(s.age, tag).toBeGreaterThanOrEqual(mainLifetime(s.mass) * 0.999);
        expect(s.spectral, tag).toBe(s.temperature >= 3900 ? 'K' : 'M');
        if (s.temperature < 3700) expect(s.radius, tag).toBeGreaterThan(40);
      }
      if (s.kind === 'supergiant') {
        expect(s.age, tag).toBeGreaterThanOrEqual(mainLifetime(s.mass) * 0.999);
        expect(s.age, tag).toBeLessThan(0.05);
        expect(s.spectral, tag).toBe(s.temperature >= 10000 ? 'B' : s.temperature >= 3900 ? 'K' : 'M');
      }
      if (s.kind === 'wolf-rayet') expect(s.age, tag).toBeLessThan(0.008);
      // Degenerate matter: the heavier, the smaller; none lighter than what single stars leave in the universe's age.
      if (s.kind === 'white dwarf') {
        expect(s.mass, tag).toBeGreaterThanOrEqual(0.555);
        expect(Math.abs(Math.log(s.radius / whiteDwarfRadius(s.mass))), tag).toBeLessThan(0.01);
      }
      // A brown dwarf only cools: its temperature its mass's and age's (Burrows and Liebert).
      if (s.kind === 'brown dwarf') {
        expect(s.mass, tag).toBeLessThanOrEqual(0.075);
        expect(Math.abs(Math.log(s.temperature / (1550 * (s.mass / 0.05) ** 0.83 * s.age ** -0.32))), tag).toBeLessThan(0.05);
      }
      // A magnetar is young and hot; a pulsar billions of years old turns in milliseconds.
      if (s.kind === 'magnetar') {
        expect(s.age, tag).toBeLessThanOrEqual(1e-4);
        expect(s.temperature, tag).toBeGreaterThanOrEqual(1e6);
      }
      if (s.kind === 'pulsar') expect(s.spin!, tag).toBeLessThanOrEqual(0.03);
    }
    expect(seen.size).toBe(10);
    // A close pair's stars never touch nor pour into each other, the seed's or set by hand.
    for (const s of all.filter((x) => x.layout === 'close pair' || x.layout === 'triple')) expect(s.separation).toBeGreaterThanOrEqual(detached(s.stars[0]!, s.stars[1]!) * 0.999);
    const hot = chosenStars({ layout: 'close pair', stars: [{ kind: 'main', temperature: 40000 }, { kind: 'main', temperature: 35000 }], separation: 0.01 }, 7);
    expect(hot.separation).toBeGreaterThanOrEqual(detached(hot.stars[0]!, hot.stars[1]!) * 0.999);
  });

  it('take the main sequence: the Sun a G star of one solar mass and light', () => {
    expect(mainSequence(5778).spectral).toBe('G');
    expect(mainSequence(35000).spectral).toBe('O');
    expect(mainSequence(3000).spectral).toBe('M');
  });

  it('makes the red dwarfs as small and dim as they are measured, each bigger and brighter than the cooler ones, nothing jumping', () => {
    // (The owner, 2026-12-16: "The coolest red dwarfs are far too big and bright. Fix that one". Pecaut and Mamajek's figures.)
    for (const [kelvin, mass, radius, light] of [[2400, 0.08, 0.104, 0.0003], [2810, 0.102, 0.137, 0.00105], [3060, 0.162, 0.196, 0.003], [3430, 0.37, 0.361, 0.016], [3850, 0.57, 0.588, 0.069]] as const) {
      const s = mainSequence(kelvin);
      for (const [is, real] of [[s.mass, mass], [s.radius, radius], [s.luminosity, light]] as const) expect(Math.abs(is / real - 1), `${kelvin} K: ${is}, ${real}`).toBeLessThan(0.1);
    }
    let last = mainSequence(2400);
    for (let kelvin = 2405; kelvin <= 6000; kelvin += 5) {
      const s = mainSequence(kelvin);
      for (const k of ['mass', 'radius', 'luminosity'] as const) {
        expect(s[k], `${k} ${kelvin} K`).toBeGreaterThan(last[k]);
        expect(s[k] / last[k], `${k} ${kelvin} K`).toBeLessThan(1.06);
      }
      last = s;
    }
  });
});

describe("the gate's world", () => {
  const worlds = SEEDS.slice(0, 900).map((seed) => ({ seed, env: seededPlanet(seed) }));

  it('is valid and wholly from its seed, its biome too', () => {
    for (const { seed, env } of worlds) {
      expect(environmentSchema.safeParse(env).success, String(seed)).toBe(true);
      expect(env.world).toBeUndefined();
    }
    expect(new Set(worlds.map((w) => w.env.biome)).size).toBeGreaterThan(15);
    // The canon Abydos (loreSeeds.ts) is a desert by its own seed.
    expect(seededPlanet(LORE_SEEDS.Abydos![0]!).biome).toBe('desert');
  });

  it('is mostly a world people can survive on, rarely a hostile one (most often round the odd stars)', () => {
    const lives = worlds.map(({ seed, env }) => gateSurvival(env, starSystem(env, seed)).length === 0);
    expect(share(lives, (v) => v)).toBeGreaterThan(0.82);
    expect(share(lives, (v) => !v)).toBeGreaterThan(0.02);
    const odd = SEEDS.filter((seed) => seededStars(seed).stars[0]!.kind === 'pulsar' || seededStars(seed).stars[0]!.kind === 'magnetar');
    expect(odd.length).toBeGreaterThan(5);
    expect(share(odd, (seed) => { const env = seededPlanet(seed); return gateSurvival(env, starSystem(env, seed)).length > 0; })).toBeGreaterThan(0.6);
  });

  it('needs a suit under a magnetar, however good its air, and so does every world there (the owner, 2026-12-07)', () => {
    // Good air and warmth on both: only their star kills.
    for (const seed of [175, 2008]) {
      const env = seededPlanet(seed);
      const system = starSystem(env, seed);
      expect(system.stars[0]!.kind).toBe('magnetar');
      expect(survival(env, system.planet.gravity)).toEqual([]);
      expect(gateSurvival(env, system)).toEqual(['magnetar']);
      const worlds = systemBodies(system, env, seed).bodies.filter((b) => b.world?.people);
      expect(worlds.length).toBeGreaterThan(1);
      for (const b of worlds) expect(b.world!.people!.filter((p) => p === 'magnetar'), b.id).toHaveLength(1);
    }
  });

  it('is shielded from its star, or not, by what stands in the way (the owner, 2026-12-07)', () => {
    const open = { field: 0, air: 0, hidden: null };
    const earth = { field: 1, air: 1, hidden: null };
    const of = (kind: Star['kind'], cover: RadiationCover, layout: StarLayout = 'single', disc = true) =>
      starDangers({ layout, stars: [{ ...SUN, kind, disc }] }, cover).map((d) => d.shield);
    // A magnetar: nothing does. A pulsar: a field and air together, rock, the planet itself.
    for (const cover of [open, earth, { ...open, hidden: 'rock' as const }, { ...open, hidden: 'planet' as const }]) expect(of('magnetar', cover)).toEqual([null]);
    expect(of('pulsar', earth)).toEqual(['field and air']);
    expect(of('pulsar', { ...earth, field: 0.2 })).toEqual([null]);
    expect(of('pulsar', { ...earth, air: 0.4 })).toEqual([null]);
    expect(of('pulsar', { ...open, hidden: 'rock' })).toEqual(['rock']);
    expect(of('pulsar', { ...open, hidden: 'planet' })).toEqual(['planet']);
    // X-rays and a fierce wind: any air one could breathe. A quiet black hole, an ordinary star: nothing to stop.
    for (const kind of ['neutron star', 'black hole', 'wolf-rayet'] as const) expect([of(kind, open), of(kind, { ...open, air: 0.3 })], kind).toEqual([[null], ['air']]);
    expect([of('black hole', open, 'single', false), of('main', open), of('white dwarf', open)]).toEqual([[], [], []]);
    // Too far off to harm, but a magnetar.
    const far = (kind: Star['kind']) => starDangers({ layout: 'wide pair', stars: [SUN, { ...SUN, kind }] }, open).length;
    expect([far('pulsar'), far('neutron star'), far('magnetar')]).toEqual([0, 0, 1]);
    // Real worlds: under a pulsar, one with a field and air, one on its night side, one with neither.
    const real = (seed: number) => { const env = seededPlanet(seed); const system = starSystem(env, seed); return [starDangers(system, gateCover(env, system.planet))[0]!.shield, gateSurvival(env, system)]; };
    expect([43, 134, 2111].map(real)).toEqual([['field and air', []], ['planet', []], [null, ['pulsar']]]);
  });

  it('counts what really kills: a damp heat before a dry one, the oxygen that reaches the lungs, never a suit against gravity', () => {
    const base = { ...EARTH_ENVIRONMENT, biome: 'plains' as const };
    const air = (pressure: number, gases: Partial<Record<Gas, number>>) => ({ ...base, atmosphere: { ...base.atmosphere, pressure, gases: { n2: 0, o2: 0, ar: 0, co2: 0, ch4: 0, h2o: 0, so2: 0, ...gases } } });
    const [dry, damp] = [air(1, { n2: 0.785, o2: 0.21, h2o: 0.005 }), air(1, { n2: 0.725, o2: 0.21, h2o: 0.065 })];
    expect([survival(dry, 1, 48), survival(dry, 1, 51), survival(damp, 1, 34), survival(damp, 1, 42), survival(damp, 1, 51)]).toEqual([[], ['too_hot'], [], ['damp_heat'], ['too_hot']]);
    // A quarter of a bar of oxygen alone, as the Apollo suits held; the same thin air with Earth's share of it.
    expect(survival(air(0.25, { o2: 1 }), 1, 15)).toEqual([]);
    expect(survival(air(0.3, { n2: 0.79, o2: 0.21 }), 1, 15)).toEqual(['little_oxygen']);
    expect(survival(air(0.05, { o2: 1 }), 1, 15)).toContain('thin_air');
    expect([needsSuit([]), needsSuit(['gravity']), needsSuit(['gravity', 'too_hot'])]).toEqual([false, false, true]);
    // An airless moon deep in its giant's belts.
    const env = seededPlanet(126);
    expect(gateSurvival(env, starSystem(env, 126))).toEqual(expect.arrayContaining(['belts', 'no_air']));
    for (const { seed, env: e } of worlds) if (gateSurvival(e, starSystem(e, seed)).includes('belts')) expect(e.atmosphere.pressure, String(seed)).toBeLessThan(0.3);
  });

  it('needs a suit where the gate stands too hot or too cold, however mild the world (the owner, 2026-12-07)', () => {
    // Its mean 36 °C and −56 °C, its gate at 74 and −72.
    for (const { seed, env } of worlds) {
      const system = starSystem(env, seed);
      const [gate, problems] = [gateTemperature(env, system.orbit.tilt), gateSurvival(env, system)];
      if (gate > 50) expect(problems, String(seed)).toContain('too_hot');
      if (gate < -60) expect(problems, String(seed)).toContain('too_cold');
    }
    const [hot, cold] = [seededPlanet(326), seededPlanet(506)];
    expect(survival(hot, 1)).toEqual([]);
    expect(gateSurvival(hot, starSystem(hot, 326))).toEqual(['too_hot']);
    expect(survival(cold, 1)).toEqual([]);
    expect(gateSurvival(cold, starSystem(cold, 506))).toEqual(['too_cold']);
  });

  it('lives by its stars: the system read back from it is the seed’s, its planets round them with the gate among them', () => {
    for (const { seed, env } of worlds.slice(0, 300)) {
      const system = starSystem(env, seed);
      expect(system.stars).toEqual(seededStars(seed).stars);
      expect(system.planets.filter((p) => p.gate)).toHaveLength(1);
      const gate = system.planets.find((p) => p.gate)!;
      expect(gate.distance).toBeCloseTo(system.orbit.distance, 2);
      for (let i = 1; i < system.planets.length; i++) expect(system.planets[i]!.distance).toBeGreaterThan(system.planets[i - 1]!.distance);
      // The gate's world as its sky has it: a giant's moon on that giant's orbit, else its own moons.
      expect(gate.kind === 'gas giant' || gate.kind === 'ice giant').toBe(system.giant !== null);
      if (!system.giant) expect(gate.moons).toBe(env.moons);
    }
  });

  it('keeps one star of its own colour when set by hand with another light', () => {
    const env: Environment = { ...seededPlanet(5), world: 'chosen', star: { temperature: 5777, insolation: 1 } };
    const system = starSystem(env, 5);
    expect(system.stars).toHaveLength(1);
    expect(system.layout).toBe('single');
    expect(system.star.spectral).toBe('G');
  });
});

describe('survival', () => {
  it("is Earth's, not Mars's or Venus's", () => {
    const earth = { ...seededPlanet(7), atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, star: { temperature: 5778, insolation: 1 } };
    expect(survival(earth, 1)).toEqual([]);
    expect(survival({ ...earth, atmosphere: ATMOSPHERE_PRESETS.mars.atmosphere }, 0.38)).toEqual(expect.arrayContaining(['thin_air', 'little_oxygen']));
    expect(survival({ ...earth, atmosphere: ATMOSPHERE_PRESETS.venus.atmosphere }, 0.9)).toEqual(expect.arrayContaining(['crushing_air', 'carbon_dioxide', 'too_hot']));
    expect(survival({ ...earth, atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere }, 0.2)).toContain('no_air');
    expect(survival(earth, 3)).toEqual(['gravity']);
  });
});

describe('a star system set by hand', () => {
  it('takes the stars chosen: their layout and kinds, the planet living by their light', async () => {
    const { chosenStars, starChoiceOf, environmentSchema } = await import('../src/index.js');
    const pair = chosenStars({ layout: 'close pair', stars: [{ kind: 'main', temperature: 5800 }, { kind: 'main', temperature: 3500 }], separation: 0.3 }, 7);
    expect(pair.stars.map((s) => s.spectral)).toEqual(['G', 'M']);
    expect(pair.lit).toBe(2);
    expect(pair.separation).toBe(0.3);
    const hole = chosenStars({ layout: 'single', stars: [{ kind: 'black hole', disc: true }] }, 7);
    expect(hole.stars[0]).toMatchObject({ kind: 'black hole', disc: true });
    expect(hole.light.luminosity).toBeGreaterThan(0.1);
    // Missing stars of a layout are main-sequence ones; the choice read back from stars makes the same stars.
    expect(chosenStars({ layout: 'triple', stars: [{ kind: 'white dwarf' }] }, 7).stars).toHaveLength(3);
    const seeded = seededStars(12);
    expect(chosenStars(starChoiceOf(seeded), 12).stars.map((s) => [s.kind, s.spectral])).toEqual(seeded.stars.map((s) => [s.kind, s.spectral]));
    // In a world set by hand: its system, its light.
    const env = { ...seededPlanet(5), world: 'chosen' as const, stars: { layout: 'wide pair' as const, stars: [{ kind: 'giant' as const }, { kind: 'pulsar' as const }], separation: 120 } };
    expect(environmentSchema.safeParse(env).success).toBe(true);
    const system = starSystem({ ...env, star: { ...env.star, temperature: chosenStars(env.stars, 5).light.temperature } }, 5);
    expect(system.stars.map((s) => s.kind)).toEqual(['giant', 'pulsar']);
    expect(system.layout).toBe('wide pair');
  });
});

describe("a black hole's view", () => {
  it('is edge on most often, face on a third of the time or so, by the star; set by hand when chosen', async () => {
    const { chosenStars, holeViewOf } = await import('../src/index.js');
    const views = Array.from({ length: 1000 }, (_, i) => holeViewOf(`star-${i}-a`));
    const face = views.filter((v) => v === 'face').length;
    expect(face).toBeGreaterThan(250);
    expect(face).toBeLessThan(450);
    expect(holeViewOf('star-9-a')).toBe(holeViewOf('star-9-a'));
    const chosen = (view?: 'edge' | 'face') => chosenStars({ layout: 'single', stars: [{ kind: 'black hole', disc: true, ...(view ? { view } : {}) }] }, 9).stars[0]!;
    expect(chosen('face').view).toBe('face');
    expect(chosen('edge').view).toBe('edge');
    expect(chosen().view).toBe(holeViewOf('star-9-a'));
    // A quiet one has no disc to see.
    expect(chosenStars({ layout: 'single', stars: [{ kind: 'black hole', disc: false, view: 'face' }] }, 9).stars[0]!.view).toBeUndefined();
  });
});
