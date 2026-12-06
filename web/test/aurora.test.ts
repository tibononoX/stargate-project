import { ATMOSPHERE_PRESETS, deriveEnvironment, planetBody, starSystem, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { PLANET_RADIUS, auroraActivity, auroraColors, auroraCurtains, auroraDance, auroraDistance, auroraGlow, auroraLightColor, auroraOval, sightHeight } from '../src/lib/aurora.ts';
import { skyLook } from '../src/lib/atmosphere.ts';
import { skyClock } from '@stargate/shared';
import { sunsetOn } from '../src/lib/glDecks.ts';
import { parseColor } from '../src/lib/glPath.ts';

const base: Environment = { ...deriveEnvironment(5, { front: 'green', mid: 'green', sky: 'blue' }), biome: 'ice', atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere };
const HOUR = 3_600_000;

describe('the aurora', () => {
  it("glows in its air's colours: green low and red high in oxygen, blue-violet in nitrogen, orange-red in carbon dioxide", () => {
    const earth = auroraColors(base);
    const [r, g] = parseColor(earth.main);
    expect(g).toBeGreaterThan(r);
    const [tr, tg] = parseColor(earth.top);
    expect(tr).toBeGreaterThan(tg);
    // On a gas giant's moon, pinker: the hydrogen its giant rains on it glows too.
    const red = (css: string) => Number(/\d+/.exec(css)![0]);
    expect(red(auroraColors(base, true).main)).toBeGreaterThan(red(earth.main) + 30);
    const nitrogen = auroraColors({ ...base, atmosphere: { ...base.atmosphere, gases: { ...base.atmosphere.gases, n2: 0.98, o2: 0.001 } } });
    const [, ng, nb] = parseColor(nitrogen.main);
    expect(nb).toBeGreaterThan(ng);
    const venus = auroraColors({ ...base, atmosphere: ATMOSPHERE_PRESETS.venus.atmosphere });
    const [vr, , vb] = parseColor(venus.main);
    expect(vr).toBeGreaterThan(vb);
  });

  it("follows its star's space weather: quiet most of the time, storms now and then, the same for everyone; more on a giant moon", () => {
    const NOW = 1_800_000_000_000;
    const sunlike: Environment = { ...base, star: { temperature: 5778, insolation: 1 } };
    const samples = (env: Environment, seed: number) => {
      const system = starSystem(env, seed);
      return Array.from({ length: 2000 }, (_, i) => auroraActivity(system, seed, NOW + i * 0.5 * HOUR));
    };
    const share = (list: number[], above: number) => list.filter((v) => v > above).length / list.length;
    const quiet = samples(sunlike, 42);
    expect(share(quiet, 0.45)).toBeLessThan(0.2);
    expect(Math.min(...quiet)).toBeGreaterThan(0.1);
    expect(Math.max(...quiet)).toBeLessThanOrEqual(1);
    // A gas giant's moon: its giant's magnetosphere storms more (on the average of many worlds).
    const moons: number[] = [];
    const alone: number[] = [];
    for (let seed = 1; seed <= 60 && (moons.length < 6 || alone.length < 6); seed++) {
      const list = starSystem(sunlike, seed).giant ? moons : alone;
      if (list.length < 6) list.push(share(samples(sunlike, seed), 0.45));
    }
    const mean = (list: number[]) => list.reduce((a, b) => a + b, 0) / list.length;
    expect(moons.length).toBe(6);
    expect(mean(moons)).toBeGreaterThan(mean(alone));
    const system = starSystem(sunlike, 42);
    expect(auroraActivity(system, 42, NOW + 5 * HOUR)).toBe(auroraActivity(system, 42, NOW + 5 * HOUR));
    // Smooth: no jump from one second to the next.
    for (let t = 0; t < 24 * HOUR; t += 60_000) expect(Math.abs(auroraActivity(system, 42, NOW + t + 1000) - auroraActivity(system, 42, NOW + t))).toBeLessThan(0.01);
  });

  it("hangs as far off as the gate is from the auroral oval: under it, over the gate; far off lower down; nearer in a storm", () => {
    // Under the oval (about 64° to 74°): its first curtains behind or over the gate.
    expect(auroraOval(0, 67)!.near).toBeLessThanOrEqual(0);
    expect(auroraOval(0, 67)!.near + auroraOval(0, 67)!.width).toBeGreaterThan(0);
    expect(auroraOval(0, -67)).toEqual(auroraOval(0, 67));
    // Further towards the equator: far off; a storm brings it nearer, over the gate at 55°, its tops taller.
    expect(auroraOval(0.2, 50)!.near).toBeGreaterThan(1000);
    expect(auroraOval(1, 50)!.near).toBeLessThan(auroraOval(0.2, 50)!.near / 2);
    expect(auroraOval(1, 55)!.near).toBeLessThanOrEqual(0);
    expect(auroraOval(1, 55)!.top).toBeGreaterThan(auroraOval(0, 55)!.top + 200);
    // Beyond the oval, towards the pole: off again.
    expect(auroraOval(0, 85)!.near).toBeGreaterThan(1000);
    expect(auroraDistance(0.3, 50)).toBe(auroraOval(0.3, 50)!.near);
    expect(auroraDistance(0.3, 50, false, { oval: null, radiusKm: 6371 })).toBe(Infinity);
    // A giant's moon: anywhere, by its strength alone.
    expect(auroraOval(0.2, 5, true)).toEqual(auroraOval(0.2, 60, true));
    expect(auroraOval(1, 5, true)!.near).toBeLessThan(auroraOval(0.2, 5, true)!.near);
  });

  it('cannot be seen far from the oval: its tops sink behind the curve, even in a storm', () => {
    // How far off a curtain's top can show over the horizon (the planet's curve).
    const seen = (top: number) => Math.sqrt(2 * PLANET_RADIUS * top);
    for (const lat of [0, 15, 25]) {
      const storm = auroraOval(1, lat)!;
      expect(storm.near, `storm at ${lat}°`).toBeGreaterThan(seen(storm.top));
    }
    // A great storm reaches mid-latitudes (Earth's do: red glows seen from 30 to 40°); a quiet night does not.
    expect(auroraOval(1, 40)!.near).toBeLessThan(seen(auroraOval(1, 40)!.top));
    expect(auroraOval(0.2, 40)!.near).toBeGreaterThan(seen(auroraOval(0.2, 40)!.top));
  });

  it("is the planet's own: none without a field, its oval by the body's, a degree of latitude by its size", () => {
    expect(auroraOval(0.5, 67, false, { oval: null, radiusKm: 6371 })).toBeNull();
    const earthLike = { oval: { equatorward: 64, poleward: 74 }, radiusKm: 6371 };
    expect(auroraOval(0.4, 50, false, earthLike)).toEqual(auroraOval(0.4, 50));
    // A weaker field: the oval nearer the equator, so nearer a gate at 50°.
    const weak = { oval: { equatorward: 55, poleward: 66 }, radiusKm: 6371 };
    expect(auroraOval(0.4, 50, false, weak)!.near).toBeLessThan(auroraOval(0.4, 50)!.near);
    // A small world: the same oval, fewer km away, on a tighter curve.
    const small = auroraOval(0.4, 50, false, { ...earthLike, radiusKm: 3200 })!;
    expect(small.near).toBeCloseTo(auroraOval(0.4, 50)!.near * (3200 / 6371), 6);
    expect(small.planet).toBe(3200);
    // The scene's: the model's body.
    const env: Environment = { ...base, star: { temperature: 5778, insolation: 1 } };
    for (let seed = 1; seed <= 20; seed++) {
      const body = planetBody(env, seed);
      expect(auroraOval(0.3, 60, false, body) === null).toBe(body.oval === null);
    }
  });

  it('hangs its curtains round the gate under the oval, from its near edge outside it, within the band', () => {
    const under = auroraOval(1, 67)!;
    const inside = auroraCurtains(under);
    expect(inside.some((d) => Math.abs(d) < 100)).toBe(true);
    expect(inside.some((d) => d < -100)).toBe(true);
    expect(inside.some((d) => d > 100)).toBe(true);
    const far = auroraOval(0.2, 50)!;
    const outside = auroraCurtains(far);
    expect(outside[0]).toBe(far.near);
    for (const list of [inside, outside]) {
      expect(list.length).toBeGreaterThan(1);
      expect(list.length).toBeLessThanOrEqual(5);
    }
    for (const d of outside) expect(d).toBeLessThanOrEqual(far.near + far.width);
  });

  it('breaks up now and then in an active display, brightening within seconds and calming over a minute or two', () => {
    const NOW = 1_800_000_000_000;
    const over = (activity: number) => Array.from({ length: 6 * 3600 }, (_, i) => auroraDance(7, NOW + i * 1000, activity));
    expect(over(0.2).every((v) => v === 0)).toBe(true);
    const storm = over(0.95);
    const dancing = storm.filter((v) => v > 0.3).length / storm.length;
    expect(dancing).toBeGreaterThan(0.05);
    expect(dancing).toBeLessThan(0.6);
    expect(Math.max(...storm)).toBeLessThanOrEqual(1);
    // No jump from one second to the next but at a breakup's onset, which rises over a few seconds.
    for (let i = 1; i < storm.length; i++) expect(Math.abs(storm[i]! - storm[i - 1]!)).toBeLessThan(0.4);
    // Calming: a minute after its peak, lower.
    const peak = storm.indexOf(Math.max(...storm));
    expect(storm[Math.min(storm.length - 1, peak + 90)]!).toBeLessThan(storm[peak]!);
    expect(auroraDance(7, NOW + 5000, 0.9)).toBe(auroraDance(7, NOW + 5000, 0.9));
  });

  it("sinks behind the planet's curve far off: a quiet aurora 1,500 km away shows only its tops", () => {
    // The line of sight just over the horizon is about 177 km up 1,500 km away: under the curtains' feet (100 km)
    // it passes over them, so only what is higher than that shows.
    expect(sightHeight(0, 1500)).toBeGreaterThan(170);
    expect(sightHeight(0, 1500)).toBeLessThan(185);
    expect(sightHeight(10, 200)).toBeCloseTo(Math.tan(Math.PI / 18) * 200 + 200 ** 2 / (2 * PLANET_RADIUS), 6);
  });
});

describe("the aurora's light on the land", () => {
  it('lights it as a fraction of a full Moon: a storm overhead brightest, a quiet arc far off next to nothing', () => {
    const overhead = auroraGlow(auroraOval(0.95, 60)!, 0.95);
    expect(overhead).toBeGreaterThan(0.2);
    expect(overhead).toBeLessThan(0.4);
    expect(auroraGlow(auroraOval(0.95, 60)!, 0.95, 1)).toBeGreaterThan(overhead * 1.8);
    const quietFar = auroraGlow(auroraOval(0.2, 50)!, 0.2);
    expect(quietFar).toBeLessThan(overhead / 10);
    // Sunk behind the curve: none.
    expect(auroraGlow(auroraOval(0.2, 15)!, 0.2)).toBe(0);
  });

  it('tints the night land its colour, green for an oxygen air', () => {
    const env: Environment = { ...base, star: { temperature: 5778, insolation: 1 }, day: { minutes: 24, offset: 0, latitude: 65 } };
    const clock = skyClock(env, 1, 0);
    const night = { ...clock, sun: { ...clock.sun, altitude: -30 }, moons: [] };
    const color = auroraLightColor(auroraColors(env));
    expect(color.g).toBeGreaterThan(color.r);
    const dark = skyLook(env, night).light;
    const lit = skyLook(env, night, null, 0, { color, strength: 0.5 }).light;
    expect(lit.g - dark.g).toBeGreaterThan(5);
    expect(lit.g - dark.g).toBeGreaterThan(lit.r - dark.r);
    expect(lit.g - dark.g).toBeGreaterThan(lit.b - dark.b);
  });
});

describe('the sunset on the cloud decks', () => {
  it('colours them with the sun low, the higher ones longer after it has set', () => {
    expect(sunsetOn(1.2, 40)).toBe(0);
    expect(sunsetOn(1.2, 1)).toBeGreaterThan(0.8);
    // Two degrees under the horizon: the low deck is in the planet's shadow, the high one still lit.
    expect(sunsetOn(1.2, -2)).toBe(0);
    expect(sunsetOn(9, -2)).toBeGreaterThan(0.3);
  });

  it("keeps a small world's clouds in the sun longer after sunset (its shadow's edge drops faster)", () => {
    expect(sunsetOn(1.2, -2, 1500)).toBeGreaterThan(sunsetOn(1.2, -2));
    expect(sunsetOn(4, 1, 6371)).toBe(sunsetOn(4, 1));
  });
});
