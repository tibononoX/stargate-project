// What hangs among the ranges (lib/among.ts): how much of it by the weather and the air's damp, where, how it looks.
import { ATMOSPHERE_PRESETS, deriveEnvironment, weatherAt, type Environment, type WeatherKind } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { NOTHING, amongLooks, amongOf, amongSpeed, dawnFog, gapsOf, humidityAt, liftingLevel, openCurtain, summitsOf, type Among, type AmongScene } from '../src/lib/among.ts';
import { decksOf } from '../src/lib/skyDecks.ts';

const base = deriveEnvironment(5, { front: 'green', mid: 'green', sky: 'blue' });
const damp: Environment = { ...base, biome: 'forest', atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere };
const dry: Environment = { ...damp, biome: 'desert', atmosphere: { ...damp.atmosphere, gases: { ...damp.atmosphere.gases, h2o: 0.0005 } } };
const at = (env: Environment, kind: WeatherKind, humidity: number, clock = { hour: 12, altitude: 45 }) => {
  const w = weatherAt(env, 1, 0, kind);
  return amongOf(w, env, decksOf(w, env, 1), humidity, clock);
};

describe('how much hangs among the ranges', () => {
  it('follows the air’s damp: nearer full at a cold dawn, nothing over a dry world', () => {
    expect(humidityAt(damp, 4, 15)).toBeGreaterThan(humidityAt(damp, 22, 15));
    expect(humidityAt(dry, 15, 15)).toBeLessThan(0.3 * humidityAt(damp, 15, 15));
    expect(humidityAt({ ...damp, atmosphere: { ...damp.atmosphere, pressure: 0 } }, 15, 15)).toBe(0);
    // (Past what water can be, 374 °C: an answer all the same.)
    expect(humidityAt({ ...damp, atmosphere: { ...damp.atmosphere, pressure: 42 } }, 600, 590)).toBeLessThan(0.05);
    expect(liftingLevel(1, 15)).toBe(0);
    expect(liftingLevel(0.3, 15)).toBeGreaterThan(liftingLevel(0.8, 15));
    expect(at(dry, 'few', 0.05).bank).toBeLessThan(0.05);
    expect(at(damp, 'scattered', 0.8).bank).toBeGreaterThan(0.2);
  });

  it('fogs the valleys before dawn, burnt off as the sun climbs', () => {
    expect(dawnFog(5, -3)).toBeGreaterThan(0.9);
    expect(dawnFog(13, 50)).toBe(0);
    expect(dawnFog(9, 30)).toBe(0);
    expect(at(damp, 'clear', 0.9, { hour: 5.5, altitude: 0 }).valley).toBeGreaterThan(0.5);
    expect(at(damp, 'clear', 0.9).valley).toBeLessThan(0.05);
  });

  it('closes over the summits under an overcast; showers with the rain; shadows only on a broken day', () => {
    expect(at(damp, 'rain', 0.8).ceiling).toBeGreaterThan(0.3);
    expect(at(damp, 'rain', 0.8).shower).toBeGreaterThan(0.3);
    expect(at(damp, 'few', 0.8).ceiling).toBe(0);
    expect(at(damp, 'clear', 0.8).shower).toBe(0);
    expect(at(damp, 'scattered', 0.6).shadow).toBeGreaterThan(0.3);
    expect(at(damp, 'clear', 0.6).shadow).toBe(0);
    expect(at(damp, 'rain', 0.6).shadow).toBeLessThan(0.1);
    expect(amongOf(weatherAt(damp, 1, 0, 'rain'), { ...damp, atmosphere: { ...damp.atmosphere, pressure: 0.01 } }, decksOf(weatherAt(damp, 1, 0, 'rain'), damp, 1), 0.8, { hour: 12, altitude: 40 })).toEqual(NOTHING);
  });
});

describe('where it hangs', () => {
  const line = (peak: number, foot: number): [number, number][] => Array.from({ length: 97 }, (_, i): [number, number] => [i * 20, foot - (foot - peak) * Math.max(0, 1 - Math.abs(i - 48) / 20)]);
  const ranges = [
    { place: 'far', distance: 20, elevation: 2.2, skyline: line(300, 440) },
    { place: 'hills', distance: 2, elevation: 0.1, skyline: line(430, 470) },
  ] as never;
  const gaps = gapsOf(ranges, 560);
  const w = weatherAt(damp, 1, 0, 'scattered');
  const white = { r: 255, g: 255, b: 255 };
  const scene: AmongScene = { seed: 4, width: 1920, horizon: 480, focal: 1000, decks: decksOf(w, damp, 1), sun: [0.3, 0.7, 0.6], sunShows: 1, cloud: { lit: white, body: white, shade: white }, sunset: white, dusk: 0, fog: white, haze: white, aerial: 0.2, humidity: 0.8, temperature: 12 };
  const all: Among = { bank: 0.8, cap: 1, ceiling: 0.5, valley: 0.8, shower: 0.6, snow: 0, shadow: 1, shaded: 0.4 };

  it('finds each range’s summits and the space before it', () => {
    expect(summitsOf(line(300, 440))[0]!.x).toBe(960);
    expect(gaps.map((g) => [g.distance, g.next, g.mountains])).toEqual([[20, 2, true], [2, 0.2, false]]);
  });

  it('lays cloud, caps and the overcast on mountains alone, fog and shadows on every range, each in its range’s place', () => {
    const [far, near] = amongLooks(all, gaps, scene);
    const forms = (l: typeof far) => new Set(l!.map((a) => a.form));
    for (const form of ['shade', 'ceiling', 'cap', 'bank', 'curtain', 'fog'] as const) expect(forms(far).has(form), form).toBe(true);
    expect([...forms(near)].sort()).toEqual(['fog', 'shade']);
    // Its shadows first (they fall on the land itself).
    expect(far![0]!.form).toBe('shade');
    for (const a of [...far!, ...near!]) {
      expect(Number.isFinite(a.perKm + a.base + a.thick + a.box.x + a.box.y + a.box.w + a.box.h + a.opacity)).toBe(true);
      expect(a.box.h).toBeGreaterThan(0);
    }
    expect(amongLooks(NOTHING, gaps, scene)).toEqual([[], []]);
    expect(amongLooks({ ...all, shadow: 1 }, gaps, { ...scene, sunShows: 0 }).flat().some((a) => a.form === 'shade')).toBe(false);
  });

  it('keeps a shower over an open sea, and drifts with the low wind', () => {
    expect(openCurtain(all, scene)?.form).toBe('curtain');
    expect(openCurtain(NOTHING, scene)).toBeNull();
    const looks = amongLooks(all, gaps, scene).flat();
    expect(amongSpeed(looks)).toBeGreaterThan(0);
    expect(amongSpeed(looks.map((a) => ({ ...a, wind: [0, 0] as [number, number] })))).toBe(0);
  });
});
