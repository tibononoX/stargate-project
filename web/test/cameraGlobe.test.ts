// The free camera's planet at its real size (src/tuner/camera/globe.ts, air.ts, far.ts): the flat land laid on the sphere and back, flying round it and out, its land, its air.
import { describe, expect, it } from 'vitest';
import { TABLE, airLayers, airMassTable, sunLeft } from '../src/tuner/camera/air.ts';
import { FROM, TO, spanFor } from '../src/tuner/camera/far.ts';
import { HOME, MADE, RADIUS, carried, flatAt, flown, globeHeight, homeAt, mapHere, planet, spaceAt, wayTo, type V3 } from '../src/tuner/camera/globe.ts';
import { farHeight } from '../src/tuner/camera/land.ts';
import { GLOBE_GLSL } from '../src/tuner/camera/globeGlsl.ts';
import { BODY, ENV } from '../src/tuner/camera/planet.ts';

const close = (a: readonly number[], b: readonly number[], d = 1e-6) => a.forEach((v, i) => expect(v).toBeCloseTo(b[i]!, -Math.log10(d)));

describe('the free camera’s planet', () => {
  it('is as big as the world it is', () => {
    expect(RADIUS).toBe(BODY.radiusKm * 1000);
  });

  it('lays the flat land on it as far from the gate and the same way round, and takes it back', () => {
    for (const [x, z] of [[0, 0], [120, -40], [900_000, 300_000], [-2_500_000, 1_200_000], [0, 15_000_000]]) {
      const d = wayTo(x!, z!);
      expect(Math.hypot(...d)).toBeCloseTo(1, 12);
      const back = flatAt(d);
      expect(back.x).toBeCloseTo(x!, 3);
      expect(back.z).toBeCloseTo(z!, 3);
    }
    // (Near the gate it is the flat land itself.)
    close(wayTo(1000, 0), [1000 / RADIUS, 1, 0], 1e-6);
  });

  it('turns a way as little as takes one place to another', () => {
    const [a, b] = [wayTo(0, 0), wayTo(3_000_000, 1_000_000)];
    close(carried(a, a, b), b);
    const v: V3 = [0.3, -0.2, 0.9];
    expect(Math.hypot(...carried(v, a, b))).toBeCloseTo(Math.hypot(...v), 12);
  });

  it('lights its ground from afar in the axes its slopes are in: the sun in its sea where it is, anywhere on it', () => {
    // (Its slopes in the chart's axes carried to a place; the sun and the eye there by the same: the gate's carried there and the eye's own drift apart away from the gate,
    // and the sun in the sea was a star and a streak on the planet's other side, 2026-12-13.)
    const unit = (v: V3): V3 => {
      const l = Math.hypot(...v);
      return [v[0] / l, v[1] / l, v[2] / l];
    };
    const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    const up = unit([0.3, 0.8, -0.5]);
    const axes = [carried([1, 0, 0], [0, 1, 0], up), up, carried([0, 0, 1], [0, 1, 0], up)];
    const sun = unit([-0.7, 0.2, 0.68]);
    for (const at of [unit([0.1, -0.9, 0.4]), unit([-0.8, 0.1, -0.6]), unit([0.31, 0.79, -0.52])]) {
      const n: V3 = unit([0.2, 0.9, -0.3]);
      const [ex, ez] = [carried(axes[0]!, up, at), carried(axes[2]!, up, at)];
      const normal: V3 = [0, 1, 2].map((k) => n[0] * ex[k]! + n[1] * at[k]! + n[2] * ez[k]!) as unknown as V3;
      const there = carried(sun, at, up);
      const local: V3 = [dot(there, axes[0]!), dot(there, axes[1]!), dot(there, axes[2]!)];
      expect(dot(n, local)).toBeCloseTo(dot(normal, sun), 9);
    }
    expect(GLOBE_GLSL).toContain('vec3 sun = carried(u_sunAt, d, u_chart[1]) * u_chart;');
    expect(GLOBE_GLSL).toContain('look = carried(u_eyeTurn * look, d, u_chart[1]) * u_chart;');
    expect(GLOBE_GLSL).toContain('vec3 ex = carried(u_chart[0], u_chart[1], at);');
  });

  it('flies straight round it, as far as it is told, and out into space', () => {
    let f = { up: wayTo(0, 0), y: 1000, yaw: 0, pitch: 0 };
    for (let i = 0; i < 100; i++) f = flown(f, [0, 0, -10_000]);
    // (A thousand km ahead, at the same height: the eye looks along the ground all the way.)
    expect(Math.hypot(flatAt(f.up).x, flatAt(f.up).z)).toBeGreaterThan(990_000);
    expect(f.y).toBeGreaterThan(1000);
    expect(f.y).toBeLessThan(80_000);
    const out = flown(f, [0, 5_000_000, 0]);
    expect(out.y).toBeCloseTo(f.y + 5_000_000, 0);
  });

  // (The first to ask for the planet: a whole world made, some seconds when every test file runs at once.)
  it('shows its own drawing only from some way up, its land the planet’s everywhere, down to its sea', { timeout: 20_000 }, () => {
    expect(spaceAt(0)).toBe(0);
    expect(spaceAt(400)).toBe(0);
    expect(spaceAt(10_000)).toBe(1);
    expect(homeAt(0)).toBe(1);
    expect(homeAt(MADE)).toBe(1);
    expect(homeAt(HOME[1] + 1)).toBe(0);
    for (const [x, z] of [[0, 0], [3000, -9000], [150_000, 20_000]]) expect(globeHeight(x!, z!)).toBe(Math.max(planet().sea, farHeight(x!, z!)));
  });

  it('has the gate on land, over its sea, and both land and sea elsewhere', () => {
    const p = planet();
    expect(mapHere([0, 1, 0])[0]).toBeGreaterThan(30);
    expect(p.sea).toBeLessThan(0);
    // Its sea's level where the planet's own land is under it.
    const heights = Array.from({ length: 400 }, (_, i) => globeHeight(Math.cos(i) * (2e6 + 20_000 * i), Math.sin(i) * (2e6 + 20_000 * i)));
    expect(Math.min(...heights)).toBe(p.sea);
    expect(new Set(heights.map((h) => h > p.sea)).size).toBe(2);
  });

  it('has air that thins out with height, the sun’s light reddened low down and none in the planet’s shadow', () => {
    const air = airLayers(ENV, BODY.scaleHeight * 1000, RADIUS);
    expect(air.gas * RADIUS).toBeCloseTo(BODY.scaleHeight * 1000, 0);
    const [high, low, set] = [sunLeft(air, 0, 1), sunLeft(air, 0, 0.05), sunLeft(air, 0, -0.2)];
    expect(high[1]).toBeGreaterThan(0.7);
    expect(low[2] / low[0]).toBeLessThan(high[2] / high[0]);
    expect(set).toEqual([0, 0, 0]);
    // From high up, the sun still shows a little under the level.
    expect(sunLeft(air, air.top, -0.05)[1]).toBeGreaterThan(0.5);
    const table = airMassTable(air);
    expect(table.length).toBe(TABLE.sun * TABLE.high * 4);
    // (Its optical depth towards the sun, held by a half float; how much of the sun's disc shows, 0 to 1.)
    expect(table.every((v, i) => v >= 0 && v <= (i % 4 === 3 ? 1 : 6e4))).toBe(true);
  });

  it('makes its far land coarser in the middle and longer as one rises, and not again for each small change', () => {
    expect(spanFor(0)).toEqual([FROM, TO]);
    const high = spanFor(40_000);
    expect(high[0]).toBeGreaterThan(FROM);
    expect(high[1]).toBeGreaterThan(TO);
    expect(spanFor(42_000, high)).toBe(high);
  });
});
