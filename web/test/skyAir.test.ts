// The real sky's air (docs/REAL_SKY_PLAN.md phase 4; src/tuner/camera/air.ts): its layers where they are on Earth, its ozone, its haze of the colour of what
// makes it, its own glow's layer, and none of it without air.
import { ATMOSPHERE_PRESETS, seededPlanet, type Environment } from '@stargate/shared';
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { skyExposure } from '../src/lib/atmosphere.ts';
import { airLayers, densities, EMPTY_AIR_HEIGHT, sunLeft, sunOnLand } from '../src/tuner/camera/air.ts';

const R = 6_371_000;
const H = 8000;
const world = (preset: keyof typeof ATMOSPHERE_PRESETS, more: Partial<Environment['atmosphere']> = {}): Environment => ({
  ...seededPlanet(1),
  atmosphere: { ...ATMOSPHERE_PRESETS[preset].atmosphere, ...more },
});
/** Straight up from the ground, what one of its parts takes of green light (its optical depth). */
const column = (a: ReturnType<typeof airLayers>, part: (d: [number, number, number, number]) => number) => {
  const steps = 4000;
  let sum = 0;
  for (let i = 0; i < steps; i++) sum += part(densities(a, ((i + 0.5) / steps) * a.top)) * (a.top / steps);
  return sum;
};

describe('the real sky’s air', () => {
  it('has Earth’s layers where they are: its dust low, its ozone at 25 km, its glow at 95 km, all under its top', () => {
    const a = airLayers(world('earth'), H, R);
    expect(a.gas * R).toBeCloseTo(H, 3);
    expect(a.dust * R).toBeCloseTo(1500, 3);
    expect(a.ozone[0] * R).toBeCloseTo(25_000, 3);
    expect(a.glow[0] * R).toBeCloseTo(95_000, 3);
    expect(a.top).toBeGreaterThanOrEqual(a.glow[0] + 2 * a.glow[1]);
    expect(a.top).toBeGreaterThanOrEqual(12 * a.gas);
    // (Its ozone a tent: all of it at its middle, none at the ground nor past its edges.)
    expect(densities(a, a.ozone[0])[3]).toBeCloseTo(1, 9);
    expect(densities(a, 0)[3]).toBe(0);
    expect(densities(a, a.ozone[0] + a.ozone[1] * 1.01)[3]).toBe(0);
  });

  it('has as much ozone overhead as Earth, taking green and orange more than blue (the blue of the twilight overhead)', () => {
    const a = airLayers(world('earth'), H, R);
    // (Earth's ozone takes some 0.03 of green light straight up: the Chappuis band.)
    const green = column(a, (d) => a.ozoneTakes[1] * d[3]);
    expect(green).toBeGreaterThan(0.02);
    expect(green).toBeLessThan(0.04);
    expect(a.ozoneTakes[1]).toBeGreaterThan(a.ozoneTakes[0]);
    expect(a.ozoneTakes[0]).toBeGreaterThan(a.ozoneTakes[2]);
    // (And the gas alone takes some 0.1 of green light straight up: Rayleigh's.)
    const gas = column(a, (d) => a.gasScatters[1] * d[0]);
    expect(gas).toBeGreaterThan(0.07);
    expect(gas).toBeLessThan(0.14);
  });

  it('lifts a dusty world’s dust as high as its gas, and a thick haze higher than a thin one', () => {
    // (Mars's: some 11 km, as its gas's.)
    expect(airLayers(world('mars'), 11_000, 3_390_000).dust * 3_390_000).toBeGreaterThan(8000);
    const [thin, thick] = [0.1, 0.9].map((haze) => airLayers(world('earth', { haze }), H, R).haze);
    expect(thick!).toBeGreaterThan(thin! * 2);
  });

  it('has a pale haze of droplets without methane, and Titan’s orange one under it', () => {
    const albedo = (a: ReturnType<typeof airLayers>) => a.hazeScatters.map((s, c) => s / a.hazeTakes[c]!);
    const [pale, orange] = [airLayers(world('earth', { haze: 0.3 }), H, R), airLayers(world('titan'), 20_000, 2_575_000)].map(albedo);
    expect(Math.min(...pale!)).toBeGreaterThan(0.9);
    expect(orange![2]).toBeLessThan(0.5);
    expect(orange![0]).toBeGreaterThan(orange![2]! * 2);
  });

  it('lets the sun’s light through unchanged without air', () => {
    const a = airLayers(world('airless'), H, R);
    expect(a.gasScatters).toEqual([0, 0, 0]);
    expect(sunLeft(a, 0, 0.01)).toEqual([1, 1, 1]);
  });

  it("sets the sun at the land's own horizon on a world without water, at its sea's on one that has some", () => {
    // (A moon of 1,820 km, its ground all some 12 km over its lowest: its sun 6 degrees under, night there.)
    const [a, high, sun] = [airLayers(world('airless'), 0, 1_820_000), 12_000 / 1_820_000, Math.sin((-6 * Math.PI) / 180)];
    expect(sunLeft(a, high, sun)).toEqual([1, 1, 1]);
    expect(sunOnLand(a, high, sun, true)).toEqual([0, 0, 0]);
    expect(sunOnLand(a, high, 0.02, true)).toEqual([1, 1, 1]);
    expect(sunOnLand(a, high, sun, false)).toEqual(sunLeft(a, high, sun));
    // (The card's the same: its sun's width, air.ts sunPath's.)
    expect(readFileSync(new URL('../src/tuner/camera/globeGlsl.ts', import.meta.url), 'utf8')).toContain('return kit_.x > 0.5 ? left * clamp(sun / 0.0094 + 0.5, 0.0, 1.0) : left;');
  });

  it('stays finite with no scale height, as an airless world has (P3W-451, world 126: NaN had blacked out the whole view, 2026-12-13)', () => {
    const a = airLayers(world('airless'), 0, R);
    for (const [k, v] of Object.entries(a)) for (const n of [v].flat()) expect(Number.isFinite(n), k).toBe(true);
    expect(a.gas).toBe(EMPTY_AIR_HEIGHT / R);
    expect([...a.gasTakes, ...a.ozoneTakes, ...a.hazeTakes, ...a.dustTakes]).toEqual(Array(12).fill(0));
    expect(densities(a, 0).every(Number.isFinite)).toBe(true);
    expect(sunLeft(a, 0, 0.3)).toEqual([1, 1, 1]);
  });
});

describe("an airless world's eye in Play in 3D", () => {
  it('opens as for the same sunlit ground under Earth’s air, not all the way as the 2D’s curve does with no sky to read', () => {
    const world = readFileSync(new URL('../src/tuner/camera/world.ts', import.meta.url), 'utf8');
    expect(world).toContain('ENV.atmosphere.pressure > 0 ? skyExposure(ENV) : skyExposure({ ...ENV, atmosphere: EARTH_AIR })');
    expect(world).toContain('exposure: EXPOSED * EYE,');
    const airless = seededPlanet(1700000141);
    expect(airless.atmosphere.pressure).toBe(0);
    const earthAir = { pressure: 1, gases: { n2: 0.78, o2: 0.209, ar: 0.0093, co2: 0.0004, ch4: 0, h2o: 0.01, so2: 0 }, dust: 0.05, haze: 0, clouds: 0 };
    expect(skyExposure({ ...airless, atmosphere: earthAir })).toBeLessThan(skyExposure(airless) / 50);
  });
});

describe("an airless world's far land from high up", () => {
  it('has no twilight: lit by its star through its air, none at all, its daylight gone as the sun’s disc sets (a blue band had lit past its terminator)', () => {
    // (Its light the near land's, globeGlsl.ts starLitAt: the star's as sunThrough leaves it, the sky's from its table, none without air:
    // test/skyLight.test.ts. The 2D's rows with their twilight, and the airless one's half a disc, gone: docs/real-sky-plan/05 phase 3.)
    const world = readFileSync(new URL('../src/tuner/camera/world.ts', import.meta.url), 'utf8');
    expect(world).not.toContain('TWILIGHT');
    const globe = readFileSync(new URL('../src/tuner/camera/globeGlsl.ts', import.meta.url), 'utf8');
    expect(globe).toContain('  starLitAt(d, high, direct, ambient, from);');
  });
});
