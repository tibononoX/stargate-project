import { describe, expect, it } from 'vitest';
import {
  ATMOSPHERE_PRESETS,
  BIOMES,
  CLIMATES,
  WEATHERS,
  climate,
  groundWetness,
  deriveEnvironment,
  lightningAt,
  nextLightning,
  spellMs,
  surfaceTemperature,
  weatherAt,
  type Biome,
  type Environment,
  type WeatherKind,
} from '../src/index.js';

const COLORS = { front: 'green', mid: 'green', sky: 'blue' };
const earth = (biome: Biome, patch: Partial<Environment> = {}): Environment => ({
  ...deriveEnvironment(5, COLORS),
  biome,
  atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0.45, dust: 0.05 },
  star: { temperature: 5778, insolation: 1 },
  day: { minutes: 30, offset: 0, latitude: 20 },
  ...patch,
});
const NOW = 1_800_000_000_000;
const kinds = (env: Environment, seed = 3, spells = 400) => {
  const seen: Partial<Record<WeatherKind, number>> = {};
  const step = spellMs(env);
  for (let i = 0; i < spells; i++) {
    const k = weatherAt(env, seed, NOW + i * step).kind;
    seen[k] = (seen[k] ?? 0) + 1 / spells;
  }
  return seen;
};

describe('the climate', () => {
  it("gives every biome shares that add up, and only weather its air allows", () => {
    for (const biome of BIOMES) {
      const total = Object.values(CLIMATES[biome]).reduce((a, b) => a + b, 0);
      expect(total, biome).toBeCloseTo(1, 5);
      const odds = climate(earth(biome));
      expect(Object.values(odds).reduce((a, b) => a + b, 0), biome).toBeCloseTo(1, 5);
      for (const k of Object.keys(odds)) expect(WEATHERS, biome).toContain(k);
    }
  });

  it('rains more in a rainforest than in a desert, fogs most in a swamp', () => {
    const wet = (b: Biome) => (climate(earth(b)).rain ?? 0) + (climate(earth(b)).storm ?? 0);
    expect(wet('jungle')).toBeGreaterThan(wet('forest'));
    expect(wet('forest')).toBeGreaterThan(wet('desert'));
    expect(climate(earth('swamp')).fog!).toBeGreaterThan(climate(earth('forest')).fog!);
    expect(climate(earth('desert')).clear!).toBeGreaterThan(0.6);
    expect(climate(earth('desert')).dust!).toBeGreaterThan(0.1);
  });

  it('has no weather without air, only dust storms and thin cloud in a Martian air', () => {
    expect(climate(earth('forest', { atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere }))).toEqual({ clear: 1 });
    const mars = climate(earth('desert', { atmosphere: ATMOSPHERE_PRESETS.mars.atmosphere }));
    expect(Object.keys(mars).sort()).toEqual(expect.arrayContaining(['clear', 'dust']));
    for (const k of Object.keys(mars)) expect(['clear', 'dust', 'cloudy']).toContain(k);
  });

  it('turns rain to snow in the cold, and rains methane on a world like Titan', () => {
    const cold = earth('forest', { star: { temperature: 5778, insolation: 0.55 } });
    expect(surfaceTemperature(cold)).toBeLessThan(-1);
    expect(climate(cold).rain ?? 0).toBe(0);
    expect(climate(cold).snow!).toBeGreaterThan(0.1);
    const titan = earth('swamp', { atmosphere: ATMOSPHERE_PRESETS.titan.atmosphere, star: { temperature: 5778, insolation: 0.011 } });
    expect(surfaceTemperature(titan)).toBeLessThan(-150);
    expect(climate(titan).rain!).toBeGreaterThan(0);
    expect(weatherAt(titan, 1, NOW, 'rain').liquid).toBe('methane');
    expect(weatherAt(earth('forest'), 1, NOW, 'rain').liquid).toBe('water');
  });

  it('keeps a sky set cloudless dry', () => {
    const dry = climate(earth('jungle', { atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0 } }));
    expect(dry).toEqual({ clear: 1 });
  });
});

describe('the weather over time', () => {
  it('is the same for everyone at the same moment, and changes from spell to spell', () => {
    const env = earth('jungle');
    expect(weatherAt(env, 3, NOW + 12_345)).toEqual(weatherAt(env, 3, NOW + 12_345));
    expect(new Set(Array.from({ length: 40 }, (_, i) => weatherAt(env, 3, NOW + i * spellMs(env)).kind)).size).toBeGreaterThan(2);
  });

  it('follows the climate over many spells', () => {
    const env = earth('forest');
    const odds = climate(env);
    const seen = kinds(env, 3, 800);
    for (const [k, share] of Object.entries(odds)) expect(Math.abs((seen[k as WeatherKind] ?? 0) - share), k).toBeLessThan(0.06);
  });

  it('changes smoothly: no jump from one second to the next', () => {
    const env = earth('jungle');
    let prev = weatherAt(env, 9, NOW);
    for (let t = 1000; t < spellMs(env) * 6; t += 1000) {
      const w = weatherAt(env, 9, NOW + t);
      for (const key of ['cover', 'rain', 'fog', 'wind', 'dark', 'lightning'] as const) expect(Math.abs(w[key] - prev[key]), `${key} at ${t}`).toBeLessThan(0.03);
      prev = w;
    }
  });

  it('lasts about a third of a day per spell, 4 to 20 minutes', () => {
    expect(spellMs(earth('forest', { day: { minutes: 12, offset: 0, latitude: 0 } }))).toBe(4 * 60_000);
    expect(spellMs(earth('forest', { day: { minutes: 30, offset: 0, latitude: 0 } }))).toBeCloseTo(9.9 * 60_000);
    expect(spellMs(earth('forest', { day: { minutes: 600, offset: 0, latitude: 0 } }))).toBe(20 * 60_000);
  });

  it('previews one weather when asked', () => {
    expect(weatherAt(earth('desert'), 1, NOW, 'blizzard')).toMatchObject({ kind: 'blizzard', snow: expect.any(Number) });
    expect(weatherAt(earth('desert'), 1, NOW, 'blizzard').snow).toBeGreaterThan(0.9);
    expect(weatherAt(earth('desert'), 1, NOW, 'clear')).toMatchObject({ rain: 0, snow: 0, fog: 0, lightning: 0 });
  });
});

describe('lightning', () => {
  const env = earth('jungle');
  it('flashes only in storms, now and then, the same for everyone', () => {
    expect(lightningAt(env, 2, NOW, 0).brightness).toBe(0);
    const flashes = new Set<number>();
    for (let t = 0; t < 600_000; t += 20) {
      const l = lightningAt(env, 2, NOW + t, 1);
      if (l.brightness > 0) flashes.add(l.id);
    }
    // ~600 s at ≈ 0.13 flashes a second: one every 8 s or so.
    expect(flashes.size).toBeGreaterThan(45);
    expect(flashes.size).toBeLessThan(120);
    expect(lightningAt(env, 2, NOW + 5000, 1)).toEqual(lightningAt(env, 2, NOW + 5000, 1));
  });

  it('says when the next flash comes, and it does', () => {
    const next = nextLightning(env, 2, NOW, 1)!;
    expect(next).toBeGreaterThan(NOW);
    expect(lightningAt(env, 2, next + 10, 1).brightness).toBeGreaterThan(0.8);
    expect(nextLightning(env, 2, NOW, 0)).toBeNull();
  });
});

describe('wet ground', () => {
  const env = earth('forest');
  const step = spellMs(env);
  // Moments at the end of a rainy spell followed by dry ones.
  const afterRain = () => {
    for (let i = 0; i < 400; i++) {
      const end = NOW + (i + 0.97) * step;
      const w = weatherAt(env, 4, end - 0.2 * step);
      const next = [1, 2, 3].map((k) => weatherAt(env, 4, end + (k - 0.5) * step).rain);
      if (w.kind === 'rain' && w.rain > 0.5 && next.every((r) => r === 0)) return end;
    }
    throw new Error('no rain then dry spell found');
  };

  it('soaks under steady rain and fills the puddles', () => {
    const end = afterRain();
    const soil = groundWetness(env, 4, end);
    expect(soil.wet).toBeGreaterThan(0.6);
    expect(soil.puddles).toBeGreaterThan(0.3);
  });

  it('dries slowly once the rain has stopped, the puddles last', () => {
    const end = afterRain();
    const at = (spells: number) => groundWetness(env, 4, end + spells * step);
    expect(at(0.5).wet).toBeLessThan(at(0).wet);
    expect(at(0.5).wet).toBeGreaterThan(0.2);
    expect(at(2.5).wet).toBeLessThan(at(0.5).wet);
    expect(at(0.5).puddles / at(0).puddles).toBeGreaterThan(at(0.5).wet / at(0).wet);
  });

  it('changes smoothly, and drains faster on sand', () => {
    let prev = groundWetness(env, 4, NOW);
    for (let t = 2000; t < step * 8; t += 2000) {
      const soil = groundWetness(env, 4, NOW + t);
      expect(Math.abs(soil.wet - prev.wet)).toBeLessThan(0.08);
      expect(Math.abs(soil.puddles - prev.puddles)).toBeLessThan(0.04);
      prev = soil;
    }
    expect(groundWetness(earth('beach'), 1, NOW, 'rain').puddles).toBeLessThan(groundWetness(earth('forest'), 1, NOW, 'rain').puddles);
  });

  it('is dry on a dry world and in the preview of a clear day, soaked in the preview of rain', () => {
    expect(groundWetness(earth('jungle', { atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0 } }), 1, NOW)).toEqual({ wet: 0, puddles: 0 });
    expect(groundWetness(env, 1, NOW, 'clear')).toEqual({ wet: 0, puddles: 0 });
    expect(groundWetness(env, 1, NOW, 'storm').wet).toBe(1);
  });
});
