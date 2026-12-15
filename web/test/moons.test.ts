// The moons as worlds of our own, drawn as they are (docs/real-sky-plan/11 phase 1; the owner: "Fix all those", of a moon's ground not turning and a moon
// drawn up close as a white egg, "Make moons real generated "planets" too"): each its world from its card, its ground baked as a planet's, drawn by the
// planets' program from space, round however near, its face to its planet, the eye metered by it. The page's own files read as text: they need a page.
import { readFileSync } from 'node:fs';
import { seededPlanet, starSystem, systemBodies, type Moon } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { MOON_GROUNDS, moonSeed, worldOfMoon, worldOfPlanet } from '../src/tuner/camera/otherWorld.ts';
import { dustPhase, heavensAt, lambertPhase, lawOf, moonPhase } from '../src/tuner/camera/heavens.ts';
import { moonFace, neighbourLight, neighboursFrom } from '../src/tuner/camera/neighbours.ts';
import { spreadOf } from '../src/tuner/camera/planetAir.ts';
import { FACE, globePlan } from '../src/tuner/camera/globeMap.ts';
import { SPIN_NEAR, groundFrameOf, groundTurn, spinMatching, spinShare, turnedAbout, turnedWith } from '../src/tuner/camera/jumperSpace.ts';
import { MATCHING_LEAST } from '../src/tuner/camera/jumperHud.ts';
import { worldMap } from '../src/tuner/camera/worldMap.ts';
import { bodiesOf, moonSphere } from '../src/tuner/camera/space.ts';
import { RADIUS } from '../src/tuner/camera/globe.ts';
import { openingClock, momentOf } from '../src/tuner/camera/dayClock.ts';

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

describe('a moon\'s ground turning under the jumper, matched (docs/real-sky-plan/11 phase 2)', () => {
  const R = 1_820_000;
  it('carried with its turning wholly within a few of its radii of its middle, none from twice that, smoothly between', () => {
    expect(spinShare(SPIN_NEAR * R, R)).toBe(1);
    expect(spinShare(0.5 * SPIN_NEAR * R, R)).toBe(1);
    expect(spinShare(2 * SPIN_NEAR * R, R)).toBe(0);
    expect(spinShare(1.5 * SPIN_NEAR * R, R)).toBeCloseTo(0.5, 12);
  });

  it('its turn from one beat to the next found from its ground as it lay and as it lies, so much of it as carries it', () => {
    const axis: [number, number, number] = [0, 0.6, 0.8];
    const face = moonFace(axis, [1, 0, 0]);
    const was = groundFrameOf(axis, face);
    const now = groundFrameOf(axis, turnedAbout(face, axis, 0.01));
    const t = groundTurn(was, now, 1);
    expect(t.angle).toBeCloseTo(0.01, 12);
    for (let i = 0; i < 3; i++) expect(t.way[i]).toBeCloseTo(axis[i]!, 9);
    expect(groundTurn(was, now, 0.25).angle).toBeCloseTo(0.0025, 12);
    expect(groundTurn(was, was, 1).angle).toBe(0);
  });

  it('carried, it stays over the same place of its ground: where it is, how it goes and which way it faces turned with it about its middle', () => {
    const axis: [number, number, number] = [0, 0, 1];
    const centre: [number, number, number] = [5e8, 0, 0];
    const turn = { way: axis, angle: Math.PI / 2 };
    const a = turnedWith({ p: [5e8 + 3e6, 0, 0], v: [10, 0, 0], q: [1, 0, 0, 0] }, centre, turn);
    expect(a.p[0]).toBeCloseTo(5e8, 3);
    expect(a.p[1]).toBeCloseTo(3e6, 3);
    expect(a.v[1]).toBeCloseTo(10, 9);
    // (Its nose, its own z, turned a quarter about the same axis: its own x now its y.)
    expect(a.q[0]).toBeCloseTo(Math.SQRT1_2, 12);
    expect(a.q[3]).toBeCloseTo(Math.SQRT1_2, 12);
  });

  it('its HUD says MATCHING GROUND SPIN while it is not carried wholly: how fast its ground goes there, how long as it closes', () => {
    const centre: [number, number, number] = [0, 0, 0];
    const spin = { way: [0, 0, 1] as [number, number, number], rate: 5e-3 };
    const p: [number, number, number] = [4.5 * R, 0, 0];
    const m = spinMatching(p, [-1000, 0, 0], centre, R, spin, 0.4, MATCHING_LEAST)!;
    expect(m.speed).toBeCloseTo(0.6 * 5e-3 * 4.5 * R, 3);
    expect(m.seconds).toBeCloseTo((4.5 - SPIN_NEAR) * R / 1000, 6);
    expect(spinMatching(p, [1000, 0, 0], centre, R, spin, 0.4, MATCHING_LEAST)!.seconds).toBeNull();
    expect(spinMatching(p, [0, 0, 0], centre, R, spin, 1, MATCHING_LEAST)).toBeNull();
    // (Over its pole its ground hardly goes: nothing told.)
    expect(spinMatching([0, 0, 4.5 * R], [0, 0, 0], centre, R, spin, 0.4, MATCHING_LEAST)).toBeNull();
  });

  it('so in the page: carried with its turning before it is flown, out in space and near the planet alike, its HUD by it', () => {
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain("const from = spunWith({ ...aloft!, p: along(aloft!.p, carriedBy(shipCarry), 1) }, 'land', heavens, (v) => v);");
    expect(trial).toContain('const from = spunWith({ ...shipFar, p: along(shipFar.p, carriedBy(shipCarry), 1) }, by.key, heavens, (v) => outOfLand(heavens, v));');
    expect(trial).toContain('return share > 0 ? turnedWith(a, shipCarry.at, { way: whole.way, angle: whole.angle * share }) : a;');
    expect(trial).toContain("h.moons.forEach((m, i) => out.set(`moon${i}`, groundFrameOf(m.axis, moonFace(m.axis, [-m.at[0], -m.at[1], -m.at[2]]))));");
    expect(trial).toContain("spinMatch ? { what: 'GROUND SPIN', ...spinMatch }");
  });
});

describe('a big moon\'s own page: its world, its sky from there (docs/real-sky-plan/11 phase 5; the owner: "Start phase 5")', () => {
  const seed = 3000;
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  const map = systemBodies(system, env, seed);
  const now = 1765000000000;
  const from = (id: string, longitude = 0.3) => ({ index: system.planets.indexOf(map.byId.get(map.byId.get(id)!.parent!)!.planet!), longitude, moon: id });
  // (World 3000's Moon b, 1,820 km, and Moon c, 1,250 km: moons of the gate's world, on their own planes in its sky.)
  const [b, c] = ['planet-3000-3-moon-2', 'planet-3000-3-moon-3'];

  it('its planet in its sky as far as the planet\'s own sky has it, the sun as big as from the planet, itself never among its planet\'s moons', () => {
    const gate = heavensAt(env, seed, now, 10, 0);
    const h = heavensAt(env, seed, now, 10, 0, from(b));
    const host = h.planets.find((p) => p.id === map.byId.get(b)!.parent)!;
    expect(host.far / 1000).toBeCloseTo(Math.hypot(...gate.moons.find((m) => m.id === b)!.at) / 1000, -1);
    expect(h.sunRadius).toBeCloseTo(gate.sunRadius, 9);
    expect(host.moons.map((m) => m.id)).not.toContain(b);
    expect(host.moons.map((m) => m.id)).toContain(c);
    expect(h.moons).toHaveLength(0);
    // (Its sister as far from it as it from its sister.)
    const toC = Math.hypot(...host.moons.find((m) => m.id === c)!.at);
    const back = heavensAt(env, seed, now, 10, 0, from(c)).planets.find((p) => p.id === host.id)!.moons.find((m) => m.id === b)!;
    expect(Math.hypot(...back.at) / 1000).toBeCloseTo(toC / 1000, -1);
  });

  it('locked to its planet as every page draws it: on its prime meridian\'s equator its planet straight up', () => {
    const h = heavensAt(env, seed, now, 0, 0, from(b, 0));
    const host = h.planets.find((p) => p.id === map.byId.get(b)!.parent)!;
    expect(host.way[1]).toBeGreaterThan(0.999);
  });

  it('a giant\'s moon: its giant in its sky once, as the giant it is where the system map gives it a face, else as every page draws it (its kind\'s disc, kept so for now)', () => {
    const moon = map.bodies.find((x) => x.role === 'moon' && x.world && x.world.radiusKm >= 300 && /giant/.test(map.byId.get(x.parent!)!.planet?.kind ?? ''))!;
    const h = heavensAt(env, seed, now, 10, 0, from(moon.id));
    expect((h.giant?.id === moon.parent ? 1 : 0) + h.planets.filter((p) => p.id === moon.parent).length).toBe(1);
  });

  it('its map made as a planet\'s is, from its own world', () => {
    const { map: m, placed } = worldMap(seed, {}, { body: b, at: null });
    expect(m.radiusKm).toBeCloseTo(1820, -1);
    expect(placed).toBeTruthy();
  }, 60_000);

  it('so in the page: its id asked for (big enough), the sky seen from it, no other world\'s page made while its own holds the eye but what goes round within it', () => {
    const planet = readFileSync(new URL('../src/tuner/camera/planet.ts', import.meta.url), 'utf8');
    expect(planet).toContain("const own = moonAsked ? (moonWorld && moonWorld.body.radiusKm * 1000 >= ROCK_UNDER ? moonWorld : null)");
    expect(planet).toContain('const gated = which === null;');
    expect(source('world.ts')).toContain("return { index: INDEX ?? MOON_OF!, longitude: up ? latLonOnPlanet(SEED, up)[1] : 0, ...(MOON ? { moon: MOON } : {}) };");
    const trial = source('CameraTrial.tsx');
    // (Within the page's own world's sphere only what goes round within it: its big moons.)
    expect(trial).toContain('const home = out < sphere * (MOON ? MOON_LEAVES : 1);');
    expect(trial).toContain('if (home && Math.hypot(...b.at) > sphere && !(leaving && b.key === roundKey)) continue;');
  });
});

describe('flown over to a big moon\'s page and back (docs/real-sky-plan/11 phase 5; the owner: "And go for Option A")', () => {
  const seed = 3000;
  const env = seededPlanet(seed);
  const h = heavensAt(env, seed, 1765005000000, 10, 0);
  const bodies = bodiesOf(h, RADIUS);

  it('each moon its id among the bodies; a big one\'s sphere as Hill has it, Moon b\'s some 16 of its radii, within its planet\'s', () => {
    const b = bodies.find((x) => x.id === 'planet-3000-3-moon-2')!;
    expect(b.kind).toBe('moon');
    const sphere = moonSphere(b, bodies);
    expect(sphere / b.radius).toBeGreaterThan(12);
    expect(sphere / b.radius).toBeLessThan(20);
    expect(sphere).toBeLessThan(Math.hypot(...b.at) / 3);
    expect(sphere).toBeLessThan(h.home.sphere);
    // (Its sphere among the bodies stays 0: the eye far out kept still from its planet, as before.)
    expect(b.sphere).toBe(0);
  });

  it('two pages of worlds whose days differ shown at the same moment (?moment=), the comparison of their drawings', () => {
    const moonEnv = worldOfMoon(seed, 'planet-3000-3-moon-2')!.env;
    const at = (e: typeof env) => momentOf(openingClock(e, 0, new URLSearchParams('moment=1765005000000')), 5000);
    expect(at(env)).toBe(at(moonEnv));
  });

  it('so in the page: a big moon made ahead heading for it, over within its sphere, its planet\'s going out past 1.1 of it; the eye handed with the ship', () => {
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain("const moon = b.kind === 'moon' && b.id !== undefined && b.id !== MOON && b.radius >= ROCK_UNDER;");
    expect(trial).toContain('if (home && Math.hypot(...b.at) > sphere && !(leaving && b.key === roundKey)) continue;');
    expect(trial).toContain('const over = moon ? moonSphere(b, bodies) / b.radius : b.key === roundKey && home ? 0 : SWAP_AT;');
    expect(trial).toContain('const home = out < sphere * (MOON ? MOON_LEAVES : 1);');
    expect(trial).toMatch(/const MOON_LEAVES = 1\.1;/);
    expect(trial).toContain("url.searchParams.set('body', b.id!);");
    expect(trial).toContain('following: { ...space, ...more(held.b), near: held.near, over: held.over, seen: r?.eyeSeen() ?? undefined },');
    const sky = readFileSync(new URL('../src/tuner/camera/glSky360.ts', import.meta.url), 'utf8');
    expect(sky).toContain('if (this.held !== null && exposure) this.adapt = this.held / exposure;');
    expect(readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8')).toContain('this.sky.held = v.eyeHeld ?? null;');
  });
});

describe('the two pages drawing each world alike at the handover (docs/real-sky-plan/11 phase 5, Option A)', () => {
  const read = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8');

  it('a moon\'s land from high up by its dust\'s law: over the disc seen, its whole as the ball\'s (its geometric albedo by its phase law)', () => {
    // (dustLit in TypeScript: Lommel and Seeliger's, twice, by its law over theirs.)
    const law = lawOf('rock');
    const dustLit = (mu0: number, mu: number, a: number) => ((2 * Math.max(mu0, 0)) / (Math.max(mu0, 0) + Math.max(mu, 1e-3))) * (moonPhase(a, law) / dustPhase(a));
    for (const deg of [0.5, 32, 90, 140]) {
      const a = (deg * Math.PI) / 180;
      // (Seen from far along -z, its sun towards +x at `a` from the eye: the mean over the disc seen.)
      const sun = [Math.sin(a), 0, Math.cos(a)];
      let sum = 0;
      const N = 200;
      for (let i = 0; i < N; i++)
        for (let j = 0; j < N; j++) {
          const [x, y] = [(2 * (i + 0.5)) / N - 1, (2 * (j + 0.5)) / N - 1];
          if (x * x + y * y >= 1) continue;
          const mu = Math.sqrt(1 - x * x - y * y);
          sum += dustLit(x * sun[0]! + y * sun[1]! + mu * sun[2]!, mu, a) * (4 / (N * N));
        }
      expect(sum / Math.PI, `${deg}`).toBeCloseTo(moonPhase(a, law), 2);
    }
    // (So at Moon b's 32 degrees from World 3000's side, under the eye 0.5 of a white ground's light, where the painted bands had 0.82.)
    const glsl = read('globeGlsl.ts');
    expect(glsl).toContain('float dustLit(float mu0, float mu, float a) {');
    expect(glsl).toContain('if (u_dust.z > 0.0) lit = mix(lit, dustLit(facing, dot(n, look), acos(clamp(dot(look, from), -1.0, 1.0))), u_dust.z);');
    expect(read('glTrial.ts')).toContain('if (u_dust.z > 0.0) lit = mix(lit, dustLit(big_, -dot(mesh, way), acos(clamp(-dot(u_sunTo, way), -1.0, 1.0))), u_dust.z);');
    expect(read('glSky360.ts')).toContain('this.dust && aloft ? smooth(DUST_FROM * RADIUS, DUST_TO * RADIUS, aloft.y) : 0');
    expect(read('world.ts')).toContain('export const homeDust = (): PhaseLaw | null => (MOON ? lawOf(');
    expect(read('CameraTrial.tsx')).toContain('dust: DUST,');
  });

  it('a planet with air by its phase as its own air lays its light: at a crescent its air forward round its limb, far over Lambert\'s', () => {
    const env = seededPlanet(3000);
    const n = neighboursFrom(starSystem(env, 3000), env, 3000, -1).find((x) => x.index === 3)!;
    const phase = (deg: number) => {
      const [s, f] = [spreadOf(n.air, n.lambert, n.mean, (deg * Math.PI) / 180), spreadOf(n.air, n.lambert, n.mean, 0)];
      return [s[0]! / f[0]!, s[1]! / f[1]!, s[2]! / f[2]!] as const;
    };
    // (Half lit, as Lambert's; World 3000 from Moon b's sphere, 148 degrees, some six times Lambert's.)
    expect(phase(90)[1] / lambertPhase(Math.PI / 2)).toBeGreaterThan(0.8);
    expect(phase(90)[1] / lambertPhase(Math.PI / 2)).toBeLessThan(1.2);
    expect(phase(148)[1] / lambertPhase((148 * Math.PI) / 180)).toBeGreaterThan(4);
    // (Its light so: its geometric albedo by that phase.)
    const light = neighbourLight(n, (148 * Math.PI) / 180, 1, 0.01, phase(148));
    expect(light[1]).toBeCloseTo(n.geometric[1] * phase(148)[1] * 1e-4, 12);
    const world = read('world.ts');
    expect(world).toContain('  if (!n.air || n.lambert || n.law) return null;');
    expect(world).toContain('neighbourLightsOf(h, all, planetReflects(), RADIUS, from, airPhase)');
    expect(world).toContain('light: neighbourLight(n, alpha, 1, wide, airPhase(n, alpha))');
  }, 60_000);

  it('the eye handed with the ship settles to the page\'s own reading slowly once let go; &eye= holds it, to set two pages side by side', () => {
    const sky = read('glSky360.ts');
    expect(sky).toContain('export const SETTLE = { tau: 6, for: 20 } as const;');
    expect(sky).toContain('const k = 1 - Math.exp(-dt / (this.held === null && this.settling > 0 ? SETTLE.tau : want < this.adapt ? 0.3 : 0.9));');
    expect(read('CameraTrial.tsx')).toContain("eyeHeld: cameByShip ? (cameBy!.follow?.()?.seen ?? null) : asked.has('eye') ? number('eye', 1) : null,");
  });
});
