// The gas giant's light as the graphics card draws it (lib/glGiant.ts): the same shapes, colours and rules as its
// SVG (features/GasGiant.tsx and the scene's rim).
import { GIANT_COLORS, type GasGiant } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { airAt, giantRim, inLitShape, ringOpacity, shade } from '../src/lib/glGiant.ts';

describe("the giant's light", () => {
  it('shades a ring colour as the SVG did: each channel times k, rounded, at most 255', () => {
    expect(shade('#e4dccb', 1)).toBe('rgb(228, 220, 203)');
    expect(shade('#e4dccb', 0.8)).toBe('rgb(182, 176, 162)');
    expect(shade('#e4dccb', 1.15)).toBe('rgb(255, 253, 233)');
  });

  it('is lit on the sun side: a crescent below half, a gibbous shape above, as litShape draws them', () => {
    // A crescent (a quarter lit): the sun's edge lit, the middle and the far side not.
    expect(inLitShape(0.95, 0, 0.25)).toBe(true);
    expect(inLitShape(0.3, 0, 0.25)).toBe(false);
    expect(inLitShape(-0.5, 0, 0.25)).toBe(false);
    // Near the poles the crescent's horns reach round (the ellipse is narrower than the disc there).
    expect(inLitShape(0.2, -0.97, 0.25)).toBe(true);
    // Gibbous (three quarters): the near half and past the middle, not the far edge.
    expect(inLitShape(0.5, 0, 0.75)).toBe(true);
    expect(inLitShape(-0.3, 0, 0.75)).toBe(true);
    expect(inLitShape(-0.7, 0, 0.75)).toBe(false);
    // Full and new.
    expect(inLitShape(-0.95, 0, 1)).toBe(true);
    expect(inLitShape(0.95, 0, 0)).toBe(false);
    // Half: the sun's half exactly.
    expect(inLitShape(0.01, 0.5, 0.5)).toBe(true);
    expect(inLitShape(-0.01, 0.5, 0.5)).toBe(false);
  });

  it('dims its rings when it is little lit (the same sun lights them)', () => {
    expect(ringOpacity(1, 1)).toBe(1);
    expect(ringOpacity(1, 0)).toBeCloseTo(0.45 + 0.55 * 0.3);
    expect(ringOpacity(0.5, 0.35)).toBeCloseTo(0.5);
  });

  it('shines through the air as the mask lets it: between the stops, padded beyond them', () => {
    const stops = Array.from({ length: 9 }, (_, i) => ({ y: 100 + i * 50, a: 1 - i * 0.1 }));
    expect(airAt(stops, 0)).toBe(1);
    expect(airAt(stops, 125)).toBeCloseTo(0.95);
    expect(airAt(stops, 500)).toBeCloseTo(0.2);
    expect(airAt(stops, 900)).toBeCloseTo(0.2);
    expect(airAt([], 300)).toBe(1);
  });

  const giant: GasGiant = { kind: 'saturnian', orbit: 'close', size: 200, altitude: 20, across: 0, tilt: 10, bands: [{ from: -1, color: GIANT_COLORS.saturnian.bands[0]! }], spot: null, rings: null, motion: { kind: 'locked', sway: 0, phase: 0 } };
  const at = { x: 500, y: 300, r: 200 };
  const sun = { x: 720, y: 300, radius: 10, opacity: 1, core: 'rgb(255, 250, 240)' };

  it('lights a rim on the sun side when the sun is near its edge, fading as it moves away', () => {
    const rim = giantRim(giant, at, sun, 0)!;
    expect(rim.r).toBeCloseTo(200.8);
    // Its gradient runs across the giant towards the sun.
    expect(rim.line).toEqual([300, 300, 700, 300]);
    expect(rim.strokes[0]).toEqual([2.4, expect.closeTo(Math.exp(-20 / 40), 6)]);
    expect(rim.strokes[1]![0]).toBe(12);
    // Far from the sun, under an overcast, or with no sun: none.
    expect(giantRim(giant, at, { ...sun, x: 1200 }, 0)).toBeNull();
    expect(giantRim(giant, at, sun, 1)).toBeNull();
    expect(giantRim(giant, at, { ...sun, opacity: 0 }, 0)).toBeNull();
  });
});
