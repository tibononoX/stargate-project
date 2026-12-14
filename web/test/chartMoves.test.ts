// The chart that moves with one (docs/PLANET_TERRAIN_PLAN.md phase 6, globe.ts origin and recentre): the trial's flat land centred on the gate near
// it, elsewhere on where one went. Nothing on the planet moves with it: each place keeps its way, its land and the ground walked on, and is put where
// it now is on the chart; near the new middle the chart's axes are the old one's, carried there (nothing turns).
import { afterEach, describe, expect, it } from 'vitest';
import { flatAt, frameAt, gateOff, origin, planet, RADIUS, recentre, UP, wayTo } from '../src/tuner/camera/globe.ts';
import { groundAt, heightAt } from '../src/tuner/camera/land.ts';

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

  it('goes anywhere on the planet and back to the gate, its frames whole', { timeout: 60_000 }, () => {
    planet();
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
  });
});
