// The star system map's layout (lib/systemMap.ts).
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { systemMap } from '../src/lib/systemMap.ts';

const mapOf = (seed: number) => {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  return { system, map: systemMap(system, seed, 'rgb(90, 120, 60)') };
};

describe('the star system map', () => {
  it('draws every planet on its own orbit, out from the stars in order, all within the frame, the gate marked once', () => {
    for (let seed = 1; seed <= 300; seed += 7) {
      const { system, map } = mapOf(seed);
      expect(map.bodies).toHaveLength(system.planets.length);
      expect(map.bodies.filter((b) => b.gate)).toHaveLength(1);
      for (let i = 1; i < map.bodies.length; i++) expect(map.bodies[i]!.orbit.rx).toBeGreaterThan(map.bodies[i - 1]!.orbit.rx);
      for (const b of map.bodies) {
        expect(b.x - b.r, `seed ${seed}`).toBeGreaterThanOrEqual(0);
        expect(b.x + b.r, `seed ${seed}`).toBeLessThanOrEqual(map.width);
        expect(b.y - b.r, `seed ${seed}`).toBeGreaterThanOrEqual(0);
        expect(b.y + b.r, `seed ${seed}`).toBeLessThanOrEqual(map.height);
        // The innermost orbit clears the stars.
        expect(b.orbit.rx).toBeGreaterThan(Math.max(...map.stars.map((s) => s.r)));
      }
    }
  });

  it('shows a close pair side by side in the middle and a far companion at the edge', () => {
    const seeds = Array.from({ length: 400 }, (_, i) => i + 1);
    const pair = seeds.find((s) => mapOf(s).system.layout === 'close pair')!;
    const wide = seeds.find((s) => mapOf(s).system.layout === 'wide pair')!;
    expect(mapOf(pair).map.stars).toHaveLength(2);
    expect(mapOf(pair).map.companion).toBeNull();
    expect(mapOf(wide).map.stars).toHaveLength(1);
    expect(mapOf(wide).map.companion).not.toBeNull();
  });

  it('is the same for the same seed', () => {
    expect(mapOf(42).map).toEqual(mapOf(42).map);
  });
});

describe('the star system map in 3D', () => {
  it('keeps each planet on its orbit as it goes round, the inner ones faster', async () => {
    const { systemScene, bodyAt } = await import('../src/lib/systemMap3d.ts');
    const env = seededPlanet(42);
    const scene = systemScene(starSystem(env, 42), 42, 'rgb(90, 120, 60)');
    for (const b of scene.bodies) {
      for (const t of [0, 7.3, 100]) {
        const [x, y, z] = bodyAt(b, t);
        expect(Math.hypot(x, y, z)).toBeCloseTo(b.orbit, 6);
      }
    }
    for (let i = 1; i < scene.bodies.length; i++) expect(scene.bodies[i]!.period).toBeGreaterThan(scene.bodies[i - 1]!.period);
  });

  it('puts what the camera looks at in the middle, turns without going over the poles, and picks the nearest under the pointer', async () => {
    const { DEFAULT_CAMERA, project, turned, zoomed, bodyUnder } = await import('../src/lib/systemMap3d.ts');
    const centre = project([0, 0, 0], DEFAULT_CAMERA, 800, 400)!;
    expect(centre.x).toBeCloseTo(400, 6);
    expect(centre.y).toBeCloseTo(200, 6);
    expect(turned(DEFAULT_CAMERA, 0, 10_000).pitch).toBeLessThan(Math.PI / 2);
    expect(zoomed(DEFAULT_CAMERA, -1e6, 2, 50).distance).toBe(2);
    const points = [
      { x: 100, y: 100, depth: 20, scale: 1, r: 10 },
      { x: 104, y: 100, depth: 10, scale: 1, r: 10 },
      { x: 300, y: 300, depth: 5, scale: 1, r: 4 },
    ];
    expect(bodyUnder(points, 102, 101)).toBe(1);
    expect(bodyUnder(points, 600, 10)).toBe(-1);
  });
});
