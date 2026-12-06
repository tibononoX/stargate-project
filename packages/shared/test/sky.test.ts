// The gate's world's sky of its system (sky.ts).
import { describe, expect, it } from 'vitest';
import { neighbourLook, seededPlanet, seededStars, skyClock, starSystem, systemSky } from '../src/index.js';

const SEEDS = Array.from({ length: 3000 }, (_, i) => i * 7919 + 13);
const find = (test: (seed: number) => boolean) => SEEDS.find(test)!;
const NOW = 1_800_000_000_000;
const skyOf = (seed: number, now = NOW) => {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  return { env, system, sky: systemSky(system, env, seed, now) };
};
const RAD = Math.PI / 180;
/** The angle between two sky bodies (degrees), from their altitude and their parts across and ahead. */
const apart = (a: { altitude: number; across: number; ahead: number }, b: { altitude: number; across: number; ahead: number }) => {
  const v = (o: typeof a) => [o.across, Math.sin(o.altitude * RAD), o.ahead];
  const [x, y] = [v(a), v(b)];
  return Math.acos(Math.min(1, x[0]! * y[0]! + x[1]! * y[1]! + x[2]! * y[2]!)) / RAD;
};

describe("the sky's sun", () => {
  it('looks as big as it is over its distance: a Sun-like star about the Sun, a red dwarf bigger, a white dwarf smaller, a pulsar a point', () => {
    const size = (test: (kind: string, spectral: string) => boolean) => skyOf(find((s) => { const host = seededStars(s).stars[0]!; return test(host.kind, host.spectral) && seededStars(s).layout === 'single'; })).sky.sunSize;
    expect(size((k, c) => k === 'main' && c === 'G')).toBeGreaterThan(0.6);
    expect(size((k, c) => k === 'main' && c === 'G')).toBeLessThan(1.6);
    expect(size((k, c) => k === 'main' && c === 'M')).toBeGreaterThan(size((k, c) => k === 'main' && c === 'G'));
    expect(size((k) => k === 'white dwarf')).toBeLessThan(0.6);
    expect(size((k) => k === 'pulsar')).toBe(0);
  });
});

describe('the rest of the system in the sky', () => {
  it("shows a close pair's second sun near the first, never farther than their separation over the planet's distance", () => {
    const seed = find((s) => seededStars(s).layout === 'close pair');
    for (let t = 0; t < 20; t++) {
      const { env, system, sky } = skyOf(seed, NOW + t * 3_600_000);
      const second = sky.others.find((o) => o.role === 'sun')!;
      expect(second).toBeDefined();
      const main = skyClock(env, seed, NOW + t * 3_600_000).sun;
      const max = (system.separation / system.orbit.distance) / RAD;
      expect(apart(main, second)).toBeLessThanOrEqual(max * 1.05 + 0.5);
    }
  });

  it("passes a close pair's second sun in front of the first on half its round, behind it on the other half", () => {
    const seed = find((s) => seededStars(s).layout === 'close pair');
    let front = 0;
    const hours = 400;
    for (let t = 0; t < hours; t++) front += skyOf(seed, NOW + t * 3_600_000).sky.others.find((o) => o.role === 'sun')!.front ? 1 : 0;
    expect(front / hours).toBeGreaterThan(0.3);
    expect(front / hours).toBeLessThan(0.7);
    const wide = skyOf(find((s) => seededStars(s).layout === 'wide pair'));
    expect(wide.sky.others.find((o) => o.role === 'companion')!.front).toBeUndefined();
  });

  it('puts a wide pair\'s companion among the stars, a single star with none', () => {
    const wide = skyOf(find((s) => seededStars(s).layout === 'wide pair'));
    expect(wide.sky.others.filter((o) => o.role === 'companion')).toHaveLength(1);
    const single = skyOf(find((s) => seededStars(s).layout === 'single'));
    expect(single.sky.others.some((o) => o.role !== 'planet')).toBe(false);
  });

  it('keeps the inner planets near the sun and gives the planets believable brightness', () => {
    let checked = 0;
    for (const seed of SEEDS.slice(0, 200)) {
      const { env, system, sky } = skyOf(seed);
      const sun = skyClock(env, seed, NOW).sun;
      for (const o of sky.others.filter((x) => x.role === 'planet')) {
        const p = system.planets.find((q) => q.id === o.id)!;
        // Fainter than its sun by far (a neighbour in a tight system can outshine Earth's full Moon: its size shows).
        expect(o.flux).toBeLessThan(0.1 * env.star.insolation);
        expect(Number.isFinite(o.size)).toBe(true);
        if (p.distance < system.orbit.distance) {
          // An inner planet's elongation is at most asin(its distance over ours), its tilt aside.
          expect(apart(sun, o)).toBeLessThanOrEqual(Math.asin(p.distance / system.orbit.distance) / RAD + 4);
          checked++;
        }
      }
      expect(sky.others.filter((x) => x.role === 'planet')).toHaveLength(system.planets.length - 1);
    }
    expect(checked).toBeGreaterThan(50);
  });

  it('is the same for the same moment', () => {
    expect(skyOf(42).sky).toEqual(skyOf(42).sky);
  });
});

describe("the neighbours' looks (neighbourLook)", () => {
  it('gives small worlds no air, giants their own, temperate big worlds often an Earth\'s, and varies by seed', () => {
    expect(neighbourLook({ kind: 'dwarf', radius: 0.2, insolation: 1 }, 5, 0).air).toBe('none');
    expect(neighbourLook({ kind: 'rocky', radius: 0.3, insolation: 1 }, 5, 0).air).toBe('none');
    expect(neighbourLook({ kind: 'gas giant', radius: 10, insolation: 0.05 }, 5, 1).air).toBe('giant');
    expect(neighbourLook({ kind: 'ice giant', radius: 4, insolation: 0.01 }, 5, 1).air).toBe('ice giant');
    const temperate = SEEDS.slice(0, 300).map((s) => neighbourLook({ kind: 'rocky', radius: 1, insolation: 1 }, s, 2).air);
    expect(temperate.filter((a) => a === 'earthlike').length).toBeGreaterThan(100);
    expect(new Set(temperate).size).toBeGreaterThan(2);
    const hot = SEEDS.slice(0, 300).map((s) => neighbourLook({ kind: 'rocky', radius: 1, insolation: 3 }, s, 2).air);
    expect(hot.every((a) => a === 'thick' || a === 'none')).toBe(true);
    expect(neighbourLook({ kind: 'rocky', radius: 1, insolation: 1 }, 77, 3)).toEqual(neighbourLook({ kind: 'rocky', radius: 1, insolation: 1 }, 77, 3));
  });

  it('puts each planet in the sky with its phase, air and colour', () => {
    const { sky } = skyOf(42);
    for (const o of sky.others.filter((x) => x.role === 'planet')) {
      expect(o.lit).toBeGreaterThanOrEqual(0);
      expect(o.lit).toBeLessThanOrEqual(1);
      expect(o.air).toBeDefined();
      expect(o.color).toBeDefined();
    }
  });
});
