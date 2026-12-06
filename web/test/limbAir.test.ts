// The air round a body's limb (lib/limbAir.ts): lit from behind, a ring; from the front, a faint blue edge; the far
// side in the shadow; reddened where the light grazed through; fading with height.
import { GIANT_COLORS, giantAtmosphere, type GasGiant } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { bodyAir, giantAir, glowAt, glowProfile, GLOW_IN, GLOW_OUT, layerProfile, limbGlow, limbVeil } from '../src/lib/limbAir.ts';

const giant: GasGiant = { kind: 'saturnian', orbit: 'close', size: 200, altitude: 20, across: 0, tilt: 10, bands: [{ from: -1, color: GIANT_COLORS.saturnian.bands[0]! }], spot: null, rings: null, motion: { kind: 'locked', sway: 0, phase: 0 } };
const WHITE = { r: 255, g: 255, b: 255 };
const SUN = { temperature: 5778, starlight: 1 };
const airOf = (g: GasGiant, seed = 7, star = SUN) => giantAir(g, giantAtmosphere(g, seed, star));
const glowOf = (lit: number, air = airOf(giant)) => limbGlow(air, lit, WHITE, 1)!;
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

describe("a gas giant's own air round its limb (shared giant.ts giantAtmosphere)", () => {
  const as = (kind: GasGiant['kind']): GasGiant => ({ ...giant, kind, bands: [{ from: -1, color: GIANT_COLORS[kind].bands[0]! }] });
  const ratio = (stop: number[]) => stop[2]! / stop[0]!;

  it("is as thick as its scale height against its size makes it: a small ice giant's the thickest, a heavy Jupiter's the thinnest", () => {
    const mean = (kind: GasGiant['kind']) => Array.from({ length: 60 }, (_, s) => airOf(as(kind), s + 1).height).reduce((a, b) => a + b, 0) / 60;
    expect(mean('ice')).toBeGreaterThan(mean('saturnian'));
    expect(mean('saturnian')).toBeGreaterThan(mean('jovian'));
    const heights = Array.from({ length: 60 }, (_, s) => airOf(as('jovian'), s + 1).height);
    expect(Math.max(...heights) / Math.min(...heights)).toBeGreaterThan(1.3);
    for (const h of heights) expect(h).toBeLessThanOrEqual(0.045);
  });

  it("rings an ice giant cyan (its methane swallows the red), a hazy Jupiter warm", () => {
    for (let seed = 1; seed <= 20; seed++) {
      const ice = limbGlow(airOf(as('ice'), seed), 0, WHITE, 1)!;
      const jove = limbGlow(airOf(as('jovian'), seed, { temperature: 7500, starlight: 1 }), 0, WHITE, 1)!;
      expect(ratio(ice.stops[4]!)).toBeGreaterThan(1.2);
      expect(ratio(ice.stops[4]!)).toBeGreaterThan(ratio(jove.stops[4]!) * 1.3);
    }
  });

  it("hazes under a hot star's ultraviolet, warmer and thicker; stays pale and clear round a red dwarf", () => {
    for (let seed = 1; seed <= 20; seed++) {
      const red = airOf(as('jovian'), seed, { temperature: 3200, starlight: 1 });
      const hot = airOf(as('jovian'), seed, { temperature: 9000, starlight: 1 });
      expect(hot.depth).toBeGreaterThan(red.depth);
      expect(hot.rayleigh).toBeLessThan(red.rayleigh);
      expect(hot.haze.b / hot.haze.r).toBeLessThan(red.haze.b / red.haze.r);
      // Its lit edge veiled in its haze the more it is hazy.
      expect(limbVeil(hot)[3]).toBeGreaterThan(limbVeil(red)[3]);
    }
  });

  it('floats a layer over some, a thin band above the limb, bluer than the glow under it', () => {
    const seed = Array.from({ length: 200 }, (_, s) => s + 1).find((s) => airOf(giant, s).layer)!;
    const glow = limbGlow(airOf(giant, seed), 0, WHITE, 1)!;
    const L = glow.layer!;
    expect(L.tint[2]).toBeGreaterThanOrEqual(L.tint[0]);
    const h = glow.height;
    const peak = layerProfile(glow, 1 + L.at * h);
    expect(peak).toBeGreaterThan(layerProfile(glow, 1 + (L.at + 2 * L.width) * h));
    expect(peak).toBeGreaterThan(layerProfile(glow, 1 + (L.at - 2 * L.width) * h));
    expect(layerProfile(glow, 1)).toBeLessThan(peak * 0.01);
    expect(layerProfile(glow, 1 + GLOW_OUT * h)).toBe(0);
    expect(layerProfile(glow, 0.9)).toBe(0);
    // None without one.
    const plain = Array.from({ length: 200 }, (_, s) => s + 1).find((s) => !airOf(giant, s).layer)!;
    expect(limbGlow(airOf(giant, plain), 0, WHITE, 1)!.layer).toBeNull();
  });
});
