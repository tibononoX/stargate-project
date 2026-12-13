// A world's biomes as Play in 3D paints its land near one, counted (src/tuner/camera/coverMap.ts; docs/biomes-plan/05, phase 0): which cover each cell
// of its map is, each cover's share beside the Earth's, the nearest place of each, and what kind of world it is; on a dozen seeds' small maps.
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { cellAreas, cellWay, COVERS, coversOf, coverShares, EARTH_SHARES, FLAT, kindOf, nearestCover } from '../src/tuner/camera/coverMap.ts';
import { globeSteps, neighboursOf } from '../src/tuner/camera/globeMap.ts';

const SEEDS = [3000, 161, 107, 17, 8, 126, 13, 41, 2, 5, 14, 21];
const mapOf = (seed: number) => {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  return { env, body: system.planet, map: globeSteps(env, seed, system.planet, system.star.age, 32).map };
};

describe("a world's biomes, counted", () => {
  it('weighs each cell by how much of the sphere it is', () => {
    const areas = cellAreas(32);
    expect(areas.reduce((s, v) => s + v, 0)).toBeCloseTo(1, 6);
    // (A face's corner smaller than its middle.)
    expect(areas[0]).toBeLessThan(0.6 * areas[16 * 32 + 16]!);
  });

  it('gives each world its kind, by its air, its water and its life', () => {
    const kinds = Object.fromEntries(SEEDS.map((seed) => [seed, ((w) => kindOf(w.env, w.body))({ env: seededPlanet(seed), body: starSystem(seededPlanet(seed), seed).planet })]));
    expect(kinds).toMatchObject({ 3000: 'living', 161: 'mars', 107: 'titan', 17: 'microbes', 8: 'alien', 126: 'airless', 13: 'dry', 41: 'dry', 21: 'lifeless' });
  });

  it("shares out each world's land among its covers, finds the nearest place of each, and none of what it hasn't", { timeout: 60_000 }, () => {
    for (const seed of SEEDS) {
      const { map } = mapOf(seed);
      const shares = coverShares(map);
      const covers = coversOf(map);
      expect(shares.reduce((s, v) => s + v, 0), String(seed)).toBeCloseTo(covers.some((c) => c >= 0) ? 1 : 0, 9);
      const next = neighboursOf(map.size);
      const whole = (c: number, k: number) => Array.from(next.subarray(c * 8, c * 8 + 8)).every((b) => b < 0 || covers[b] === k);
      for (let k = 0; k < COVERS.length; k++) {
        const at = covers.indexOf(k);
        // (From anywhere, one of its own: inside it, on a plain, where it has cells with no other round them on one; from such a cell, that one.)
        if (at >= 0) {
          const found = nearestCover(map, k, [0, 1, 0]);
          expect(covers[found], `${seed} ${COVERS[k]}`).toBe(k);
          const inside = covers.findIndex((v, c) => v === k && whole(c, k));
          const plain = covers.findIndex((v, c) => v === k && whole(c, k) && map.cells[c * 4 + 3]! < FLAT);
          if (inside >= 0) expect(whole(found, k), `${seed} ${COVERS[k]}`).toBe(true);
          if (plain >= 0) {
            expect(map.cells[found * 4 + 3], `${seed} ${COVERS[k]}`).toBeLessThan(FLAT);
            expect(nearestCover(map, k, cellWay(map.size, plain))).toBe(plain);
          }
        } else {
          expect(shares[k]).toBe(0);
          expect(nearestCover(map, k, [0, 1, 0])).toBe(-1);
        }
      }
    }
  });

  it("sets the Earth's land beside them, its meadows and steppes together", () => {
    const known = COVERS.filter((c) => c !== 'steppe').map((c) => EARTH_SHARES[c] ?? 0);
    expect(known.reduce((s, v) => s + v, 0)).toBeGreaterThan(0.85);
    expect(known.reduce((s, v) => s + v, 0)).toBeLessThanOrEqual(1);
    expect(EARTH_SHARES.meadows).toBe(EARTH_SHARES.steppe);
  });
});
