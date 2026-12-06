// The weather set by hand (lib/weatherTweaks.ts, the scene viewer's weather editor), and its place in a share link.
import { ATMOSPHERE_PRESETS, deriveEnvironment, weatherAt, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { amongOf } from '../src/lib/among.ts';
import { decksOf } from '../src/lib/skyDecks.ts';
import { TWEAKS, groupSet, tweakAmong, tweakDecks, tweakFields, tweakGround, tweakPath, tweaksOfFields, tweakValueIn, tweakWeather, validTweaks, withTweak, withoutGroup } from '../src/lib/weatherTweaks.ts';
import { controlValues, decodeShort, encodeShort } from '../src/viewer/conditions.ts';

const env: Environment = { ...deriveEnvironment(5, { front: 'green', mid: 'green', sky: 'blue' }), biome: 'plains', atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0.5 } };
const w = weatherAt(env, 1, 0, 'scattered');
const def = (path: string) => TWEAKS.find((d) => tweakPath(d) === path)!;

describe('the weather set by hand', () => {
  it('sets the weather’s own parts and layers, the rest as it was', () => {
    const t = { 'weather.rain': 0.8, 'layers.low': 0.9 };
    const out = tweakWeather(w, t);
    expect(out.rain).toBe(0.8);
    expect(out.layers.low).toBe(0.9);
    expect(out.layers.high).toBe(w.layers.high);
    expect(out.snow).toBe(w.snow);
    expect(tweakWeather(w, undefined)).toBe(w);
    expect(tweakWeather(w, {})).toBe(w);
  });

  it('makes the clouds from the layers set, then holds a cloud’s own numbers over them', () => {
    // A low layer set closes the low deck the decks are made from...
    expect(decksOf(tweakWeather(w, { 'layers.low': 1 }), env, 1).low.cover).toBeGreaterThan(decksOf(w, env, 1).low.cover);
    // ... and a deck's own number set holds over it.
    const decks = tweakDecks(decksOf(tweakWeather(w, { 'layers.low': 1 }), env, 1), { 'low.cover': 0.2, 'low.height': 2.5, 'heaps.base': 1.7, 'heaps.share': 0.4, 'sky.halo': 0.6, 'lenses.iris': 1, 'lenses.share': 0.1 });
    expect(decks.low.cover).toBe(0.2);
    expect(decks.low.height).toBe(2.5);
    expect(decks.convection.base).toBe(1.7);
    expect(decks.convection.share).toBe(0.4);
    expect(decks.halo).toBe(0.6);
    expect(decks.lenses.iris).toBe(true);
    expect(decks.lenses.share).toBe(0.1);
    expect(decks.mid).toEqual(decksOf(w, env, 1).mid);
  });

  it('reads back what each number is now, set or the weather’s own', () => {
    const decks = decksOf(w, env, 1);
    const among = amongOf(w, env, decks, 0.6, { hour: 12, altitude: 50 });
    const now = (path: string) => tweakValueIn(def(path), w, decks, among, { snow: 0.3, hail: 0.1, ice: 0.2 });
    expect(now('weather.cover')).toBe(w.cover);
    expect(now('layers.convective')).toBe(w.layers.convective);
    expect(now('high.cell')).toBe(decks.high.cell);
    expect(now('heaps.top')).toBe(decks.convection.top);
    expect(now('lenses.iris')).toBe(0);
    expect(now('among.bank')).toBe(among.bank);
    // What hangs among the mountains, set: that number alone.
    expect(tweakAmong(among, { 'among.valley': 0.7 })).toEqual({ ...among, valley: 0.7 });
    expect(tweakAmong(among, { 'weather.rain': 0.7 })).toBe(among);
    // The snow lying, set.
    expect(now('ground.snow')).toBe(0.3);
    expect(now('ground.hail')).toBe(0.1);
    expect(now('ground.ice')).toBe(0.2);
    const soil = { wet: 0.2, snow: 0, hail: 0.1, ice: 0 };
    expect(tweakGround(soil, { 'ground.snow': 0.6 })).toEqual({ ...soil, snow: 0.6 });
    expect(tweakGround(soil, { 'weather.rain': 0.6 })).toBe(soil);
    expect(tweakWeather(w, { 'weather.temperature': -12 }).temperature).toBe(-12);
    // Every number has a reading (none undefined or broken).
    for (const d of TWEAKS) expect(Number.isFinite(tweakValueIn(d, w, decks, among, { snow: 0.3, hail: 0.1, ice: 0.2 })), tweakPath(d)).toBe(true);
  });

  it('keeps each number in its range; gives a number or a whole section back to the weather', () => {
    const t = withTweak(undefined, def('low.height'), 99);
    expect(t['low.height']).toBe(def('low.height').max);
    expect(withTweak(t, def('low.height'), undefined)).toEqual({});
    const both = withTweak(withTweak({}, def('mid.cover'), 0.5), def('heaps.share'), 0.3);
    expect(groupSet(both, 'mid')).toBe(true);
    expect(withoutGroup(both, 'mid')).toEqual({ 'heaps.share': 0.3 });
    expect(groupSet(withoutGroup(both, 'mid'), 'mid')).toBe(false);
  });

  it('takes nothing on trust from a preset or a link', () => {
    expect(validTweaks(undefined)).toBe(true);
    expect(validTweaks({ 'weather.rain': 0.5, 'heaps.cap': 12 })).toBe(true);
    expect(validTweaks({ 'weather.rain': 2 })).toBe(false);
    expect(validTweaks({ 'weather.nothing': 0.5 })).toBe(false);
    expect(validTweaks({ 'weather.rain': '0.5' })).toBe(false);
    expect(validTweaks({ 'weather.rain': Number.NaN })).toBe(false);
    expect(validTweaks([])).toBe(false);
  });

  it('still takes every number a range allowed before: a kept preset or link never goes invalid', () => {
    // The lenses' spacing went from 1-30 km to 1-40 km when their field changed; its floor stayed.
    expect(validTweaks({ 'lenses.cell': 1 })).toBe(true);
    expect(validTweaks({ 'lenses.cell': 30 })).toBe(true);
    expect(def('lenses.cell').min).toBeLessThanOrEqual(1);
  });
});

describe('the weather set by hand in a share link', () => {
  const FRAMES = ['Desktop 1920 × 1080'];
  const base = { planetId: 3, seed: 1234, env: null, at: 1_800_000_000_000, weather: 'scattered', giant: { mode: 'seed' as const }, open: false, chevrons: 2, frame: FRAMES[0]! };

  it('rides in a short link and comes back the same', () => {
    const tweaks = { 'weather.rain': 0.35, 'low.height': 1.8, 'heaps.share': 0.42, 'lenses.iris': 1 };
    expect(tweaksOfFields(tweakFields(tweaks).slice(1))).toEqual(tweaks);
    const back = decodeShort(encodeShort({ ...base, tweaks }, FRAMES), FRAMES)!;
    expect(back.tweaks).toEqual(tweaks);
    expect(back.weather).toBe('scattered');
    // With the puddles and edited conditions round it.
    const all = decodeShort(encodeShort({ ...base, env, water: { puddles: 0.5, flood: 0, rain: 0.2 }, tweaks }, FRAMES), FRAMES)!;
    expect(all.tweaks).toEqual(tweaks);
    expect(all.water).toEqual({ puddles: 0.5, flood: 0, rain: 0.2 });
    expect(all.env!.biome).toBe('plains');
  });

  it('leaves a link without them as it was, and refuses a broken one', () => {
    expect(encodeShort({ ...base }, FRAMES)).not.toContain('_t_');
    expect(decodeShort(encodeShort({ ...base }, FRAMES), FRAMES)!.tweaks).toBeUndefined();
    expect(decodeShort(`${encodeShort(base, FRAMES)}_t_999p0.5`, FRAMES)).toBeNull();
    expect(decodeShort(`${encodeShort(base, FRAMES)}_t_0p7`, FRAMES)).toBeNull();
  });

  it('marks each number set as changed', () => {
    const parts = { planetId: null, seed: 1, live: true, weather: '', giant: { mode: 'seed' as const }, open: false, chevrons: 0, frame: FRAMES[0]!, water: { on: false, puddles: 0, flood: 0, rain: 0 }, gl: null };
    const own = controlValues(parts, env, { hour: 12, days: 0 });
    const set = controlValues({ ...parts, tweaks: { 'heaps.base': 1.5 } }, env, { hour: 12, days: 0 });
    expect(own['tw:heaps.base']).toBe('');
    expect(set['tw:heaps.base']).toBe('1.5');
    expect(set['tw:low.cover']).toBe('');
  });
});
