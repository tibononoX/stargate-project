// The moons as worlds of our own, drawn as they are (docs/real-sky-plan/11 phase 1; the owner: "Fix all those", of a moon's ground not turning and a moon
// drawn up close as a white egg, "Make moons real generated "planets" too"): each its world from its card, its ground baked as a planet's, drawn by the
// planets' program from space, round however near, its face to its planet, the eye metered by it. The page's own files read as text: they need a page.
import { readFileSync } from 'node:fs';
import { seededPlanet, starSystem, systemBodies, type Moon } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { MOON_GROUNDS, moonSeed, worldOfMoon, worldOfPlanet } from '../src/tuner/camera/otherWorld.ts';
import { heavensAt } from '../src/tuner/camera/heavens.ts';
import { moonFace } from '../src/tuner/camera/neighbours.ts';
import { FACE, globePlan } from '../src/tuner/camera/globeMap.ts';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');
const T = 1.765e12;
const moonsOf = (seed: number) => {
  const env = seededPlanet(seed);
  return { env, moons: systemBodies(starSystem(env, seed), env, seed).bodies.filter((b) => b.role === 'moon' && b.world) };
};
const len = (v: readonly number[]) => Math.hypot(v[0]!, v[1]!, v[2]!);
const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;

describe('each moon a world of our own (docs/real-sky-plan/11 phase 1)', () => {
  it('its world from its card: its ground by its kind, its air a haze moon\'s alone, its size and pull the card\'s, its day one of its rounds', () => {
    let seen = 0;
    for (const seed of [3000, 10, 42, 741]) {
      const { env, moons } = moonsOf(seed);
      for (const m of moons) {
        const own = worldOfMoon(seed, m.id)!;
        const card = m.world as Moon;
        const kind = MOON_GROUNDS[m.surface ?? 'rock'];
        expect(own.env.biome).toBe(kind.biome);
        expect(own.env.variant).toBe(kind.variant);
        expect(own.body.radiusKm).toBe(card.radiusKm);
        expect(own.body.gravity).toBe(card.gravity);
        expect(own.env.giant).toBe('none');
        if (m.surface !== 'haze') expect(own.env.atmosphere.pressure).toBe(0);
        // (Locked, every moon of the card's: one turn in one of its rounds, at the game's pace as every world's.)
        expect(card.day).toBeNull();
        expect(own.env.day.minutes).toBeCloseTo(card.days * env.day.minutes, 6);
        seen++;
      }
    }
    expect(seen).toBeGreaterThan(10);
  });

  it('its own seed, the same each time and apart from its sisters\'; none for what is no moon', () => {
    const { moons } = moonsOf(3000);
    const seeds = moons.map((m) => moonSeed(3000, m.id));
    expect(moons.map((m) => moonSeed(3000, m.id))).toEqual(seeds);
    expect(new Set(seeds).size).toBe(seeds.length);
    expect(worldOfMoon(3000, 'nothing')).toBeNull();
    // (A planet's own world is still worldOfPlanet's.)
    expect(worldOfMoon(3000, starSystem(seededPlanet(3000), 3000).planets[0]!.id)).toBeNull();
    expect(worldOfPlanet).toBeTypeOf('function');
  });

  it('its land\'s map made as a planet\'s, however small (seed 3000\'s 1,820 km moon and an 11 km one)', () => {
    for (const [seed, id] of [[3000, 'planet-3000-3-moon-2'], [10, 'planet-10-2-2']] as const) {
      const own = worldOfMoon(seed, id)!;
      const { map } = globePlan(own.env, own.seed, own.body, 4.5, FACE, {}, own.orbit);
      expect(map).toBeTruthy();
    }
  }, 20_000);

  it('in the sky each moon known by its id on the system map, and its axis: the gate\'s world\'s their own planes\', another planet\'s its planet\'s', () => {
    for (const seed of [3000, 10]) {
      const { env, moons } = moonsOf(seed);
      const ids = new Set(moons.map((m) => m.id));
      const h = heavensAt(env, seed, T, env.day.latitude, 0);
      expect(h.moons.length).toBeGreaterThan(0);
      for (const m of [...h.moons, ...h.planets.flatMap((p) => p.moons)]) {
        expect(ids.has(m.id)).toBe(true);
        expect(len(m.axis)).toBeCloseTo(1, 9);
      }
    }
  });

  it('its face to its planet: its prime meridian the way to it, square to its axis', () => {
    const axis = [0, 0.6, 0.8];
    const toPlanet = [3, 1, -2];
    const m = moonFace(axis, toPlanet);
    expect(len(m)).toBeCloseTo(1, 12);
    expect(dot(m, axis)).toBeCloseTo(0, 12);
    expect(dot(m, toPlanet)).toBeGreaterThan(0);
    // (As it goes round, its face goes round with the way to its planet: the way to it a quarter of a round on about its axis, its face a quarter of a
    // turn on, about the same axis.)
    const turned = [axis[1]! * m[2] - axis[2]! * m[1], axis[2]! * m[0] - axis[0]! * m[2], axis[0]! * m[1] - axis[1]! * m[0]];
    const later = moonFace(axis, turned.map((c, i) => c * 5 + axis[i]! * 2));
    expect(dot(m, later)).toBeCloseTo(0, 12);
    for (let i = 0; i < 3; i++) expect(later[i]).toBeCloseTo(turned[i]!, 12);
  });

  it('so in the page: its ground asked for and baked by its id, drawn by the planets\' program from space, round however near, the eye metered by it', () => {
    const world = source('world.ts');
    expect(world).toContain('h.moons.forEach((m, i) => asPlanet(m, { at: [0, 0, 0], radius: RADIUS, sun: h.sun, light: 1, reflects: planetReflects(), umbra }, i));');
    expect(world).toContain('ground: g ? { slot: 0, of: g, turn: groundTurn(m.axis, faces, g.frame) } : null,');
    expect(world).toContain('if (m.ground) m.ground = { ...m.ground, slot: MOON_SLOT + k };');
    expect(world).toContain('for (const p of list) if (p.near && p !== widest) p.near = null;');
    expect(world).toContain('if (!p.ground && px >= GROUND_FROM) neighbourGroundOf(SYSTEM_SEED, p.moon, true);');
    expect(source('maps/groundWorker.ts')).toContain("const own = typeof neighbour === 'string' ? worldOfMoon(seed, neighbour) : neighbourOf(system, env, seed, neighbour).own;");
    const sky = source('glSky360.ts');
    expect(sky).toContain('vec3 n_ = normalize(way * (along_ - sr_ * sqrt(max(0.0, 1.0 - q_ * q_))) - p_.xyz);');
    expect(sky).toContain('float mu_ = clamp(-dot(n_, way), 0.0, 1.0);');
    expect(sky).toContain('.filter((_, i) => !(sky.planets ?? []).some((p) => p.ownMoon === i));');
    expect(sky).toContain('ground: Math.max(ground, ...(sky.planets ?? []).filter((p) => p.moon !== undefined).map(disc)), land, sun }');
    expect(sky).toContain('const day = sky.sunLight !== undefined ? lum(sunThroughEye(air).map((c, i) => c * g.star[i]!)) * sky.sunLight * (1 - 0.98 * this.view.eclipsed) : lum(landLit);');
  });
});
