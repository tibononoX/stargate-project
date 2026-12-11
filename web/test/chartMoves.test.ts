// The chart that moves with one (docs/PLANET_TERRAIN_PLAN.md phase 6, globe.ts origin and recentre): the trial's flat land centred on the gate near
// it, elsewhere on where one went. Nothing on the planet moves with it: each place keeps its way, its land and the ground walked on, and is put where
// it now is on the chart; near the new middle the chart's axes are the old one's, carried there (nothing turns).
import { afterEach, describe, expect, it } from 'vitest';
import { flatAt, frameAt, gateOff, origin, planet, RADIUS, recentre, UP, wayTo } from '../src/tuner/camera/globe.ts';
import { clear, gateNear, groundAt, heightAt, PIECE, pieceIn, points, THING } from '../src/tuner/camera/land.ts';
import { cubesRound, spotIn } from '../src/tuner/camera/cells.ts';
import { plantedOf } from '../src/tuner/camera/forest.ts';
import { lookPoint } from '../src/tuner/camera/look.ts';
import { seededRandom } from '@stargate/shared';

const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
afterEach(() => {
  recentre('gate');
});

describe('the chart that moves', () => {
  it('puts every place where it is on the planet: its way, its land and its ground the same', { timeout: 60_000 }, () => {
    planet();
    // (Some places round where it moves to, a few metres to a few kilometres off: their ways, heights and ground before.)
    const to = { x: 4200, z: -1800 };
    const places = Array.from({ length: 40 }, (_, k) => ({ x: to.x + 3000 * Math.cos(k * 2.4) * ((k % 9) / 9), z: to.z + 3000 * Math.sin(k * 2.4) * ((k % 7) / 7) }));
    const before = places.map(({ x, z }) => ({ way: wayTo(x, z), height: heightAt(x, z), ground: groundAt(x, z) }));
    const { carry } = recentre(to);
    expect(origin.atGate).toBe(false);
    expect(gateNear.here).toBe(false);
    places.forEach(({ x, z }, k) => {
      const now = carry(x, z);
      const way = wayTo(now.x, now.z);
      expect(Math.hypot(...way.map((c, i) => c - before[k]!.way[i]!)) * 7.5e6, 'its way, m').toBeLessThan(1e-6);
      expect(Math.abs(heightAt(now.x, now.z) - before[k]!.height), 'its land, m').toBeLessThan(1e-6);
      expect(Math.abs(groundAt(now.x, now.z) - before[k]!.ground), 'its ground, m').toBeLessThan(1e-6);
      // (Near the new middle, as far apart as before: the chart is not stretched there.)
      expect(Math.abs(Math.hypot(now.x, now.z) - Math.hypot(x - to.x, z - to.z)), 'from the middle, m').toBeLessThan(0.02);
    });
    // (Its middle where it moved to, nothing turned there.)
    const middle = carry(to.x, to.z);
    expect(Math.hypot(middle.x, middle.z)).toBeLessThan(1e-6);
    expect(Math.abs(middle.turn)).toBeLessThan(1e-9);
  });

  it('keeps what stands where it is on the planet: the same things in the same places, whatever the chart, each tree its own kind', { timeout: 60_000 }, () => {
    planet();
    const near = { x: 3600, z: 2200 };
    const cubes = cubesRound(points.at(near.x, near.z), points.radius, PIECE, 90).slice(0, 12);
    const before = cubes.map((c) => pieceIn(c));
    const { carry } = recentre({ x: 3400, z: 2000 });
    cubes.forEach((c, k) => {
      const after = pieceIn(c);
      for (const [kind, list] of Object.entries(before[k]!.things)) {
        const now = after.things[kind as keyof typeof after.things];
        expect(now.length, kind).toBe(list.length);
        for (let i = 0; i < list.length; i += THING) {
          const at = carry(list[i]!, list[i + 2]!);
          expect(Math.hypot(now[i]! - at.x, now[i + 2]! - at.z), 'where, m').toBeLessThan(1e-3);
          expect(Math.abs(now[i + 1]! - list[i + 1]!), 'how high, m').toBeLessThan(1e-3);
        }
      }
      // (Each tree its own kind: by its own draws, not by where it is on the chart.)
      expect(Array.from(plantedOf(after.things).filter((_, i) => i % 8 === 6))).toEqual(Array.from(plantedOf(before[k]!.things).filter((_, i) => i % 8 === 6)));
    });
  });

  it('stands as many things to the square metre everywhere: the lattice’s cubes keep as many places on the land', () => {
    // (Round the gate, a quarter of the way round the planet and near its far side: the places kept within 300 m, a square metre each.)
    for (const way of [[0, 1, 0], [0.70710678, 0.70710678, 0], [0.3, -0.9, 0.31622777]] as const) {
      const at = lookPoint(way, RADIUS);
      const random = seededRandom(7, 1);
      let kept = 0;
      for (const c of cubesRound(at, RADIUS, PIECE, 300))
        for (let t = 0; t < 400; t++) {
          const d = spotIn(c, PIECE, RADIUS, random);
          if (d && Math.hypot(...lookPoint(d, RADIUS).map((v, i) => v - at[i]!)) < 300) kept++;
        }
      // (400 a cube, a cube's side thick: 400 to a square of the side.)
      expect(kept / (Math.PI * 300 ** 2) / (400 / PIECE ** 2), String(way)).toBeCloseTo(1, 1);
    }
  });

  it('goes anywhere on the planet and back to the gate, its frames whole, the gate kept clear only on its own', { timeout: 60_000 }, () => {
    planet();
    expect(clear(0, 1, 0)).toBe(false);
    // (Some 3,000 km off, in steps; and the far side of the planet, where the gate's own chart could not go.)
    for (let k = 0; k < 20; k++) recentre({ x: 150_000, z: 40_000 });
    expect(gateOff(origin.at) / 1000).toBeGreaterThan(2500);
    for (let k = 0; k < 120; k++) recentre({ x: -150_000, z: 90_000 });
    expect(dot(origin.at, UP)).toBeLessThan(-0.5);
    for (const at of [{ x: 0, z: 0 }, { x: 900, z: -300 }]) {
      const f = frameAt(wayTo(at.x, at.z));
      expect(Math.abs(dot(f[0]!, f[2]!)) + Math.abs(dot(f[0]!, f[1]!)) + Math.abs(dot(f[1]!, f[2]!))).toBeLessThan(1e-9);
      expect(Math.abs(dot(f[1]!, wayTo(at.x, at.z)) - 1)).toBeLessThan(1e-12);
      expect(Math.hypot(...Object.values(flatAt(wayTo(at.x, at.z)))) - Math.hypot(at.x, at.z)).toBeLessThan(1e-6);
    }
    recentre('gate');
    expect(origin.atGate).toBe(true);
    expect(flatAt(UP)).toEqual({ x: 0, z: 0 });
    expect(clear(0, 1, 0)).toBe(false);
    expect(gateNear.here).toBe(true);
  });
});
