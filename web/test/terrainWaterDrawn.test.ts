// The planet's water as the graphics card draws it (docs/TERRAIN_PLAN.md phase 5): its sea's and lakes' surface, its rivers as wide as they are, its
// salt; the first level's cells and its finer levels' tiles.
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { CHANNELS, DRY, faceWay, globeSteps, levelSize, LOESS_SHOWS, neighboursOf, oneAt, TILE, TILE_SIDE, tileOf, WET } from '../src/tuner/camera/globeMap.ts';
import { riverIn, widthOf } from '../src/tuner/camera/valleys.ts';
import { WATER } from '../src/tuner/camera/water.ts';

const SEED = 3000;
const made = (size?: number) => {
  const env = seededPlanet(SEED);
  const system = starSystem(env, SEED);
  return globeSteps(env, SEED, system.planet, system.star.age, size);
};

describe("the planet's water as it is drawn", () => {
  it('covers so much of a cell as a river is wide', () => {
    // A cell narrower than the river: all water in it, none off its banks.
    expect(riverIn(0, 50, 20)).toBe(1);
    expect(riverIn(200, 50, 20)).toBe(0);
    // A cell wider than it: as much of it as the river is wide.
    expect(riverIn(0, 50, 1000)).toBeCloseTo(0.1, 9);
    expect(riverIn(400, 50, 1000)).toBeCloseTo(0.1, 9);
    expect(riverIn(600, 50, 1000)).toBe(0);
  });

  it('gives each cell its water: the sea, its lakes, their shores, dry land, its rivers, its salt', () => {
    const { map, steps } = made(32);
    const w = steps.water;
    const n = map.cells.length / CHANNELS;
    const next = neighboursOf(map.size);
    const cellM = ((Math.PI / 2) * map.radiusKm * 1000) / map.size;
    let [lakes, dry] = [0, 0];
    for (let c = 0; c < n; c++) {
      const surface = map.wet[c * WET]!;
      const near = Array.from(next.subarray(c * 8, c * 8 + 8)).filter((b) => b >= 0);
      const lake = w.lake[c]! >= 0 ? w.lakes[w.lake[c]!]! : null;
      if (w.ocean[c] || near.some((b) => w.ocean[b])) expect(surface, String(c)).toBe(0);
      else if (map.water[c * WATER]! > 0) {
        lakes++;
        expect(surface, String(c)).toBe(lake!.level);
        expect(surface, String(c)).toBeGreaterThan(map.cells[c * CHANNELS]!);
      } else if (near.some((b) => map.water[b * WATER]! > 0)) expect(surface, String(c)).toBe(map.cells[c * CHANNELS]! - 50);
      else {
        dry++;
        expect(surface).toBe(DRY);
      }
      // (Its salt; under 0, its loess: marks.ts.)
      const loess = steps.marks.loess[c]!;
      expect(map.wet[c * WET + 2], String(c)).toBeCloseTo(lake?.closed ? 1 : loess > 0 ? -Math.min(1, loess / LOESS_SHOWS) : 0, 6);
      if (!w.ocean[c]) expect(map.wet[c * WET + 1]).toBeCloseTo(Math.min(1, widthOf(w.flow[c]!) / cellM), 6);
    }
    expect(lakes).toBeGreaterThan(0);
    expect(dry).toBeGreaterThan(n / 10);
  });

  it("gives each tile its water, the first level's between its cells, its rivers' as its valleys have them, its lakes' floors under them", () => {
    const { map, plan } = made();
    const size = map.size;
    // A tile over a lake's middle, and over a river's.
    const next = neighboursOf(size);
    const inLake = (c: number) => map.water[c * WATER]! > 0 && !plan.water.ocean[c];
    // (Its lake water all round it.)
    const lake = Array.from({ length: map.cells.length / CHANNELS }, (_, c) => c).find((c) => inLake(c) && Array.from(next.subarray(c * 8, c * 8 + 8)).every((b) => b >= 0 && inLake(b)))!;
    expect(lake).toBeDefined();
    const level = 3;
    const G = levelSize(level);
    const [f, j0, i0] = [Math.floor(lake / size / size), Math.floor(lake / size) % size, lake % size];
    const key = { level, face: f, i: Math.floor(((i0 + 0.5) / size) * (G / TILE)), j: Math.floor(((j0 + 0.5) / size) * (G / TILE)) };
    const water = new Float32Array(TILE_SIDE * TILE_SIDE * WET);
    const land = tileOf(plan, map, key, water);
    // The same land as without its water.
    expect(Array.from(land)).toEqual(Array.from(tileOf(plan, map, key)));
    let [under, rivers] = [0, 0];
    for (let b = 0; b < TILE_SIDE; b++)
      for (let a = 0; a < TILE_SIDE; a++) {
        const s = b * TILE_SIDE + a;
        const gi = Math.min(G - 1, Math.max(0, key.i * TILE - 1 + a));
        const gj = Math.min(G - 1, Math.max(0, key.j * TILE - 1 + b));
        const d = faceWay(f, (gi + 0.5) / G, (gj + 0.5) / G);
        expect(water[s * WET]).toBe(Math.round(oneAt(plan.surface, size, d)));
        expect(water[s * WET + 1]).toBeGreaterThanOrEqual(0);
        expect(water[s * WET + 1]).toBeLessThanOrEqual(1);
        if (water[s * WET + 1]! > 0) rivers++;
        // (Where the first level is all lake, its finer land lies under its water.)
        if (oneAt(plan.lakes, size, d) > 0.999) {
          under++;
          expect(land[s * CHANNELS]!, String(s)).toBeLessThanOrEqual(water[s * WET]! + 0.5);
        }
      }
    expect(under).toBeGreaterThan(0);
    // (No river in a lake's water.)
    expect(rivers).toBe(0);
    // Over its biggest river off the sea and its lakes, away from any delta (where it parts into its fingers: phase 7): some of its tile is river.
    const middle = (c: number) => faceWay(Math.floor(c / size / size), ((c % size) + 0.5) / size, ((Math.floor(c / size) % size) + 0.5) / size);
    const metres = (a: number, b: number) => {
      const [p, q] = [middle(a), middle(b)];
      return Math.acos(Math.min(1, p[0] * q[0] + p[1] * q[1] + p[2] * q[2])) * map.radiusKm * 1000;
    };
    const river = Array.from({ length: map.cells.length / CHANNELS }, (_, c) => c)
      .filter((c) => !plan.water.ocean[c] && plan.water.lake[c]! < 0 && plan.water.down[c]! >= 0)
      .sort((x, y) => plan.water.flow[y]! - plan.water.flow[x]!)
      .find((c) => plan.shapes.mouths.every((m) => metres(c, m.cell) > m.radius + 100_000))!;
    const [rf, rj, ri] = [Math.floor(river / size / size), Math.floor(river / size) % size, river % size];
    const wet = new Float32Array(TILE_SIDE * TILE_SIDE * WET);
    // (A level-3 tile, some 100 km: a river wanders through its cell, and a level-4 tile at its middle misses it a third of the time.)
    tileOf(plan, map, { level: 3, face: rf, i: Math.floor(((ri + 0.5) / size) * (levelSize(3) / TILE)), j: Math.floor(((rj + 0.5) / size) * (levelSize(3) / TILE)) }, wet);
    // (Its water, or its bed of bare gravel where it braids: docs/TERRAIN_PLAN.md phase 7.)
    expect(Array.from({ length: TILE_SIDE * TILE_SIDE }, (_, s) => wet[s * WET + 1]! + wet[s * WET + 3]!).some((v) => v > 0.5)).toBe(true);
  }, 60_000);
});
