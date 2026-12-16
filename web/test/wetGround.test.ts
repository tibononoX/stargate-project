// Wet ground (src/tuner/camera/wetGround.ts; docs/biomes-plan/13, the biomes plan's phase 8): which covers its water makes, where; what stands in it, zone by
// zone; the card's rule by the same numbers. (The two sides' plants measured against each other in the game: part 13.)
import { describe, expect, it } from 'vitest';
import { COVER_GLSL, coverClimate, coverWeights, COVERS, forestMargin, N_COVERS, PLANT_COVERS, wateredShare, type Cover } from '../src/tuner/camera/cover.ts';
import { offMaps, NOT_ON_MAPS } from '../src/tuner/camera/coverMap.ts';
import { EARTHLIKE } from '../src/tuner/camera/kit.ts';
import { lookAt } from '../src/tuner/camera/look.ts';
import { POOLED } from '../src/tuner/camera/nearWaterPaint.ts';
import { KINDS, isPlant } from '../src/tuner/camera/things.ts';
import { OFTEN, SIZED } from '../src/tuner/camera/thingPlaces.ts';
import { GROWN_FS } from '../src/tuner/camera/treePlacesGlsl.ts';
import { FOREST_KINDS, WET_BY, wetTreeOf } from '../src/tuner/camera/treePlaces.ts';
import { BOG, DRY_HERE, isWet, MARSH, MARSH_TREES, poolOf, RIBBON, RUNS, seasOwn, TIDE, tideOf, treeStands, WATERED, wateredBy, wetKind, WET_COVERS, WET_ROWS, wetTrees, type WetHere } from '../src/tuner/camera/wetGround.ts';

/** The cover of a flat place so high over its fresh water (m), in a climate: its summer's warmth, its rain, half its year's swing, °C and m a year. */
const coverAt = (c: { summer: number; rain: number; half: number; term?: number; driest?: number }, wet: Partial<WetHere> = {}, field = 0, above = 200, kit = EARTHLIKE): Cover => {
  const out = coverWeights(coverClimate(c.summer, c.rain, c.half, c.term ?? 0.14, c.driest ?? 0.06, 0), field, 0, new Float32Array(N_COVERS), kit, above, 0, { ...DRY_HERE, tan: 0.01, ...wet });
  expect(out.reduce((a, b) => a + b, 0)).toBeCloseTo(1, 5);
  return COVERS[out.indexOf(Math.max(...out))]!;
};
const TEMPERATE = { summer: 18, rain: 0.9, half: 9 };
const WARM = { summer: 27, rain: 1.6, half: 7 };
const TROPICS = { summer: 27, rain: 2.4, half: 2 };
const DESERT = { summer: 33, rain: 0.05, half: 9 };
const COLD_DESERT = { summer: 20, rain: 0.05, half: 14 };
const TAIGA = { summer: 15, rain: 0.6, half: 17 };
const WET_COOL = { summer: 13, rain: 1.6, half: 5 };

describe('wet ground', () => {
  it('is none where nothing is told of its water, nor far over it, nor on a slope: the covers as they were', () => {
    for (const c of [TEMPERATE, WARM, TROPICS, DESERT, TAIGA]) {
      const dry = coverAt(c, { tan: 10 });
      expect(isWet(dry)).toBe(false);
      expect(coverAt(c, { low: 12 })).toBe(dry);
      expect(coverAt(c, { low: 0.5, tan: 0.3 })).toBe(dry);
    }
  });
  it('is marsh by the water of a land that is not dry, swamp forest where it is warm, a bog where it is cold, a green ribbon in a dry land', () => {
    expect(coverAt(TEMPERATE, { low: 0.5 })).toBe('marsh');
    expect(coverAt(WARM, { low: 0.5 })).toBe('swamp forest');
    expect(coverAt(TROPICS, { low: 0.5 })).toBe('swamp forest');
    expect(coverAt(TAIGA, { low: 0.5 })).toBe('bog');
    expect(coverAt(DESERT, { low: 3 })).toBe('green ribbon');
    expect(coverAt(COLD_DESERT, { low: 3 })).toBe('green ribbon');
  });
  it('stands in its water to 2 m deep and up to some 1.2 m over it, wide here and a bare bank there by the choosing field; a ribbon some 130 m wide by a river', () => {
    expect(coverAt(TEMPERATE, { low: -1.5 })).toBe('marsh');
    expect(isWet(coverAt(TEMPERATE, { low: -2.5 }))).toBe(false);
    const top = (c: typeof TEMPERATE, field: number) => Array.from({ length: 200 }, (_, i) => i * 0.05).filter((low) => isWet(coverAt(c, { low }, field))).length * 0.05;
    expect(top(TEMPERATE, 0)).toBeCloseTo(MARSH.top, 0);
    expect(top(TEMPERATE, 0.9)).toBeGreaterThan(1.8);
    expect(top(TEMPERATE, -0.9)).toBeLessThan(0.6);
    expect(top(DESERT, 0)).toBeCloseTo(RIBBON.top, 0);
    expect(isWet(coverAt(DESERT, { low: -1 }))).toBe(false);
  });
  it('by a river is its biome’s own down to its bank, a fringe of reeds at its edge alone: no swamp, no bog, no willow; a dry land’s ribbon as it was', () => {
    for (const c of [TEMPERATE, WARM, TROPICS, TAIGA]) {
      for (const field of [-0.9, 0, 0.9]) {
        const own = coverAt(c, { low: 1000 }, field);
        for (const low of [0.7, 1, 2]) expect(coverAt(c, { low, run: 1 }, field)).toBe(own);
        // (Its water open, nothing of wet ground's in it.)
        for (const low of [-0.5, -1.5]) expect(isWet(coverAt(c, { low, run: 1 }, field))).toBe(false);
      }
      expect(coverAt(c, { low: 0.05, run: 1 })).toBe('marsh');
    }
    expect(RUNS.top + RUNS.by).toBeLessThan(MARSH_TREES[0]);
    expect(coverAt(DESERT, { low: 3, run: 1 })).toBe('green ribbon');
  });
  it('is bog without any water by it on the cold woods’ lowest flats, and where it rains all year under cool summers, but on steep ground', () => {
    expect(coverAt(TAIGA, { floor: 1 }, 0.5)).toBe('bog');
    expect(coverAt(TAIGA, { floor: 0.5 }, 0.5)).toBe('taiga');
    expect(coverAt(TAIGA, { floor: 1, tan: BOG.flat[1] }, 0.5)).toBe('taiga');
    expect(coverAt(WET_COOL)).toBe('bog');
    expect(coverAt(WET_COOL, { tan: BOG.steep[1] })).not.toBe('bog');
    expect(coverAt({ ...WET_COOL, rain: 0.95 })).not.toBe('bog');
  });
  it('is mangrove or salt marsh between the tides of a flat coast out of the waves, a beach on the others; none on a desert’s coast', () => {
    expect(coverAt(TROPICS, { tide: 1 }, 0, 0.5)).toBe('mangrove');
    expect(coverAt(TEMPERATE, { tide: 1 }, 0, 0.5)).toBe('salt marsh');
    expect(coverAt(TROPICS, {}, 0, 0.5)).toBe('beach');
    expect(coverAt(TROPICS, { tide: 1, tan: TIDE.flat[1] }, 0, 0.5)).toBe('beach');
    expect(coverAt(DESERT, { tide: 1 }, 0, 0.5)).toBe('beach');
    expect(isWet(coverAt(TROPICS, { tide: 1 }, 0, 2))).toBe(false);
    // (By the planet's country, or a river's mouth. The sea's own water makes no marsh: as high over it as over its sea.)
    expect([tideOf(0.4, 1000), tideOf(0.6, 1000), tideOf(0.4, 1)]).toEqual([0, 1, 1]);
    expect([seasOwn(0.8, 0.8), seasOwn(0.8, 3)]).toEqual([true, false]);
  });
  it('has none of it on a world where nothing grows or without water; all of it its plants’', () => {
    for (const c of WET_COVERS) expect(PLANT_COVERS).toContain(c);
    expect(isWet(coverAt(TEMPERATE, { low: 0.5 }, 0, 200, { ...EARTHLIKE, noPlants: 1 }))).toBe(false);
    expect(isWet(coverAt(TEMPERATE, { low: 0.5 }, 0, 200, { ...EARTHLIKE, noWater: 1 }))).toBe(false);
  });
  it('gives its plants all the water they need: a desert river’s trees grow whole', () => {
    const c = coverClimate(DESERT.summer, DESERT.rain, DESERT.half, 0.14, 0.06, 0);
    expect(forestMargin(c, 0)).toBeLessThan(0);
    expect(forestMargin({ ...c, wets: wateredBy(c.wets, 1) }, 0)).toBeGreaterThan(2);
    expect([wateredBy(0.1, 1), wateredBy(5, 1), wateredBy(0.1, 0)]).toEqual([WATERED, 5, 0.1]);
    const shares = new Float32Array(N_COVERS);
    shares[COVERS.indexOf('green ribbon')] = 0.5;
    shares[COVERS.indexOf('bog')] = 0.5;
    expect(wateredShare(shares)).toBe(0.5);
  });
  it('is on no map, told by the covers it lies beside: its trees’ pictures made on a world that can have it', () => {
    for (const c of WET_COVERS) expect(NOT_ON_MAPS).toContain(c);
    const on = (...covers: Cover[]) => offMaps(Float32Array.from(COVERS, (c) => (covers.includes(c) ? 1 : 0)));
    expect(on('desert')).toEqual(['beach', 'salt marsh', 'green ribbon', 'fresh lava', 'old lava']);
    expect(on('jungle')).toContain('mangrove');
    expect(on('taiga')).toContain('bog');
    expect(on('taiga')).not.toContain('mangrove');
  });
});

describe('what stands in it', () => {
  const kinds = (cover: (typeof WET_COVERS)[number], low: number, still = true, hot = false) => new Set(Array.from({ length: 100 }, (_, i) => wetKind(cover, low, i / 100, still, hot, 0)).filter(Boolean));
  it('comes in its order out of a marsh’s water: lilies, reeds and cattails, sedges, the wet meadow, its willows last', () => {
    expect([...kinds('marsh', -1.5)]).toEqual(['lily']);
    expect([...kinds('marsh', -0.5)]).toEqual(['reed', 'cattail']);
    expect([...kinds('marsh', 0.15)]).toContain('tussock');
    expect([...kinds('marsh', 0.6)]).toEqual(['iris', 'yellow', 'white', 'tuft']);
    expect([wetTrees('marsh', 0.5), wetTrees('marsh', 1)]).toEqual([0, 1]);
    // (No lilies on a river; papyrus where its winters are hot; nothing past 2 m.)
    expect(kinds('marsh', -1.5, false).size).toBe(0);
    expect(kinds('marsh', -0.5, true, true)).toContain('papyrus');
    expect(kinds('marsh', -2.5).size).toBe(0);
  });
  it('has a row for any height, each kind one of the land’s, sized', () => {
    for (const c of WET_COVERS) {
      expect(WET_ROWS[c].at(-1)!.to).toBeGreaterThan(50);
      for (const r of WET_ROWS[c])
        for (const [kind, upTo] of [...r.kinds, ...(r.hot ?? [])]) {
          expect(KINDS, kind).toContain(kind);
          expect(SIZED[kind as keyof typeof SIZED], kind).toBeDefined();
          expect(isPlant(kind as (typeof KINDS)[number]) || kind === 'tuft', kind).toBe(true);
          expect(upTo).toBeLessThanOrEqual(1);
        }
    }
    expect(OFTEN.fern).toBeGreaterThan(0);
  });
  it('stands swamp trees in 1.5 m of water, mangroves under the tide, the rest on dry land', () => {
    expect([treeStands('swamp forest', 1.4, 100, 1, -0.4), treeStands('swamp forest', 1.6, 100, 1, -0.4)]).toEqual([true, false]);
    expect([treeStands('mangrove', -60, -0.5, 1, -0.4), treeStands('mangrove', -60, -0.7, 1, -0.4)]).toEqual([true, false]);
    expect([treeStands('marsh', -0.9, 100, 1, -0.4), treeStands('marsh', 0.1, 100, 1, -0.4), treeStands('woods', -60, 0.5, 1, -0.4)]).toEqual([true, false, false]);
  });
  it('has its own trees by its warmth: willows and alders, swamp cypresses, palms where it is hot, poplars along a cool desert’s river', () => {
    const of = (cover: string, warm: number, summer: number) => new Set(Array.from({ length: 100 }, (_, i) => FOREST_KINDS[wetTreeOf(cover, i / 100, warm, summer)]));
    expect(of('marsh', 9, 18)).toEqual(new Set(['willow', 'beech']));
    expect(of('swamp forest', 18, 26)).toEqual(new Set(['swampCypress']));
    expect(of('swamp forest', 25, 27)).toEqual(new Set(['canopyTree', 'palm']));
    expect(of('green ribbon', 8, 22)).toEqual(new Set(['poplar', 'willow']));
    expect(of('green ribbon', 24, 33)).toEqual(new Set(['palm', 'acacia']));
    expect(of('mangrove', 26, 28)).toEqual(new Set(['mangrove']));
    expect(of('bog', -1, 15)).toEqual(new Set(['pine']));
    expect(WET_BY.sick).toBeLessThan(0.5);
  });
  it('has pools on some 15 % of a flat bog, none on a slope, where nothing grows', () => {
    let pools = 0;
    const n = 6000;
    for (let i = 0; i < n; i++) {
      const p = [((i * 7919) % 100_003) * 1.7, ((i * 104_729) % 99_991) * 0.9, ((i * 1_299_709) % 100_019) * 1.3] as const;
      pools += poolOf(lookAt(p, 'groves'), lookAt(p, 'tops'), 0) / n;
    }
    expect(pools).toBeGreaterThan(POOLED - 0.03);
    expect(pools).toBeLessThan(POOLED + 0.03);
    expect(poolOf(1, 1, 0.1)).toBe(0);
    expect(wetKind('bog', 5, 0.1, false, false, 1)).toBeNull();
  });
  it('is worked out on the card by the same numbers, its slopes by the land’s own up', async () => {
    for (const v of [MARSH.top, MARSH.by, RIBBON.top, RIBBON.by, BOG.rain, TIDE.top]) expect(COVER_GLSL).toContain(String(v));
    for (const c of WET_COVERS) expect(COVER_GLSL).toContain(`cw${COVERS.indexOf(c)}_ = rest * k`);
    for (const [cover, rows] of Object.entries(WET_ROWS)) for (const r of rows) for (const [kind, upTo] of r.kinds) expect(GROWN_FS, `${cover} ${kind}`).toContain(`k < ${Number.isInteger(upTo) ? upTo.toFixed(1) : upTo} ? ${KINDS.indexOf(kind)} :`);
    expect(GROWN_FS).toContain('if (own_) y_ -= max(0.0, lastWater.x);');
    // (The slope's normal is the chart's, its up y: read against the way up at the gate, flat ground far from it was steep, and a salt flat had no crust.)
    const { readFileSync } = await import('node:fs');
    const land = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8');
    expect(land).toContain('float up_ = clamp(n.y, 1e-3, 1.0);');
    expect(land).not.toContain('dot(mesh, normalize(v_way))');
  });
});
