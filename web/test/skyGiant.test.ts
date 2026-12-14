// The giant a world goes round and its other suns in Play in 3D's sky (docs/real-sky-plan/05 phase 4; src/tuner/camera/heavens.ts, world.ts, glSky360.ts):
// where they are, as bright as they are, drawn, lighting the air and the land, hiding the sun.
import { readFileSync } from 'node:fs';
import { giantAtmosphere, seededPlanet, starSystem, systemBodies, GIANT_COLORS, type GasGiant } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { GIANT_ALBEDO, giantAirOf, giantAirThrough, giantFace, heavensAt } from '../src/tuner/camera/heavens.ts';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');
const lum = (c: readonly number[]) => 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!;
/** The first worlds with a giant, a close pair and a far companion (seeds). */
const find = (test: (seed: number) => boolean) => {
  for (let seed = 1; seed < 400; seed++) if (test(seed)) return seed;
  throw new Error('none');
};
const mapOf = (seed: number) => {
  const env = seededPlanet(seed);
  const stars = starSystem(env, seed);
  return { env, stars, map: systemBodies(stars, env, seed) };
};
const GIANT = find((s) => !!mapOf(s).map.gate.parent);
const PAIR = find((s) => mapOf(s).stars.layout === 'close pair');
const WIDE = find((s) => mapOf(s).stars.layout === 'wide pair');

describe('the giant a world goes round', () => {
  it('is where the system map has it, as big as it is there', () => {
    const { env, map } = mapOf(GIANT);
    const h = heavensAt(env, GIANT, 0, 10, 0);
    const host = map.byId.get(map.gate.parent!)!;
    expect(h.giant).not.toBeNull();
    expect(h.giant!.radius).toBe(host.world!.radiusKm * 1000);
    // (Its distance the gate's orbit round it; its axis the gate's world's, a unit long.)
    const far = Math.hypot(...h.giant!.at) / 1000;
    expect(far).toBeCloseTo(map.gate.orbit!.distance * 149_597_870.7, -2);
    expect(Math.hypot(...h.giant!.axis)).toBeCloseTo(1, 9);
    // (A world that goes round no giant has none.)
    expect(heavensAt(seededPlanet(PAIR), PAIR, 0, 10, 0).giant).toBeNull();
  });

  it('reflects as much as its kind does, as measured, its hue kept: full, 2/3 of what it reflects on the whole', () => {
    expect(GIANT_ALBEDO).toEqual({ jovian: 0.538, saturnian: 0.499, ice: 0.488, neptunian: 0.442 });
    for (const kind of ['jovian', 'saturnian', 'ice', 'neptunian'] as const) {
      const colors = GIANT_COLORS[kind].bands;
      const look = { kind, bands: colors.map((color, i) => ({ from: -1 + (2 * i) / colors.length, color })), spot: null, rings: null } as unknown as GasGiant;
      const face = giantFace(look);
      // (None past 0.95: a bright giant's palette, taken that bright, clips, and comes out a little darker than its kind.)
      for (const b of face.bands) for (const c of b.albedo) expect(c).toBeLessThanOrEqual(0.95);
      expect((2 / 3) * lum(face.mean)).toBeGreaterThan(0.85 * GIANT_ALBEDO[kind]);
      expect((2 / 3) * lum(face.mean)).toBeLessThanOrEqual(GIANT_ALBEDO[kind] + 1e-9);
      // (Its north at the top of the 2D's disc: its first band starts at its pole.)
      expect(face.bands[0]!.top).toBeCloseTo(1, 9);
    }
  });

  it('wears its own air as the 2D game\'s giant does (lib/limbAir.ts giantAir), its clouds under it as bright full as its kind on the whole', () => {
    const { stars, map } = mapOf(GIANT);
    const look = map.byId.get(map.gate.parent!)!.giant!;
    const a = giantAtmosphere(look, GIANT, { temperature: stars.star.temperature, starlight: stars.orbit.starlight });
    const air = giantAirOf(look, a);
    // (Its scale height some twenty times a Jupiter\'s real one, squeezed: 0.0025 to 0.016 of its radius; its gas\'s share against its haze\'s.)
    expect(air.height).toBeGreaterThanOrEqual(0.0025);
    expect(air.height).toBeLessThanOrEqual(0.016);
    expect(air.height).toBeCloseTo(Math.min(0.016, Math.max(0.0025, 0.0042 * (a.height / 2.3e-4) ** 0.4)), 12);
    expect(air.rayleigh).toBeCloseTo(0.12 / (0.12 + air.depth), 12);
    expect(air.g).toBeCloseTo(0.8 - 0.3 * a.haze.fine, 12);
    // (What it lets through at its full disc\'s middle, down and back up, its forward light going on; its clouds made that much brighter, the whole as its kind.)
    const through = giantAirThrough(air);
    for (const c of through) expect(c).toBeGreaterThan(0.3);
    const face = giantFace(look, a);
    expect(face.air).toEqual(air);
    // (Less where its colours top out under a thick haze: no cloud brighter than 0.95. This ringed one comes to some three quarters of its kind.)
    expect((2 / 3) * lum(face.mean) * lum(through)).toBeGreaterThan(0.7 * GIANT_ALBEDO[look.kind]);
    expect((2 / 3) * lum(face.mean) * lum(through)).toBeLessThanOrEqual(GIANT_ALBEDO[look.kind] + 1e-9);
    // (Drawn: its clouds through it and the sunlight down through it, its light over them; round its limb, what a way grazing it meets, lit as it is there.)
    const sky = source('glSky360.ts');
    expect(sky).toContain('      moons = (u_sun.rgb * albedo / 3.1415927 * lit * down * through_ + air) * disc;');
    expect(sky).toContain('      moons += giantAirAt(p, z, 2.0 * chap * exp(-z), d, th) * (1.0 - smoothstep(7.0, 9.0, z)) * (1.0 - disc);');
    // (Under its sun\'s horizon only what rises above its shadow is lit: its terminator soft, its rim an arc by the sun.)
    expect(sky).toContain('  lit = exp(-max(0.0, high - hp));');
  });

  it('lights the land by its phase, as bright full as a ball of its clouds: hundreds to thousands of full moons', () => {
    const world = source('world.ts');
    expect(world).toContain('    const k = (2 / 3) * (Math.min(0.9999, h.giant.radius / far) ** 2) * phase;');
    expect(world).toContain("    all.push({ at: way, light: h.giant.face.mean.map((c) => c * k) as unknown as V3, kind: 'giant', which: 0, bright: false });");
    // (Bright enough to count by day when it is a ten-thousandth of the sun's: the land's light by it then too, globeGlsl.ts starLitAt.)
    expect(world).toContain('    .map((b) => ({ ...b, bright: lum(b.light) > 1e-4 }));');
    expect(source('globeGlsl.ts')).toContain('    if (u_bodyLight[m].a < 1.5 && sun.y >= 0.1) continue;');
  });

  it('is drawn in the sky: its bands, its storm, its rings and their shadow, the planet\'s shadow on it, hiding the sun', () => {
    const sky = source('glSky360.ts');
    expect(sky).toContain('        albedo = mix(albedo, u_bands[i].yzw, smoothstep(u_bands[i].x + 0.01, u_bands[i].x - 0.01, lat));');
    expect(sky).toContain('        if (t > 0.0) lit *= 1.0 - ringAt(length(n + u_sunway * t)).x;');
    expect(sky).toContain('      if (tp > 0.0) lit *= smoothstep(u_giantHome.w - u_seen.x * tp, u_giantHome.w + u_seen.x * tp, length(p + u_sunway * tp - u_giantHome.xyz));');
    expect(sky).toContain('      moons = (u_sun.rgb * albedo / 3.1415927 * lit * down * through_ + air) * disc;\n      cover = disc;');
    // (Its world's numbers in uniforms, never in the shader's text: CLAUDE.md, worldPrograms.test.ts.)
    expect(sky).toContain('uniform vec4 u_bands[${GIANT_BANDS}];');
    expect(sky).toContain('uniform vec4 u_ringlets[${RINGLETS}];');
    // (It hides the sun from where one stands: world.ts clockFrom.)
    expect(source('world.ts')).toContain('    eclipsed = Math.max(eclipsed, covered(h.sunRadius, Math.asin(wide), Math.acos(Math.min(1, Math.max(-1, way[0] * h.sun[0] + way[1] * h.sun[1] + way[2] * h.sun[2])))));');
  });
});

describe('its other suns', () => {
  it('are where the system map has them, each as bright as its luminosity over its distance squared beside the sun\'s', () => {
    const { env, stars, map } = mapOf(PAIR);
    const h = heavensAt(env, PAIR, 0, 10, 0);
    expect(h.suns.length).toBe(1);
    const places = map.places(0);
    const home = places.get(map.gate.id)!;
    const far = (id: string) => Math.hypot(...places.get(id)!.map((c, i) => c - home[i]!));
    const second = stars.stars[1]!;
    const want = second.luminosity / far(second.id) ** 2 / (stars.star.luminosity / far(stars.star.id) ** 2);
    expect(h.suns[0]!.share).toBeCloseTo(want, 9);
    expect(h.suns[0]!.temperature).toBe(second.temperature);
    // (A close pair's suns a few degrees apart, over 400 worlds 0.05 to 17.)
    const apart = (Math.acos(Math.min(1, h.suns[0]!.way.reduce((s, c, i) => s + c * h.sun[i]!, 0))) * 180) / Math.PI;
    expect(apart).toBeLessThan(20);
    // (A wide pair's far companion: a point, as bright as a moon or so.)
    const wide = heavensAt(seededPlanet(WIDE), WIDE, 0, 10, 0);
    expect(wide.suns.length).toBe(1);
    expect(wide.suns[0]!.share).toBeLessThan(1e-2);
  });

  it('are drawn as the sun is, one before the other hiding it where they meet, each with its glare, and light the land and the air', () => {
    const sky = source('glSky360.ts');
    expect(sky).toContain('        beyond += u_sun.rgb * u_sunsLight[i].rgb * dim2 * disc2 * (u_sunsLight[i].a > 0.5 ? 1.0 - sunDisc : 1.0) * (1.0 - cover) / (3.1415927 * rs2 * rs2);');
    // (And a planet crossing it, docs/real-sky-plan/08: skyPlanets.test.ts.)
    expect(sky).toContain('      beyond += u_sun.rgb * u_sun.a * dim * sunDisc * (1.0 - cover) * (1.0 - before) * (1.0 - planetOver) / (3.1415927 * rs * rs);');
    expect(sky).toContain('    g += u_sunsGlare[i].rgb * (10.0 / (o * o * o) + 0.6 / (o * o));');
    // (Their light: a share of the sun's by colour, their star's over the sun's; as much as the sun or the giant leaves; a nearer one hiding the sun.)
    const world = source('world.ts');
    expect(world).toContain('  return own.map((c, i) => (s.share * c) / Math.max(1e-6, sun[i]!)) as unknown as V3;');
    expect(world).toContain('  for (const s of h.suns) eclipsed = Math.max(eclipsed, s.hides);');
    expect(world).toContain("  h.suns.forEach((s, i) => all.push({ at: s.way, light: sunTint(s).map((c) => c * (1 - s.hidden)) as unknown as V3, kind: 'sun', which: i, bright: false }));");
  });
});
