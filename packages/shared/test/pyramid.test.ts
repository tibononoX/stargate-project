// The pyramid (docs/PLANET_PLAN.md, phase 2): the seed's stars, its planets, the gate's world round them.
import { describe, expect, it } from 'vitest';
import { LORE_SEEDS, ATMOSPHERE_PRESETS, environmentSchema, mainSequence, planetBody, seededPlanet, seededStars, starSystem, survival, type Environment } from '../src/index.js';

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

  it('take the main sequence: the Sun a G star of one solar mass and light', () => {
    expect(mainSequence(5778).spectral).toBe('G');
    expect(mainSequence(35000).spectral).toBe('O');
    expect(mainSequence(3000).spectral).toBe('M');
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
    const lives = worlds.map(({ seed, env }) => survival(env, planetBody(env, seed).gravity).length === 0);
    expect(share(lives, (v) => v)).toBeGreaterThan(0.82);
    expect(share(lives, (v) => !v)).toBeGreaterThan(0.02);
    const odd = SEEDS.filter((seed) => seededStars(seed).stars[0]!.kind === 'pulsar' || seededStars(seed).stars[0]!.kind === 'magnetar');
    expect(odd.length).toBeGreaterThan(5);
    expect(share(odd, (seed) => { const env = seededPlanet(seed); return survival(env, planetBody(env, seed).gravity).length > 0; })).toBeGreaterThan(0.6);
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
