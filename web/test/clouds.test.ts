import { ATMOSPHERE_PRESETS, BIOMES, deriveEnvironment, seededRandom, weatherAt, type Environment, type WeatherKind } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { buildClouds, cloudShows, cloudWeights } from '../src/lib/clouds.ts';

const base: Environment = { ...deriveEnvironment(5, { front: 'green', mid: 'green', sky: 'blue' }), atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0.5 } };
const clouds = (env: Environment, seed = 3) => buildClouds({ env, random: seededRandom(seed, 80), horizon: 520, visible: 1920, scale: 1, perScreen: (n) => Math.round(n) });
const weights = (kind: WeatherKind) => cloudWeights(weatherAt(base, 1, 0, kind));

describe('the clouds', () => {
  it("draws each biome's own kinds, with no broken numbers", () => {
    for (const biome of BIOMES) {
      const list = clouds({ ...base, biome });
      // None seen from under the sea or underground.
      if (biome === 'undersea' || biome === 'cavern' || biome === 'icecave') {
        expect(list, biome).toHaveLength(0);
        continue;
      }
      expect(list.length, biome).toBeGreaterThan(2);
      for (const c of list) expect(c.body + c.shade + c.light, `${biome} ${c.kind}`).not.toMatch(/NaN|Infinity|undefined/);
    }
    expect(new Set(clouds({ ...base, biome: 'jungle' }).map((c) => c.kind))).toContain('cumulonimbus');
    expect(new Set(clouds({ ...base, biome: 'desert' }).map((c) => c.kind))).not.toContain('nimbostratus');
    expect(new Set(clouds({ ...base, biome: 'ice' }).map((c) => c.kind))).toContain('lenticular');
  });

  it('has none without air, faint ice cirrus in a thin air, amber haze on a Titan', () => {
    expect(clouds({ ...base, atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere })).toEqual([]);
    const thin = clouds({ ...base, biome: 'desert', atmosphere: ATMOSPHERE_PRESETS.mars.atmosphere });
    expect(thin.every((c) => c.kind === 'cirrus' && c.tint === 'ice')).toBe(true);
    const titan = clouds({ ...base, biome: 'ice', atmosphere: ATMOSPHERE_PRESETS.titan.atmosphere });
    expect(titan.some((c) => c.kind === 'haze' && c.tint === 'amber')).toBe(true);
  });

  it('draws low clouds smaller towards the horizon', () => {
    const cumulus = clouds({ ...base, biome: 'beach' }, 9).filter((c) => c.kind === 'cumulus');
    const high = cumulus.reduce((a, b) => (a.y < b.y ? a : b));
    const low = cumulus.reduce((a, b) => (a.y > b.y ? a : b));
    expect(low.width).toBeLessThan(high.width * 1.2);
  });

  it("follows the weather's layers: cirrus ahead of a low, the mackerel sky, the low deck, the day's towers", () => {
    const fair = weatherAt(base, 1, 0, 'few');
    const at = (layers: Partial<typeof fair.layers>) => cloudWeights({ ...fair, layers: { high: 0, mid: 0, low: 0, convective: 0, ...layers } });
    expect(at({ high: 0.9 }).cirrus).toBeGreaterThan(at({}).cirrus + 0.4);
    expect(at({ mid: 0.9 }).altocumulus).toBeGreaterThan(at({}).altocumulus + 0.4);
    expect(at({ low: 0.9 }).stratocumulus).toBeGreaterThan(at({}).stratocumulus + 0.4);
    expect(at({ convective: 0.9 }).congestus).toBeGreaterThan(at({}).congestus + 0.3);
    // Under a thick low deck the high cloud is hidden.
    expect(at({ high: 0.9, low: 1 }).cirrus).toBeLessThan(at({ high: 0.9 }).cirrus);
  });

  it('shows the kinds the weather makes', () => {
    // A clear sky is cloudless but for a rare thin cirrus or a lens over the mountains.
    for (const kind of ['cumulus', 'congestus', 'cumulonimbus', 'stratocumulus', 'altocumulus', 'stratus', 'nimbostratus'] as const) expect(weights('clear')[kind], kind).toBe(0);
    expect(weights('clear').cirrus).toBeLessThan(0.2);
    expect(weights('few').cumulus).toBeGreaterThan(0.1);
    expect(weights('few').cumulus).toBeLessThan(0.5);
    expect(weights('scattered').cumulus).toBeGreaterThan(0.6);
    expect(weights('scattered').altocumulus).toBeGreaterThan(weights('few').altocumulus);
    expect(weights('rain').nimbostratus).toBeGreaterThan(0.6);
    expect(weights('rain').cumulus).toBeLessThan(0.3);
    expect(weights('storm').cumulonimbus).toBeGreaterThan(0.8);
    expect(weights('fog').stratus).toBeGreaterThan(0.6);
    expect(weights('cloudy').stratocumulus).toBeGreaterThan(weights('scattered').stratocumulus);
  });

  it('shows more clouds, not fainter ones, as the sky fills', () => {
    const sky = clouds({ ...base, biome: 'plains' });
    const count = (kind: WeatherKind) => sky.filter((c) => cloudShows(c, weights(kind)) > 0.5).length;
    expect(count('clear')).toBeLessThan(count('few'));
    expect(count('few')).toBeLessThan(count('scattered'));
    for (const c of sky) {
      const shown = cloudShows(c, weights('scattered'));
      expect(shown === 0 || shown > 0.5 || Math.abs(weights('scattered')[c.kind] - c.rank) < 0.17).toBe(true);
    }
  });
});
