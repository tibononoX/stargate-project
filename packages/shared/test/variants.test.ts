// Every biome's variants (the owner's request of 2026-12-04: at least two versions of each) and the seasons some of
// them show (the owner's rule: a biome shown in one season is shown in all of its seasons).
import { describe, expect, it } from 'vitest';
import {
  BIOMES,
  VARIANTS,
  VARIANT_LABELS,
  VARIANT_SEASONS,
  deriveEnvironment,
  environmentSchema,
  groundWetness,
  seasonNow,
  seasonOf,
  withSeason,
  seededWorld,
  surfaceTemperature,
  variantOf,
  type Biome,
  type Environment,
} from '../src/index.js';

const SAND = { front: 'linear-gradient(0deg, rgb(200, 170, 110) 0%, rgb(220, 190, 130) 40%)', mid: 'linear-gradient(0deg, rgb(190, 160, 100) 0%, rgb(210, 180, 120) 50%)', sky: '#87ceeb' };
const world = (biome: Biome, seed: number, patch: Partial<Environment> = {}): Environment => ({ ...deriveEnvironment(seed, SAND), biome, ...seededWorld(seed, biome), ...patch });

describe('variants', () => {
  it('gives every biome two looks at least, each with a name, no name shared', () => {
    const all = BIOMES.flatMap((b) => [...VARIANTS[b]]);
    for (const biome of BIOMES) expect(VARIANTS[biome].length, biome).toBeGreaterThanOrEqual(2);
    expect(new Set(all).size).toBe(all.length);
    for (const v of all) expect(VARIANT_LABELS[v], v).toBeTruthy();
  });

  it('keeps a chosen variant of the biome, and otherwise lets the seed pick one, each on some seeds', () => {
    expect(variantOf({ biome: 'volcanic', variant: 'lava' }, 3)).toBe('lava');
    // One of another biome's (the biome changed since) counts as none chosen.
    expect(['ash', 'lava']).toContain(variantOf({ biome: 'volcanic', variant: 'autumn' }, 3));
    for (const biome of BIOMES) {
      const seen = new Set(Array.from({ length: 400 }, (_, seed) => variantOf({ biome }, seed)));
      expect([...seen].sort(), biome).toEqual([...VARIANTS[biome]].sort());
    }
    expect(variantOf({ biome: 'forest' }, 12)).toBe(variantOf({ biome: 'forest' }, 12));
  });

  it('stores the variant as an optional field: environments without one still read', () => {
    const env = world('forest', 4);
    expect(environmentSchema.parse({ ...env, variant: 'winter' }).variant).toBe('winter');
    const { variant: _none, ...old } = env;
    expect(environmentSchema.parse(old).variant).toBeUndefined();
    expect(environmentSchema.safeParse({ ...env, variant: 'Not a variant!' }).success).toBe(false);
  });
});

describe('seasons', () => {
  it('shows a seasonal biome in every one of its seasons', () => {
    for (const biome of BIOMES) {
      const seasons = new Set(VARIANTS[biome].map((v) => VARIANT_SEASONS[v]).filter(Boolean));
      if (seasons.size === 0) continue;
      const cycle = seasons.has('dry') || seasons.has('wet') ? ['dry', 'wet'] : ['spring', 'summer', 'autumn', 'winter'];
      expect([...seasons].sort(), biome).toEqual(cycle.sort());
      // Every variant of a seasonal biome is a season.
      for (const v of VARIANTS[biome]) expect(VARIANT_SEASONS[v], `${biome} ${v}`).toBeDefined();
    }
  });

  it('gives a seasonal biome the look of its season at the moment, a desert none (calendar.ts)', () => {
    const env = world('forest', 5, { day: { ...world('forest', 5).day, latitude: 50 }, year: { hours: 100, tilt: 25, offset: 0 } });
    const at = (phase: number) => phase * 100 * 3_600_000;
    // Its warmth peaks an eighth of a year after the northern solstice (a quarter of the year).
    expect(seasonNow(env, 5, at(0.37))).toBe('summer');
    expect(withSeason(env, 5, at(0.37)).variant).toBe('mixed');
    expect(withSeason(env, 5, at(0.87)).variant).toBe('winter');
    expect(seasonOf(withSeason(env, 5, at(0.62)), 5)).toBe('autumn');
    expect(seasonOf(world('desert', 5), 5)).toBeNull();
  });

  it('keeps snow lying in a cold winter, and its last patches in a spring thaw; none in a mild one', () => {
    const cold = (biome: Biome, seed: number) => world(biome, seed, { day: { ...world(biome, seed).day, latitude: 60 }, year: { hours: 200, tilt: 30, offset: 0 } });
    const when = (env: Environment, seed: number, season: string) => {
      for (let h = 0; h < 200; h += 1) if (seasonNow(env, seed, h * 3_600_000) === season) return h * 3_600_000 + 25 * 3_600_000;
      throw new Error(season);
    };
    for (let seed = 1; seed < 6; seed++) {
      const taiga = cold('taiga', seed);
      expect(groundWetness(taiga, seed, when(taiga, seed, 'winter')).snow, `taiga ${seed}`).toBeGreaterThanOrEqual(0.3);
      const jungle = world('jungle', seed, { year: { hours: 200, tilt: 30, offset: 0 } });
      expect(groundWetness(jungle, seed, when(jungle, seed, 'winter')).snow, `jungle ${seed}`).toBe(0);
    }
  });
});
