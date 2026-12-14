// Rivers' valleys (docs/TERRAIN_PLAN.md phase 4; TERRAIN_RULES 3.8, 3.9 and 3.10's pass 4): beds by the stream-power law from the mouths up, drowned
// mouths after an ice age, valleys and their tributaries cut in the finer levels, ridges between them.
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { CHANNELS, faceWay, globeSteps, levelSize, mapAt, neighboursOf, TILE, TILE_SIDE, tileOf } from '../src/tuner/camera/globeMap.ts';
import { CANYONS } from '../src/tuner/camera/marks.ts';
import { FJORD, floorOf, ksOf, reliefOf, sideOf, sidesFor, widthOf } from '../src/tuner/camera/valleys.ts';

const made = (seed: number, size?: number) => {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  return globeSteps(env, seed, system.planet, system.star.age, size);
};
/** A world with ice ages and a sea that fell (the 3D one), one without. */
const [ICY, WARM] = [3000, 2];

describe("rivers' valleys", { timeout: 60_000 }, () => {
  it('shapes a valley by its river and its rock', () => {
    // A river's width (Leopold): 100 m³/s some 70 m wide.
    expect(widthOf(100)).toBeCloseTo(72, 0);
    // Its floor a floodplain some ten times as wide where it is gentle, itself alone where steep; a glacier's wide.
    expect(floorOf(100, 0.0002, false)).toBeCloseTo(5 * widthOf(100), 0);
    expect(floorOf(100, 0.01, false)).toBeCloseTo(widthOf(100) / 2, 0);
    expect(floorOf(1, 0.01, true)).toBeGreaterThan(500);
    // Its sides never steeper than its rock holds (31°), gentler on quiet land, a glacier's walls steeper; up to its ridges halfway to the next.
    expect(sideOf(1, false)).toBeCloseTo(Math.tan((31 * Math.PI) / 180), 1);
    expect(sideOf(0, false)).toBeLessThan(0.1);
    expect(sideOf(0, true)).toBe(1);
    expect(sidesFor(0.6, 300, 0, 10_000)).toBeCloseTo(0.06, 6);
    expect(sidesFor(0.6, 5000, 0, 10_000)).toBe(0.6);
    // Steeper rivers where the land rises fast; deeper valleys in high ranges.
    expect(ksOf(1, true)).toBeGreaterThan(ksOf(1, false));
    expect(ksOf(0, true)).toBe(30);
    expect(reliefOf(1)).toBe(3000);
    expect(reliefOf(0)).toBe(300);
  });

  it('lays each bed from its mouth up, never over its land nor further under it than half its relief', () => {
    for (const seed of [ICY, WARM]) {
      const { map, steps } = made(seed, 32);
      const { valleys: v, water: w } = steps;
      let rivers = 0;
      for (let c = 0; c < v.bed.length; c++) {
        const bed = v.bed[c]!;
        if (Number.isNaN(bed)) continue;
        rivers++;
        // (Its ground as its rivers found it: before its loess was laid over it, marks.ts.)
        const loess = steps.marks.loess[c]!;
        const ground = map.cells[c * CHANNELS]! - loess;
        expect(bed, String(c)).toBeLessThanOrEqual(ground + 1.01);
        // (A canyon's river is cut as deep as its fall lets it; under loess its land was more mountainous than its map has it now.)
        if (steps.marks.canyon[c]) expect(bed, String(c)).toBeGreaterThanOrEqual(ground - CANYONS.deep - 1.01);
        else if (!loess) expect(bed, String(c)).toBeGreaterThanOrEqual(ground - reliefOf(map.cells[c * CHANNELS + 3]!) / 2 - 0.01);
        // Downstream never higher (but across a lake, where water runs over its surface).
        const d = w.down[c]!;
        if (d >= 0 && w.lake[c]! < 0 && !Number.isNaN(v.bed[d]!)) expect(v.bed[d]!, String(c)).toBeLessThanOrEqual(Math.max(bed, ground) + 0.01);
      }
      expect(rivers).toBeGreaterThan(100);
    }
  });

  it('drowns its mouths after an ice age, glaciers deeper (fjords), unless their rock filled them; none on a world without one', () => {
    const icy = made(ICY, 32);
    const fell = icy.map.history.seaFall;
    expect(icy.map.history.iceAges).not.toBe('none');
    const mouths = Array.from(icy.steps.valleys.mouth).filter((v) => !Number.isNaN(v));
    expect(mouths.length).toBeGreaterThan(20);
    expect(mouths.some((v) => v < -1)).toBe(true);
    expect(mouths.some((v) => v > -1)).toBe(true);
    for (const v of mouths) expect(v).toBeGreaterThanOrEqual(-(fell + FJORD) - 0.01);
    const warm = made(WARM, 32);
    expect(warm.map.history.iceAges).toBe('none');
    for (const v of warm.steps.valleys.mouth) if (!Number.isNaN(v)) expect(v).toBe(0);
  });

  it('cuts its valleys into its finer levels, the same on both sides of a tile’s edge, its mean that of its first level', () => {
    const { map, plan, steps } = made(ICY);
    const size = map.size;
    // A high range whose river cuts deep, land all round it (by a trench, a coast that wanders some km takes its mean kilometres down).
    const near = neighboursOf(size);
    const c0 = Array.from({ length: map.cells.length / CHANNELS }, (_, c) => c)
      .filter((c) => map.cells[c * CHANNELS + 3]! > 0.8 && !Number.isNaN(steps.valleys.bed[c]!) && near.subarray(c * 8, c * 8 + 8).every((b) => b < 0 || map.cells[b * CHANNELS]! > 0))
      .sort((a, b) => map.cells[b * CHANNELS]! - steps.valleys.bed[b]! - (map.cells[a * CHANNELS]! - steps.valleys.bed[a]!))[0]!;
    const [f, j0, i0] = [Math.floor(c0 / size / size), Math.floor(c0 / size) % size, c0 % size];
    const level = 3;
    const G = levelSize(level);
    const [ti, tj] = [Math.floor(((i0 + 0.5) / size) * (G / TILE)), Math.floor(((j0 + 0.5) / size) * (G / TILE))];
    const [a, b] = [tileOf(plan, map, { level, face: f, i: ti, j: tj }), tileOf(plan, map, { level, face: f, i: ti + 1, j: tj })];
    for (let r = 1; r <= TILE; r++) {
      expect(a[(r * TILE_SIDE + TILE) * CHANNELS]).toBe(b[(r * TILE_SIDE) * CHANNELS]);
      expect(a[(r * TILE_SIDE + TILE + 1) * CHANNELS]).toBe(b[(r * TILE_SIDE + 1) * CHANNELS]);
    }
    // Valleys and ridges: some 1 km and more between them in so high a range.
    const heights = Array.from({ length: TILE_SIDE * TILE_SIDE }, (_, k) => a[k * CHANNELS]!);
    expect(Math.max(...heights) - Math.min(...heights)).toBeGreaterThan(1000);
    // Its mean the first level's there, within some of its relief.
    const m = new Float32Array(CHANNELS);
    let [sum, ref] = [0, 0];
    for (let y = 1; y <= TILE; y++)
      for (let x = 1; x <= TILE; x++) {
        sum += a[(y * TILE_SIDE + x) * CHANNELS]!;
        ref += mapAt(map.cells, size, faceWay(f, (ti * TILE + x - 0.5) / G, (tj * TILE + y - 0.5) / G), m)[0]!;
      }
    expect(Math.abs(sum - ref) / (TILE * TILE)).toBeLessThan(reliefOf(1) / 3);
  });

  it('heaps no land up to a small stream left hanging over a great valley: no cones standing alone', () => {
    // (World 3000 at −22.6, 166.9, the owner's picture of 2026-12-12. With the land filled up to its streams' beds, 84 of this tile's cells stood over 200 m
    // over all the land three cells round them, one 1,067 m; at the level before, 144.)
    const { map, plan } = made(ICY);
    const lone = (key: { level: number; face: number; i: number; j: number }) => {
      const tile = tileOf(plan, map, key);
      const h = (x: number, y: number) => tile[(y * TILE_SIDE + x) * CHANNELS]!;
      let count = 0;
      for (let y = 3; y < TILE_SIDE - 3; y++)
        for (let x = 3; x < TILE_SIDE - 3; x++) {
          const round = [[3, 0], [-3, 0], [0, 3], [0, -3], [2, 2], [-2, 2], [2, -2], [-2, -2]].map(([a, b]) => h(x + a!, y + b!));
          if (h(x, y) - Math.max(...round) > 200) count++;
        }
      return count;
    };
    expect(lone({ level: 4, face: 1, i: 236, j: 274 })).toBe(0);
    expect(lone({ level: 3, face: 1, i: 59, j: 68 })).toBe(0);
  });
});
