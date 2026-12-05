// The air round a body's limb (lib/limbAir.ts): lit from behind, a ring; from the front, a faint blue edge; the far
// side in the shadow; reddened where the light grazed through; fading with height.
import { GIANT_COLORS, type GasGiant } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { bodyAir, giantAir, glowAt, glowProfile, GLOW_IN, GLOW_OUT, limbGlow } from '../src/lib/limbAir.ts';

const giant: GasGiant = { kind: 'saturnian', orbit: 'close', size: 200, altitude: 20, across: 0, tilt: 10, bands: [{ from: -1, color: GIANT_COLORS.saturnian.bands[0]! }], spot: null, rings: null, motion: { kind: 'locked', sway: 0, phase: 0 } };
const WHITE = { r: 255, g: 255, b: 255 };
const glowOf = (lit: number, air = giantAir(giant)) => limbGlow(air, lit, WHITE, 1)!;
const strength = (lit: number) => glowOf(lit).stops.map((s) => s[3]);

describe("a body's air round its limb", () => {
  it('rings it bright when the sun is right behind it, and only faintly edges it from the front', () => {
    expect(Math.min(...strength(0))).toBeGreaterThan(0.6);
    expect(Math.max(...strength(1))).toBeLessThan(0.3);
    // From the front, the gas's blue shows more than the haze's warmth.
    const front = glowOf(1).stops[4]!;
    const back = glowOf(0).stops[4]!;
    expect(front[2] / front[0]).toBeGreaterThan(back[2] / back[0]);
  });

  it('leaves the far side in the shadow as the sun moves off from right behind, its own side lit', () => {
    const half = strength(0.5);
    expect(half[0]).toBeLessThan(0.02);
    expect(half[8]).toBeGreaterThan(half[0]! + 0.05);
    // The ring shrinks towards the sun: the far side dims first.
    expect(strength(0.15)[0]).toBeLessThan(strength(0)[0]!);
    expect(strength(0.15)[8]).toBeGreaterThan(0.5);
  });

  it('is redder where the light grazed through the air to reach it (the shadow side) than on the sun side', () => {
    const stops = glowOf(0.15).stops.filter((s) => s[3] > 0.02);
    const first = stops[0]!;
    const last = stops[stops.length - 1]!;
    expect(first[2] / first[0]).toBeLessThan(last[2] / last[0]);
  });

  it('shows most at the limb, thinning with height, a little over the disc, nothing beyond', () => {
    const glow = glowOf(0);
    const h = glow.height;
    expect(glowProfile(glow, 1 - 1e-9)).toBeCloseTo(glowProfile(glow, 1), 3);
    expect(glowProfile(glow, 1 + h)).toBeLessThan(glowProfile(glow, 1));
    expect(glowProfile(glow, 1 + 3 * h)).toBeLessThan(glowProfile(glow, 1 + h));
    expect(glowProfile(glow, 1 + GLOW_OUT * h)).toBe(0);
    expect(glowProfile(glow, 1 - 3 * h)).toBeLessThan(glowProfile(glow, 1));
    expect(glowProfile(glow, 1 - GLOW_IN * h)).toBe(0);
    expect(glowProfile(glow, 0.5)).toBe(0);
    // Between its points along the limb, in between.
    expect(glowAt(glow, 0.5)).toEqual(glow.stops[4]);
    expect(glowAt(glow, 1 / 16)[3]).toBeCloseTo((glow.stops[0]![3] + glow.stops[1]![3]) / 2, 6);
  });

  it('follows the air: none, none to see; a Titan haze reaches higher than an Earth; thin air glows less', () => {
    expect(bodyAir('none', WHITE)).toBeNull();
    const earth = bodyAir('earthlike', { r: 140, g: 168, b: 205 })!;
    const titan = bodyAir('hazy', { r: 214, g: 150, b: 74 })!;
    const mars = bodyAir('thin', { r: 190, g: 122, b: 82 })!;
    expect(titan.height).toBeGreaterThan(earth.height);
    expect(glowProfile(glowOf(0, mars), 1 + mars.height)).toBeLessThan(glowProfile(glowOf(0, titan), 1 + mars.height));
    // An Earth lit from behind us edges blue; a Titan, orange.
    const e = glowOf(1, earth).stops[4]!;
    const t = glowOf(0, titan).stops[4]!;
    expect(e[2]).toBeGreaterThan(e[0]);
    expect(t[0]).toBeGreaterThan(t[2]);
    // No light, or an overcast hiding it: none.
    expect(limbGlow(earth, 0, WHITE, 0)).toBeNull();
  });
});
