import { ATMOSPHERE_PRESETS, BIOMES, deriveEnvironment, type Environment, type SkyClock } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { airMass, skyLook, starColor } from '../src/lib/atmosphere.ts';
import { frontClipPath, midClipPath, midRidge, ridgeAt } from '../src/lib/landscape.ts';
import { RING_BOTTOM, buildMount } from '../src/lib/mount.ts';
import { buildScene, plantColor } from '../src/lib/scene.ts';

const COLORS = { front: 'rgb(60, 120, 50)', mid: 'rgb(80, 140, 70)', sky: '#87ceeb' };
const base: Environment = { ...deriveEnvironment(4242, COLORS), sky: 'atmosphere', moons: 0 };
const world = (preset: keyof typeof ATMOSPHERE_PRESETS, insolation = 1, temperature = 5778): Environment => ({
  ...base,
  atmosphere: { ...ATMOSPHERE_PRESETS[preset].atmosphere, clouds: 0 },
  star: { temperature, insolation },
});
const at = (altitude: number): SkyClock => ({ phase: 0.5, hour: 12, sun: { altitude, across: 0.5 }, moons: [], starRotation: 0 });
const rgb = (css: string) => css.match(/\d+/g)!.slice(0, 3).map(Number) as [number, number, number];
const zenith = (env: Environment, altitude: number) => rgb(skyLook(env, at(altitude)).stops[0]!.color);
const horizon = (env: Environment, altitude: number) => rgb(skyLook(env, at(altitude)).stops.at(-1)!.color);

describe('the atmosphere', () => {
  it('makes an Earth sky blue by day, orange at the horizon at sunset, dark at night', () => {
    const [r, g, b] = zenith(world('earth'), 60);
    expect(b).toBeGreaterThan(g);
    expect(g).toBeGreaterThan(r);
    const [hr, hg, hb] = horizon(world('earth'), 0);
    expect(hr).toBeGreaterThan(hg);
    expect(hg).toBeGreaterThan(hb);
    expect(Math.max(...zenith(world('earth'), -25))).toBeLessThan(40);
  });

  it('turns a dusty CO₂ sky butterscotch and an airless one black', () => {
    const [r, g, b] = zenith(world('mars', 0.43), 50);
    expect(r).toBeGreaterThan(g);
    expect(g).toBeGreaterThan(b);
    expect(zenith(world('airless'), 60)).toEqual([0, 0, 0]);
    expect(skyLook(world('airless'), at(60)).stars).toBe(1);
  });

  it('tints a Titan-like haze orange, a red dwarf\'s sunlight orange', () => {
    const [r, , b] = zenith(world('titan', 0.011), 60);
    expect(r).toBeGreaterThan(b);
    const [sr, sg, sb] = starColor(3200);
    expect(sr).toBeGreaterThan(sg);
    expect(sg).toBeGreaterThan(sb);
  });

  it('lights the land white at an Earth noon, darker and warmer near sunset', () => {
    expect(skyLook(world('earth'), at(60)).light).toEqual({ r: 255, g: 255, b: 255 });
    const dusk = skyLook(world('earth'), at(1)).light;
    expect(dusk.r).toBeLessThan(200);
    expect(skyLook(world('earth'), at(-30)).night).toBe(1);
  });

  it('shows the painted sky by day and the computed one at night', () => {
    const painted = { ...world('earth'), sky: 'painted' as const };
    expect(skyLook(painted, at(50)).computedOpacity).toBe(0);
    expect(skyLook(painted, at(-20)).computedOpacity).toBe(1);
    expect(skyLook(world('earth'), at(50)).computedOpacity).toBe(1);
  });

  it('uses real air masses', () => {
    expect(airMass(90)).toBeCloseTo(1, 2);
    expect(airMass(0)).toBeGreaterThan(35);
  });
});

describe('the biome scene', () => {
  const scene = (biome: Environment['biome'], over: Partial<Parameters<typeof buildScene>[0]> = {}) =>
    buildScene({ seed: 4242, environment: { ...base, biome }, colors: COLORS, width: 1920, height: 1080, viewportWidth: 1920, viewportHeight: 1080, temperature: 15, ...over });

  it('is the same for the same planet, different for another seed', () => {
    expect(scene('forest')).toEqual(scene('forest'));
    expect(scene('forest', { seed: 4243 }).details).not.toEqual(scene('forest').details);
  });

  it('draws something for every biome', () => {
    for (const biome of BIOMES) {
      const s = scene(biome);
      expect(s.details.length + s.far.length, biome).toBeGreaterThan(0);
      for (const shape of [...s.details, ...s.far, ...s.glow]) expect(shape.d, biome).not.toMatch(/NaN|undefined/);
    }
  });

  it('keeps the old hills exactly: same clip paths for the same seed', () => {
    expect(midClipPath(12487, 1920)).toBe(midClipPath(12487, 1920));
    const ridge = midRidge(12487, 1920);
    expect(ridgeAt(ridge, 0)).toBe(ridge[0]!.y);
    expect(ridgeAt(ridge, 5)).toBe((ridge[0]!.y + ridge[1]!.y) / 2);
    expect(frontClipPath(12487, 1920)).toMatch(/^polygon\(0% 5\d%/);
  });

  it('draws less with less detail, and nothing in the air of an airless world', () => {
    const count = (s: ReturnType<typeof scene>) => s.details.reduce((n, d) => n + d.d.split('Z').length, 0);
    expect(count(scene('forest', { environment: { ...base, biome: 'forest', detail: 0.2 } }))).toBeLessThan(count(scene('forest')));
    const airless = scene('rocky', { environment: { ...base, biome: 'rocky', atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere } });
    expect(airless.clouds).toEqual([]);
    expect(airless.aurora).toBeNull();
  });

  it('snows on ice worlds, rains on warm wet ones', () => {
    expect(scene('ice').particles.some((p) => p.kind === 'snow')).toBe(true);
    const wet = { ...base, biome: 'jungle' as const, atmosphere: { ...base.atmosphere, clouds: 0.9, pressure: 1, gases: { ...base.atmosphere.gases, h2o: 0.04 } } };
    expect(scene('jungle', { environment: wet, temperature: 25 }).particles.some((p) => p.kind === 'rain')).toBe(true);
  });

  it('greens plants under the Sun, darkens them under red dwarfs', () => {
    const sun = plantColor(5800);
    expect(sun.g).toBeGreaterThan(sun.r);
    const dwarf = plantColor(3000);
    expect(dwarf.r + dwarf.g + dwarf.b).toBeLessThan(sun.r + sun.g + sun.b);
  });
});

describe('what the gate stands on', () => {
  const gate = { cx: 960, top: 54, size: 650 };
  const mount = (m: Environment['mount']) => buildMount({ seed: 7, environment: { ...base, mount: m }, gate, width: 1920, height: 1080 });
  const groundTop = (clip: string, x: number) => {
    const points = [...clip.matchAll(/([\d.]+)px ([\d.]+)px/g)].map((p) => [Number(p[1]), Number(p[2])] as const);
    return points.reduce((best, p) => (Math.abs(p[0] - x) < Math.abs(best[0] - x) ? p : best))[1];
  };
  const ringBottom = gate.top + RING_BOTTOM * gate.size;

  it('sinks the ring in a rise of ground drawn in front of it', () => {
    const m = mount('buried');
    expect(m.inFront).toBe(true);
    expect(groundTop(m.ground, gate.cx)).toBeLessThan(ringBottom - 0.05 * gate.size);
    expect(groundTop(m.ground, 0)).toBeGreaterThan(ringBottom);
  });

  it('stands it on a stone platform with steps, behind it, on ground below the steps', () => {
    const m = mount('ramp');
    expect(m.inFront).toBe(false);
    expect(m.shapes.filter((s) => s.fill === 'stoneTop').length).toBeGreaterThan(6);
    expect(groundTop(m.ground, gate.cx)).toBeGreaterThan(ringBottom + 0.15 * gate.size);
  });

  it('follows the gate and has no broken numbers', () => {
    for (const m of [mount('ramp'), mount('buried')]) {
      expect(m.ground).not.toMatch(/NaN/);
      for (const s of m.shapes) expect(s.d).not.toMatch(/NaN|undefined/);
    }
    const small = buildMount({ seed: 7, environment: { ...base, mount: 'buried' }, gate: { cx: 187, top: 49, size: 375 }, width: 1920, height: 1080 });
    expect(groundTop(small.ground, 187)).toBeLessThan(49 + RING_BOTTOM * 375);
  });
});
