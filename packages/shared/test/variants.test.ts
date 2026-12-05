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
  seasonOf,
  seasonalTemperature,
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

  it('makes winter colder than the year and summer warmer', () => {
    const at = (variant: string) => seasonalTemperature(world('forest', 5, { variant }), 5);
    const year = surfaceTemperature(world('forest', 5));
    expect(at('winter')).toBeLessThan(year - 10);
    expect(at('mixed')).toBeGreaterThan(year);
    expect(seasonOf(world('forest', 5, { variant: 'autumn' }), 5)).toBe('autumn');
    expect(seasonOf(world('desert', 5), 5)).toBeNull();
  });

  it('keeps snow lying all winter, and its last patches in a spring thaw', () => {
    const now = Date.UTC(2026, 11, 4);
    for (let seed = 1; seed < 6; seed++) {
      expect(groundWetness(world('forest', seed, { variant: 'winter' }), seed, now).snow).toBeGreaterThanOrEqual(0.6);
      expect(groundWetness(world('taiga', seed, { variant: 'thaw' }), seed, now).snow).toBeGreaterThan(0.15);
    }
  });
});
