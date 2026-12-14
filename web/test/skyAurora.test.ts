// Play in 3D's aurora (docs/real-sky-plan/05 phase 5; src/tuner/camera/aurora.ts, glAurora.ts): the 2D game's, copied and taken to the real planet: its
// brightness by the International Brightness Coefficient's classes, its lines' own light and colours, its ovals round the magnetic poles, its light on
// the land; drawn on the real ball, in the eye's units, and nothing the eye cannot see.
import { ATMOSPHERE_PRESETS, seededPlanet, type Environment } from '@stargate/shared';
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { auroraDance as dance2d } from '../src/lib/aurora.ts';
import { auroraDance, auroraHeights, auroraKr, auroraLight, auroraOnLand, auroraOval, cdPerKr, lineColor, type AuroraNow } from '../src/tuner/camera/aurora.ts';

const SUN_CD = 127_000;
const Y = (c: readonly number[]) => 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!;
const world = (preset: keyof typeof ATMOSPHERE_PRESETS, gases?: Partial<Environment['atmosphere']['gases']>): Environment => {
  const atmosphere = ATMOSPHERE_PRESETS[preset].atmosphere;
  return { ...seededPlanet(1), atmosphere: { ...atmosphere, gases: { ...atmosphere.gases, ...gases } } };
};
const source = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');

describe('the aurora as bright as its lines are', () => {
  it("is as bright as the International Brightness Coefficient's classes by its strength: a quiet arc a few kR, a great storm's breakup over class IV", () => {
    expect(auroraKr(0.2, 0)).toBeGreaterThan(1);
    expect(auroraKr(0.2, 0)).toBeLessThan(10);
    expect(auroraKr(0.5, 0)).toBeGreaterThan(10);
    expect(auroraKr(1, 0)).toBeGreaterThan(100);
    expect(auroraKr(1, 1)).toBeGreaterThan(1000);
  });

  it("knows a kilorayleigh of each line's light: the green's 1.9e-4 cd/m² (as the Milky Way's, class I), the blue's and the red's far less to the eye", () => {
    expect(cdPerKr('green')).toBeCloseTo(1.93e-4, 5);
    expect(cdPerKr('red') / cdPerKr('green')).toBeCloseTo(0.235, 2);
    expect(cdPerKr('blue') / cdPerKr('green')).toBeLessThan(0.02);
  });

  it('gives each line its colour as a screen shows it, its luminance 1: oxygen a yellowish green, its red line red, nitrogen violet-blue', () => {
    for (const line of ['green', 'red', 'blue', 'first'] as const) {
      expect(Y(lineColor(line))).toBeCloseTo(1, 6);
      expect(Math.min(...lineColor(line))).toBeGreaterThanOrEqual(0);
    }
    const [r, g, b] = lineColor('green');
    expect(g).toBeGreaterThan(r);
    expect(r).toBeGreaterThan(b);
    expect(lineColor('red')[0]).toBeGreaterThan(4 * lineColor('red')[1]);
    expect(lineColor('blue')[2]).toBeGreaterThan(lineColor('blue')[0]);
  });

  it("lights by what its air is made of: an Earth's green, a nitrogen world's faint and violet, no green without oxygen", () => {
    const earth = auroraLight(world('earth'), SUN_CD);
    // (An Earth's: its green per kR in the sky's units, and nitrogen's blue with it.)
    expect(Y(earth.main) * SUN_CD).toBeGreaterThan(0.95 * cdPerKr('green'));
    expect(Y(earth.main) * SUN_CD).toBeLessThan(1.05 * cdPerKr('green'));
    expect(earth.main[1]).toBeGreaterThan(earth.main[2]);
    const nitrogen = auroraLight(world('earth', { o2: 0, n2: 1 }), SUN_CD);
    expect(Y(nitrogen.main)).toBeLessThan(Y(earth.main) / 20);
    expect(nitrogen.main[2]).toBeGreaterThan(nitrogen.main[1]);
  });
});

describe('the aurora where it is', () => {
  it("keeps the planet's own oval when quiet, pushes it towards the equator in a storm (the Earth's from 64° to some 50°), its day side nearer the pole", () => {
    const quiet = auroraOval(0, { equatorward: 64, poleward: 74 }, false)!;
    expect(quiet.equatorward).toBeCloseTo(64, 1);
    expect(quiet.poleward).toBeCloseTo(74, 1);
    const storm = auroraOval(1, { equatorward: 64, poleward: 74 }, false)!;
    expect(storm.equatorward).toBeGreaterThan(45);
    expect(storm.equatorward).toBeLessThan(55);
    expect(storm.shift).toBeGreaterThan(0);
    expect(auroraOval(0.5, null, false)).toBeNull();
    // (A giant's moon, no field of its own: where its giant's particles reach it, Ganymede's.)
    expect(auroraOval(0, null, true)!.equatorward).toBeCloseTo(40, 0);
  });

  it("breaks up as the 2D game's does: the same moments for every player", () => {
    for (const now of [1_765_000_000_000, 1_765_100_123_456, 1_765_275_400_000]) for (const a of [0.2, 0.5, 0.9]) expect(auroraDance(7, now, a)).toBe(dance2d(7, now, a));
  });

  it("stands as high as its world's air is tall, the Earth's lower edge some 100 km up, its tops 230 km when quiet, 530 in a great storm", () => {
    expect(auroraHeights(0, 8)).toMatchObject({ base: 100, top: 230 });
    expect(auroraHeights(1, 8).top).toBe(530);
    expect(auroraHeights(0, 16).base).toBe(200);
  });
});

describe('its light on the land', () => {
  const now = (activity: number, dance: number): AuroraNow => ({ ...auroraOval(activity, { equatorward: 64, poleward: 74 }, false)!, activity, dance, kr: auroraKr(activity, dance), heights: auroraHeights(activity, 8), light: auroraLight(world('earth'), SUN_CD), seed: 1 });
  // (A place on the oval's edge at midnight, and one on the equator: the pole along z, the sun's other side along y.)
  const at = (lat: number) => [0, Math.cos((lat * Math.PI) / 180), Math.sin((lat * Math.PI) / 180)] as const;
  const lux = (a: AuroraNow, lat: number) => Y(auroraOnLand(a, at(lat), [0, 0, 1], [0, 1, 0], 6371).light) * SUN_CD;

  it('lights the land under a great one as the full Moon does (class IV: Chamberlain 1961), a quiet one some hundredths of that, none far from it', () => {
    const great = now(1, 1);
    const under = lux(great, great.equatorward + 2);
    expect(under).toBeGreaterThan(0.05);
    expect(under).toBeLessThan(1);
    expect(lux(now(0.2, 0), 66)).toBeLessThan(under / 20);
    expect(lux(great, 0)).toBe(0);
  });

  it('comes from towards the oval, from a place short of it', () => {
    const a = now(0.6, 0);
    const up = at(a.equatorward - 5);
    const from = auroraOnLand(a, up, [0, 0, 1], [0, 1, 0], 6371).from;
    // (Over its horizon, towards the pole: along z more than the place's own up is.)
    expect(from[0] * up[0] + from[1] * up[1] + from[2] * up[2]).toBeGreaterThan(0);
    expect(from[2]).toBeGreaterThan(up[2]);
  });
});

describe('drawn on the real planet, in the eye', () => {
  it("steps each way through its layer over the ball, round both magnetic poles, its night side the brighter: no world's number in its text", () => {
    const gl = source('glAurora.ts');
    expect(gl).toContain('  vec2 outer = ball(u_eye, d, R + top + 80.0 * k_);');
    expect(gl).toContain('  return vec2(asin(min(1.0, abs(z))) - (0.5 - 0.5 * cos(round_)) * u_oval.z, round_);');
    expect(gl).toContain('    float side = (0.15 + 0.85 * (0.5 + 0.5 * cos(ov.y))) * (1.0 - smoothstep(2.6, 3.1, abs(ov.y)));');
    // (Its loop as long as is asked when it draws: a fixed one unrolled into a compile of seconds, lib/glAurora.ts.)
    expect(gl).toContain('  int steps = clamp(int(span / 10.0) + 16, 16, u_steps);');
    expect(gl).not.toMatch(/6371|6\.371/);
  });

  it("is added to the sky's own light before the eye's curve, and laid over the land from above its floor", () => {
    const sky = source('glSky360.ts');
    expect(sky).toContain('  beyond += moons + aurora * (1.0 - u_auroraOn.y);');
    expect(sky).toContain('  if (u_auroraOn.y > 0.5) c = 1.0 - (1.0 - min(c, vec3(1.0))) * (1.0 - asSeen(u_globe.z * aurora));');
    const trial = source('glTrial.ts');
    expect(trial).toContain('    this.sky.auroraOver = !!(from && a && from.y / 1000 > a.now.heights.floor);');
    expect(trial).toMatch(/seenFrom!\.y \/ 1000 > auroraSky\.now\.heights\.floor\)\n\s+this\.aurora\.overLand\(/);
  });

  it("lights the land as every other body does, and the eye's meter takes its light over the sky", () => {
    expect(source('world.ts')).toContain("  if (aurora && aurora.land[0] + aurora.land[1] + aurora.land[2] > 0) all.push({ at: aurora.from, light: aurora.land, kind: 'aurora', which: 0, bright: false });");
    expect(source('glSky360.ts')).toContain('      const aurora = g.aurora ? g.exposure * lum(g.aurora.sky) : 0;');
  });
});
