// Lakes, rivers and salt flats near whoever is there (docs/biomes-plan/12): the rivers beside a place, one level a lake, what its water makes of the land,
// what each piece of the land keeps of it, and what stays out of it.
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { faceWay, globeSteps, lakeAt, levelSize, oneAt, SALT_LIES, SALT_SIDES, saltLies, TILE, TILE_SIDE, TILE_WATER, tileOf, WET, type TileKey, type V3 } from '../src/tuner/camera/globeMap.ts';
import { Lod } from '../src/tuner/camera/lod.ts';
import { BANKS, banksAt, barredBy, bedGravel, clearOfRiver, CLEAR, FILM, filmNow, hilly, NEAR_WATER_GLSL, NO_WATER_HERE, overWater, RIM, RIVER, riverSeen, riverWithin, RIVERS_AT, WATER_NUMBERS, waterOn, WETNESS, type WaterHere } from '../src/tuner/camera/nearWater.ts';
import { NEAR_WATER_PAINT_GLSL } from '../src/tuner/camera/nearWaterPaint.ts';
import { lakeGround, type DistrictLake } from '../src/tuner/camera/shapes.ts';
import { waterFrom, waterPacked } from '../src/tuner/camera/terrain.ts';
import { BEACH, inland } from '../src/tuner/camera/cover.ts';
import { GROWN_FS } from '../src/tuner/camera/treePlacesGlsl.ts';
import { MAKER_FS } from '../src/tuner/camera/terrainGlsl.ts';
import { bedFrom, bedPacked, besideAt, HEAD, riverFrom, RIVERS_FELT, RIVERS_KEPT, riverPacked, wideFrom, widePacked, type Beside, type Piece } from '../src/tuner/camera/valleys.ts';

const R = 7_000_000;
/** A straight river on the ground round (0, 1, 0), from a to b (x and z, m), as a tile's lists have it. */
function piece(a: readonly [number, number], b: readonly [number, number], o: Partial<Piece> = {}): Piece {
  const way = ([x, z]: readonly [number, number]): V3 => {
    const l = Math.hypot(x / R, 1, z / R);
    return [x / R / l, 1 / l, z / R / l];
  };
  const [p, q] = [way(a), way(b)];
  const ab: V3 = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
  const len2 = ab[0] ** 2 + ab[1] ** 2 + ab[2] ** 2;
  const left: V3 = [p[1] * ab[2] - p[2] * ab[1], p[2] * ab[0] - p[0] * ab[2], p[0] * ab[1] - p[1] * ab[0]];
  return { a: p, b: q, bedA: 100, bedB: 90, side: 0.2, floor: 0, reach: 20_000, wide: 50, pattern: 1, phase: 0, wave: 1000, step: 0, stem: 1, into: 0, joins: 1, ab, len2, m: [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2, (p[2] + q[2]) / 2], halfLen: Math.sqrt(len2) / 2, bedMin: 90, left, ...o };
}
const at = (x: number, z: number): V3 => {
  const l = Math.hypot(x / R, 1, z / R);
  return [x / R / l, 1 / l, z / R / l];
};
const beside = (list: Piece[], x: number, z: number, box = 450): Beside[] => besideAt({ radiusM: R }, [list], at(x, z), box);
/** A place's water with one river by it. */
const river = (s: number, wide: number, o: { bed?: number; full?: number; threads?: number; calm?: number; surface?: number; salt?: number } = {}): WaterHere =>
  Float32Array.from([o.surface ?? -30_000, 0, o.salt ?? 0, 0, o.calm ?? 1, s, wide, o.bed ?? 0, o.full ?? 1, o.threads ?? 0, ...new Array(WATER_NUMBERS - 10).fill(0)]);
const wet = (w: WaterHere, h: number, lies: readonly [number, number] = [0, 0], px = 0) => ({ ...waterOn(w, h, lies, px, { ...WETNESS }) });

describe('the rivers beside a place', () => {
  it('says how far off its river is, on which side, and what it is there', () => {
    const list = [piece([-5000, 0], [5000, 0])];
    const [[a], [b]] = [beside(list, 0, 300), beside(list, 0, -300)];
    expect(Math.abs(a!.off)).toBeCloseTo(300, 0);
    expect(a!.off).toBeCloseTo(-b!.off, 0);
    expect([a!.wide, a!.full, a!.stem]).toEqual([50, 1, 1]);
    expect(a!.bed).toBeCloseTo(95, 1);
    // None further than it is felt.
    expect(beside(list, 0, (RIVERS_FELT + 1) * 450 + 300)).toEqual([]);
  });

  it('tells each river once, by its nearest piece, the nearest first, as many as it keeps', () => {
    // A river in two pieces, one joining it from the side; two more further off.
    const list = [piece([-5000, 0], [0, 0]), piece([0, 0], [5000, 0]), piece([1200, 4000], [0, 0], { wide: 20, stem: 2, into: 1, last: true }), piece([-5000, -900], [5000, -900], { stem: 3 }), piece([-5000, -1500], [5000, -1500], { stem: 4 })];
    expect(beside(list, 400, 900).map((r) => r.stem)).toEqual([2, 1, 3]);
    expect(beside(list, 400, 900)).toHaveLength(RIVERS_KEPT);
    // Each smooth as one goes by, its side kept: through nought on its own river alone.
    let last: Beside[] = [];
    let crossed = 0;
    for (let x = -600; x <= 1400; x += 5) {
      const now = beside(list, x, 900);
      for (const r of now) {
        const was = last.find((o) => o.stem === r.stem);
        if (!was) continue;
        expect(Math.abs(r.off - was.off)).toBeLessThan(6);
        if (r.off * was.off < 0) crossed++;
      }
      last = now;
    }
    expect(crossed).toBe(1);
  });

  it('tells one that runs into another by its own line a little way past its mouth, with whose it is and by which side: then no more', () => {
    const list = [piece([-5000, 0], [5000, 0]), piece([0, 4000], [0, 0], { wide: 20, stem: 2, into: 1, joins: -1, last: true })];
    const of = (x: number, z: number) => beside(list, x, z).find((r) => r.stem === 2)!;
    expect([of(100, 300).into, of(100, 300).joins]).toEqual([1, -1]);
    // (As far off its line, on the same side, before and past it.)
    for (const z of [600, 100, -100, -400]) expect(of(100, z).off).toBeCloseTo(of(100, 2000).off, 1);
    expect([of(100, 300).full, of(100, -300).full]).toEqual([1, 1]);
    expect(of(100, -450 * 2.6).full).toBe(0);
  });

  it('begins a stream at its source: nothing there, all of it HEAD m down', () => {
    const list = [piece([0, 0], [10_000, 0], { head: true })];
    expect(beside(list, 1, 100)[0]!.full).toBeCloseTo(0, 5);
    expect(beside(list, HEAD / 2, 100)[0]!.full).toBeCloseTo(0.5, 1);
    expect(beside(list, HEAD + 10, 100)[0]!.full).toBe(1);
  });

  it('packs its bed with how far its land is let be, and its numbers, exactly enough for the card', () => {
    for (const [bed, calm] of [[0, 1], [-430.3, 0], [8848.8, 0.5]] as const) {
      const [b, c] = bedFrom(Math.fround(bedPacked(bed, calm)));
      expect(Math.abs(b - bed)).toBeLessThanOrEqual(0.0626);
      expect(Math.abs(c - calm)).toBeLessThan(0.009);
    }
    for (const r of [[1, 0, 1, 0], [2047, 1023, -1, 1], [2047, 1, 1, -1]] as const) expect(riverFrom(Math.fround(riverPacked(r[0], r[1], r[2], r[3])))).toEqual([...r]);
  });

  it('packs a half width and how much of a river it is in one number, exactly enough', () => {
    for (const [w, f] of [[0, 0], [1.5, 0.3], [50.2, 1], [5500, 0.5]] as const) {
      const [wide, full] = wideFrom(Math.fround(widePacked(w, f)));
      expect(wide).toBeCloseTo(w, 1);
      expect(Math.abs(full - f)).toBeLessThan(0.005);
    }
  });
});

describe('what its water makes of the land', () => {
  it('leaves dry land, its sea and its coasts as they were', () => {
    for (const high of [3000, 500, 12, 0.5]) for (const s of [-30_000, -600, 0]) expect(overWater(high, s, 1)).toBe(high);
    expect(overWater(-40, 0, 1)).toBe(-40);
    expect(banksAt(NO_WATER_HERE, 321, { ...BANKS })).toEqual({ base: 321, hills: 1, bumps: 1, mid: 1 });
    expect(hilly(80, 30, -20, { base: 0, hills: 1, bumps: 1, mid: 1 })).toEqual([80, 30]);
    expect(wet(NO_WATER_HERE, 321)).toEqual({ ground: 321, surface: -30_000, depth: CLEAR });
  });

  it('has a dry hollow lower than the sea as land, its lake over its floor', () => {
    expect(overWater(-80, -30_000, 1)).toBe(80);
    expect(overWater(-80, -50, 0)).toBe(-30);
    expect(overWater(700, 650, 0)).toBe(50);
  });

  it('cuts a river in its plain: deepest in its middle, its water level from bank to bank, its edge at its width', () => {
    const W = 60;
    const h = 100;
    const [middle, edge, bank, plain] = [wet(river(0, W), h), wet(river(W - 0.5, W), h), wet(river(W + 1, W), h), wet(river(W + 300, W), h)];
    expect(middle.depth).toBeGreaterThan(2);
    expect(edge.depth).toBeGreaterThan(0);
    expect(edge.depth).toBeLessThan(0.1);
    expect(bank.depth).toBeLessThan(0);
    expect(middle.surface).toBeCloseTo(edge.surface, 6);
    expect(middle.ground).toBeLessThan(edge.ground);
    expect(plain.ground).toBe(h);
    expect(plain.surface).toBe(-30_000);
    // One wades in: no more than one in three under the water's edge, whatever its size.
    for (const wide of [2, 20, 300, 2000]) expect(wet(river(wide - 1, wide), h).depth).toBeLessThan(0.75);
  });

  it('has a river end in the one it runs into: their waters at one level, none of its own on the far side (the owner: they "don’t actually cross over")', () => {
    const [W, T, h] = [60, 12, 100];
    // (The great one along x; the other down to it from its left, seen on its own line.)
    const at = (off: number, off2 = 0, threads = 0) => {
      const w = river(off, W, { threads });
      w.set([off2, T, 0, 1, 0, 1], RIVERS_AT[1]!);
      return w;
    };
    const far = wet(at(700), h);
    expect(far.depth).toBeGreaterThan(0.5);
    expect(h - far.surface).toBeLessThan(0.7);
    // Its water comes down to the other's as it nears it, never in a step.
    let last = far.surface;
    for (let off = 700; off >= -0.8 * W; off -= 2) {
      const now = wet(at(off), h);
      expect(now.depth, String(off)).toBeGreaterThan(0.3);
      expect(Math.abs(now.surface - last)).toBeLessThan(0.05);
      last = now.surface;
    }
    expect(last).toBeCloseTo(wet(river(0, W), h).surface, 6);
    // Past it, dry land as if there were none, whether the great one runs in one or braided.
    for (const threads of [0, 1])
      for (const lies of [[0, 0], [0.8, -0.6], [-0.8, 0.6]] as const)
        for (let off = -W * 2.7; off > -900; off -= 10) {
          const [own, none] = [wet(at(off, 0, threads), h, lies), wet(river(off, W, { threads }), h, lies)];
          expect(own.ground, `${off}`).toBeCloseTo(none.ground, 6);
          expect(own.depth).toBeCloseTo(none.depth, 6);
        }
  });

  it('lays its plain at its bed and has the hills rise from it, never in a slot: both back as they were beyond its valley', () => {
    const b = banksAt(river(0, 5, { bed: 400 }), 460, { ...BANKS });
    expect(b.base).toBeCloseTo(400, 3);
    expect([b.hills, b.bumps]).toEqual([0, 0]);
    // (Hills 300 m high over their lowest: no steeper beside a brook than some 35 degrees.)
    for (let s = 0; s < 1000; s += 10) expect((banksAt(river(s + 10, 2), 0, { ...BANKS }).hills - banksAt(river(s, 2), 0, { ...BANKS }).hills) * 300).toBeLessThan(7);
    const far = banksAt(river(5000, 5, { bed: 400 }), 460, { ...BANKS });
    expect([far.base, far.hills, far.bumps]).toEqual([460, 1, 1]);
    // Never filled up to it.
    expect(banksAt(river(0, 5, { bed: 400 }), 390, { ...BANKS }).base).toBe(390);
  });

  it('braids a river over bare gravel, and parts another into channels with islands between', () => {
    // (Two threads, wherever they lie: riverBends.ts. Between them a bar, both at once where they cross, never any water by its banks.)
    const water = (threads: number, lies: readonly [number, number]) => Array.from({ length: 401 }, (_, k) => wet(river(k - 200, 60, { threads }), 100, lies).depth);
    const parts = (d: number[]) => d.filter((v, k) => v > 0 && !(d[k - 1]! > 0)).length;
    expect([parts(water(1, [-1, 1])), parts(water(1, [0.5, 0.15])), parts(water(1, [1, -1]))]).toEqual([2, 1, 2]);
    for (const a of [-1, -0.4, 0, 0.6, 1])
      for (const b of [-1, -0.3, 0, 0.7, 1]) {
        const d = water(1, [a, b]);
        expect(d.findIndex((v) => v > 0)).toBeGreaterThan(200 - 60 * (1 + RIVER.braided.wide));
        expect(d.reverse().findIndex((v) => v > 0)).toBeGreaterThan(200 - 60 * (1 + RIVER.braided.wide));
        expect(Math.min(...d.slice(90, 311))).toBeGreaterThanOrEqual(-RIVER.braided.high - 1e-9);
      }
    expect([bedGravel(river(110, 60, { threads: 1 })), bedGravel(river(170, 60, { threads: 1 })), bedGravel(river(120, 60))]).toEqual([1, 0, 0]);
    expect(barredBy({ depth: -0.6, salt: 0, gravel: 1 })).toBe(true);
    expect([parts(water(-1, [-1, 1])), parts(water(-1, [0, 0])), parts(water(-1, [1, 1]))]).toEqual([3, 1, 2]);
  });

  it('tells a river too narrow for a piece as so much of its land, never half by its depth', () => {
    const W = 10;
    for (const px of [1, 4, 8, 20, 100]) {
      const depths = Array.from({ length: 41 }, (_, k) => wet(river(k - 20, W), 100, [0, 0], px).depth);
      const wide = depths.filter((d) => d > 0).length;
      // (By its depth where that shows it two pieces wide or more, never one point of it here and there: beads, seen from high up; else not at all.)
      expect(wide === 0 || wide >= 2 * px, `${px}: ${wide}`).toBe(true);
      if (wide === 0) expect(riverSeen(river(0, W), px)).toBeGreaterThan(Math.min(0.9, (1.5 * W) / px));
    }
    expect(riverSeen(river(0, W), 1)).toBe(0);
    expect(riverSeen(river(300, W), 100)).toBe(0);
  });

  it('parts its sea from a hollow lower than it: land between, the sea’s share told apart from its lakes’', () => {
    // (A face's cells: the sea's, then a hollow's, dry.)
    const size = 4;
    const n = 6 * size * size;
    const surface = Float32Array.from({ length: n }, (_, c) => (c % size < 2 ? 0 : -30_000));
    const lakes = new Float32Array(n);
    const at4 = (x: number) => faceWay(0, (x + 0.5) / size, 1.5 / size);
    expect(lakeAt(lakes, surface, size, at4(0.5))).toEqual([0, 0, 1]);
    expect(lakeAt(lakes, surface, size, at4(1.5))[2]).toBeCloseTo(0.5, 5);
    expect(lakeAt(lakes, surface, size, at4(2.5))[2]).toBeCloseTo(0, 5);
    lakes.fill(1);
    expect(lakeAt(lakes, surface, size, at4(0.5))).toEqual([1, 0, 0]);
    // No beach there, however near the sea's level; none of its heights changed elsewhere.
    for (const above of [-300, -1, 0, 1, 40]) expect(inland(above)).toBeGreaterThan(BEACH.top + BEACH.soft);
  });

  it('lays a salt flat flat, and wets it after its rains', () => {
    expect(banksAt(river(5000, 0, { salt: 0.8 }), 50, { ...BANKS }).hills).toBe(0);
    // (Its hills back by degrees up its hollow's sides, past where its salt is seen: its rim is as level as it.)
    expect(banksAt(river(5000, 0, { salt: RIM }), 50, { ...BANKS }).hills).toBe(0);
    const sides = Array.from({ length: 40 }, (_, k) => banksAt(river(5000, 0, { salt: saltLies(k * 5) }), 50, { ...BANKS }).hills);
    expect(sides[0]).toBe(0);
    expect(sides[39]).toBe(1);
    for (let k = 1; k < 40; k++) expect(sides[k]! - sides[k - 1]!).toBeLessThan(0.1);
    expect(saltLies(0)).toBe(1);
    expect(saltLies(SALT_LIES[1])).toBeLessThanOrEqual(SALT_SIDES.share);
    // (Rain in its summer: wet then, dry in winter. In its winter: the other way round. All year: neither.)
    expect(filmNow(2 * FILM.even, 1)).toBeGreaterThan(FILM.from[1]);
    expect(filmNow(2 * FILM.even, -1)).toBe(0);
    expect(filmNow(0, -1)).toBe(1);
    expect(filmNow(FILM.even, 1)).toBeLessThan(FILM.from[0]);
  });

  it('lets nothing grow in its water, on its salt or on its gravel', () => {
    expect(barredBy({ depth: 2, salt: 0, gravel: 0 })).toBe(true);
    expect(barredBy({ depth: CLEAR, salt: 0.6, gravel: 0 })).toBe(true);
    expect(barredBy({ depth: CLEAR, salt: 0, gravel: 0.6 })).toBe(true);
    expect(barredBy({ depth: -2, salt: 0, gravel: 0 })).toBe(false);
    expect(riverWithin(river(30, 10), 25)).toBe(true);
    expect(riverWithin(river(60, 10), 25)).toBe(false);
    expect(clearOfRiver(900, 10, 1, 0)).toBe(true);
    expect(clearOfRiver(500, 10, 1, 0)).toBe(false);
    expect(clearOfRiver(0, 0, 0, 0)).toBe(true);
  });

  it('holds a small lake’s land round it: its floor under it, its shore over it, its banks gentle both ways', () => {
    const l: DistrictLake = { at: [0, 1, 0], id: 1, off: 0, deep: 6, knob: 0, holds: 1000 };
    expect(lakeGround({ ...l, off: -50 }, 200, 230)).toBe(194);
    expect(lakeGround({ ...l, off: -50, knob: 3 }, 200, 190)).toBe(203);
    for (const h of [150, 201, 260])
      for (let off = 0; off < 500; off += 10) {
        const [a, b] = [lakeGround({ ...l, off }, 200, h), lakeGround({ ...l, off: off + 10 }, 200, h)];
        expect(a).toBeGreaterThanOrEqual(200);
        expect(Math.abs(b - a)).toBeLessThan(1.6);
      }
  });
});

describe("a world's own", { timeout: 120_000 }, () => {
  const made = (seed: number) => {
    const env = seededPlanet(seed);
    const system = starSystem(env, seed);
    return globeSteps(env, seed, system.planet, system.star.age);
  };
  const keyAt = (map: { size: number }, c: number, level = 4): TileKey => {
    const [S, G] = [map.size, levelSize(level)];
    const [f, i, j] = [Math.floor(c / S / S), c % S, Math.floor(c / S) % S];
    return { level, face: f, i: Math.floor((((i + 0.5) / S) * G) / TILE), j: Math.floor((((j + 0.5) / S) * G) / TILE) };
  };

  it('has each of its lakes, the sea’s level too, at one level all over: none of it aslant, its hollows lower than the sea dry or their own lake’s', () => {
    const { map, plan, steps } = made(3000);
    const S = map.size;
    const levels = new Set([0, ...steps.water.lakes.map((l) => Math.round(l.level))]);
    const hollow = (c: number) => map.cells[c * 4]! < -20 && map.wet[c * 4]! !== 0;
    const inLake = (c: number) => steps.water.lake[c]! >= 0 && map.water[c * 4]! > 0;
    const picked = [hollow, inLake].flatMap((is) => Array.from(steps.water.lake.keys()).filter(is).filter((_, k) => k % 9 === 0).slice(0, 6));
    expect(picked.length).toBe(12);
    let [wetAt, dryLow, aslant] = [0, 0, 0];
    for (const c of picked) {
      const key = keyAt(map, c, 2);
      const water = new Float32Array(TILE_WATER);
      const land = tileOf(plan, map, key, water);
      const G = levelSize(2);
      for (let k = 0; k < TILE_SIDE * TILE_SIDE; k++) {
        const o = k * WET;
        if (water[o]! <= land[o]!) {
          if (land[o]! < -20) dryLow++;
          continue;
        }
        wetAt++;
        // (A lake district's small lakes each at its own.)
        const d = faceWay(key.face, (key.i * TILE - 1 + (k % TILE_SIDE) + 0.5) / G, (key.j * TILE - 1 + Math.floor(k / TILE_SIDE) + 0.5) / G);
        if (!levels.has(water[o]!) && oneAt(plan.shapes.lakeShare, S, d) <= 0) aslant++;
      }
    }
    expect(wetAt).toBeGreaterThan(1000);
    // (Land lower than its sea, and dry.)
    expect(dryLow).toBeGreaterThan(1000);
    expect(aslant).toBe(0);
  });

  it('gives a tile its rivers: where one runs, its off goes through nought, its bed no higher than its land; the whole read the same', () => {
    const { map, plan, steps } = made(3000);
    const w = steps.water;
    const c = Array.from(w.flow.keys()).find((k) => !w.ocean[k] && w.lake[k]! < 0 && w.flow[k]! > 4000 && w.flow[k]! < 9000 && map.cells[k * 4]! > 200)!;
    const key = keyAt(map, c);
    const lod = new Lod(map);
    let crossed = 0;
    // (Its tile and those round it: its river wanders through some of them.)
    for (let dj = -1; dj <= 1; dj++)
      for (let di = -1; di <= 1; di++) {
        const k = { ...key, i: key.i + di, j: key.j + dj };
        const water = new Float32Array(TILE_WATER);
        const land = tileOf(plan, map, k, water);
        lod.add(k, land, 0, water);
        const one = TILE_SIDE * TILE_SIDE * WET;
        for (let b = 1; b < TILE_SIDE - 1; b++)
          for (let a = 1; a < TILE_SIDE - 2; a++) {
            const o = one + (b * TILE_SIDE + a) * WET;
            // (The same river's, from one cell to the next.)
            if (!water[o + 1]! || !water[o + WET + 1]! || riverFrom(water[o + 3]!)[0] !== riverFrom(water[o + WET + 3]!)[0]) continue;
            if (water[o]! * water[o + WET]! < 0 && Math.abs(water[o]! - water[o + WET]!) < 900) crossed++;
          }
      }
    expect(crossed).toBeGreaterThan(5);
    // Read whole at a cell's very middle: its own off, smoothed over its neighbours'.
    const G = levelSize(4);
    const x = key.i * TILE + 20;
    const y = key.j * TILE + 30;
    const read = lod.waterWhole(key.face, x, y, 4, new Float32Array(WATER_NUMBERS));
    expect(read.length).toBe(WATER_NUMBERS);
    expect(read[RIVERS_AT[0]! + 3]).toBeGreaterThanOrEqual(0);
    expect(faceWay(key.face, (x + 0.5) / G, (y + 0.5) / G).length).toBe(3);
  });
});

describe('what each piece keeps of it, and the card’s rule', () => {
  it('packs its depth, its river’s share, its salt and its gravel in one number, finest by its shores', () => {
    for (const deep of [-60, -3, -0.4, -0.02, 0, 0.01, 0.3, 4, 60, 250]) {
      const [d, river, salt, gravel] = waterFrom(waterPacked(deep, 0.4, -0.5, 0.6));
      expect(Math.abs(d - deep), String(deep)).toBeLessThan(0.0002 + 0.006 * Math.sqrt(Math.abs(deep)));
      expect(river).toBeCloseTo(0.4, 2);
      expect(salt).toBeCloseTo(-0.5, 1);
      expect(gravel).toBeCloseTo(0.6, 1);
    }
    expect(waterFrom(waterPacked(0, 0, 0, 0)).slice(1)).toEqual([0, 0, 0]);
    // (Where its sea does not reach: its gravel less one, turned over.)
    expect(waterFrom(waterPacked(-5, 0, 0, -1))[3]).toBe(-1);
    expect(waterFrom(waterPacked(-5, 0, 0, -1.6))[3]).toBeCloseTo(-1.6, 1);
  });

  it('writes the same numbers in the card’s rule, read by the land’s maker and by what is planted', () => {
    for (const v of [RIVER.steep, RIVER.hills[0], RIVER.deep[2], RIVER.bank[2], RIVER.seen[1]]) expect(NEAR_WATER_GLSL).toContain(String(v));
    for (const text of [MAKER_FS, GROWN_FS]) {
      expect(text).toContain('vec4 wet = waterOn(water, h, lies, px, u_high);');
      expect(text.split('float landAt(').length).toBe(2);
    }
    expect(GROWN_FS).toContain('treeStands(top, sunk_, seaOver_,');
    // (Its sea's level is the sea's where that reaches alone, and a beach is by it.)
    expect(MAKER_FS).toContain('seaHere_ = water.a.x > -0.5;');
    expect(MAKER_FS).toContain('return max(h, wet.y - ');
    expect(NEAR_WATER_PAINT_GLSL).toContain('gravelOf(w.w)');
    expect(GROWN_FS).toContain('seaOver_ = sea0 ? y - u_land.x : 1e6;');
  });
});
