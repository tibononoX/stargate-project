// Craters by rule 2.9 (docs/CRATER_PLAN.md phases 0 and 2; craters.ts, relief.ts cratersAt).
import { keepsCraters } from '../src/tuner/camera/glTerrain.ts';
import { CRATERS_KEPT_GLSL } from '../src/tuner/camera/terrain.ts';
import { MAKER_FS } from '../src/tuner/camera/terrainGlsl.ts';
import { describe, expect, it } from 'vitest';
import { airCut, airLets, cellsHold, complexFrom, crater, craters1km, craterSeen, cratersOver, craterWorld, CRATER_CELLS, CRATER_SHAPE, depthsOf, FILLS, groundAge, NO_CRATERS, seenOver, VOLUMES, widthOf, type CraterWorld } from '../src/tuner/camera/craters.ts';
import { readFileSync } from 'node:fs';
import { craterBlocksAt, cratersAt, CRATERS, CRATERS_FOR_COVERS, FRESH, freshMean, LATTICES, RELIEF_GLSL } from '../src/tuner/camera/relief.ts';
import { discFresh, MAP_NARROWEST, mapCraters } from '../src/tuner/camera/mapCraters.ts';
import { EARTHLIKE } from '../src/tuner/camera/kit.ts';
import { riseOf } from '../src/tuner/camera/volcanoes.ts';
import type { Environment } from '@stargate/shared';

const G = 9.80665;
const air = (pressure: number) => ({ atmosphere: { pressure } }) as unknown as Environment;
const moon: CraterWorld = craterWorld({ env: air(0), seed: 1, regime: 'dead', age: 4.5, gravity: 1.62, water: false, high: 500, ice: false, giantMoon: false, titan: false });
const earth: CraterWorld = craterWorld({ env: air(1), seed: 1, regime: 'plates', age: 4.5, gravity: G, water: true, high: 0, ice: false, giantMoon: false, titan: false });

describe('craters by rule 2.9', () => {
  it('as many as the Moon has on ground so old, never past the equilibrium', () => {
    expect(craters1km(1)).toBeCloseTo(0.0008, 4);
    expect(craters1km(3.5)).toBeGreaterThan(0.004);
    expect(craters1km(3.5)).toBeLessThan(0.006);
    expect(craters1km(4)).toBeGreaterThan(0.055);
    expect(craters1km(4)).toBeLessThan(0.07);
    // (Small ones capped: 0.08 / D².)
    expect(cratersOver(0.1, { age: 4, rate: 1 })).toBeCloseTo(8, 6);
    expect(cratersOver(10, { age: 4, rate: 1 })).toBeCloseTo(craters1km(4) / 100, 8);
  });

  it('the air stops the small ones: Venus none under 2 km, the Earth few under 100 m, airless none stopped', () => {
    const venus = airCut(92, 8.87);
    expect(airLets(2, venus)).toBe(0);
    expect(airLets(25, venus)).toBe(1);
    const earthCut = airCut(1, G);
    expect(earthCut).toBeCloseTo(0.1, 3);
    expect(airLets(0.04, earthCut)).toBe(0);
    expect(airLets(0.25, earthCut)).toBe(1);
    expect(airCut(0, 1.62)).toBe(0);
    expect(airCut(0.006, 3.71)).toBeLessThan(0.006);
  });

  it('complex past 3 km over the pull in g: the Moon 18 km, Mars 8, the Earth 3, ice half', () => {
    expect(complexFrom(1.62, false)).toBeCloseTo(18.2, 0);
    expect(complexFrom(3.71, false)).toBeCloseTo(7.9, 0);
    expect(complexFrom(G, false)).toBeCloseTo(3, 5);
    expect(complexFrom(G, true)).toBeCloseTo(1.5, 5);
  });

  it('each shape whole at its rim and gone past twice its radius; seen coarse, it holds as much', () => {
    for (const complex of [false, true]) {
      expect(crater(1 - 1e-9, 2, 0.4, complex)).toBeCloseTo(crater(1, 2, 0.4, complex), 5);
      expect(Math.abs(crater(1.999, 2, 0.4, complex))).toBeLessThan(0.001);
      expect(crater(2, 2, 0.4, complex)).toBe(0);
      expect(crater(0, 2, 0.4, complex)).toBeLessThan(0);
      const sum = (gone: number) => {
        let v = 0;
        for (let i = 0; i < 4000; i++) v += craterSeen((i + 0.5) / 2000, 2, 0.4, complex, gone) * 2 * Math.PI * ((i + 0.5) / 2000) * (1 / 2000);
        return v;
      };
      expect(sum(1)).toBeCloseTo(sum(0), 3);
      expect(sum(0.5)).toBeCloseTo(sum(0), 3);
    }
    expect(VOLUMES.simple[0]).toBeLessThan(0);
  });

  it("each world's own: a dead airless one old and full, the Earth's worn away but its big ones, a heat-pipe's none", () => {
    expect(moon.old).toBe(4.5);
    expect(moon.plains).toBeLessThan(moon.old);
    expect(groundAge(moon, 1000)).toBe(moon.old);
    expect(groundAge(moon, 0)).toBe(moon.plains);
    expect(earth.wear).toBe(50);
    expect(groundAge(earth, -100)).toBe(earth.seaFloor);
    // (The Earth: a 1 km crater lasts 20 Myr; a 20 km one keeps far more of its own.)
    expect(seenOver(1, earth, 1)).toBeLessThan(seenOver(1, moon, 4.5) / 1000);
    expect(seenOver(20, earth, 1)).toBeGreaterThan(0);
    const io = craterWorld({ env: air(0), seed: 1, regime: 'heatpipe', age: 4.5, gravity: 1.8, water: false, high: 0, ice: false, giantMoon: true, titan: false });
    expect(seenOver(1, io, groundAge(io, 100))).toBe(0);
    // (A giant's moon: 2 to 4 times its system's rate.)
    const lone = craterWorld({ env: air(0), seed: 9, regime: 'dead', age: 4.5, gravity: 1.62, water: false, high: 0, ice: false, giantMoon: false, titan: false });
    const moonOf = craterWorld({ env: air(0), seed: 9, regime: 'dead', age: 4.5, gravity: 1.62, water: false, high: 0, ice: false, giantMoon: true, titan: false });
    expect(moonOf.rate / lone.rate).toBeGreaterThanOrEqual(2);
    expect(moonOf.rate / lone.rate).toBeLessThanOrEqual(4);
  });

  it("the land's lattices: an old airless world's small ones saturated, the Earth's all but empty; widths from a fifth to four fifths of a cell", () => {
    expect(LATTICES.slice(CRATERS)).toEqual([...CRATER_CELLS]);
    expect(cellsHold(0.025, moon, 4.5).fill).toBe(1);
    expect(cellsHold(0.025, earth, 1).fill).toBe(0);
    expect(cellsHold(25.6, earth, 1).fill).toBeLessThan(0.01);
    for (const u of [0, 0.3, 0.999]) {
      const w = widthOf(1, 2, u);
      expect(w).toBeGreaterThanOrEqual(0.2 - 1e-9);
      expect(w).toBeLessThanOrEqual(0.8 + 1e-9);
    }
  });
});

describe("the land's craters (relief.ts cratersAt)", () => {
  const R = 1_700_000;
  // (A grid over 40 km by 40 km of ground on a moon of 1,700 km: many cells of every lattice but the widest two.)
  const places = Array.from({ length: 6400 }, (_, k) => {
    const [x, z] = [((k % 80) - 40) * 500 + 137, (Math.floor(k / 80) - 40) * 500 + 59];
    const d = [x / R, 1, z / R];
    const l = Math.hypot(d[0]!, d[1]!, d[2]!);
    const up = [d[0]! / l, d[1]! / l, d[2]! / l] as [number, number, number];
    return { q: [R * up[0] + 1000, R * (up[1] - 1) - 2000, R * up[2] + 500] as [number, number, number], up };
  });

  it('none with no planet', () => {
    expect(cratersAt(places[3]!.q, places[3]!.up, 100, 0, NO_CRATERS)).toBe(0);
  });

  it('an old airless world full of them, as deep as their widths make them; its mean the same however coarse the pieces (no pumping)', () => {
    const mean = (v: number[]) => v.reduce((s, x) => s + x, 0) / v.length;
    const at = (px: number) => places.map((p) => cratersAt(p.q, p.up, 1000, px, moon));
    const fine = at(0);
    expect(fine.filter((h) => h !== 0).length).toBeGreaterThan(fine.length * 0.5);
    expect(Math.min(...fine)).toBeLessThan(-1);
    for (const h of fine) expect(Number.isFinite(h)).toBe(true);
    // (At 400 m its lattices of cells to 1.6 km are all gone, their mean in their place; the wider ones' craters each a dip that holds as much.)
    const coarse = at(400);
    expect(Math.abs(mean(coarse) - mean(fine))).toBeLessThan(0.15 * Math.abs(mean(fine)) + 0.3);
  });
});

describe("a world's big craters, on its map (mapCraters.ts, volcanoes.ts riseOf)", () => {
  it('as many as its ground keeps: an old airless world hundreds, the widest first, each on the sphere; a heat-pipe none', () => {
    const list = mapCraters(moon, 1737);
    expect(list.length).toBeGreaterThan(50);
    expect(list.length).toBeLessThan(5000);
    for (let i = 1; i < list.length; i++) expect(list[i]!.crater).toBeLessThanOrEqual(list[i - 1]!.crater);
    for (const v of list) {
      expect(Math.hypot(...v.at)).toBeCloseTo(1, 6);
      expect(2 * v.crater * 1737).toBeGreaterThanOrEqual(MAP_NARROWEST - 1e-6);
      expect(v.kind === 'basin').toBe(2 * v.crater * 1737 > moon.complex);
    }
    const io = craterWorld({ env: air(0), seed: 1, regime: 'heatpipe', age: 4.5, gravity: 1.8, water: false, high: 0, ice: false, giantMoon: true, titan: false });
    expect(mapCraters(io, 1820)).toEqual([]);
    // (Its own: another seed, other places.)
    const other = mapCraters({ ...moon, salt: moon.salt + 101 }, 1737);
    expect(other[0]!.at).not.toEqual(list[0]!.at);
  });

  it('laid on its map, each holds as much however coarse its cells', () => {
    const v = mapCraters(moon, 1737)[10]!;
    const sum = (cell: number) => {
      let total = 0;
      const n = 4000;
      for (let i = 0; i < n; i++) {
        const off = ((i + 0.5) / n) * 3 * Math.max(v.wide, 1.2 * cell);
        total += riseOf(v, off, cell) * 2 * Math.PI * off * ((3 * Math.max(v.wide, 1.2 * cell)) / n);
      }
      return total;
    };
    const fine = sum(v.crater / 20);
    expect(fine).toBeLessThan(0);
    for (const cell of [v.crater / 2, v.crater * 2, v.crater * 6]) expect(sum(cell)).toBeCloseTo(fine, -Math.floor(Math.log10(Math.abs(fine))) + 2);
  });
});

describe("fresh craters' ground (relief.ts craterFresh, glTrial.ts)", () => {
  it('bright only on an airless world, at most a share of the young ones, none round the gate', () => {
    expect(FRESH.youngMost).toBeLessThanOrEqual(0.3);
    expect(RELIEF_GLSL).toContain(`if (young_ >= ${FRESH.youngMost.toFixed(2)}`);
    const land = readFileSync(new URL('../src/tuner/camera/glTrial.ts', import.meta.url), 'utf8');
    // (Made once a piece and kept with its slopes, on a dry world alone, none worked out a pixel: terrain.ts CRATERS_KEPT_GLSL; the owner, 2026-12-15:
    // "do both", then "optimize, optimize and optimize". How high they lie, which parts its high ground from its plains, the same.)
    expect(land).toContain("'    craterFresh_ = pieceCraters_.y;\\n'");
    expect(land).toContain("'      craterUnder_ = pieceCraters_.x;\\n'");
    expect(MAKER_FS).toContain(`craters.x = cratersOf2(stepTo(x), d, map0.x, spacing, spacing, ${CRATERS_FOR_COVERS}, false).x;`);
    // (From 3 km up each pixel's own, the smallest finer than its pieces keep them.)
    expect(land.match(/craterFresh\(/g)).toHaveLength(1);
    expect(land).toContain("(once ? '    if (craterRule_.y < 1e-3) {");
    expect(MAKER_FS).toContain('if (craterRule_.y < 1e-3) craters.y = craterFresh(stepTo(x), d, map0.x, spacing);');
    expect(MAKER_FS).toContain('o = uvec4(slopeAt(t, false), slopeAt(t, true), waterKept() ? texelFetch(u_fineHeights, t + 1, 0).b : cratersKept() ? cratersPacked(craters.x, craters.y) : 0u, river);');
    // (Its pieces' atlas with room for them on the same worlds alone: glTerrain.ts keepsCraters.)
    expect(CRATERS_KEPT_GLSL).toContain('return kit_.x > 0.5 && craterRule_.x > 0.0;');
    const dry = { ...EARTHLIKE, noWater: 1 };
    expect([{ kit: dry, craters: { ...NO_CRATERS, rate: 1 } }, { kit: dry, craters: NO_CRATERS }, { kit: EARTHLIKE, craters: { ...NO_CRATERS, rate: 1 } }].map((m) => keepsCraters(m as never))).toEqual([true, false, false]);
  });
});

describe("blocks round fresh craters (relief.ts craterBlocksAt, thingPlaces.ts and treePlacesGlsl.ts mayBe)", () => {
  it('strewn round a few young craters on an airless world, nowhere else; the card reads the same', () => {
    const R = 1_700_000;
    const at = (k: number) => {
      const [x, z] = [((k % 150) - 75) * 300 + 11, (Math.floor(k / 150) - 75) * 300 + 7];
      const l = Math.hypot(x / R, 1, z / R);
      const up = [x / R / l, 1 / l, z / R / l] as [number, number, number];
      return { q: [R * up[0] + 3000, R * (up[1] - 1) - 1000, R * up[2] + 2000] as [number, number, number], up };
    };
    const blocks = Array.from({ length: 22500 }, (_, k) => at(k)).map(({ q, up }) => craterBlocksAt(q, up, moon));
    const strewn = blocks.filter((b) => b > 0.3).length / blocks.length;
    expect(strewn).toBeGreaterThan(0.001);
    expect(strewn).toBeLessThan(0.3);
    for (const b of blocks) expect(b).toBeLessThanOrEqual(1);
    expect(craterBlocksAt(at(5).q, at(5).up, NO_CRATERS)).toBe(0);
    const card = readFileSync(new URL('../src/tuner/camera/treePlacesGlsl.ts', import.meta.url), 'utf8');
    expect(card).toContain("max(${look('stony', 'q')}, craterBlocks(q, thingUp_))");
    const processor = readFileSync(new URL('../src/tuner/camera/thingPlaces.ts', import.meta.url), 'utf8');
    expect(processor).toContain("Math.max(lookAt(p, 'stony'), blocksAt(p))");
  });
});

describe('old craters filled and sunk (craters.ts depthsOf: FILLS, GHOSTS)', () => {
  const base = { env: air(0.006), seed: 3, regime: 'stagnant' as const, age: 4.5, gravity: 3.71, water: false, high: 0, ice: false, giantMoon: false, titan: false };
  it("a Mars's old bowls filled with dust, its young ones as made; an icy world's oldest wide ones ghosts", () => {
    const mars = craterWorld({ ...base, dusty: true });
    const bare = craterWorld(base);
    expect(mars.fill).toBe(FILLS.dusty);
    expect(depthsOf(20, mars, 1).deep).toBeCloseTo(depthsOf(20, bare, 1).deep, 6);
    expect(depthsOf(20, mars, 0.3).deep).toBeCloseTo(depthsOf(20, bare, 0.3).deep * (1 - FILLS.dusty), 6);
    expect(depthsOf(20, mars, 0.3).rim).toBeCloseTo(depthsOf(20, bare, 0.3).rim, 6);
    const ice = craterWorld({ ...base, env: air(0), regime: 'ice', ice: true });
    expect(depthsOf(200, ice, 0.3).deep).toBeLessThan(0.15 * depthsOf(200, { ...ice, ice: 0 }, 0.3).deep * CRATER_SHAPE.softOnIce);
    expect(depthsOf(5, ice, 0.3).deep).toBeCloseTo(depthsOf(5, { ...ice, ice: 0 }, 0.3).deep * CRATER_SHAPE.softOnIce, 6);
    expect(depthsOf(200, ice, 1).deep).toBeCloseTo(depthsOf(200, { ...ice, ice: 0, complex: ice.complex }, 1).deep * CRATER_SHAPE.softOnIce, 6);
  });
});

describe('young craters on a far disc (relief.ts freshMean, mapCraters.ts discFresh, maps/groundWorker.ts)', () => {
  it("an airless world a little brighter on the whole; a young big one bright to its rays' end, none elsewhere", () => {
    const mean = freshMean(moon, 1_737_000);
    expect(mean).toBeGreaterThan(0);
    expect(mean).toBeLessThan(0.5);
    expect(freshMean(NO_CRATERS, 1_737_000)).toBe(0);
    const young = { ...mapCraters(moon, 1737)[0]!, age: 0 };
    expect(discFresh(young.at, [young], moon)).toBe(1);
    const far: [number, number, number] = [-young.at[0], -young.at[1], -young.at[2]];
    expect(discFresh(far, [young], moon)).toBeLessThan(1e-6);
    expect(discFresh(young.at, [{ ...young, age: 1 }], moon)).toBe(0);
  });
});
