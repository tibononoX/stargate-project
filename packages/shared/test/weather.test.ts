import { describe, expect, it } from 'vitest';
import {
  ATMOSPHERE_PRESETS,
  BIOMES,
  CLIMATES,
  WEATHERS,
  climate,
  giantEclipse,
  seasonNow,
  groundWetness,
  localTemperature,
  deriveEnvironment,
  lightningAt,
  nextLightning,
  flashDistance,
  flashGrounds,
  lightningDrive,
  gustFactor,
  windAt,
  windSpeed,
  spellMs,
  surfaceTemperature,
  weatherAt,
  type Biome,
  type Environment,
  type Season,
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
    const desert = climate(earth('desert'));
    expect(desert.clear! + desert.few!).toBeGreaterThan(0.6);
    expect(desert.clear!).toBeGreaterThan(desert.scattered!);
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
    // (Once the hail that fell with it has melted: it keeps the ground soaked.)
    expect(at(3).puddles / at(0).puddles).toBeGreaterThan(at(3).wet / at(0).wet);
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
    const bare = { wet: 0, puddles: 0, snow: 0, hail: 0, flood: 0, filled: 0, blown: false };
    expect(groundWetness(earth('jungle', { atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0 } }), 1, NOW)).toEqual(bare);
    expect(groundWetness(env, 1, NOW, 'clear')).toEqual(bare);
    expect(groundWetness(env, 1, NOW, 'storm').wet).toBe(1);
  });
});

describe('floods', () => {
  const sample = (biome: Parameters<typeof earth>[0]) => {
    const out: { flood: number; filled: number }[] = [];
    for (let seed = 1; seed <= 24; seed++) {
      const env = earth(biome);
      const step = spellMs(env) / 2;
      for (let i = 0; i < 200; i++) out.push(groundWetness(env, seed, NOW + i * step));
    }
    return out;
  };

  it('are rare but happen on wet worlds, never on sand, and only over puddles already full', () => {
    const jungle = sample('jungle');
    const flooded = jungle.filter((s) => s.flood > 0.3).length / jungle.length;
    expect(flooded).toBeGreaterThan(0);
    expect(flooded).toBeLessThan(0.02);
    expect(Math.max(...jungle.map((s) => s.flood))).toBeGreaterThan(0.3);
    for (const s of jungle) if (s.flood > 0.1) expect(s.filled).toBeGreaterThan(0.5);
    expect(Math.max(...sample('desert').map((s) => s.flood))).toBe(0);
    // A long sample of the weather's history: 2.5 s alone, past 5 s under the whole check's load.
  }, 20_000);

  it('never show in a preview of a storm: a flood takes spells of downpour', () => {
    expect(groundWetness(earth('jungle'), 1, NOW, 'storm').flood).toBe(0);
    expect(groundWetness(earth('jungle'), 1, NOW, 'storm').puddles).toBeGreaterThan(0.5);
  });
});

describe('fair weather', () => {
  it('is clear (cloudless), few clouds or scattered clouds before an overcast', () => {
    const cover = (k: WeatherKind) => weatherAt(earth('forest'), 1, NOW, k).cover;
    expect(cover('clear')).toBe(0);
    expect(cover('few')).toBeGreaterThan(0);
    expect(cover('scattered')).toBeGreaterThan(cover('few'));
    expect(cover('cloudy')).toBeGreaterThan(cover('scattered'));
    const odds = climate(earth('forest'));
    expect(odds.few!).toBeGreaterThan(0.05);
    expect(odds.scattered!).toBeGreaterThan(0.05);
  });
});

describe('settled snow', () => {
  // A world just below freezing on average, and a deeply frozen one.
  const atTemperature = (env: Environment, target: number): Environment => {
    let lo = 0.05;
    let hi = 3;
    for (let i = 0; i < 40; i++) {
      const mid = (lo + hi) / 2;
      if (surfaceTemperature({ ...env, star: { ...env.star, insolation: mid } }) < target) lo = mid;
      else hi = mid;
    }
    return { ...env, star: { ...env.star, insolation: lo } };
  };
  // Its summer (a winter variant keeps its snow lying) just below freezing: 5 °C warmer than its year round.
  const near = atTemperature(earth('taiga', { variant: 'spruce', atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0.6, gases: { ...ATMOSPHERE_PRESETS.earth.atmosphere.gases, h2o: 0.004 } } }), -7);
  const frozen = earth('tundra', { variant: 'summer', star: { temperature: 5778, insolation: 0.6 } });
  const afterSnow = (env: Environment) => {
    const step = spellMs(env);
    for (let i = 0; i < 600; i++) {
      const end = NOW + (i + 0.97) * step;
      const w = weatherAt(env, 4, end - 0.2 * step);
      const next = [1, 2, 3].map((k) => weatherAt(env, 4, end + (k - 0.5) * step).snow);
      if (w.snow > 0.5 && next.every((x) => x === 0)) return end;
    }
    throw new Error('no snow then dry spell');
  };

  it('settles while it snows, white in the preview of snow', () => {
    expect(groundWetness(near, 1, NOW, 'snow').snow).toBeGreaterThan(0.5);
    expect(groundWetness(near, 1, NOW, 'rain').snow).toBe(0);
    expect(groundWetness(frozen, 4, afterSnow(frozen)).snow).toBeGreaterThan(0.5);
  });

  it('melts when the days warm above freezing, wetting the ground, and lasts in the deep cold', () => {
    expect(surfaceTemperature(near)).toBeLessThan(-1);
    const temps = Array.from({ length: 48 }, (_, h) => localTemperature(near, 4, NOW + (h / 48) * near.day.minutes * 60_000));
    expect(Math.max(...temps)).toBeGreaterThan(0);
    const end = afterSnow(near);
    const step = spellMs(near);
    const later = groundWetness(near, 4, end + 3 * step);
    expect(later.snow).toBeLessThan(groundWetness(near, 4, end).snow * 0.8);
    const coldEnd = afterSnow(frozen);
    expect(groundWetness(frozen, 4, coldEnd + 3 * spellMs(frozen)).snow).toBeGreaterThan(groundWetness(frozen, 4, coldEnd).snow * 0.7);
  });

  it('swings more between day and night in a thin dry air', () => {
    const swing = (env: Environment) => {
      const temps = Array.from({ length: 48 }, (_, h) => localTemperature(env, 4, NOW + (h / 48) * env.day.minutes * 60_000));
      return Math.max(...temps) - Math.min(...temps);
    };
    expect(swing(earth('desert', { atmosphere: ATMOSPHERE_PRESETS.mars.atmosphere }))).toBeGreaterThan(swing(earth('jungle')) * 2);
  });
});

describe('the weather systems', () => {
  // A fixed year (8 days, a fair tilt), so the seasons are where the test says.
  const year = { hours: 192, tilt: 25, offset: 0 };
  const inSeason = (env: Environment, season: Season, seed = 3) => {
    const times: number[] = [];
    for (let t = 0; t < year.hours * 3_600_000; t += 600_000) if (seasonNow(env, seed, NOW + t) === season) times.push(NOW + t);
    return times;
  };
  const shareOf = (env: Environment, times: number[], test: (w: ReturnType<typeof weatherAt>) => boolean, seed = 3) =>
    times.filter((t) => test(weatherAt(env, seed, t))).length / times.length;
  const wet = (w: ReturnType<typeof weatherAt>) => w.kind === 'rain' || w.kind === 'storm' || w.kind === 'snow' || w.kind === 'blizzard';

  it('rains in its season: a Mediterranean winter, a savanna wet season', () => {
    const med = earth('mediterranean', { year, world: 'chosen', giant: 'none' });
    expect(shareOf(med, inSeason(med, 'winter'), wet)).toBeGreaterThan(3 * shareOf(med, inSeason(med, 'summer'), wet));
    const savanna = earth('savanna', { year, world: 'chosen', giant: 'none' });
    expect(shareOf(savanna, inSeason(savanna, 'wet'), wet)).toBeGreaterThan(5 * Math.max(0.005, shareOf(savanna, inSeason(savanna, 'dry'), wet)));
  });

  it('snows in a taiga winter, rains in its summer', () => {
    const taiga = earth('taiga', { year, world: 'chosen', giant: 'none', day: { minutes: 30, offset: 0, latitude: 55 } });
    const snowy = (w: ReturnType<typeof weatherAt>) => w.kind === 'snow' || w.kind === 'blizzard';
    const rainy = (w: ReturnType<typeof weatherAt>) => w.kind === 'rain' || w.kind === 'storm';
    const winter = inSeason(taiga, 'winter');
    const summer = inSeason(taiga, 'summer');
    expect(shareOf(taiga, winter, snowy)).toBeGreaterThan(shareOf(taiga, winter, rainy));
    expect(shareOf(taiga, summer, rainy)).toBeGreaterThan(shareOf(taiga, summer, snowy));
  });

  it('sends its high cloud and its warm front ahead of the rain', () => {
    const env = earth('forest', { year, world: 'chosen', giant: 'none' });
    const step = spellMs(env) / 10;
    let onsets = 0;
    let heralded = 0;
    let prev = weatherAt(env, 4, NOW);
    for (let t = step; t < spellMs(env) * 300; t += step) {
      const w = weatherAt(env, 4, NOW + t);
      if (wet(w) && !wet(prev)) {
        onsets++;
        // In the spell before: cirrus thickening, or the warm front itself.
        let seen = false;
        for (let b = 1; b <= 10 && !seen; b++) {
          const before = weatherAt(env, 4, NOW + t - b * step);
          seen = before.front === 'warm' || before.layers.high > 0.4;
        }
        if (seen) heralded++;
      }
      prev = w;
    }
    expect(onsets).toBeGreaterThan(5);
    expect(heralded / onsets).toBeGreaterThan(0.6);
  });

  it('falls as sleet only near freezing, and as rain or snow either side', () => {
    const env = earth('tundra', { year, world: 'chosen', giant: 'none', day: { minutes: 30, offset: 0, latitude: 60 } });
    let sleet = 0;
    for (let t = 0; t < year.hours * 3_600_000; t += 300_000) {
      const w = weatherAt(env, 2, NOW + t);
      if (w.sleet > 0) {
        sleet++;
        expect(Math.abs(w.temperature)).toBeLessThan(1.5);
      }
      if (w.temperature > 2) expect(w.snow).toBe(0);
      if (w.temperature < -2) expect(w.rain).toBe(0);
    }
    expect(sleet).toBeGreaterThan(0);
  });

  it("cools in its giant's shadow, a while after the eclipse begins", () => {
    // A far giant (no tidal heat to change the climate), the same year with or without it.
    const day = { minutes: 60, offset: 0, latitude: 10 };
    const moon = earth('plains', { world: 'chosen', giant: { size: 100 }, year: { hours: 200, tilt: 5, offset: 0 }, day });
    const alone = { ...moon, giant: 'none' as const };
    let start = 0;
    while (giantEclipse(moon, 1, NOW + start) < 0.9) start += 20_000;
    expect(weatherAt(moon, 1, NOW + start - 1_800_000).temperature).toBeCloseTo(weatherAt(alone, 1, NOW + start - 1_800_000).temperature, 5);
    expect(weatherAt(moon, 1, NOW + start).eclipse).toBeGreaterThan(0.9);
    const later = NOW + start + 300_000;
    expect(giantEclipse(moon, 1, later)).toBeGreaterThan(0.9);
    expect(weatherAt(alone, 1, later).temperature - weatherAt(moon, 1, later).temperature).toBeGreaterThan(3);
  });

  it('brings ash to a moon its giant kneads hot', () => {
    const hot = earth('rocky', { world: 'chosen', giant: { size: 450 }, year, day: { minutes: 30, offset: 0, latitude: 10 } });
    const cool = { ...hot, giant: 'none' as const };
    expect(climate(cool, 1, NOW).ash ?? 0).toBe(0);
    expect(climate(hot, 1, NOW).ash ?? 0).toBeGreaterThan(0.04);
  });
});

describe("the flashes' distance", () => {
  const env = earth('jungle');
  it('strikes close as often as not under a full storm, only far at its edge', () => {
    const median = (strength: number) => {
      const d = Array.from({ length: 400 }, (_, i) => flashDistance(2, i, strength)).sort((a, b) => a - b);
      return d[200]!;
    };
    expect(median(1)).toBeLessThan(4);
    expect(median(0.5)).toBeGreaterThan(7);
    for (let i = 0; i < 400; i++) expect(flashDistance(2, i, 1)).toBeGreaterThanOrEqual(0.15);
  });

  it('strikes the ground with a tenth to a third of its flashes, the rest staying in the cloud', () => {
    const share = (strength: number) => Array.from({ length: 2000 }, (_, i) => flashGrounds(2, i, strength)).filter(Boolean).length / 2000;
    // Worldwide about 10 to 33 % of flashes reach the ground; the violent storms flash most within themselves.
    expect(share(0.1)).toBeGreaterThan(0.27);
    expect(share(0.1)).toBeLessThan(0.34);
    expect(share(1)).toBeGreaterThan(0.08);
    expect(share(1)).toBeLessThan(0.13);
    expect(flashGrounds(2, 17, 0.5)).toBe(flashGrounds(2, 17, 0.5));
  });

  it("flashes most in the late afternoon and evening, and in the warmth, by the planet's own day", () => {
    const day = { ...env, day: { ...env.day, minutes: 1440 } };
    // Late afternoon against the small hours: about three times as many.
    expect(lightningDrive(day, 17, 25) / lightningDrive(day, 4, 25)).toBeGreaterThan(2.5);
    expect(lightningDrive(day, 19, 25)).toBeGreaterThan(lightningDrive(day, 11, 25));
    // Over a whole warm day, as many as the storm has.
    const mean = Array.from({ length: 96 }, (_, k) => lightningDrive(day, k / 4, 25)).reduce((a, b) => a + b, 0) / 96;
    expect(mean).toBeCloseTo(1, 1);
    // A third near freezing, full from about 22 °C.
    expect(lightningDrive(day, 17, 0) / lightningDrive(day, 17, 25)).toBeCloseTo(0.35, 2);
    // On a world of a 40-hour day, its own late afternoon.
    const long = { ...env, day: { ...env.day, minutes: 2400 } };
    expect(lightningDrive(long, 17, 25)).toBeGreaterThan(lightningDrive(long, 5, 25));
  });

  it('is told with each flash, the same for everyone', () => {
    const next = nextLightning(env, 2, NOW, 0.8)!;
    const flash = lightningAt(env, 2, next + 1, 0.8);
    expect(flash.distance).toBe(flashDistance(2, flash.id, 0.8));
    expect(flash.ground).toBe(flashGrounds(2, flash.id, 0.8));
    expect(lightningAt(env, 2, next + 1, 0.8)).toEqual(flash);
  });
});

describe('the wind', () => {
  const env = earth('plains');
  it("blows from the weather's wind: a light air in fair weather, a gale in a storm", () => {
    expect(windSpeed(0.1)).toBeLessThan(3);
    expect(windSpeed(0.2)).toBeGreaterThan(2.5);
    expect(windSpeed(1)).toBeGreaterThan(20);
    const clear = windAt(env, 3, NOW, weatherAt(env, 3, NOW, 'clear'));
    const storm = windAt(env, 3, NOW, weatherAt(env, 3, NOW, 'storm'));
    expect(storm.mean).toBeGreaterThan(clear.mean * 5);
    expect(windAt(env, 3, NOW).mean).toBeCloseTo(windAt(env, 3, NOW, weatherAt(env, 3, NOW)).mean, 9);
  });

  it('gusts about its mean, more in a gale, smoothly, the same for everyone', () => {
    const factors = (intensity: number) => Array.from({ length: 4000 }, (_, i) => gustFactor(5, NOW + i * 1500, intensity));
    const stats = (f: number[]) => {
      const mean = f.reduce((a, b) => a + b, 0) / f.length;
      return { mean, sd: Math.sqrt(f.reduce((a, b) => a + (b - mean) ** 2, 0) / f.length) };
    };
    const breeze = stats(factors(0.22));
    const gale = stats(factors(0.37));
    expect(breeze.mean).toBeCloseTo(1, 1);
    expect(breeze.sd).toBeGreaterThan(0.12);
    expect(breeze.sd).toBeLessThan(0.32);
    expect(gale.sd).toBeGreaterThan(breeze.sd);
    // Smooth, no jumps: a tenth of a second changes it little (a sharp gust rises about a tenth of the mean in it).
    for (let i = 0; i < 2000; i++) expect(Math.abs(gustFactor(5, NOW + i * 977 + 100, 0.3) - gustFactor(5, NOW + i * 977, 0.3))).toBeLessThan(0.15);
    expect(gustFactor(5, NOW, 0.3)).toBe(gustFactor(5, NOW, 0.3));
  });

  it("blows the low clouds' way, and not at all without air", () => {
    const a = windAt(env, 3, NOW);
    expect(Math.abs(a.direction - windAt(env, 3, NOW + 1000).direction)).toBeLessThan(0.01);
    const airless = { ...env, atmosphere: { ...env.atmosphere, pressure: 0 } };
    expect(windAt(airless, 3, NOW).speed).toBe(0);
  });
});
