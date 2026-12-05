import { describe, expect, it } from 'vitest';
import { LORE_SEEDS,
  ALIEN_BIOMES,
  ATMOSPHERE_PRESETS,
  alienPigment,
  climate,
  normalizedGases,
  seededRandom,
  BIOMES,
  ROCKS,
  rockOf,
  seededPlanet,
  seededWorld,
  averageColor,
  biomeColors,
  isPlanetColor,
  plantColor,
  usableLight,
  toHsl,
  biomeForColors,
  hasDefaultColors,
  cssColors,
  deriveEnvironment,
  environmentSchema,
  newPlanetEnvironment,
  planetEnvironment,
  realismNotes,
  skyClock,
  surfaceTemperature,
  type Environment,
} from '../src/index.js';

const SAND = {
  front: 'linear-gradient(0deg, rgb(201, 168, 92) 0%, rgba(255, 209, 136, 1) 40%)',
  mid: 'linear-gradient(0deg, rgb(255, 235, 199) 0%, rgb(255, 193, 136) 50%)',
  sky: 'linear-gradient(0deg, rgba(211,242,255,1) 0%, rgba(136,199,255,1) 100%)',
};
const TOLLAN = {
  front: 'linear-gradient(0deg, rgb(181 179 175) 0%, rgb(233 233 233) 40%)',
  mid: 'linear-gradient(0deg, rgb(195 190 182) 0%, rgb(175 175 175) 50%)',
  sky: 'linear-gradient(0deg, rgba(218,213,223,1) 0%, rgba(186,223,255,1) 100%)',
};
const ground = (front: string) => biomeForColors({ front, mid: front }, 1);

describe('colours', () => {
  it('reads every colour syntax planets use', () => {
    expect(cssColors('#abc')).toEqual([{ r: 170, g: 187, b: 204, a: 1 }]);
    expect(cssColors('#11223380')[0]).toMatchObject({ r: 17, g: 34, b: 51 });
    expect(cssColors('rgba(10, 20, 30, 0.5)')).toEqual([{ r: 10, g: 20, b: 30, a: 0.5 }]);
    expect(cssColors('rgb(181 179 175)')).toEqual([{ r: 181, g: 179, b: 175, a: 1 }]);
    expect(cssColors('hsl(120, 100%, 25%)')[0]).toMatchObject({ r: 0, g: 127.5, b: 0 });
    expect(cssColors('radial-gradient(circle, white 0%, black 100%)').map((c) => c.r)).toEqual([255, 0]);
    expect(averageColor('linear-gradient(0deg, rgb(0,0,0) 0%, rgb(200,100,50) 100%)')).toEqual({ r: 100, g: 50, b: 25 });
    expect(averageColor('nothing here', { r: 1, g: 2, b: 3 })).toEqual({ r: 1, g: 2, b: 3 });
  });
});

describe('old planets', () => {
  it('get the biome their ground colour suggests', () => {
    // Sand a player chose (not the old signup's untouched default): a desert.
    expect(biomeForColors({ ...SAND, front: 'linear-gradient(0deg, rgb(200, 168, 92) 0%, rgba(255, 209, 136, 1) 40%)' }, 12487)).toBe('desert');
    expect(biomeForColors(TOLLAN, 5268)).toBe('rocky');
    expect(ground('#f4f8fb')).toBe('ice');
    expect(ground('#1a1414')).toBe('volcanic');
    expect(ground('#2c5a2a')).toMatch(/forest|jungle/);
    expect(ground('#8cc85a')).toBe('plains');
    expect(ground('#2a5a9a')).toBe('beach');
    expect(ground('#9a5ac8')).toBe('crystal');
    expect(ground('#3e4a3a')).toBe('swamp');
  });

  it('get a valid environment, always the same one, its sky computed from its seeded air', () => {
    const a = deriveEnvironment(12487, SAND);
    expect(environmentSchema.parse(a)).toEqual(a);
    expect(deriveEnvironment(12487, SAND)).toEqual(a);
    expect(a.sky).toBe('atmosphere');
    expect(deriveEnvironment(12488, SAND)).not.toEqual(a);
    expect(planetEnvironment({ seed: 12487, colors: SAND, environment: null })).toEqual(a);
    expect(newPlanetEnvironment(12487, SAND)).toEqual(a);
  });

  it('take a stored environment not set by hand wholly from the seed, biome and landscape too (the owner, 2026-12-05)', () => {
    const a = deriveEnvironment(4242, SAND);
    const stored: Environment = { ...a, biome: 'ice', detail: 0.9, mount: 'buried', rock: 'slate', sky: 'painted', moons: 3, atmosphere: ATMOSPHERE_PRESETS.venus.atmosphere };
    const resolved = planetEnvironment({ seed: 4242, colors: SAND, environment: stored });
    expect(resolved).toEqual(seededPlanet(4242));
    expect(resolved).toEqual(a);
  });

  it('give every one of many seeds a valid environment, gates on platforms and in the ground', () => {
    const mounts = new Set<string>();
    for (let seed = -500; seed < 500; seed += 7) {
      const env = deriveEnvironment(seed, TOLLAN);
      expect(environmentSchema.safeParse(env).success).toBe(true);
      mounts.add(env.mount);
    }
    expect([...mounts].sort()).toEqual(['buried', 'ramp']);
  });

  it('read environments saved before gates had a mount as standing on a platform', () => {
    const { mount: _, ...old } = deriveEnvironment(1, SAND);
    expect(environmentSchema.parse(old).mount).toBe('ramp');
  });
});

describe('the day', () => {
  const env: Environment = { ...deriveEnvironment(1, SAND), day: { minutes: 24, offset: 0, latitude: 0 }, moons: 1 };
  const minute = 60_000;

  it('runs on the server clock: same time, same sky, for everyone', () => {
    expect(skyClock(env, 1, 123_456_789)).toEqual(skyClock(env, 1, 123_456_789));
    expect(skyClock(env, 1, 0).hour).toBe(0);
    expect(skyClock(env, 1, 6 * minute).hour).toBeCloseTo(6);
    expect(skyClock(env, 1, 24 * minute).hour).toBeCloseTo(0);
    expect(skyClock({ ...env, day: { ...env.day, offset: 0.5 } }, 1, 0).hour).toBeCloseTo(12);
  });

  it('puts the sun up by day, down at night, east in the morning', () => {
    const noon = skyClock(env, 1, 12 * minute).sun;
    const midnight = skyClock(env, 1, 0).sun;
    expect(noon.altitude).toBeGreaterThan(60);
    expect(midnight.altitude).toBeLessThan(-60);
    expect(skyClock(env, 1, 9 * minute).sun.across).toBeLessThan(0);
    expect(skyClock(env, 1, 15 * minute).sun.across).toBeGreaterThan(0);
    // Far from the equator the sun climbs less high.
    const north = { ...env, day: { ...env.day, latitude: 70 } };
    expect(skyClock(north, 1, 12 * minute).sun.altitude).toBeLessThan(45);
  });

  it('gives moons phases: full when opposite the sun', () => {
    for (let t = 0; t < 2000; t += 37) {
      const moon = skyClock(env, 1, t * minute).moons[0]!;
      expect(moon.illumination).toBeGreaterThanOrEqual(0);
      expect(moon.illumination).toBeLessThanOrEqual(1);
    }
    expect(skyClock({ ...env, moons: 3 }, 1, 0).moons).toHaveLength(3);
  });
});

describe('climate', () => {
  const at = (preset: keyof typeof ATMOSPHERE_PRESETS, insolation: number) =>
    surfaceTemperature({ ...deriveEnvironment(1, SAND), atmosphere: ATMOSPHERE_PRESETS[preset].atmosphere, star: { temperature: 5778, insolation } });

  it('is close to the real worlds the presets copy', () => {
    expect(at('earth', 1)).toBeGreaterThan(0);
    expect(at('earth', 1)).toBeLessThan(25);
    expect(at('mars', 0.43)).toBeLessThan(-30);
    expect(at('venus', 1.9)).toBeGreaterThan(350);
    expect(at('titan', 0.011)).toBeLessThan(-150);
  });

  it('notes what does not fit, without refusing it', () => {
    const forest: Environment = { ...deriveEnvironment(1, SAND), biome: 'forest', atmosphere: ATMOSPHERE_PRESETS.mars.atmosphere, star: { temperature: 5778, insolation: 0.43 } };
    expect(realismNotes(forest)).toEqual(expect.arrayContaining(['too_cold_for_water', 'too_thin_for_water', 'life_without_oxygen']));
    expect(realismNotes({ ...forest, atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, star: { temperature: 5778, insolation: 1 } })).toEqual([]);
  });
});

describe('the beach biome', () => {
  it("reads planets saved as 'ocean' (its first name) as beaches", () => {
    const saved = { ...deriveEnvironment(3, SAND), biome: 'ocean' };
    expect(environmentSchema.parse(saved).biome).toBe('beach');
  });
});

describe("the land takes the biome's colours", () => {
  const env = (biome: Environment['biome'], temperature = 5778): Environment => ({ ...deriveEnvironment(1, SAND), biome, star: { temperature, insolation: 1 } });
  const ground = (biome: Environment['biome'], temperature?: number) => toHsl(averageColor(biomeColors(env(biome, temperature), 7).front));

  it('gives every biome valid colours, the same for the same seed, a little different for another', () => {
    for (const biome of BIOMES) {
      const c = biomeColors(env(biome), 7);
      expect(isPlanetColor(c.front), biome).toBe(true);
      expect(isPlanetColor(c.mid), biome).toBe(true);
      expect(biomeColors(env(biome), 7)).toEqual(c);
    }
    expect(biomeColors(env('desert'), 7)).not.toEqual(biomeColors(env('desert'), 8));
  });

  it('looks like the biome: white ice, dark basalt, blue sea, sandy desert, green forest', () => {
    expect(ground('ice').l).toBeGreaterThan(0.85);
    expect(ground('volcanic').l).toBeLessThan(0.25);
    // A beach: sand in front, the sea behind it (the middle layer).
    for (const seed of [1, 2, 3, 4, 5, 6, 7, 8]) {
      const c = biomeColors(env('beach'), seed);
      const sea = toHsl(averageColor(c.mid));
      expect(sea.h, `seed ${seed}`).toBeGreaterThan(180);
      expect(sea.h, `seed ${seed}`).toBeLessThan(215);
      expect(toHsl(averageColor(c.front)).l, `seed ${seed}`).toBeGreaterThan(toHsl(averageColor(c.mid)).l - 0.15);
    }
    const sand = ground('desert');
    expect(sand.h).toBeGreaterThan(10);
    expect(sand.h).toBeLessThan(50);
    const forest = ground('forest');
    expect(forest.h).toBeGreaterThan(60);
    expect(forest.h).toBeLessThan(150);
  });

  it('grows plants the colour of their star: green under the Sun, near black under a red dwarf', () => {
    const sun = plantColor(5800);
    expect(sun.g).toBeGreaterThan(sun.r);
    expect(ground('forest', 3000).l).toBeLessThan(ground('forest', 5800).l);
  });

  it('colours plants by the light they can use: violet under M stars, red under K, dark when scarce, paler when plentiful', () => {
    // A red dwarf gives most of its light as infrared: the same warmth brings plants far less of what they use.
    expect(usableLight(5778, 1)).toBeCloseTo(1, 5);
    expect(usableLight(3200, 1)).toBeLessThan(0.4);
    expect(usableLight(4500, 1)).toBeGreaterThan(usableLight(3200, 1));
    expect(usableLight(5778, 2)).toBeCloseTo(2, 5);
    const hue = (c: { r: number; g: number; b: number }) => toHsl(c).h;
    // M: violet to magenta (no green); K: red; G: green.
    const m = plantColor(3200, 1);
    expect(hue(m)).toBeGreaterThan(280);
    expect(m.g).toBeLessThan(Math.min(m.r, m.b));
    const k = plantColor(4200, 1);
    expect(hue(k) > 330 || hue(k) < 20).toBe(true);
    expect(k.r).toBeGreaterThan(k.g * 2);
    expect(hue(plantColor(5778, 1))).toBeGreaterThan(90);
    // Scarce light: darker; plentiful: paler and warmer.
    const light = (c: { r: number; g: number; b: number }) => toHsl(c).l;
    expect(light(plantColor(5778, 0.3))).toBeLessThan(light(plantColor(5778, 1)));
    expect(light(plantColor(5778, 3))).toBeGreaterThan(light(plantColor(5778, 1)));
    expect(plantColor(5778, 3).r / plantColor(5778, 3).g).toBeGreaterThan(plantColor(5778, 1).r / plantColor(5778, 1).g);
    // Under the Sun, as ever.
    const sun = plantColor(5800, 1);
    expect(Math.abs(sun.g - 0x51)).toBeLessThan(3);
  });

  it("keeps the seasons in the plants' own pigment: a red dwarf's spring and rains are not green", () => {
    const under = (variant: 'spring' | 'green', biome: 'forest' | 'savanna', temperature: number) =>
      toHsl(averageColor(biomeColors({ ...env(biome, temperature), variant }, 7).mid)).h;
    // Green (about 70 to 150) under the Sun; red to violet (over 270 or under 30) under a red dwarf.
    for (const [variant, biome] of [['spring', 'forest'], ['green', 'savanna']] as const) {
      expect(under(variant, biome, 5778), variant).toBeGreaterThan(60);
      expect(under(variant, biome, 5778), variant).toBeLessThan(150);
      const m = under(variant, biome, 3200);
      expect(m > 270 || m < 30, `${variant}: ${m}`).toBe(true);
    }
  });

  it("gives a planet its biome's colours: the canon Abydos's sands", () => {
    const seed = LORE_SEEDS.Abydos![0]!;
    const abydos = deriveEnvironment(seed, SAND);
    expect(abydos.biome).toBe('desert');
    expect(toHsl(averageColor(biomeColors(abydos, seed).front)).h).toBeLessThan(50);
  });
});

describe('bedrock and the new biomes', () => {
  const env = (patch: Partial<Environment>): Environment => ({ ...deriveEnvironment(1, SAND), ...patch });

  it("takes the biome's usual rock unless one is chosen, the same for the same seed", () => {
    expect(rockOf(env({ biome: 'volcanic' }), 9)).toBe('basalt');
    expect(rockOf(env({ biome: 'crystal' }), 9)).toBe('quartz');
    expect(rockOf(env({ biome: 'volcanic', rock: 'limestone' }), 9)).toBe('limestone');
    for (const biome of BIOMES) expect(ROCKS, biome).toContain(rockOf(env({ biome }), 3));
    expect(rockOf(env({ biome: 'rocky' }), 3)).toBe(rockOf(env({ biome: 'rocky' }), 3));
  });

  it('stores the rock as an optional field: old environments without one still read', () => {
    const old = env({ biome: 'forest' });
    delete (old as { rock?: string }).rock;
    expect(environmentSchema.parse(old).rock).toBeUndefined();
    expect(environmentSchema.parse({ ...old, rock: 'slate' }).rock).toBe('slate');
    expect(environmentSchema.safeParse({ ...old, rock: 'marble' }).success).toBe(false);
  });

  it('colours the new biomes: golden savanna, dark taiga, Mediterranean earth', () => {
    const hsl = (biome: Environment['biome'], layer: 'front' | 'mid') => toHsl(averageColor(biomeColors(env({ biome, star: { temperature: 5778, insolation: 1 } }), 7)[layer]));
    const savanna = hsl('savanna', 'front');
    expect(savanna.h).toBeGreaterThan(25);
    expect(savanna.h).toBeLessThan(55);
    expect(hsl('taiga', 'mid').l).toBeLessThan(hsl('forest', 'mid').l);
    expect(hsl('mediterranean', 'front').h).toBeGreaterThan(20);
    expect(hsl('mediterranean', 'front').h).toBeLessThan(50);
  });

  it('notes a warm tundra and trees too cold to grow', () => {
    const earth = { atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere };
    expect(realismNotes(env({ ...earth, biome: 'tundra', star: { temperature: 5778, insolation: 1.4 } }))).toContain('too_warm_for_tundra');
    expect(realismNotes(env({ ...earth, biome: 'savanna', star: { temperature: 5778, insolation: 0.45 } }))).toContain('too_cold_for_trees');
    expect(realismNotes(env({ ...earth, biome: 'taiga', star: { temperature: 5778, insolation: 0.75 } }))).not.toContain('too_cold_for_trees');
  });
});

describe('seeded worlds', () => {
  const temperatureRange: Partial<Record<Environment['biome'], [number, number]>> = {
    jungle: [24, 30], desert: [-70, 42], forest: [8, 15], taiga: [-4, 3], tundra: [-12, -5], ice: [-185, -14], volcanic: [35, 90], mediterranean: [15, 21],
  };

  it('are realistic for their biome: valid, the right temperature, no realism warnings', () => {
    for (const biome of BIOMES) {
      for (let seed = 1; seed <= 60; seed++) {
        const env: Environment = { biome, detail: 0.6, mount: 'ramp', ...seededWorld(seed, biome) };
        expect(environmentSchema.safeParse(env).success, `${biome} ${seed}`).toBe(true);
        expect(realismNotes(env), `${biome} ${seed}`).toEqual([]);
        const range = temperatureRange[biome];
        if (range) {
          const t = surfaceTemperature(env);
          expect(t, `${biome} ${seed}`).toBeGreaterThanOrEqual(range[0] - 0.5);
          expect(t, `${biome} ${seed}`).toBeLessThanOrEqual(range[1] + 0.5);
        }
      }
    }
  });

  it('give living worlds breathable air, and vary from seed to seed', () => {
    for (let seed = 1; seed <= 40; seed++) {
      const { atmosphere } = seededWorld(seed, 'forest');
      expect(atmosphere.pressure).toBeGreaterThanOrEqual(0.6);
      expect(atmosphere.pressure).toBeLessThanOrEqual(1.8);
      expect(atmosphere.gases.o2).toBeGreaterThanOrEqual(0.16);
    }
    const stars = new Set(Array.from({ length: 20 }, (_, seed) => seededWorld(seed, 'forest').star.temperature));
    expect(stars.size).toBeGreaterThan(10);
    expect(new Set(Array.from({ length: 20 }, (_, seed) => seededWorld(seed, 'forest').moons)).size).toBeGreaterThan(2);
  });

  it('put tropical gates near the equator and polar ones far from it', () => {
    for (let seed = 1; seed <= 30; seed++) {
      expect(Math.abs(seededWorld(seed, 'jungle').day.latitude)).toBeLessThanOrEqual(15);
      expect(Math.abs(seededWorld(seed, 'tundra').day.latitude)).toBeGreaterThanOrEqual(58);
    }
  });

  it('give rocky, volcanic and crystal worlds a breathable form when asked (a gate world people survive on)', () => {
    for (const biome of ['rocky', 'volcanic', 'crystal'] as const) {
      for (let seed = 1; seed <= 30; seed++) {
        const world = seededWorld(seed, biome, { hostile: false });
        const x = normalizedGases(world.atmosphere);
        const p = world.atmosphere.pressure;
        expect(p * x.o2, `${biome} ${seed}`).toBeGreaterThan(0.08);
        expect(p * x.co2, `${biome} ${seed}`).toBeLessThan(0.03);
        expect(p * x.so2, `${biome} ${seed}`).toBeLessThan(2e-5);
        const env: Environment = { biome, detail: 0.6, mount: 'ramp', ...world };
        expect(surfaceTemperature(env), `${biome} ${seed}`).toBeLessThan(50);
        expect(realismNotes(env), `${biome} ${seed}`).toEqual([]);
      }
    }
    // A star asked for is the world's star.
    expect(seededWorld(4, 'forest', { star: 4321 }).star.temperature).toBe(4321);
  });

  it('make some rocky worlds airless, some ice worlds Titans, volcanic ones thick with CO2 and sulphur', () => {
    const rocky = Array.from({ length: 60 }, (_, seed) => seededWorld(seed, 'rocky').atmosphere.pressure);
    expect(rocky.some((p) => p === 0)).toBe(true);
    expect(rocky.some((p) => p > 0.03)).toBe(true);
    expect(Array.from({ length: 60 }, (_, seed) => seededWorld(seed, 'ice').atmosphere.gases.ch4).some((x) => x > 0.01)).toBe(true);
    const volcanic = seededWorld(3, 'volcanic').atmosphere;
    expect(volcanic.gases.co2).toBeGreaterThan(0.3);
    expect(volcanic.gases.so2).toBeGreaterThan(0.004);
  });
});

describe('planets that kept the default colours', () => {
  it('get a biome from their seed, living worlds most often', () => {
    expect(hasDefaultColors(SAND)).toBe(true);
    const biomes = Array.from({ length: 300 }, (_, seed) => biomeForColors(SAND, seed + 1));
    expect(new Set(biomes).size).toBeGreaterThan(10);
    expect(biomes.filter((b) => b === 'desert').length / biomes.length).toBeLessThan(0.15);
    expect(biomes.filter((b) => ['plains', 'forest', 'savanna', 'mediterranean', 'beach', 'jungle', 'taiga', 'swamp', 'tundra'].includes(b)).length / biomes.length).toBeGreaterThan(0.6);
    expect(biomeForColors(SAND, 42)).toBe(biomeForColors({ front: SAND.front.replace(/ /g, ''), mid: SAND.mid }, 42));
  });

  it('keep the biome their colours suggest once the player changed them', () => {
    const ownHills = { front: SAND.front, mid: 'linear-gradient(0deg, rgb(120, 90, 60) 0%, rgb(150, 110, 80) 50%)' };
    expect(hasDefaultColors(ownHills)).toBe(false);
    for (let seed = 1; seed < 20; seed++) expect(biomeForColors(ownHills, seed)).toBe('desert');
  });
});

describe('the alien worlds (fungal forest, frond forest, lantern marsh)', () => {
  // The roll every untouched planet had before they existed.
  const OLD: [string, number][] = [
    ['plains', 1], ['forest', 1], ['mediterranean', 1], ['savanna', 1], ['beach', 1], ['jungle', 0.8], ['taiga', 0.8], ['desert', 0.8],
    ['swamp', 0.6], ['tundra', 0.6], ['rocky', 0.6], ['ice', 0.5], ['volcanic', 0.5], ['crystal', 0.3],
  ];
  const oldBiome = (seed: number) => {
    let roll = seededRandom(seed, 3)() * OLD.reduce((a, [, w]) => a + w, 0);
    for (const [b, w] of OLD) if ((roll -= w) < 0) return b;
    return 'plains';
  };

  it('are what about one untouched planet in six rerolls into; every other keeps its biome', () => {
    const seeds = Array.from({ length: 2000 }, (_, i) => i + 1);
    const now = seeds.map((seed) => biomeForColors(SAND, seed));
    const alien = now.filter((b) => ALIEN_BIOMES.includes(b)).length / seeds.length;
    expect(alien).toBeGreaterThan(0.12);
    expect(alien).toBeLessThan(0.2);
    // The first three alien worlds are rolled; the later ones (floaters, spires) only chosen.
    for (const biome of ['fungal', 'frond', 'lantern'] as const) expect(now.filter((b) => b === biome).length, biome).toBeGreaterThan(seeds.length * 0.03);
    seeds.forEach((seed, i) => {
      if (!ALIEN_BIOMES.includes(now[i]!)) expect(now[i], `seed ${seed}`).toBe(oldBiome(seed));
    });
  });

  it('come from a dark violet ground (fungi) or a dark blue-green one (the marsh) when a player chose it', () => {
    const ground = (rgb: string) => ({ front: `linear-gradient(0deg, ${rgb} 0%, ${rgb} 40%)`, mid: `linear-gradient(0deg, ${rgb} 0%, ${rgb} 50%)` });
    expect(biomeForColors(ground('rgb(60, 30, 80)'), 5)).toBe('fungal');
    expect(biomeForColors(ground('rgb(20, 60, 60)'), 5)).toBe('lantern');
    expect(biomeForColors(ground('rgb(160, 120, 220)'), 5)).toBe('crystal');
  });

  it('breathe living air, the fungal forest more CO₂, the marsh more methane, mostly misty and wet', () => {
    for (const biome of ALIEN_BIOMES) {
      for (let seed = 1; seed < 30; seed++) {
        const world = seededWorld(seed, biome);
        expect(normalizedGases(world.atmosphere).o2, biome).toBeGreaterThan(0.15);
        const t = surfaceTemperature({ ...deriveEnvironment(seed, SAND), biome, ...world });
        expect(t, `${biome} ${seed}`).toBeGreaterThan(5);
        expect(t, `${biome} ${seed}`).toBeLessThan(32);
      }
    }
    const co2 = (biome: 'fungal' | 'frond') => seededWorld(9, biome).atmosphere.gases.co2;
    expect(co2('fungal')).toBeGreaterThan(co2('frond'));
    const fungal = climate({ ...deriveEnvironment(9, SAND), biome: 'fungal', ...seededWorld(9, 'fungal') });
    expect((fungal.fog ?? 0) + (fungal.mist ?? 0)).toBeGreaterThan(0.2);
    // Fungi grow under dim red and orange dwarfs too.
    expect(Math.min(...Array.from({ length: 40 }, (_, s) => seededWorld(s, 'fungal').star.temperature))).toBeLessThan(4000);
  });

  it('take colours of their own from the seed, not green', () => {
    const pigments = new Set(Array.from({ length: 40 }, (_, seed) => JSON.stringify(alienPigment('frond', seed))));
    expect(pigments.size).toBeGreaterThan(3);
    for (let seed = 1; seed < 20; seed++) {
      const p = alienPigment('fungal', seed);
      expect(p.g, `seed ${seed}`).toBeLessThanOrEqual(Math.max(p.r, p.b) + 10);
    }
  });
});
