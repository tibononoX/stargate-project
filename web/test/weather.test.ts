import { ATMOSPHERE_PRESETS, deriveEnvironment, flashDistance, flashGrounds, lightningAt, skyClock, weatherAt, type Environment, type WeatherKind } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { skyLook } from '../src/lib/atmosphere.ts';
import { ASH, DUST, FOG, RAIN_FAR, RAIN_NEAR, SNOW_FAR, SNOW_NEAR, flashLook, tinted, weatherAir, weatherLayers, weatherLook } from '../src/lib/weather.ts';

const env: Environment = {
  ...deriveEnvironment(5, { front: 'green', mid: 'green', sky: 'blue' }),
  biome: 'forest',
  sky: 'atmosphere',
  atmosphere: { ...ATMOSPHERE_PRESETS.earth.atmosphere },
  star: { temperature: 5778, insolation: 1 },
  day: { minutes: 24, offset: 0, latitude: 20 },
};
const noon = (12 / 24) * 24 * 60_000;
const midnight = 0;
const ground = { r: 90, g: 120, b: 60 };
const at = (kind: WeatherKind, time = noon) => {
  const w = weatherAt(env, 1, time, kind);
  const look = weatherLook(skyLook(weatherAir(env, w), skyClock(env, 1, time)), w);
  return { w, look, layers: weatherLayers(w, look, ground) };
};
const lum = (css: string) => (css.match(/[\d.]+/g) ?? []).slice(0, 3).map(Number).reduce((a, b) => a + b, 0);

describe('how the weather looks', () => {
  it('draws nothing on a clear day', () => {
    const { layers } = at('clear');
    expect(layers.far).toHaveLength(0);
    expect(layers.near).toHaveLength(0);
    expect(layers.fog.far).toBe(0);
  });

  it('thickens the fog with distance', () => {
    const { fog } = at('fog').layers;
    expect(fog.far).toBeGreaterThan(fog.mid);
    expect(fog.mid).toBeGreaterThan(fog.near);
    expect(fog.near).toBeGreaterThan(0);
  });

  it('clouds the sky and darkens storms', () => {
    expect(weatherAir(env, at('cloudy').w).atmosphere.clouds).toBeGreaterThan(env.atmosphere.clouds);
    expect(weatherAir(env, at('clear').w).atmosphere.clouds).toBeLessThan(env.atmosphere.clouds);
    const storm = at('storm').look.light;
    const clear = at('clear').look.light;
    expect(storm.r + storm.g + storm.b).toBeLessThan(0.75 * (clear.r + clear.g + clear.b));
  });

  it('lights the rain by the sky: pale by day, dark at night; amber when it is methane', () => {
    const day = at('rain').layers.near[0]!;
    const night = at('rain', midnight).layers.near[0]!;
    expect(lum(night.color)).toBeLessThan(lum(day.color) * 0.5);
    const titan = weatherLayers({ ...at('rain').w, liquid: 'methane' }, at('rain').look, ground).near[0]!;
    const [r, , b] = (titan.color.match(/[\d.]+/g) ?? []).map(Number);
    expect(r!).toBeGreaterThan(b! + 40);
  });

  it('slants the rain with the wind, blows the snow sideways in a blizzard, and moves by whole tiles', () => {
    expect(Math.abs(at('storm').layers.near[0]!.angle)).toBeGreaterThan(Math.abs(at('rain').layers.near[0]!.angle));
    expect(Math.abs(at('blizzard').layers.near[0]!.angle)).toBeGreaterThan(Math.abs(at('snow').layers.near[0]!.angle) + 10);
    for (const kind of ['rain', 'storm', 'snow', 'blizzard', 'dust', 'ash'] as const) {
      for (const layer of [...at(kind).layers.far, ...at(kind).layers.near]) {
        expect(layer.move[0] % layer.size[0], kind).toBe(0);
        expect(layer.move[1] % layer.size[1], kind).toBe(0);
      }
    }
  });

  it('paints a white tile in a layer colour, rounded so the light makes few new images', () => {
    for (const t of [RAIN_FAR, RAIN_NEAR, SNOW_FAR, SNOW_NEAR, ASH, DUST, FOG]) {
      expect(t).toContain('%23fff');
      const red = tinted(t, 'rgba(201, 100, 3, 1.000)');
      expect(red).not.toContain('%23fff"');
      expect(decodeURIComponent(red)).toContain('#c86404');
    }
    expect(tinted(RAIN_FAR, 'rgb(201, 100, 3)')).toBe(tinted(RAIN_FAR, 'rgb(200, 101, 4)'));
    expect(tinted(RAIN_FAR, 'rgb(255, 255, 255)')).toContain('%23ffffff');
    expect(tinted(RAIN_FAR, 'transparent')).toBe(RAIN_FAR);
  });

  it('builds its tiles as SVG images with no broken numbers', () => {
    for (const t of [RAIN_FAR, RAIN_NEAR, SNOW_FAR, SNOW_NEAR, ASH, DUST, FOG]) {
      expect(t.startsWith('url("data:image/svg+xml,')).toBe(true);
      expect(decodeURIComponent(t)).not.toMatch(/NaN|undefined/);
    }
  });
});

describe("what falls, by the planet's gravity", () => {
  it('falls slower on a light world and faster on a heavy one, within limits; dust is blown, not fallen', () => {
    const rain = at('rain');
    const w = { ...rain.w, snow: 0.6, dust: 0.5, ash: 0.4 };
    const look = rain.look;
    const earth = weatherLayers(w, look, ground);
    const light = weatherLayers(w, look, ground, 0.38);
    const heavy = weatherLayers(w, look, ground, 2.5);
    for (const [i, layer] of earth.near.entries()) {
      if (layer.tile === DUST) {
        expect(light.near[i]!.duration).toBe(layer.duration);
        continue;
      }
      expect(light.near[i]!.duration).toBeCloseTo(layer.duration / Math.sqrt(0.38), 6);
      expect(heavy.near[i]!.duration).toBeCloseTo(layer.duration / Math.sqrt(2.5), 6);
    }
    expect(weatherLayers(w, look, ground, 0.05).near[0]!.duration).toBeCloseTo(earth.near[0]!.duration / 0.55, 6);
  });
});

describe('a lightning flash, seen as it is heard', () => {
  const view = { width: 1920, horizon: 470, k: 1 };
  const at = (distance: number, ground: boolean, rain = 0.5) => flashLook({ brightness: 1, x: 0.5, distance, ground }, view, 1.2, rain);

  it('lights the sky less the farther it is, a far one low over where it is', () => {
    expect(at(1, true).sky).toBeGreaterThan(at(8, true).sky);
    expect(at(8, true).sky).toBeGreaterThan(at(20, true).sky);
    expect(at(1, true).glow).toBeNull();
    const far = at(20, false).glow!;
    expect(far.x).toBe(960);
    expect(far.y).toBeGreaterThan(view.horizon * 0.6);
    expect(far.y).toBeLessThanOrEqual(view.horizon);
  });

  it('draws a bolt for a ground strike only: across the sky near, short, thin and faint far off, none beyond the rain', () => {
    expect(at(1, false).bolt).toBeNull();
    const near = at(1, true).bolt!;
    const far = at(9, true).bolt!;
    expect(near.top).toBeCloseTo(view.horizon * 0.05, 6);
    expect(near.scale).toBeCloseTo(1, 6);
    expect(far.top).toBeGreaterThan(view.horizon * 0.6);
    expect(far.scale).toBeLessThan(0.4);
    expect(far.width).toBeLessThan(near.width);
    expect(far.opacity).toBeLessThan(near.opacity);
    expect(at(14, true, 0).bolt).not.toBeNull();
    expect(at(14, true, 1).bolt).toBeNull();
  });

  it('agrees with the thunder: the same distance and ground strike for the same flash', () => {
    const env = deriveEnvironment(7);
    for (let t = 0; t < 120_000; t += 50) {
      const f = lightningAt(env, 7, 1.8e12 + t, 0.8);
      if (f.brightness <= 0) continue;
      expect(f.distance).toBe(flashDistance(7, f.id, 0.8));
      expect(f.ground).toBe(flashGrounds(7, f.id, 0.8));
      expect(flashLook(f, view, 1.2, 0).bolt !== null).toBe(f.ground && f.distance < 16);
    }
  });
});
