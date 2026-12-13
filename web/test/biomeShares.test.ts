// A world's biomes as Play in 3D paints its land near one, counted (src/tuner/camera/coverMap.ts; docs/biomes-plan/05, phase 0): which cover each cell
// of its map is, each cover's share beside the Earth's, the nearest place of each, and what kind of world it is; on a dozen seeds' small maps.
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { cellAreas, cellWay, COVERS, coversOf, coverShares, EARTH_SHARES, FLAT, kindOf, nearestCover } from '../src/tuner/camera/coverMap.ts';
import { globeSteps, neighboursOf } from '../src/tuner/camera/globeMap.ts';
import { kitOf } from '../src/tuner/camera/kit.ts';
import { planetBody } from '@stargate/shared';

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
    // (21, a breathable desert world, has plants by the owner's B1: kit.ts.)
    expect(kinds).toMatchObject({ 3000: 'living', 161: 'mars', 107: 'titan', 17: 'microbes', 8: 'alien', 126: 'airless', 13: 'dry', 41: 'dry', 21: 'living' });
    expect(kindOf(seededPlanet(33), starSystem(seededPlanet(33), 33).planet)).toBe('lifeless');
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

describe('what a world can have (its kit: docs/biomes-plan/02)', () => {
  const kit = (seed: number, life?: 'none' | 'microbial' | 'complex') => {
    const env = seededPlanet(seed);
    return kitOf(env, planetBody(env, seed), life);
  };
  it('has plants wherever its air has the oxygen and its water is liquid, but on a crystal world (the owner\'s B1)', () => {
    expect(kit(3000)).toEqual({ water: true, plants: true, alien: false });
    // (A breathable desert world, its 2D biome lifeless: plants.)
    expect(kit(21)).toMatchObject({ water: true, plants: true });
    expect(kit(17)).toMatchObject({ water: true, plants: false });
    // (No oxygen: none; no liquid water, a Mars, a world of lava: none, and no water.)
    expect(kit(33)).toMatchObject({ water: true, plants: false });
    expect(kit(161)).toMatchObject({ water: false, plants: false });
    expect(kit(41)).toMatchObject({ water: false, plants: false });
    // (Its life set by hand wins, but no plant without water.)
    expect(kit(3000, 'none').plants).toBe(false);
    expect(kit(161, 'complex').plants).toBe(false);
    expect(kit(8).alien).toBe(true);
  });

  it('leaves water without plants on some one world in ten, as the plan counted', () => {
    let [bare, changed] = [0, 0];
    for (let seed = 1; seed <= 2000; seed++) {
      const env = seededPlanet(seed);
      const body = planetBody(env, seed);
      const k = kitOf(env, body);
      if (k.water && !k.plants) bare++;
      if (k.plants !== (body.life === 'complex')) changed++;
    }
    expect(bare / 2000).toBeGreaterThan(0.08);
    expect(bare / 2000).toBeLessThan(0.14);
    expect(changed / 2000).toBeGreaterThan(0.1);
  });
});

