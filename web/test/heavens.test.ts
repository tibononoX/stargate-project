// The sky's bodies where they really are (src/tuner/camera/heavens.ts, docs/REAL_SKY_PLAN.md): the planet turning on its axis as it goes round its
// star, its moons on their own orbits; what the gate's sky shows of them agrees with the game's own sky where it should (the hour, the sun's path,
// the moons' phases), and is what the bodies make of it elsewhere (their planes, their sizes, their eclipses).
import { bodyAt, seededPlanet, skyClock, skyTraits, yearOf, yearPhase, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { covered, heavensAt, laplaceAxis, litShare, seenMiddle, sunOnMoon } from '../src/tuner/camera/heavens.ts';

const RAD = Math.PI / 180;
const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
const WORLDS = [3000, 68, 99, 7, 12, 451].map((seed) => ({ seed, env: seededPlanet(seed) }));
/** Moments through a year of each, at every hour. */
const momentsOf = (env: Environment) => Array.from({ length: 40 }, (_, i) => 1.7e12 + i * env.day.minutes * 60_000 * 2.37);

describe('the heavens', () => {
  it("keep the land's axes square, right-handed, turning with the planet", () => {
    for (const { seed, env } of WORLDS) {
      const [a, b] = momentsOf(env);
      const h = heavensAt(env, seed, a!, env.day.latitude, 0.7);
      const [x, y, z] = h.axes;
      for (const v of h.axes) expect(Math.hypot(...v)).toBeCloseTo(1, 9);
      expect(dot(x, y)).toBeCloseTo(0, 9);
      expect(dot(y, z)).toBeCloseTo(0, 9);
      // (x × y = z.)
      expect(x[1] * y[2] - x[2] * y[1]).toBeCloseTo(z[0], 9);
      expect(heavensAt(env, seed, b!, env.day.latitude, 0.7).axes[1]).not.toEqual(y);
    }
  });

  it("put the sun where the game's sky has it at its hour, its height through the year the real one's (asin(sin tilt sin λ), the 2D's a sine)", () => {
    for (const { seed, env } of WORLDS) {
      for (const t of momentsOf(env)) {
        const clock = skyClock(env, seed, t);
        const tilt = yearOf(env, seed).tilt * RAD;
        const declination = Math.asin(Math.sin(tilt) * Math.sin(2 * Math.PI * yearPhase(env, seed, t))) / RAD;
        const sun = env.day.locked === undefined ? bodyAt((clock.phase - 0.5) * 2 * Math.PI, declination, env.day.latitude) : clock.sun;
        const h = heavensAt(env, seed, t, env.day.latitude, 0);
        expect(Math.asin(h.sun[1]) / RAD).toBeCloseTo(sun.altitude, 1);
        // (Facing as the 2D's: x its across, -z its ahead.)
        if (Math.cos(sun.altitude * RAD) > 0.2) {
          expect(h.sun[0]).toBeCloseTo(sun.across, 1);
          expect(-h.sun[2]).toBeCloseTo(sun.ahead, 1);
        }
      }
    }
  });

  it("keep the stars still among the bodies: a turn of the gate's view turns its land, not the sun's way there", () => {
    const { seed, env } = WORLDS[0]!;
    const t = momentsOf(env)[3]!;
    const [a, b] = [heavensAt(env, seed, t, env.day.latitude, 0), heavensAt(env, seed, t, env.day.latitude, 1.1)];
    const inSystem = (h: typeof a, v: readonly number[]) => [0, 1, 2].map((k) => h.axes[0][k]! * v[0]! + h.axes[1][k]! * v[1]! + h.axes[2][k]! * v[2]!);
    inSystem(a, a.sun).forEach((c, k) => expect(c).toBeCloseTo(inSystem(b, b.sun)[k]!, 9));
  });

  it("light the moons as the game's sky has them: new and full at the same moments, waxing the same", () => {
    for (const { seed, env } of WORLDS.filter((w) => w.env.moons > 0)) {
      for (const t of momentsOf(env)) {
        const sky = skyClock(env, seed, t);
        const h = heavensAt(env, seed, t, env.day.latitude, 0);
        h.moons.forEach((m, i) => {
          // (From the planet's middle: within its own plane's lean of the 2D's.)
          expect(litShare(m.at, [0, 0, 0], h.sun)).toBeCloseTo(sky.moons[i]!.illumination, 1);
          expect(m.elongation < Math.PI).toBe(sky.moons[i]!.waxing);
        });
      }
    }
  });

  it('keep each moon as far off and as big as the system map has it, its size in the sky the game sky’s', () => {
    for (const { seed, env } of WORLDS.filter((w) => w.env.moons > 0)) {
      const h = heavensAt(env, seed, momentsOf(env)[0]!, env.day.latitude, 0);
      const traits = skyTraits(seed, env.moons).moons;
      expect(h.moons).toHaveLength(env.moons);
      h.moons.forEach((m, i) => {
        const far = Math.hypot(...m.at);
        // (Its radius over its distance: the Sun's from Earth times its size, as gateMoons makes it.)
        expect(m.radius / far / 0.00465).toBeCloseTo(traits[i]!.size, 2);
      });
    }
  });

  it("lean each moon's plane between its world's equator and its orbit: the near by the equator, the far by the orbit", () => {
    const axis: [number, number, number] = [Math.sin(25 * RAD), 0, Math.cos(25 * RAD)];
    const orbit: [number, number, number] = [0, 0, 1];
    const lean = (km: number) => Math.acos(dot(laplaceAxis(axis, orbit, km, 6371, 1.496e8, 3e-6), axis)) / RAD;
    expect(lean(20_000)).toBeLessThan(0.5);
    expect(lean(2_000_000)).toBeGreaterThan(24.5);
    expect(lean(60_000)).toBeGreaterThan(lean(30_000));
  });

  it('darken a moon in its world’s shadow, and hide the sun behind a moon as much as their discs meet', () => {
    const sun: [number, number, number] = [1, 0, 0];
    const R = 6.371e6;
    expect(sunOnMoon([-3.8e8, 0, 0], 1.7e6, sun, 0.00465, R)).toBe(0);
    expect(sunOnMoon([-3.8e8, 2e7, 0], 1.7e6, sun, 0.00465, R)).toBe(1);
    expect(sunOnMoon([3.8e8, 0, 0], 1.7e6, sun, 0.00465, R)).toBe(1);
    const half = sunOnMoon([-3.8e8, 6.4e6, 0], 1.7e6, sun, 0.00465, R);
    expect(half).toBeGreaterThan(0.2);
    expect(half).toBeLessThan(0.8);
    expect(covered(0.0047, 0.0049, 0)).toBe(1);
    expect(covered(0.0047, 0.0049, 0.01)).toBe(0);
    expect(covered(0.0047, 0.0023, 0)).toBeCloseTo(0.24, 2);
    expect(covered(0.0047, 0.0047, 0.0047)).toBeCloseTo(0.391, 2);
  });
});

describe("the gate's world's own axes, seen from its land (gateBasis: Play in 3D's system map lays its ground by them)", () => {
  it('are those heavensAt turns the land by, at any latitude, facing and hour', async () => {
    const { gateBasis, heavensAt } = await import('../src/tuner/camera/heavens.ts');
    const { seededPlanet, starSystem, systemBodies, cross3 } = await import('@stargate/shared');
    for (const [seed, latitude, facing, now] of [
      [3000, 23, 0.4, 1.8e12],
      [7, -41, 2.9, 1.9e12],
      [123, 0.5, -1.2, 2.1e12],
    ] as const) {
      const env = seededPlanet(seed);
      const gate = systemBodies(starSystem(env, seed), env, seed).gate;
      const { axes } = heavensAt(env, seed, now, latitude, facing);
      const into = (v: readonly number[]) => axes.map((a) => a[0] * v[0]! + a[1] * v[1]! + a[2] * v[2]!);
      const b = gateBasis(latitude, facing);
      const meridian = gate.facing(now);
      for (const [mine, theirs] of [
        [b.axis, into(gate.axis)],
        [b.meridian, into(meridian)],
        [b.east, into(cross3(gate.axis, meridian))],
      ] as const)
        for (let i = 0; i < 3; i++) expect(mine[i]).toBeCloseTo(theirs[i]!, 6);
    }
  });
});

describe('the sun\'s glare from what is seen of it (the owner, 2026-12-14: "The sun glows through that giant")', () => {
  const angle = (a: readonly number[], b: readonly number[]) => Math.acos(Math.min(1, a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!));
  const way = (deg: number): [number, number, number] => [Math.sin((deg * Math.PI) / 180), 0, Math.cos((deg * Math.PI) / 180)];
  const sun: [number, number, number] = [0, 0, 1];
  const r = 0.0129;

  it('from its middle with nothing before it, or all of it hidden', () => {
    expect(seenMiddle(sun, r, [])).toEqual(sun);
    expect(seenMiddle(sun, r, [{ way: way(30), radius: 0.1 }])).toEqual(sun);
    expect(seenMiddle(sun, r, [{ way: sun, radius: 2 * r }])).toEqual(sun);
  });

  it('half of it hidden: from the middle of the half seen, 4/(3 pi) of its radius out', () => {
    // (A disc so big its edge is near straight, through the sun's middle.)
    const big = 0.5;
    const m = seenMiddle(sun, r, [{ way: way(-(big * 180) / Math.PI), radius: big }]);
    expect(m[0]).toBeGreaterThan(0);
    expect(angle(m, sun) / r).toBeCloseTo(4 / (3 * Math.PI), 1);
  });

  it('world 9\'s giant before it, its edge alone showing: from that edge, past the giant\'s limb, never within it', () => {
    // (As measured in the browser: the sun 0.74 degrees wide in radius, the giant 13.73, their middles 13.13 apart; 95 % of the sun hidden.)
    const giant = { way: way(-13.13), radius: (13.73 * Math.PI) / 180 };
    const m = seenMiddle(sun, r, [giant]);
    expect(angle(m, giant.way)).toBeGreaterThan(giant.radius);
    expect(angle(m, sun)).toBeLessThan(r);
    expect(covered(r, giant.radius, angle(giant.way, sun))).toBeGreaterThan(0.9);
  });

  it('so in the sky: every program\'s glare round it, worked out from the moons and the giant before the sun', () => {
    const read = (f: string) => readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8');
    const sky = read('glSky360.ts');
    expect(sky).toContain('  float off = max(0.3, degrees(acos(clamp(dot(d, u_glareWay), -1.0, 1.0))));');
    expect(sky).toContain('    if (u.u_glareWay) gl.uniform3fv(u.u_glareWay, glare ?? sun);');
    const world = read('world.ts');
    expect(world).toContain('glare: local(seenMiddle(h.sun, h.sunRadius, covers))');
    expect(world).toContain('    covers.push({ way, radius: Math.asin(wide) });');
    expect(world).toContain('    glare: skyWay(clock.glare),');
  });
});
