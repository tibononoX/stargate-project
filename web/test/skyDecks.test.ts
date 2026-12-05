import { ATMOSPHERE_PRESETS, deriveEnvironment, weatherAt, type Environment, type Weather, type WeatherKind } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { deckPoint, deckRate, decksOf, skyDirection } from '../src/lib/skyDecks.ts';
import { skyPoint } from '../src/lib/skyProjection.ts';

const base: Environment = { ...deriveEnvironment(5, { front: 'green', mid: 'green', sky: 'blue' }), biome: 'forest', atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere, clouds: 0.5 } };
const preview = (kind: WeatherKind, env = base) => decksOf(weatherAt(env, 1, 0, kind), env, 1);
const at = (patch: Partial<Weather>) => decksOf({ ...weatherAt(base, 1, 0, 'clear'), ...patch }, base, 1);

describe('the cloud decks', () => {
  it("rise with the air's scale height: high on a light world, low on a heavy one, within limits", () => {
    const w = { ...weatherAt(base, 1, 0, 'clear'), layers: { high: 0.6, mid: 0.5, low: 0.4, convective: 0 } };
    const earth = decksOf(w, base, 1, { scaleHeight: 8.5 });
    expect(earth.low.height).toBeCloseTo(decksOf(w, base, 1).low.height, 6);
    const light = decksOf(w, base, 1, { scaleHeight: 17 });
    expect(light.mid.height).toBeCloseTo(earth.mid.height * 2, 6);
    expect(light.mid.cell).toBeGreaterThan(earth.mid.cell);
    expect(light.mid.cell).toBeLessThan(earth.mid.cell * 2);
    expect(decksOf(w, base, 1, { scaleHeight: 1 }).high.height).toBeCloseTo(earth.high.height * 0.5, 6);
    expect(decksOf(w, base, 1, { scaleHeight: 80 }).high.height).toBeCloseTo(earth.high.height * 2.5, 6);
  });

  it('turns the layers into decks at their heights, the higher faster', () => {
    const d = at({ layers: { high: 0.6, mid: 0.5, low: 0.4, convective: 0 }, wind: 0.5 });
    expect(d.low.height).toBeLessThan(d.mid.height);
    expect(d.mid.height).toBeLessThan(d.high.height);
    expect(d.low.cover).toBeCloseTo(0.4, 5);
    expect(d.mid.cover).toBeCloseTo(0.5, 5);
    expect(d.high.cover).toBeCloseTo(0.6, 5);
    const speed = (x: { wind: [number, number] }) => Math.hypot(...x.wind);
    expect(speed(d.high)).toBeGreaterThan(speed(d.mid));
    expect(speed(d.mid)).toBeGreaterThan(speed(d.low));
  });

  it('closes the low deck under an overcast and in rain, its base dark and ragged in rain', () => {
    expect(preview('clear').low.cover).toBeLessThan(0.1);
    expect(preview('cloudy').low.cover).toBeGreaterThan(0.6);
    const rain = preview('rain');
    expect(rain.low.cover).toBeGreaterThan(0.95);
    expect(rain.low.ragged).toBeGreaterThan(0.5);
    expect(rain.low.dark).toBeGreaterThan(preview('cloudy').low.dark);
    // Whole, it smooths (a ceiling, not cells).
    expect(rain.low.lumps).toBeLessThan(preview('few').low.lumps);
  });

  it('shows a halo only through a thin high veil', () => {
    expect(at({ layers: { high: 0.9, mid: 0, low: 0, convective: 0 } }).halo).toBeGreaterThan(0.5);
    expect(at({ layers: { high: 0.9, mid: 0, low: 0.9, convective: 0 }, cover: 0.95 }).halo).toBe(0);
    expect(at({ layers: { high: 0.2, mid: 0, low: 0, convective: 0 } }).halo).toBeLessThan(0.05);
  });

  it('has no decks without air or under a smog, only a faint high one in a thin air', () => {
    const airless = { ...base, atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere };
    const titan = { ...base, atmosphere: ATMOSPHERE_PRESETS.titan.atmosphere };
    const mars = { ...base, atmosphere: ATMOSPHERE_PRESETS.mars.atmosphere };
    for (const env of [airless, titan]) {
      const d = decksOf({ ...weatherAt(env, 1, 0, 'cloudy'), layers: { high: 1, mid: 1, low: 1, convective: 0 } }, env, 1);
      expect(d.low.cover + d.mid.cover + d.high.cover).toBe(0);
    }
    const thin = decksOf({ ...weatherAt(mars, 1, 0, 'cloudy'), layers: { high: 1, mid: 1, low: 1, convective: 0 } }, mars, 1);
    expect(thin.low.cover + thin.mid.cover).toBe(0);
    expect(thin.high.cover).toBeGreaterThan(0);
    expect(thin.high.cover).toBeLessThan(0.3);
  });

  it("reads the sky's projection back: a point drawn by skyPoint is seen in its own direction", () => {
    const vw = 1920;
    const horizon = 560;
    for (const [altitude, across] of [[10, 0], [35, 0.4], [70, -0.2], [2, -0.8]] as const) {
      const p = skyPoint({ altitude, across }, vw, horizon);
      const [right, up] = skyDirection(p.x, p.y, vw, horizon);
      expect(right).toBeCloseTo(across, 4);
      expect(up).toBeCloseTo(Math.sin((altitude * Math.PI) / 180), 4);
    }
  });

  it('meets a deck far off near the horizon, close overhead', () => {
    expect(deckPoint([0, 1, 0], 2)!.distance).toBeCloseTo(2, 5);
    expect(deckPoint([0, 0.05, 0.9987], 2)!.distance).toBeCloseTo(40, 5);
    expect(deckPoint([0, -0.1, 0.99], 2)).toBeNull();
  });

  it('is drawn as often as it visibly moves, within limits', () => {
    const calm = at({ layers: { high: 0, mid: 0, low: 0.8, convective: 0 }, wind: 0 });
    const gale = at({ layers: { high: 0.8, mid: 0, low: 0.8, convective: 0 }, wind: 1 });
    expect(deckRate(calm, 250)).toBeGreaterThanOrEqual(4);
    expect(deckRate(gale, 250)).toBeGreaterThan(deckRate(calm, 250));
    expect(deckRate(gale, 250)).toBeLessThanOrEqual(30);
  });
});
