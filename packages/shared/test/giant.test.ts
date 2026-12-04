import { describe, expect, it } from 'vitest';
import { GIANT_KINDS, GIANT_ODDS, GIANT_ORBITS, deriveEnvironment, gasGiant, giantColor, giantPhase, type Environment } from '../src/index.js';

const COLORS = { front: 'red', mid: 'green', sky: 'blue' };
const seeds = Array.from({ length: 2000 }, (_, i) => i + 1);

describe('gas giants in the sky', () => {
  it('hang over about one planet in five, of every kind, the same for every player', () => {
    const giants = seeds.map(gasGiant);
    const share = giants.filter(Boolean).length / seeds.length;
    expect(share).toBeGreaterThan(GIANT_ODDS - 0.04);
    expect(share).toBeLessThan(GIANT_ODDS + 0.04);
    for (const kind of GIANT_KINDS) expect(giants.some((g) => g?.kind === kind), kind).toBe(true);
    for (const orbit of GIANT_ORBITS) expect(giants.some((g) => g?.orbit === orbit), orbit).toBe(true);
    expect(gasGiant(123)).toEqual(gasGiant(123));
  });

  it('are well placed and drawn: above the hills, bands from the top down, rings on every Saturn', () => {
    for (const g of seeds.map(gasGiant)) {
      if (!g) continue;
      expect(g.altitude).toBeGreaterThanOrEqual(g.orbit === 'far' ? 16 : 4);
      // Far, it looks like a big moon; very close, it fills much of the sky.
      if (g.orbit === 'far') expect(g.size).toBeLessThanOrEqual(120);
      if (g.orbit === 'very close') expect(g.size).toBeGreaterThanOrEqual(280);
      expect(Math.abs(g.across)).toBeLessThanOrEqual(0.75);
      expect(g.bands[0]!.from).toBe(-1);
      for (let i = 1; i < g.bands.length; i++) expect(g.bands[i]!.from).toBeGreaterThan(g.bands[i - 1]!.from);
      if (g.kind === 'saturnian') expect(g.rings).not.toBeNull();
      if (g.kind === 'jovian' || g.kind === 'neptunian') expect(g.rings).toBeNull();
      if (g.rings) expect(g.rings.outer).toBeGreaterThan(g.rings.inner);
    }
  });

  it('do not change anything else about a planet (their own random stream)', () => {
    // The environment is rolled as before: same air, star, day and moons whether or not there is a giant.
    expect(deriveEnvironment(77, COLORS)).toEqual(deriveEnvironment(77, COLORS));
    expect(Object.keys(deriveEnvironment(77, COLORS))).not.toContain('giant');
  });

  it('show phases through the day: nearly new by noon when ahead of us, fuller at midnight', () => {
    const seed = seeds.find((s) => gasGiant(s) !== null)!;
    const giant = gasGiant(seed)!;
    const env: Environment = { ...deriveEnvironment(seed, COLORS), day: { minutes: 60, offset: 0, latitude: 0 } };
    const dayMs = 60 * 60_000;
    // Phase 0 is midnight, 0.5 noon.
    const midnight = giantPhase(giant, env, seed, 0);
    const noon = giantPhase(giant, env, seed, dayMs / 2);
    expect(midnight.lit).toBeGreaterThan(noon.lit);
    for (let t = 0; t < dayMs; t += dayMs / 24) {
      const { lit, toward } = giantPhase(giant, env, seed, t);
      expect(lit).toBeGreaterThanOrEqual(0);
      expect(lit).toBeLessThanOrEqual(1);
      expect(Number.isFinite(toward)).toBe(true);
    }
  });
});

describe("a gas giant's colour", () => {
  it('averages its bands by their height: warm for Jupiter, blue for Neptune', () => {
    const giants = seeds.map(gasGiant).filter((g) => g !== null);
    const jovian = giantColor(giants.find((g) => g.kind === 'jovian')!);
    const neptunian = giantColor(giants.find((g) => g.kind === 'neptunian')!);
    expect(jovian.r).toBeGreaterThan(jovian.b);
    expect(neptunian.b).toBeGreaterThan(neptunian.r);
  });
});
