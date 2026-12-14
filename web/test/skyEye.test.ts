// The eye in the real sky (docs/REAL_SKY_PLAN.md phase 4, docs/real-sky-plan/05 phases 2 and 4; src/tuner/camera/glSky360.ts eyeFor): the view's mean taken
// to mid-grey by day, the land round it metered with the sky on foot, closing over a bright day; at dusk and at night opening only as far as a human eye's
// threshold of seeing lets it (Ferwerda et al. 1996), so that a moonlit land looks as much darker than a sunlit one as it does to us.
import { describe, expect, it } from 'vitest';
import { ADAPT, eyeFor, LAND_IN_VIEW, seesFrom, WEBER } from '../src/tuner/camera/glSky360.ts';

const dark = { sky: 0, below: 0, ground: 0, land: 0, sun: 0 };
/** The cd/m² of a 1 of what the eye meters: a sunlit meadow's 0.2 some 6350 cd/m² (127,000 lux on 15 %). */
const CD = 127_000 / 4;

describe('the eye under the real sky', () => {
  it('takes the view to mid-grey by day, closing over a bright land, the sun keeping it from opening', () => {
    expect(eyeFor({ ...dark, sky: ADAPT.from, land: ADAPT.from }, 2, CD)).toBeCloseTo(1, 9);
    const bright = eyeFor({ ...dark, sky: 1.5, land: 4, sun: 30 }, 2, CD);
    expect(bright).toBeLessThan(0.15);
    expect(bright).toBeGreaterThanOrEqual(ADAPT.least);
    // (The sun still up keeps it from opening much, the sky round it dim.)
    expect(eyeFor({ ...dark, sky: 0.05, sun: 10 }, 2, CD)).toBeLessThan(eyeFor({ ...dark, sky: 0.05 }, 2, CD) / 2);
  });

  it("sees the faintest difference a human eye does: as the light by day, its rods' least under a starlit night's", () => {
    // (Ferwerda et al.'s threshold-versus-intensity: the cones' Weber's law above 10^1.9 cd/m², the rods' floor of 10^-2.86 under 10^-3.94.)
    expect(seesFrom(1000)).toBeCloseTo(10 ** (3 - 1.255), 6);
    expect(seesFrom(1e-5)).toBeCloseTo(10 ** -2.86, 9);
    expect(seesFrom(WEBER)).toBeCloseTo(10 ** (1.9 - 1.255), 2);
    // (Smooth across the cones' and the rods' bends: no step.)
    for (const l of [-3.94, -2.6, -1.44, 1.9]) expect(seesFrom(10 ** (l + 1e-6)) / seesFrom(10 ** (l - 1e-6))).toBeCloseTo(1, 1);
    for (let l = -5; l < 4; l += 0.25) expect(seesFrom(10 ** (l + 0.25))).toBeGreaterThanOrEqual(seesFrom(10 ** l));
  });

  it('shows the dusk and the night as much darker than the day as a human eye sees them: a full moon some 15 times, a starlit night some 300', () => {
    // (What the land looks: its light times how open the eye is, beside a sunlit meadow's: a uniform view of so many cd/m².)
    const shown = (cd: number) => {
      const seen = cd / CD;
      return (seen * eyeFor({ ...dark, sky: seen, land: seen }, 2, CD)) / ADAPT.from;
    };
    const [noon, overcast, dusk, fullMoon, quarterMoon, starlit] = [6350, 600, 1, 0.01, 0.001, 1e-4].map(shown);
    expect(noon).toBeCloseTo(1, 6);
    // (An overcast day nearly as bright as a sunny one: the cones keep up.)
    expect(overcast).toBeGreaterThan(0.7);
    expect(dusk).toBeGreaterThan(1 / 15);
    expect(dusk).toBeLessThan(1 / 6);
    // (A full moon's land, 0.25 lux on 15 %: some 15 times darker than a sunlit one, as Tumblin and Rushmeier's brightness has it too, 13.)
    expect(fullMoon).toBeGreaterThan(1 / 25);
    expect(fullMoon).toBeLessThan(1 / 10);
    // (A starlit one near the limit of seeing: shapes against the sky.)
    expect(starlit).toBeGreaterThan(1 / 800);
    expect(starlit).toBeLessThan(1 / 200);
    expect([noon, overcast, dusk, fullMoon, quarterMoon, starlit].every((v, i, all) => i === 0 || v! < all[i - 1]!)).toBe(true);
    // (Before: a power of the light alone, a near-full moon's land shown half as bright as noon's.)
  });

  it('heeds the planet under it from high up: lit, it keeps the eye from opening to the dark sky above', () => {
    const above = { ...dark, sky: 0.01 };
    expect(eyeFor({ ...above, ground: 3 }, 30_000, CD)).toBeLessThan(eyeFor(above, 30_000, CD) / 5);
    // (On the ground, the land round it, lit as it is, is LAND_IN_VIEW of what it meters: a sunlit land keeps it from opening to a dim sky.)
    expect(LAND_IN_VIEW).toBe(0.5);
    expect(eyeFor({ ...above, land: 3 }, 2, CD)).toBeLessThan(eyeFor(above, 2, CD) / 5);
    expect(eyeFor({ ...above, ground: 3 }, 2, CD)).toBe(eyeFor(above, 2, CD));
  });

  it('closes from space over the bright day side as over a bright land', () => {
    const planet = { ...dark, below: 0.6, ground: 2 };
    expect(eyeFor(planet, 3_000_000, CD)).toBeLessThan(0.3);
    expect(eyeFor(planet, 3_000_000, CD)).toBeGreaterThanOrEqual(ADAPT.least);
  });
});
