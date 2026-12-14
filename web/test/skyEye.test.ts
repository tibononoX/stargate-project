// The eye in the real sky (docs/REAL_SKY_PLAN.md phase 4, docs/real-sky-plan/05 phase 2; src/tuner/camera/glSky360.ts eyeFor): the view's mean taken to
// mid-grey, the land round it metered with the sky on foot, closing over a bright day, opening at dusk and more at night but never all the way.
import { describe, expect, it } from 'vitest';
import { ADAPT, eyeFor, LAND_IN_VIEW } from '../src/tuner/camera/glSky360.ts';

const dark = { sky: 0, below: 0, ground: 0, land: 0, sun: 0 };

describe('the eye under the real sky', () => {
  it('takes the view to mid-grey: as by day where its mean is so, closing over a bright land, the sun keeping it from opening', () => {
    expect(eyeFor({ ...dark, sky: ADAPT.from, land: ADAPT.from }, 2)).toBeCloseTo(1, 9);
    const bright = eyeFor({ ...dark, sky: 1.5, land: 4, sun: 30 }, 2);
    expect(bright).toBeLessThan(0.15);
    expect(bright).toBeGreaterThanOrEqual(ADAPT.least);
    // (The sun still up keeps it from opening much, the sky round it dim.)
    expect(eyeFor({ ...dark, sky: 0.05, sun: 10 }, 2)).toBeLessThan(eyeFor({ ...dark, sky: 0.05 }, 2) / 2);
  });
  it('opens as the sky darkens, more for a moonless night than a moonlit one, never past its most', () => {
    const [dusk, moonlit, moonless] = [0.05, 2e-5, 1e-7].map((sky) => eyeFor({ ...dark, sky }, 2));
    expect(dusk).toBeGreaterThan(1);
    expect(moonlit).toBeGreaterThan(dusk!);
    expect(moonless).toBeGreaterThanOrEqual(moonlit!);
    expect(moonless).toBeLessThanOrEqual(ADAPT.most);
    // (Not all the way: the darker sky stays darker once seen.)
    expect(moonlit! * 2e-5).toBeLessThan(dusk! * 0.05);
  });

  it('heeds the planet under it from high up: lit, it keeps the eye from opening to the dark sky above', () => {
    const above = { ...dark, sky: 0.01 };
    expect(eyeFor({ ...above, ground: 3 }, 30_000)).toBeLessThan(eyeFor(above, 30_000) / 5);
    // (On the ground, the land round it, lit as it is, is LAND_IN_VIEW of what it meters: a sunlit land keeps it from opening to a dim sky.)
    expect(LAND_IN_VIEW).toBe(0.5);
    expect(eyeFor({ ...above, land: 3 }, 2)).toBeLessThan(eyeFor(above, 2) / 5);
    expect(eyeFor({ ...above, ground: 3 }, 2)).toBe(eyeFor(above, 2));
  });

  it('closes from space over the bright day side as over a bright land', () => {
    const planet = { ...dark, below: 0.6, ground: 2 };
    expect(eyeFor(planet, 3_000_000)).toBeLessThan(0.3);
    expect(eyeFor(planet, 3_000_000)).toBeGreaterThanOrEqual(ADAPT.least);
  });
});
