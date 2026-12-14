// The eye in the real sky (docs/REAL_SKY_PLAN.md phase 4; src/tuner/camera/glSky360.ts eyeFor): as by day under a bright sky, opening at dusk and more at
// night but never all the way, and from high up over a bright planet closing past a day's.
import { describe, expect, it } from 'vitest';
import { ADAPT, eyeFor } from '../src/tuner/camera/glSky360.ts';

const dark = { sky: 0, below: 0, ground: 0, sun: 0 };

describe('the eye under the real sky', () => {
  it('is as by day under a bright sky, the sun up', () => {
    expect(eyeFor({ ...dark, sky: 1.2, sun: 40 }, 2)).toBe(1);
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
    // (On the ground, the land under the eye is not metered: its light is the 2D's.)
    expect(eyeFor({ ...above, ground: 3 }, 2)).toBe(eyeFor(above, 2));
  });

  it('closes past a day’s eye from space over the bright day side, but only from space', () => {
    const planet = { ...dark, below: 0.6, ground: 2 };
    expect(eyeFor(planet, 3_000_000)).toBeLessThan(0.6);
    expect(eyeFor(planet, 3_000_000)).toBeGreaterThanOrEqual(ADAPT.space);
    expect(eyeFor(planet, 10_000)).toBeGreaterThanOrEqual(1);
  });
});
