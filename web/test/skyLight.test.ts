// The sky's light on the land (docs/real-sky-plan/05, phase 1; src/tuner/camera/skyLight.ts): from the world's own air, blue under the Earth's, reddish
// under Mars's by day, the twilight's once the star has set, none without air; and its table made on the graphics card as its twin has it.
import { ATMOSPHERE_PRESETS, seededPlanet, type Environment } from '@stargate/shared';
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { airLayers, sunLeft } from '../src/tuner/camera/air.ts';
import { manyTable, SKY_LIGHT, SKY_LIGHT_FS, SKY_LIGHT_GLSL, skyLightAt, skyLightHigh, skyLightSun } from '../src/tuner/camera/skyLight.ts';

const world = (preset: keyof typeof ATMOSPHERE_PRESETS, more: Partial<Environment['atmosphere']> = {}): Environment => ({
  ...seededPlanet(1),
  atmosphere: { ...ATMOSPHERE_PRESETS[preset].atmosphere, ...more },
});
const Y = (c: readonly number[]) => 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!;
const earth = airLayers(world('earth'), 8000, 6_371_000);
const earthMany = manyTable(earth);
const source = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');

describe("the sky's light on the land", () => {
  it("is some 10 to 20 % of the light on level ground under the Earth's clear sky with the sun high (Iqbal 1983), and blue", () => {
    const sun = Math.sin((60 * Math.PI) / 180);
    const sky = skyLightAt(earth, 0, sun, earthMany);
    const direct = sunLeft(earth, 0, sun).map((v) => v * sun);
    const share = Y(sky) / (Y(sky) + Y(direct));
    expect(share).toBeGreaterThan(0.07);
    expect(share).toBeLessThan(0.22);
    expect(sky[2]).toBeGreaterThan(sky[1]);
    expect(sky[1]).toBeGreaterThan(sky[0]);
  });

  it('is all the light left once the star has set, and fades through the twilight', () => {
    const noon = Y(skyLightAt(earth, 0, 0.9, earthMany));
    const set = Math.sin((-3 * Math.PI) / 180);
    expect(Y(sunLeft(earth, 0, set))).toBe(0);
    const dusk = Y(skyLightAt(earth, 0, set, earthMany));
    expect(dusk).toBeGreaterThan(1e-4 * noon);
    expect(dusk).toBeLessThan(0.1 * noon);
    const night = Y(skyLightAt(earth, 0, Math.sin((-20 * Math.PI) / 180), earthMany));
    expect(night).toBeLessThan(0.01 * dusk);
  });

  it("is reddish by day under Mars's dusty air, where the Earth's is blue", () => {
    const mars = airLayers(world('mars'), 11_100, 3_389_500);
    const sky = skyLightAt(mars, 0, 0.7, manyTable(mars));
    expect(Y(sky)).toBeGreaterThan(0);
    expect(sky[0]).toBeGreaterThan(sky[2]);
  });

  it('is none at all without air', () => {
    const none = airLayers(world('earth', { pressure: 0 }), 0, 3_000_000);
    const sky = skyLightAt(none, 0, 0.8, manyTable(none));
    for (const c of sky) expect(c).toBeLessThan(1e-9);
  });

  it('is less high up, where less of the air is over the place', () => {
    expect(Y(skyLightAt(earth, 4000 / 6_371_000, 0.8, earthMany))).toBeLessThan(Y(skyLightAt(earth, 0, 0.8, earthMany)));
  });
});

describe('its table on the graphics card', () => {
  it('is read where it is written: the star’s height and the height laid as the air’s own table has them', () => {
    expect(skyLightSun(0)).toBe(-1);
    expect(skyLightSun(SKY_LIGHT.sun - 1)).toBe(1);
    expect(skyLightHigh(SKY_LIGHT.high - 1, earth.top)).toBeCloseTo(earth.top, 12);
    const fs = SKY_LIGHT_FS('');
    expect(fs).toContain('float mu = sign(u) * u * u;');
    expect(fs).toContain('float high = max(1e-7, at.y * at.y * u_airs.z);');
    expect(SKY_LIGHT_GLSL).toContain('vec2 at = vec2(0.5 + 0.5 * sign(sun) * sqrt(min(1.0, abs(sun))), sqrt(clamp(high / u_airs.z, 0.0, 1.0)));');
    // (Each way's light along it to the air's top, the ways spread as their cosine, each as much: pi over their count.)
    expect(fs).toContain(`airLight(from, d, 0.0, end, ${SKY_LIGHT.steps}, 1.7, through, light);`);
    expect(fs).toContain(`o = vec4(sum * 3.1415927 / ${SKY_LIGHT.ways * SKY_LIGHT.ways}.0, 1.0);`);
  });

  it('is made once an air, after the light scattered many times, with the star as 1, no moon and no glow of its own', () => {
    const sky = source('glSky360.ts');
    const made = sky.indexOf('// The sky\'s light on the land, once for each air');
    expect(made).toBeGreaterThan(sky.indexOf('// The light scattered many times, once for each air'));
    const pass = sky.slice(made, made + 1400);
    for (const set of ['gl.uniform3f(u.u_sunAt, 0, 1, 0)', 'gl.uniform3f(u.u_star, 1, 1, 1)', 'gl.uniform4f(u.u_moonLight, 0, 0, 0, 0)', 'gl.uniform3f(u.u_airglow, 0, 0, 0)', 'gl.uniform1f(u.u_manyOn, 1)'])
      expect(pass).toContain(set);
    expect(pass).toContain('table.of = air.globe.air;');
  });
});
