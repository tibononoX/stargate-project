// Every world on an orbit that holds (system.ts `aroundBoth`, `aroundOne`; the owner's request, 2026-12-06: 3 % of seeds had
// a planet nearer its two suns than they were to each other). The limits are Holman & Wiegert's (1999), written again here.
import { describe, expect, it } from 'vitest';
import { aroundBoth, aroundOne, detached, seededPlanet, seededStars, starSystem, systemMotion, type Environment, type StarSystem } from '../src/index.js';

const both = (share: number) => {
  const m = Math.min(share, 1 - share);
  return 1.6 + 4.12 * m - 5.09 * m ** 2;
};
const one = (share: number) => 0.464 - 0.38 * share;
const SYSTEMS = Array.from({ length: 8000 }, (_, i) => i + 1).map((seed) => {
  const env = seededPlanet(seed);
  return { seed, env, system: starSystem(env, seed) };
});
const pairs = SYSTEMS.filter(({ system }) => system.layout === 'close pair' || system.layout === 'triple');

/** What breaks a system's orbits up, if anything. */
function trouble(system: StarSystem, env: Environment, seed: number): string | null {
  const [a, b] = system.stars;
  const far = systemMotion(system, env, seed).far;
  const near = system.layout === 'close pair' || system.layout === 'triple';
  if (near) {
    if (system.separation < detached(a!, b!) * 0.99) return 'its suns touch';
    const least = both(b!.mass / (a!.mass + b!.mass)) * system.separation;
    if (system.planets.some((p) => p.distance < least)) return `a planet within ${least} AU of its two suns`;
  }
  if (far) {
    const inner = near ? a!.mass + b!.mass : a!.mass;
    const most = one(far.star.mass / (inner + far.star.mass)) * far.distance;
    if (system.planets.some((p) => p.distance > most)) return `a planet past ${most} AU, its far star at ${far.distance}`;
  }
  return null;
}

describe('the orbits of every seed’s system', () => {
  it('hold: round both of a close pair, well within a far companion', () => {
    expect(pairs.length).toBeGreaterThan(1200);
    for (const { seed, env, system } of SYSTEMS) expect(trouble(system, env, seed), String(seed)).toBeNull();
  });

  it('keep the suns as far apart as drawn when they can be, and no two alike when not', () => {
    const moved = pairs.filter(({ seed, system }) => system.separation !== seededStars(seed).separation);
    expect(moved.length / pairs.length).toBeGreaterThan(0.2);
    expect(moved.length / pairs.length).toBeLessThan(0.6);
    for (const { seed, system } of moved) expect(system.separation).toBeLessThan(seededStars(seed).separation);
    // Spread out, not heaped at the limit.
    const ratios = moved.map(({ system }) => system.orbit.distance / system.separation).sort((x, y) => x - y);
    expect(ratios[Math.floor(ratios.length * 0.9)]! / ratios[Math.floor(ratios.length * 0.1)]!).toBeGreaterThan(2.5);
    expect(new Set(ratios.map((r) => r.toFixed(2))).size).toBeGreaterThan(ratios.length / 5);
  });

  it('hold when the stars are set by hand too', () => {
    for (const seed of [3, 11, 24, 33, 271, 5039]) {
      for (const layout of ['close pair', 'wide pair', 'triple'] as const) {
        for (const separation of [0.01, 0.5, 40, 5000]) {
          for (const temperature of [2400, 5800, 30_000]) {
            const env: Environment = { ...seededPlanet(seed), world: 'chosen', stars: { layout, stars: [{ kind: 'main', temperature }, { kind: 'main', temperature }, { kind: 'main' }], separation } };
            expect(trouble(starSystem(env, seed), env, seed), `${seed} ${layout} ${separation} ${temperature}`).toBeNull();
          }
        }
      }
    }
  });

  it('by the limits astronomers found', () => {
    expect(aroundBoth(0.5)).toBeCloseTo(2.39, 2);
    expect(aroundBoth(0.9)).toBeCloseTo(aroundBoth(0.1), 10);
    expect(aroundOne(0.5)).toBeCloseTo(0.274, 3);
  });
});
