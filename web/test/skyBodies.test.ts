// Every body of the system that could be seen is drawn in the sky (the owner, 2026-12-14: "In the sky, every possibly visible bodys should be visible"; "get the
// other moons of the gas giants sorted out"): the giant's other moons, the world's sisters (heavens.ts, space.ts), and every other planet's moons wherever
// they are seen from, as bright as they are there (world.ts planetsFrom). docs/LOOK_RULES.md "The sky in 3D".
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { seededPlanet, starSystem, systemBodies } from '@stargate/shared';
import { heavensAt } from '../src/tuner/camera/heavens.ts';
import { RADIUS } from '../src/tuner/camera/globe.ts';
import { bodiesOf } from '../src/tuner/camera/space.ts';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');

describe('the giant\'s other moons, the world\'s sisters', () => {
  // (World 9's gate's world goes round a giant of 25,800 km with three other moons, 8 to 60 km.)
  const seed = 9;
  const env = seededPlanet(seed);
  const map = systemBodies(starSystem(env, seed), env, seed);
  const h = heavensAt(env, seed, 1765000000000, 10, 0);

  it('in its sky, each where the system map has it round the giant: never the world itself', () => {
    const giant = h.giant!;
    const sisters = map.bodies.filter((b) => b.role === 'moon' && b.parent === giant.id && b !== map.gate);
    expect(giant.moons.map((m) => m.id).sort()).toEqual(sisters.map((b) => b.id).sort());
    expect(giant.moons.map((m) => m.id)).not.toContain(map.gate.id);
    for (const m of giant.moons) {
      const body = sisters.find((b) => b.id === m.id)!;
      // (So far from the giant as its round's.)
      expect(Math.hypot(...m.at.map((c, i) => c - giant.at[i]!)) / 1.495978707e11).toBeCloseTo(body.orbit!.distance, 3);
    }
  });

  it('bodies of the system to fly by: carried with, kept from, the small ones the rocks they are, their planet the giant', () => {
    const bodies = bodiesOf(h, RADIUS);
    const sisters = bodies.filter((b) => b.key.startsWith('giantmoon'));
    expect(sisters).toHaveLength(h.giant!.moons.length);
    for (const b of sisters) expect([b.kind, b.of]).toEqual(['moon', -1]);
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain("b.of === undefined ? o.kind === 'home' : b.of < 0 ? o.kind === 'giant' : o.key === `planet${b.of}`");
    expect(trial).toContain("h.giant?.moons.forEach((m, i) => add(`giantmoon${i}`, m, 'giant'));");
    expect(source('world.ts')).toContain('g?.moons.forEach((m, i) => out.set(`giantmoon${i}`, groundFrameOf(m.axis, moonFace(m.axis, [g.at[0] - m.at[0], g.at[1] - m.at[1], g.at[2] - m.at[2]]))));');
  });
});

describe('every other planet\'s moons, wherever they are seen from', () => {
  it('drawn as bright as they are there, from the faintest star\'s light up; the giant\'s too, by its light', () => {
    const world = source('world.ts');
    expect(world).toMatch(/for \(const p of h\.planets\) \{\n    if \(p === held \|\| !p\.moons\.length\) continue;/);
    expect(world).toContain('for (const m of p.moons) asPlanet(m, { at: pAt, radius: p.radius, sun: p.sun, light: p.light, reflects: n.reflects, umbra });');
    expect(world).toContain('for (const m of giant.moons) asPlanet(m, { at: giant.at, radius: giant.radius, sun, light: 1, reflects: giant.face.mean, umbra: [0, 0, 0] });');
    // (Each left out under the faintest star drawn, as a planet is.)
    expect(world).toContain('if (lum(light.map((c, i) => c * star[i]!)) < FAINTEST) return onPlanet;');
  });
});
