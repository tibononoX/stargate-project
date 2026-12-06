// The air round a body's limb (lib/limbAir.ts): lit from behind, a ring; from the front, a faint blue edge; the far
// side in the shadow; reddened where the light grazed through; fading with height; seen from near, an arc by the sun.
import { GIANT_COLORS, giantAngularRadius, giantAtmosphere, type GasGiant } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { bodyAir, drawnLit, erfc, giantAir, glowAt, glowProfile, GLOW_IN, GLOW_OUT, layerProfile, limbGlow, limbVeil, rimLight, shadowShare, type LimbGlow } from '../src/lib/limbAir.ts';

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
    expect(glowProfile(glow, 1 - (GLOW_IN + 0.01) * h)).toBe(0);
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
    // A crisp rim, a few pixels thick on a big one.
    for (const h of heights) expect(h).toBeLessThanOrEqual(0.016);
  });

  it("rings an ice giant cyan (its methane swallows the red), a hazy Jupiter warm", () => {
    const ratios: number[] = [];
    for (let seed = 1; seed <= 20; seed++) {
      const air = airOf(as('ice'), seed);
      const ice = ratio(limbGlow(air, 0, WHITE, 1)!.stops[4]!);
      // Without its methane, warmer: a thick brown haze can take some of its cyan, never all of it.
      const dry = ratio(limbGlow({ ...air, absorb: [0, 0, 0] }, 0, WHITE, 1)!.stops[4]!);
      expect(ice).toBeGreaterThan(dry * 1.3);
      const jove = ratio(limbGlow(airOf(as('jovian'), seed, { temperature: 7500, starlight: 1 }), 0, WHITE, 1)!.stops[4]!);
      expect(ice).toBeGreaterThan(jove * 1.3);
      ratios.push(ice);
    }
    expect(ratios.reduce((a, b) => a + b, 0) / ratios.length).toBeGreaterThan(1.5);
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
    // Above where the rest shows (a line of sight's one optical depth).
    expect(L.at).toBeGreaterThan(Math.log(glow.tangent) + 1.5);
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

describe("a body's air round its limb seen from near (a giant from its moon)", () => {
  // The lit share a faraway eye gives a body with the sun `angle` (radians) from its centre in our sky.
  const sunAt = (angle: number) => (1 - Math.cos(angle)) / 2;
  const sized = (kind: GasGiant['kind'], size: number): GasGiant => ({ ...giant, kind, size, bands: [{ from: -1, color: GIANT_COLORS[kind].bands[0]! }] });
  // How far round the limb from the sun (radians) half its air is sunlit (the graphics card's, per pixel).
  const reach = (glow: LimbGlow) => {
    let c = 1;
    while (c > -1 && shadowShare(glow.shadow, c, 1) > 0.5) c -= 0.001;
    return Math.acos(c);
  };

  it('rings a body that looks small with the sun right behind it, never one that looks big', () => {
    const far = limbGlow(airOf(giant), 0, WHITE, 1, 0.02)!;
    expect(Math.min(...far.stops.map((s) => s[3]))).toBeGreaterThan(0.6);
    // From near, the air the eye grazes is on its night side, the sun far under its horizon: at 52 degrees across
    // (the test giant) next to nothing, at 104 nothing at all.
    expect(giantAngularRadius(giant)).toBeCloseTo(0.453, 2);
    const near = limbGlow(airOf(giant), 0, WHITE, 1, giantAngularRadius(giant));
    expect(Math.max(0, ...(near?.stops.map((s) => s[3]) ?? []))).toBeLessThan(0.05);
    const big = sized('saturnian', 400);
    expect(limbGlow(airOf(big), 0, WHITE, 1, giantAngularRadius(big))).toBeNull();
  });

  it('shows an arc by the sun as it goes behind a big one, narrowing and fading as it goes deeper', () => {
    const big = giantAngularRadius(giant);
    const at = (deeper: number) => limbGlow(airOf(giant), sunAt(big - deeper), WHITE, 1, big);
    const edge = at(0)!;
    // The sun at its limb: bright by the sun, nothing on the far half.
    expect(edge.stops[8]![3]).toBeGreaterThan(0.5);
    expect(Math.max(...edge.stops.slice(0, 4).map((s) => s[3]))).toBeLessThan(0.05);
    expect(reach(edge)).toBeGreaterThan(0.2);
    expect(reach(edge)).toBeLessThan(1);
    // A degree deeper: shorter and dimmer; deep behind it, none.
    const deeper = at(0.02)!;
    expect(reach(deeper)).toBeLessThan(reach(edge) - 0.03);
    expect(shadowShare(deeper.shadow, 1, 1)).toBeLessThan(shadowShare(edge.shadow, 1, 1));
    // Nearly at its middle: next to nothing.
    expect(at(0.42)?.peak ?? 0).toBeLessThan(0.1);
    // Coming out beside it, the sun lights the near side all along the arc again.
    expect(reach(at(-0.03)!)).toBeGreaterThan(reach(edge));
  });

  it("keeps a light giant's ring from nearer than a heavy one's: its air reaches higher", () => {
    // The sun right behind a giant of a size in the sky (px, on a full-size screen): its ring's strength.
    const ring = (kind: GasGiant['kind'], size: number) => {
      const g = sized(kind, size);
      return limbGlow(airOf(g), 0, WHITE, 1, giantAngularRadius(g))?.stops[4]![3] ?? 0;
    };
    // The smallest the game rolls wear it whatever they are; a middling one, the light ones.
    for (const kind of ['ice', 'saturnian', 'jovian'] as const) expect(ring(kind, 45)).toBeGreaterThan(0.5);
    expect(ring('ice', 130)).toBeGreaterThan(ring('saturnian', 130));
    expect(ring('saturnian', 130)).toBeGreaterThan(ring('jovian', 130));
    // A very close one, none.
    expect(ring('ice', 450)).toBeLessThan(0.05);
  });

  it('darkens the air over its disc with the sun behind it, lights it with the sun in front', () => {
    const big = giantAngularRadius(giant);
    const behind = limbGlow(airOf(giant), sunAt(big - 0.02), WHITE, 1, big)!;
    // Over the disc, the air a way in from its edge is on its night side: dark within a few hundredths of its radius.
    expect(shadowShare(behind.shadow, 1, 0, 0.97)).toBeLessThan(shadowShare(behind.shadow, 1, 0, 1));
    expect(shadowShare(behind.shadow, 1, 0, 0.9)).toBeLessThan(0.02);
    expect(shadowShare(behind.shadow, 1, 0, 0.8)).toBeLessThan(2e-3);
    const front = limbGlow(airOf(giant), 0.9, WHITE, 1, big)!;
    expect(shadowShare(front.shadow, 0, 0, 0.5)).toBe(1);
  });

  it("makes its light white-hot by the sun behind it, redder at its foot than higher up", () => {
    const g = { ...giant, kind: 'jovian' as const, bands: [{ from: -1, color: GIANT_COLORS.jovian.bands[0]! }] };
    const glow = limbGlow(airOf(g), 0, WHITE, 1, 0.02)!;
    const top = (l: number[]) => Math.max(...l);
    // Lit from right behind, far brighter than white (a thin rim shares its pixel with the dark).
    expect(top(rimLight(glow, 1, 1, 3))).toBeGreaterThan(2);
    const red = (l: number[]) => l[0]! / l[2]!;
    expect(red(rimLight(glow, 1, 1, 0.5))).toBeGreaterThan(red(rimLight(glow, 1, 1, 4)));
    // A quarter turn of its light off from straight on: far dimmer.
    const side = limbGlow(airOf(g), 0.5, WHITE, 1)!;
    expect(top(rimLight(side, 1, 1, 3))).toBeLessThan(top(rimLight(glow, 1, 1, 3)) / 5);
  });

  it('lights the higher air first, all of it where the sun is over its horizon', () => {
    const big = giantAngularRadius(giant);
    const glow = limbGlow(airOf(giant), sunAt(big - 0.02), WHITE, 1, big)!;
    const shares = [0, 1, 2, 4].map((k) => shadowShare(glow.shadow, 0.95, k));
    for (let i = 1; i < shares.length; i++) expect(shares[i]!).toBeGreaterThan(shares[i - 1]!);
    const out = limbGlow(airOf(giant), sunAt(big + 0.05), WHITE, 1, big)!;
    expect(shadowShare(out.shadow, 1, 0)).toBe(1);
    // From afar, the old way: the far side dark with the sun to the side, every point sunlit with it behind us.
    expect(shadowShare(limbGlow(airOf(giant), 0.5, WHITE, 1)!.shadow, -1, 1)).toBeLessThan(1e-3);
    expect(shadowShare(limbGlow(airOf(giant), 1, WHITE, 1)!.shadow, -1, 0)).toBe(1);
  });

  it('goes by the sun as drawn near the giant, by its true angle far off', () => {
    // The drawn sky squeezes its height: near the disc the sun drawn behind it is behind it for the glow too.
    const at = (drawn: number, lit: number) => Math.acos(1 - 2 * drawnLit(0.5, drawn, lit));
    expect(at(0.8, sunAt(0.55))).toBeCloseTo(0.4, 6);
    expect(at(1.2, sunAt(1))).toBeCloseTo(0.6, 6);
    expect(at(4, sunAt(1.7))).toBeCloseTo(1.7, 6);
    // Between, eased: no jump.
    const a = at(2.2, sunAt(1));
    expect(a).toBeGreaterThan(1);
    expect(a).toBeLessThan(1.1);
  });

  it('works the error function out closely (the shader has the same)', () => {
    expect(erfc(0)).toBeCloseTo(1, 6);
    expect(erfc(0.5)).toBeCloseTo(0.4795, 4);
    expect(erfc(1)).toBeCloseTo(0.1573, 4);
    expect(erfc(2)).toBeCloseTo(0.004678, 5);
    expect(erfc(-1)).toBeCloseTo(1.8427, 4);
  });
});
