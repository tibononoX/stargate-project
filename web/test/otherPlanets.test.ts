// Down to the other planets of a star system (docs/real-sky-plan/10 phase 8): a page whose world is another planet (camera/planet.ts `?body=`,
// otherWorld.ts, worldMap.ts), its sky from there (heavens.ts From), drawn as every page of its system draws it (world.ts, neighbours.ts planetAsSeen); the
// world ahead made unseen and the ship handed over to it (voyage.ts, CameraTrial.tsx: read as text, they need a page).
import { readFileSync } from 'node:fs';
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { heavensAt, hourFrom, type Heavens, type V3 } from '../src/tuner/camera/heavens.ts';
import { groundTurn, neighbourOf, neighboursFrom, planetAsSeen, turned } from '../src/tuner/camera/neighbours.ts';
import { latLonOnPlanet, neighbourFrame, systemOfPlanet, wayOnPlanet, worldOfPlanet } from '../src/tuner/camera/otherWorld.ts';
import { dangersOf, drawnOf, placeAt } from '../src/tuner/camera/place.ts';
import { HOME_DISC, latLonUnder, outOfLand } from '../src/tuner/camera/space.ts';
import { worldMap } from '../src/tuner/camera/worldMap.ts';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');
const T = 1.765e12;
/** Seed 10: its gate's world its fifth planet, its seventh a dusty rocky world with two moons (as phase 7 looked at it). */
const SEED = 10;
const BODY = 6;
const ENV = seededPlanet(SEED);
const SYSTEM = starSystem(ENV, SEED);
const GATE = SYSTEM.planets.findIndex((p) => p.gate);
const near = (a: readonly number[], b: readonly number[], digits = 6) => [0, 1, 2].forEach((i) => expect(a[i]).toBeCloseTo(b[i]!, digits));
const len = (v: readonly number[]) => Math.hypot(v[0]!, v[1]!, v[2]!);
const minus = (a: readonly number[], b: readonly number[]): V3 => [a[0]! - b[0]!, a[1]! - b[1]!, a[2]! - b[2]!];
const plus = (a: readonly number[], b: readonly number[]): V3 => [a[0]! + b[0]!, a[1]! + b[1]!, a[2]! + b[2]!];
/** Where a planet of `h` is from its home's middle, in the system's axes, m. */
const atOf = (h: Heavens, index: number) => {
  const p = h.planets.find((q) => q.index === index)!;
  return outOfLand(h, p.way.map((c) => c * p.far));
};

describe('another planet as a world of its own (phase 8)', () => {
  it('is the world its ground is painted from: neighbourOf\'s own; none for a giant, nor for the gate\'s world', () => {
    expect(GATE).toBe(4);
    for (const [i, p] of SYSTEM.planets.entries()) {
      const own = worldOfPlanet(SEED, i);
      if (p.gate || p.kind === 'gas giant' || p.kind === 'ice giant') expect(own).toBeNull();
      else expect(own).toEqual(neighbourOf(SYSTEM, ENV, SEED, i).own);
    }
    const own = worldOfPlanet(SEED, BODY)!;
    // (A desert by its thin dusty air; where one stands on it its place's biome, worked out as a gate's is.)
    expect(own.env.biome).toBe('desert');
    expect(own.body.radiusKm).toBe(7327);
  });

  it('lays a place on its map by its latitude and its longitude east of its prime meridian, and back', () => {
    const { seed } = worldOfPlanet(SEED, BODY)!;
    for (const [lat, lon] of [[0, 0], [0.3, -2], [-1.2, 2.9], [1.5, 0.7]] as const) {
      const way = wayOnPlanet(seed, lat, lon);
      expect(len(way)).toBeCloseTo(1, 12);
      const [la, lo] = latLonOnPlanet(seed, way);
      expect(la).toBeCloseTo(lat, 10);
      expect(lo).toBeCloseTo(lon, 10);
    }
    // (Its prime meridian at its equator: its frame's first column.)
    near(wayOnPlanet(seed, 0, 0), neighbourFrame(seed).slice(0, 3), 12);
  });

  it('comes down where it is asked: its place there, told as a gate\'s is', () => {
    const own = worldOfPlanet(SEED, BODY)!;
    const way = wayOnPlanet(own.seed, -0.2, 1.1);
    const { map, placed } = worldMap(SEED, {}, { body: BODY, at: way });
    near(placed.up, way, 9);
    expect(placed.latitude).toBeCloseTo((-0.2 * 180) / Math.PI, 6);
    expect(map.radiusKm).toBe(own.body.radiusKm);
    const again = placeAt(map, own.env, own.body.gravity, dangersOf(own.env, systemOfPlanet(SYSTEM, own)), drawnOf(map), way);
    expect(again).toEqual(placed);
    expect(['rocky', 'desert', 'volcanic', 'ice']).toContain(placed.biome);
    // (A whole planet's map made and placed on twice: some 3 s warm, more cold, all the more when the machine is busy; 15 s on 2026-12-15 before
    // globeMap.ts facePoint was made cheap.)
  }, 30_000);
});

describe('its sky, from there (phase 8)', () => {
  const lat = -0.2;
  const lon = 1.1;
  const gate = heavensAt(ENV, SEED, T, ENV.day.latitude, 0);
  const there = heavensAt(ENV, SEED, T, (lat * 180) / Math.PI, 0, { index: BODY, longitude: lon });

  it('has the system\'s other planets where they are, the gate\'s world among them, itself not', () => {
    expect(there.planets.map((p) => p.index)).toContain(GATE);
    expect(there.planets.map((p) => p.index)).not.toContain(BODY);
    const from = atOf(gate, BODY);
    for (const p of gate.planets) {
      if (p.index === BODY) continue;
      const seen = atOf(there, p.index);
      const want = minus(atOf(gate, p.index), from);
      near(seen.map((c) => c / len(want)), want.map((c) => c / len(want)), 9);
    }
    // (And the gate's world: where the planet is from it, the other way.)
    near(atOf(there, GATE).map((c) => c / len(from)), from.map((c) => -c / len(from)), 9);
    // (Their light beside its own: the gate's world gets so much more, nearer its star.)
    expect(there.planets.find((p) => p.index === GATE)!.light).toBeCloseTo(SYSTEM.planets[GATE]!.insolation / SYSTEM.planets[BODY]!.insolation, 9);
  });

  it('stands on it where asked: the land\'s up its place\'s, by the planet\'s axis and its prime meridian as the system turns it', () => {
    const p = gate.planets.find((q) => q.index === BODY)!;
    const [axis, meridian] = [outOfLand(gate, p.axis), outOfLand(gate, p.meridian)];
    const east = [axis[1] * meridian[2] - axis[2] * meridian[1], axis[2] * meridian[0] - axis[0] * meridian[2], axis[0] * meridian[1] - axis[1] * meridian[0]];
    const up = [0, 1, 2].map((i) => Math.cos(lat) * (Math.cos(lon) * meridian[i]! + Math.sin(lon) * east[i]!) + Math.sin(lat) * axis[i]!);
    near(outOfLand(there, [0, 1, 0]), up, 9);
    // (Its sun: the same way from anywhere on it.)
    near(outOfLand(there, there.sun), outOfLand(gate, p.sun), 6);
    // (Its sun bigger as it is nearer its star than the gate's world, or smaller.)
    expect(there.sunRadius / gate.sunRadius).toBeCloseTo(SYSTEM.orbit.distance / SYSTEM.planets[BODY]!.distance, 2);
  });

  it('tells its hour by where its sun is: noon on its meridian, six in the east, eighteen in the west', () => {
    const [m, e]: [number, number, number][] = [[1, 0, 0], [0, 0, 1]];
    expect(hourFrom([1, 0, 0], m!, e!).hour).toBeCloseTo(12, 9);
    expect(hourFrom([0, 0, 1], m!, e!).hour).toBeCloseTo(6, 9);
    expect(hourFrom([0, 0, -1], m!, e!).hour).toBeCloseTo(18, 9);
    expect(hourFrom([-1, 0, 0], m!, e!).hour % 24).toBeCloseTo(0, 9);
    expect(there.phase).toBeCloseTo(there.hour / 24, 12);
  });

  it('has its own moons where the system map has them; the gate\'s world\'s where its own sky has them, as every page of its system does', () => {
    const from = atOf(gate, BODY);
    const p = gate.planets.find((q) => q.index === BODY)!;
    expect(there.moons.length).toBe(p.moons.length);
    there.moons.forEach((m, i) => near(outOfLand(there, m.at).map((c) => c / 1e9), minus(outOfLand(gate, p.moons[i]!.at), from).map((c) => c / 1e9), 6));
    const g = there.planets.find((q) => q.index === GATE)!;
    expect(g.moons.length).toBe(gate.moons.length);
    const gAt = atOf(there, GATE);
    g.moons.forEach((m, i) => near(minus(outOfLand(there, m.at), gAt).map((c) => c / 1e6), outOfLand(gate, gate.moons[i]!.at).map((c) => c / 1e6), 3));
    // (Each of them lit as it is from there: new, it is before its sun.)
    for (const m of there.moons) expect(m.elongation).toBeGreaterThanOrEqual(0);
  });

  it('turns a place under the ship onto its map as its ground is laid on its disc', () => {
    const p = gate.planets.find((q) => q.index === BODY)!;
    const { seed } = worldOfPlanet(SEED, BODY)!;
    const q = groundTurn(p.axis, p.meridian, neighbourFrame(seed));
    for (const v of [[0.3, -0.5, 0.8], [-1, 0.2, 0.1], [0, 1, 0.01]] as const) {
      const [la, lo] = latLonUnder(v, p.axis, p.meridian);
      const unit = v.map((c) => c / len(v)) as unknown as V3;
      near(turned(q, unit), wayOnPlanet(seed, la, lo), 9);
    }
  });
});

describe('the ship going over from one page to the next (phase 8)', () => {
  it('draws each planet with the same numbers from every page of its system, its own from far out too', () => {
    const fromGate = neighboursFrom(SYSTEM, ENV, SEED, null).find((n) => n.index === BODY)!;
    expect(planetAsSeen(SYSTEM, ENV, SEED, BODY)).toEqual(fromGate);
    const fromThere = neighboursFrom(SYSTEM, ENV, SEED, BODY).find((n) => n.index === GATE)!;
    expect(planetAsSeen(SYSTEM, ENV, SEED, GATE)).toEqual(fromThere);
    expect(fromThere.own!.seed).toBe(SEED);
    expect(fromThere.own!.env).toBe(ENV);
    const world = source('world.ts');
    expect(world).toContain('homeSeen ??= planetAsSeen(starSystem(GATE_WORLD, SYSTEM_SEED), GATE_WORLD, SYSTEM_SEED, HOME_INDEX);');
    // (From a moon, every planet, its own among them: docs/real-sky-plan/11 phase 5.)
    expect(world).toContain('own: neighboursFrom(starSystem(GATE_WORLD, SYSTEM_SEED), GATE_WORLD, SYSTEM_SEED, MOON ? -1 : INDEX)');
  });

  it('makes the world ahead unseen as the ship heads for it, and goes over to it while it is a disc there as here', () => {
    const voyage = source('voyage.ts');
    const swap = Number(voyage.match(/export const SWAP_AT = (\d+);/)![1]);
    expect(swap).toBeGreaterThan(HOME_DISC);
    // (A big moon's where its sphere has it: docs/real-sky-plan/11 phase 5.)
    expect(voyage).toContain('if (a.ready && eye.near < (eye.over ?? SWAP_AT)) this.swap(a);');
    // (The world left taken down, the one ahead's own page's takedown kept; given up, the one ahead's.)
    expect(voyage).toContain('leaving: this.leave };');
    expect(voyage).toContain('a.leaving?.();');
    expect(voyage).toContain('if (this.leave !== a.leaving) this.leave?.();');
    const trial = source('CameraTrial.tsx');
    expect(Number(trial.match(/const PREPARE_FROM = (\d+);/)![1])).toBeGreaterThan(swap * 10);
    expect(trial).toContain("far = { of: 'home', at: following.at, ahead: following.ahead, up: following.up };");
    expect(trial).toContain('if (heading > 0.7 || (isMoon(toward.b) ? toward.ratio < 1 : toward.near < PREPARE_FROM / 3)) {');
    expect(trial).toContain('if (comes.drawn && landShown({ calm, missing: t_?.counts.missing ?? 0, drawnFor, stillFor: still }) && (!cameByShip || homeGroundReady())) {');
    expect(source('globe.ts')).toContain('export const gateHere = () => GATED && origin.atGate;');
  });
});
