// Where every tree stands (src/tuner/camera/treePlaces.ts; docs/land-up-close-plan/10-one-ground-at-every-distance.md phase 3, R3): one place a tree, the
// same whoever looks and from however far, none on another, as many as its woods grow, on the land, clear of the gate. The processor's way, the graphics card's
// the same (treePlacesGlsl.ts; glWoods.ts compareTrees measures them against each other in the page).
import { afterEach, beforeAll, describe, expect, it } from 'vitest';
import { chartOfLatLon, mapWayOf, planet, RADIUS, recentre, wayTo } from '../src/tuner/camera/globe.ts';
import { bigSlope, climates, edgeBy, heightAt, KAWOOSH, KAWOOSH_MARGIN, limits, points, TREE, woodBy, woodedAt } from '../src/tuner/camera/land.ts';
import { lookAt, lookPoint } from '../src/tuner/camera/look.ts';
import { atGate } from '../src/tuner/camera/glWoods.ts';
import { blocksRound } from '../src/tuner/camera/glLattice.ts';
import { GROWN_FS, GROWN_SIDE, READ_AT, readAt, ROOF_FS, TREE_OF_GLSL, UNDER_FS } from '../src/tuner/camera/treePlacesGlsl.ts';
import { FINE } from '../src/tuner/camera/thingPlaces.ts';
import { worldForms, worldNumbers } from '../src/tuner/camera/worldBlock.ts';
import { has } from '../src/tuner/camera/forms.ts';
import { offMap, onMap } from '../src/tuner/camera/globeMap.ts';
import { ringOf } from '../src/tuner/camera/relief.ts';
import { EXACT_AT, exactAt, exactOf, mapCellOf, ringFrom } from '../src/tuner/camera/terrain.ts';
import { COVERS, FIRS, firShare } from '../src/tuner/camera/cover.ts';
import { acrossOf, AGED, ageIn, burnOf, BURNS, clumpOf, kindIn, moundNear, MOUNDS, CONIFERS, bigOf, BLOCK, BLOCKS, CELL, CELL_ANGLE, CELLS, cellHash, chartFit, CLIMB, drawOf, EVERGREEN, footOf, FOREST_KINDS, gathered, GROVE_BITS, GROVES, latticeOf, LEAVES_AT, leavesOf, lieOn, metricOf, nameOf, onChart, PATCH, patchCorner, PATCHES, RAW, reachOfTree, ROUND, SHORE, SIZE_STEP, SIZES, southOf, stepIn, tallOf, TILE, tileFrame, TILES, treeOf, treesIn, turnOf, wayOfCell, WIDE, WORDS, type Trees } from '../src/tuner/camera/treePlaces.ts';
import { LEAF } from '../src/tuner/camera/quadtree.ts';
import { ageAt, AT_STAGE, BORDER, chosen, kinAt, ROOF_ROUND, ROOM, stageAt, storeys, WAYS, type Would } from '../src/tuner/camera/treeStands.ts';
import { ANCIENT, CROWN_AT, DEAD, GROWN, isDead, OLD, YOUNG } from '../src/tuner/trees/ageing.ts';

// (The planet worked out once: some seconds.)
beforeAll(() => void planet(), 60_000);
afterEach(() => void recentre('gate'));

type Stood = { i: number; j: number; x: number; y: number; z: number; size: number; tree: number; reach: number; leaves: number; grove: number; climbs: [number, number]; thick: number };
/** A block's trees by what is kept of them, where they are on the chart now. */
function stood(face: number, bi: number, bj: number, t: Trees): Stood[] {
  const fit = chartFit(face, bi, bj);
  return Array.from({ length: t.words.length / WORDS }, (_, k) => {
    const [place, kept, lies] = [t.words[WORDS * k]!, t.words[WORDS * k + 1]!, t.words[WORDS * k + 2]!];
    const { x, z } = onChart(fit, ...acrossOf(place));
    const tree = treeOf(kept);
    return { i: bi * BLOCK + ((place & 65535) + 0.5) / 256, j: bj * BLOCK + ((place >>> 16) + 0.5) / 256, x, y: footOf(t, kept), z, size: bigOf(kept), tree, reach: reachOfTree(tree) * bigOf(kept), leaves: leavesOf(kept, lies), grove: (lies >>> 24) & ((1 << GROVE_BITS) - 1), climbs: lieOn(fit, lies), thick: ((lies >>> 16) & 255) / 255 };
  });
}
/** The trees of some tiles round a place of the planet, the chart moved there: `n` by `n` tiles, from the one it is in; how many hectares of it are wooded. */
function round(latitude: number, longitude: number, n = 1): { trees: Stood[]; face: number; ti: number; tj: number; hectares: number } {
  recentre(chartOfLatLon(latitude, longitude));
  const [face, i, j] = latticeOf(mapWayOf(latitude, longitude));
  const [ti, tj] = [Math.floor(i / TILE), Math.floor(j / TILE)];
  const raws = new Map<string, ReturnType<typeof treesIn>>();
  for (let b = 0; b < n; b++)
    for (let a = 0; a < n; a++) {
      const key = `${Math.floor(((ti + a) * TILE) / BLOCK)},${Math.floor(((tj + b) * TILE) / BLOCK)}`;
      if (!raws.has(key)) raws.set(key, new Uint32Array(BLOCK * BLOCK * RAW));
      treesIn(face, ti + a, tj + b, raws.get(key));
    }
  const trees = [...raws].flatMap(([key, raw]) => ((b) => stood(face, b[0]!, b[1]!, gathered(raw)))(key.split(',').map(Number)));
  const [E, F, G] = metricOf(i, j, RADIUS);
  // (How much of it its woods' pattern has trees on, standing as its covers' do there (biomeKit.ts stand): its glades and gaps aside.)
  const places = Array.from({ length: 1600 }, (_, k) => {
    const d = points.fromMap(wayOfCell(face, (ti + (n * ((k % 40) + 0.5)) / 40) * TILE, (tj + (n * (Math.floor(k / 40) + 0.5)) / 40) * TILE));
    const { x, z } = points.chart(d);
    const y = heightAt(x, z);
    woodedAt(x, z, y, climates.at(x, z, y));
    return woodBy(lookPoint(d, points.radius), TREE.stand);
  });
  const wooded = places.reduce((s, v) => s + v, 0) / places.length;
  return { trees, face, ti, tj, hectares: (wooded * Math.sqrt(E * G - F * F) * (n * TILE) ** 2) / 1e4 };
}
/** Fully grown woods of three kinds on the trial's world, and woods near their limits. */
const WOODS_AT = { woods: [-18, 112], evergreen: [-6, 88], taiga: [-49.552, -26.8781], jungle: [1.3128, 174.2101], thin: [-43.8783, 48.9064], savanna: [13.1299, -39.4515] } as const;

describe('where each tree stands', () => {
  it('cuts any planet into cells of one size, 4 to 5.6 m a side, and finds any place again', () => {
    planet();
    for (const [u, v] of [[0.5, 0.5], [0, 0.5], [0.5, 1], [0, 0], [1, 1], [0.1, 0.83], [0.71, 0.3]] as const) {
      const [i, j] = [Math.min(CELLS - 3, Math.max(2, Math.floor(u * CELLS))), Math.min(CELLS - 3, Math.max(2, Math.floor(v * CELLS)))];
      const [E, F, G] = metricOf(i, j, RADIUS);
      for (const side of [E, G]) {
        expect(Math.sqrt(side), `${u}, ${v}`).toBeLessThan(CELL + 1e-6);
        expect(Math.sqrt(side), `${u}, ${v}`).toBeGreaterThan(0.7 * CELL);
      }
      // (Its measure is the planet's: the way between two places, m.)
      const far = (di: number, dj: number) => Math.hypot(...wayOfCell(3, i + di, j + dj).map((c, k) => c - wayOfCell(3, i, j)[k]!)) * RADIUS;
      for (const [di, dj] of [[1, 0], [0, 1], [1.4, -0.8], [-2, 1.9]] as const) expect(far(di, dj) / Math.sqrt(E * di * di + 2 * F * di * dj + G * dj * dj), `${u}, ${v}`).toBeCloseTo(1, 4);
      // (Two of the roof's too near each other are never more than ROOF_ROUND cells apart: the widest of old crowns, so far into each other.)
      const least = Math.min(...[[E, F, G], [G, F, E]].map(([a, b, c]) => Math.sqrt(a! - (b! * b!) / c!)));
      expect(ROOF_ROUND * least).toBeGreaterThan(0.95 * ROOM.most * 2 * Math.min(WIDE, 7.2) * CROWN_AT[OLD]! * (SIZES[0] + SIZES[1]));
    }
    for (let k = 0; k < 60; k++) {
      const [face, i, j] = [k % 6, ((k * 0.618) % 1) * CELLS, ((k * 0.414) % 1) * CELLS];
      const back = latticeOf(wayOfCell(face, i, j));
      expect(back[0]).toBe(face);
      expect(Math.hypot(back[1] - i, back[2] - j)).toBeLessThan(1e-6);
    }
    expect(BLOCKS * BLOCK).toBe(CELLS);
    expect(CELL_ANGLE * CELLS).toBeCloseTo(Math.PI / 2, 12);
  });

  it("places a cell from its tile's middle in small numbers, where its way is (the graphics card's way)", () => {
    planet();
    for (const [face, ti, tj] of [[0, 12, 30_000], [2, 16_384, 16_384], [5, 32_000, 400], [4, 9000, 20_111]] as const) {
      const f = tileFrame(face, ti, tj);
      for (const [ei, ej] of [[0, 0], [32, -32], [-34, 34], [11.3, 27.9]] as const) {
        const s = stepIn(f, ei, ej);
        const q = [f.middle[0] + s[0], f.middle[1] + s[1], f.middle[2] + s[2]];
        const n = Math.hypot(...q);
        const way = points.fromMap(wayOfCell(face, (ti + 0.5) * TILE + ei, (tj + 0.5) * TILE + ej));
        expect(Math.hypot(...way.map((c, k) => c - q[k]! / n)) * RADIUS, 'm off').toBeLessThan(1e-4);
      }
    }
    // (Its border and the cells its slopes are read at lie within the nine places its land is read exactly from.)
    expect(READ_AT).toBeGreaterThan(TILE / 2 + BORDER);
    expect(GROWN_SIDE).toBe(BLOCK + 2 * ROUND);
  });

  it("reads the map where each of a tile's trees is and at the six places round it, as a piece of the land does (terrain.ts exactOf)", () => {
    const { map, turn } = planet();
    const most = { here: 0, round: 0 };
    let read = 0;
    for (let k = 0; k < 60; k++) {
      const [face, ti, tj] = [k % 6, Math.floor(((k * 0.618) % 1) * (CELLS / TILE)), Math.floor(((k * 0.414) % 1) * (CELLS / TILE))];
      const e = exactOf(readAt(face, ti, tj), map.radiusKm, turn);
      if (!e) continue;
      read++;
      // (To a cell past its border: a tree's ground is read a cell either way.)
      const far = TILE / 2 + BORDER + 1;
      for (const [u, v] of [[0, 0], [far, far], [-far, 0.3 * far], [0.6 * far, -far], [-0.7 * far, -0.9 * far]] as const) {
        const way = wayOfCell(face, (ti + 0.5) * TILE + u, (tj + 0.5) * TILE + v);
        // (Where the card has it on a piece's grid: GROWN_FS.)
        const [a, b] = [u, v].map((c) => EXACT_AT[1] + (c * (EXACT_AT[2] - EXACT_AT[1])) / READ_AT) as [number, number];
        const [, x, y] = mapCellOf(way, map.radiusKm);
        const [x_, y_] = exactAt(e, a, b);
        most.here = Math.max(most.here, Math.hypot(x_ - x, y_ - y));
        ringOf(offMap(turn, way), RADIUS).forEach((w, n) => {
          const [, x2, y2] = mapCellOf(onMap(turn, w), map.radiusKm);
          const [dx, dy] = ringFrom(e, n, a, b);
          most.round = Math.max(most.round, Math.hypot(x_ + dx - x2, y_ + dy - y2));
        });
      }
    }
    // (In cells of its finest level, some 600 m: its own place to a millimetre; those 900 m round it to some millimetres, to decimetres where an edge of the
    // cells of the noise it is read aside by runs between the two: they only tell a valley's floor.)
    expect(read).toBeGreaterThan(50);
    expect(most.here).toBeLessThan(2e-6);
    expect(most.round).toBeLessThan(1e-3);
  });

  it('puts a block on the chart by twelve numbers, to a tenth of a millimetre, wherever the chart is', () => {
    planet();
    for (const [latitude, longitude] of Object.values(WOODS_AT)) {
      recentre(chartOfLatLon(latitude, longitude));
      for (const b of blocksRound(4000, -2500, 3000).slice(0, 4)) {
        const fit = chartFit(b.face, b.i, b.j);
        for (let k = 0; k < 20; k++) {
          const [s, t] = [((k * 0.618) % 1) * 2 - 1, ((k * 0.414) % 1) * 2 - 1];
          const is = points.chart(points.fromMap(wayOfCell(b.face, (b.i + (s + 1) / 2) * BLOCK, (b.j + (t + 1) / 2) * BLOCK)));
          const put = onChart(fit, s, t);
          // (Kept in 32 bits: half a millimetre some kilometres from the chart's middle.)
          expect(Math.hypot(put.x - is.x, put.z - is.z)).toBeLessThan(1.5e-3);
        }
      }
    }
  });

  it('lays blocks over all the land round a place, side by side, over the edges of the cube too', () => {
    planet();
    // (By the gate, on an edge and by a corner of the cube: every place within reach is in one of them.)
    for (const way of [mapWayOf(10, 30), wayOfCell(0, CELLS - 100, CELLS / 3), wayOfCell(4, 90, CELLS - 70)]) {
      recentre(points.chart(points.fromMap(way)));
      const blocks = new Set(blocksRound(0, 0, 2100).map((b) => b.key));
      expect(blocks.size).toBeGreaterThan(9);
      for (let k = 0; k < 300; k++) {
        const [r, a] = [2090 * Math.sqrt(k / 300), k * 2.4];
        const { turn } = planet();
        const d = wayTo(r * Math.cos(a), r * Math.sin(a));
        const q = [0, 1, 2].map((c) => turn[c]! * d[0] + turn[3 + c]! * d[1] + turn[6 + c]! * d[2]) as unknown as readonly [number, number, number];
        const [face, i, j] = latticeOf(q);
        expect(blocks.has(`${face},${Math.floor(i / BLOCK)},${Math.floor(j / BLOCK)}`), `${r}, ${a}`).toBe(true);
      }
    }
  });

  it('grows as many to the hectare wherever its woods are whole, of their own kinds, none on another, tile to tile', { timeout: 120_000 }, () => {
    planet();
    for (const [name, [low, high]] of Object.entries<readonly [number, number]>({ woods: [130, 320], taiga: [160, 400], jungle: [100, 300], evergreen: [100, 300] })) {
      const { trees, hectares } = round(WOODS_AT[name as keyof typeof WOODS_AT][0], WOODS_AT[name as keyof typeof WOODS_AT][1], 2);
      const many = trees.length / hectares;
      expect(many, name).toBeGreaterThan(low);
      expect(many, name).toBeLessThan(high);
      const kinds = new Set(trees.map((t) => nameOf(t.tree)));
      // (The taiga's conifers as its climate has them, spruces and larches where winters are coldest (coniferOf), a birch in ten among them; in the woods
      // spruces among oaks, beeches and birches; no conifer in the jungle; standing dead ones in all, a few in a hundred: part 08.)
      const conifers = [...kinds].filter((k) => CONIFERS.includes(k));
      const share = (...of: string[]) => trees.filter((t) => of.includes(nameOf(t.tree))).length / trees.length;
      const broad = [...kinds].filter((k) => !CONIFERS.includes(k) && k !== 'blossom').sort();
      if (name === 'taiga') {
        expect(broad).toEqual(['birch']);
        expect(share('birch')).toBeGreaterThan(0.03);
        expect(share('birch')).toBeLessThan(0.25);
      } else if (name === 'jungle') {
        // (Its own: trees of the roof, palms, tree ferns, now and then a giant: phase 5.)
        expect(broad.filter((k) => !['canopyTree', 'giant', 'palm', 'treeFern', 'mossyTree', 'bamboo'].includes(k))).toEqual([]);
        expect(share('canopyTree')).toBeGreaterThan(0.3);
        expect(share('palm')).toBeGreaterThan(0.1);
        expect(share('giant')).toBeLessThan(0.05);
      } else if (name === 'evergreen') {
        // (Laurels on its wet side, tree ferns in its gullies: phase 7.)
        expect(broad.filter((k) => !['laurel', 'gum', 'treeFern'].includes(k))).toEqual([]);
        expect(share('laurel')).toBeGreaterThan(0.45);
      } else expect(broad, name).toEqual(['beech', 'birch', 'oak']);
      expect(conifers.includes('spruce'), name).toBe(name !== 'jungle' && name !== 'evergreen');
      // (Of every age, the dead a few in a hundred, the very old fewer.)
      const aged = (f: (age: number) => boolean) => trees.filter((t) => f(ageIn(t.tree))).length / trees.length;
      expect(aged(isDead), name).toBeGreaterThan(0.005);
      expect(aged(isDead), name).toBeLessThan(0.08);
      expect(aged((a) => a === ANCIENT), name).toBeLessThan(0.03);
      for (const age of [YOUNG, GROWN, OLD]) expect(aged((a) => a === age), `${name} ${age}`).toBeGreaterThan(0.05);
      // (Each with its own woods' leaves, a fir its own all year; thick, as its wood is all round it.)
      const cover = GROVES.indexOf((name === 'evergreen' ? 'evergreen forest' : name) as (typeof GROVES)[number]);
      expect(trees.filter((t) => t.grove === cover).length / trees.length, name).toBeGreaterThan(0.9);
      expect(trees.every((t) => t.leaves === EVERGREEN || t.leaves % GROVES.length === t.grove)).toBe(true);
      expect(trees.every((t) => (t.leaves === EVERGREEN) === CONIFERS.includes(nameOf(t.tree)))).toBe(true);
      expect(trees.reduce((s, t) => s + t.thick, 0) / trees.length, name).toBeGreaterThan(0.85);
      // (None of the roof's nearer than so much of the wider crown: from a tile to the next too, its neighbours looked for in squares of 16 m. The grown are all the roof's; a dead one has no crown to keep clear.)
      const squares = new Map<string, Stood[]>(), at = (x: number, z: number) => `${Math.floor(x / 16)},${Math.floor(z / 16)}`, roof = trees.filter((t) => ageIn(t.tree) >= GROWN && !isDead(ageIn(t.tree)));
      for (const t of roof) squares.set(at(t.x, t.z), [...(squares.get(at(t.x, t.z)) ?? []), t]);
      let nearest = Infinity;
      for (const t of roof)
        for (const dx of [0, 16, -16]) for (const dz of [0, 16, -16])
          for (const o of squares.get(at(t.x + dx, t.z + dz)) ?? []) if (o !== t) nearest = Math.min(nearest, Math.hypot(o.x - t.x, o.z - t.z) / (2 * Math.max(o.reach, t.reach)));
      expect(nearest, name).toBeGreaterThan(ROOM.least - 2e-3);
      expect(nearest, name).toBeLessThan(ROOM.least + 0.08);
    }
  });

  it('keeps every tree where it is, whatever the chart: the same cells, the same trees, as high', { timeout: 60_000 }, () => {
    planet();
    const { trees, face, ti, tj } = round(...WOODS_AT.thin);
    expect(trees.length).toBeGreaterThan(400);
    recentre({ x: 2600, z: -1900 });
    const [bi, bj] = [Math.floor((ti * TILE) / BLOCK), Math.floor((tj * TILE) / BLOCK)];
    const again = stood(face, bi, bj, gathered(treesIn(face, ti, tj)));
    expect(again.map((t) => [t.i, t.j, t.tree, t.size])).toEqual(trees.map((t) => [t.i, t.j, t.tree, t.size]));
    expect(Math.max(...again.map((t, k) => Math.abs(t.y - trees[k]!.y)))).toBeLessThan(1e-3);
    // (And where it is on the chart now is where its way is.)
    for (const t of again.filter((_, k) => k % 40 === 0)) {
      const is = points.chart(points.fromMap(wayOfCell(face, t.i, t.j)));
      expect(Math.hypot(t.x - is.x, t.z - is.z)).toBeLessThan(2e-3);
    }
  });

  it('stands each on its own land, where its cover grows it, as big as it grows there', { timeout: 60_000 }, () => {
    planet();
    const thin = round(...WOODS_AT.thin);
    let [sum, many] = [0, 0];
    for (const t of thin.trees) {
      const y = heightAt(t.x, t.z);
      expect(Math.abs(y - t.y), 'its foot, m').toBeLessThan(0.03);
      expect(t.y).toBeGreaterThan(limits.sea + SHORE - 0.03);
      const w = woodedAt(t.x, t.z, y, climates.at(t.x, t.z, y));
      expect(w).toBeGreaterThan(0);
      // (From its own size at its least to its most, as much as its woods have grown there.)
      expect(t.size).toBeGreaterThan(0.62 * TREE.size - SIZE_STEP);
      expect(t.size).toBeLessThan((SIZES[0] + SIZES[1]) * TREE.size + SIZE_STEP);
      [sum, many] = [sum + w, many + 1];
    }
    // (Woods near their limit: not all of their trees, and so fewer to the hectare than where they are whole.)
    expect(sum / many).toBeLessThan(0.97);
    // (Each told how its ground lies, its big forms' slope, to a step either way.)
    for (const t of thin.trees.filter((_, k) => k % 9 === 0)) {
      const slope = bigSlope(t.x, t.z);
      for (const k of [0, 1] as const) expect(Math.abs(t.climbs[k] - slope[k]), `${t.climbs} against ${slope}`).toBeLessThan(1.5 / CLIMB.steps);
    }
    expect(Math.max(...thin.trees.map((t) => Math.hypot(...t.climbs)))).toBeGreaterThan(0.05);
  });

  it("stands a savanna's trees apart and a wood's under one roof, not both in the old groves (docs/biomes-plan/10, phase 6b)", { timeout: 120_000 }, () => {
    planet();
    // (How evenly they stand: Clark and Evans's R, the mean distance to the nearest tree over chance's, 0.5 / √density, those 20 m in from the edges;
    // 1 by chance, over it evenly spaced, under it in clumps (S247). In the old groves: the woods 0.96, the savanna 0.72 (2026-12-13); its patches of
    // fire and its covers' edges make the rest of its clumps over a square this wide, its own clumps the next of phase 6b.)
    const evenness = (trees: Stood[]) => {
      const [xs, zs] = [trees.map((t) => t.x), trees.map((t) => t.z)];
      const [x0, x1, z0, z1] = [Math.min(...xs), Math.max(...xs), Math.min(...zs), Math.max(...zs)];
      const grid = new Map<string, Stood[]>();
      const key = (x: number, z: number) => `${Math.floor(x / 10)},${Math.floor(z / 10)}`;
      for (const t of trees) (grid.get(key(t.x, t.z)) ?? grid.set(key(t.x, t.z), []).get(key(t.x, t.z))!).push(t);
      let [sum, n] = [0, 0];
      for (const t of trees) {
        if (t.x < x0 + 20 || t.x > x1 - 20 || t.z < z0 + 20 || t.z > z1 - 20) continue;
        let best = Infinity;
        for (let r = 1; r <= 3 && best === Infinity; r++)
          for (let a = -r; a <= r; a++) for (let b = -r; b <= r; b++) for (const o of grid.get(key(t.x + 10 * a, t.z + 10 * b)) ?? []) if (o !== t) best = Math.min(best, Math.hypot(o.x - t.x, o.z - t.z));
        if (best < Infinity) [sum, n] = [sum + best, n + 1];
      }
      return sum / n / (0.5 / Math.sqrt(trees.length / ((x1 - x0) * (z1 - z0))));
    };
    // (A savanna's in small clumps round their mothers since 2026-12-16, 0.7 to 0.85 in a square of 120 m: docs/seeded-trees-plan/07.)
    expect(evenness(round(...WOODS_AT.savanna, 2).trees)).toBeGreaterThan(0.58);
    // (A wood's in its stands, its glades among them: over 1 in a square of 120 m of one.)
    expect(evenness(round(...WOODS_AT.woods, 2).trees)).toBeGreaterThan(0.78);
  });

  it('stands its trees by kind, by age and by height as the land has them (docs/biomes-plan/10, phase 6b)', { timeout: 300_000 }, () => {
    planet();
    // (Each tree's spot as the land judges it: how its trees stand there, where it lies, how near an edge.)
    const judged = (face: number, t: Stood) => {
      const d = points.fromMap(wayOfCell(face, t.i, t.j));
      woodedAt(t.x, t.z, t.y, climates.at(t.x, t.z, t.y));
      return { edge: edgeBy(lookPoint(d, points.radius), TREE.stand), floor: TREE.lies[0], ridge: TREE.lies[1], fire: lookAt(lookPoint(d, points.radius), 'fire'), age: t.tree % AGED };
    };
    // (Kin together, round their mothers and in their stands: a tree's nearest is of its own kind more often than in a mix tree by tree.)
    const woods = round(...WOODS_AT.woods, 2);
    const counts = new Map<string, number>();
    for (const t of woods.trees) counts.set(nameOf(t.tree), (counts.get(nameOf(t.tree)) ?? 0) + 1);
    const own = woods.trees.filter((t) => ((o) => nameOf(o.tree) === nameOf(t.tree))(woods.trees.reduce((a, b) => (b !== t && Math.hypot(b.x - t.x, b.z - t.z) < Math.hypot(a.x - t.x, a.z - t.z) ? b : a), { ...t, x: Infinity }))).length / woods.trees.length;
    expect(own).toBeGreaterThan([...counts.values()].reduce((s, n) => s + (n / woods.trees.length) ** 2, 0) + 0.03);
    // (More of the young at a gap's edge than within: treeStands.ts ageAt.)
    const seen = woods.trees.map((t) => judged(woods.face, t));
    const young = (of: typeof seen) => of.filter((j) => j.age === 0).length / of.length;
    const [edges, within] = [seen.filter((j) => j.edge > 0.6), seen.filter((j) => j.edge < 0.05)];
    expect(edges.length).toBeGreaterThan(100);
    expect(young(edges)).toBeGreaterThan(young(within) + 0.02);
    // (Taller on a valley's floor than on a ridge, part 08: HEIGHTS. Where a place lies needs the map's finer levels, which this planet has not: the card
    // and the processor's trees measured against each other in the page, glWoods.ts compareTrees, show it is told.)
    expect(tallOf(1, 0, -1)).toBeGreaterThan(1.1);
    expect(tallOf(0, 1, -1)).toBeLessThan(0.9);
    expect(tallOf(0, 0, 0)).toBe(BURNS.size[0]);
    // (A taiga's burns: a quarter of it young, its trees half as big, birches thick among them; the old ones' past a third: BURNS, S231 to S233.)
    const taiga = round(...WOODS_AT.taiga, 2);
    const burnt = taiga.trees.map((t) => ({ t, burn: burnOf(judged(taiga.face, t).fire) }));
    const [youngs, others] = [burnt.filter((b) => b.burn === 0), burnt.filter((b) => b.burn > 0)];
    // (Its patches some 700 m wide, so many a square this size holds few: their shares over the whole planet.)
    const fires = Array.from({ length: 20_000 }, (_, k) => burnOf(lookAt(lookPoint(points.fromMap(wayOfCell(k % 6, ((k * 0.6180339) % 1) * CELLS, ((k * 0.4142135) % 1) * CELLS)), points.radius), 'fire')));
    expect(fires.filter((b) => b === 0).length / fires.length).toBeCloseTo(0.26, 1);
    expect(fires.filter((b) => b === 2).length / fires.length).toBeCloseTo(0.37, 1);
    expect(youngs.length).toBeGreaterThan(100);
    expect(youngs.reduce((s, b) => s + b.t.size, 0) / youngs.length).toBeLessThan(0.8 * (others.reduce((s, b) => s + b.t.size, 0) / others.length));
    const birch = (of: typeof burnt) => of.filter((b) => nameOf(b.t.tree) === 'birch').length / of.length;
    expect(birch(youngs)).toBeGreaterThan(1.5 * birch(others));
    expect(youngs.filter((b) => ageIn(b.t.tree) < GROWN).length / youngs.length).toBeGreaterThan(0.8);
  });

  it("crowds a savanna's trees on its mounds' thickets where its world has them, off their bare tops where not; on their small clumps (part 10)", { timeout: 120_000 }, () => {
    planet();
    const { trees, face } = round(...WOODS_AT.savanna, 2);
    const near = trees.map((t) => moundNear(face, Math.floor(t.i), Math.floor(t.j), t.i - Math.floor(t.i), t.j - Math.floor(t.j)));
    const by = near.filter((d) => d < MOUNDS.thicket).length / near.length;
    const cells = (MOUNDS.thicket ** 2 * Math.PI) / MOUNDS.every ** 2;
    if (has(worldForms().bits, 'thickets')) expect(by).toBeGreaterThan(2 * cells);
    else expect(Math.min(...near)).toBeGreaterThanOrEqual(MOUNDS.bare);
    // (Its clumps as many trees on the whole as before: clumpOf's mean 1 over the noise's spread.)
    const mean = Array.from({ length: 1001 }, (_, k) => clumpOf(k / 1000)).reduce((a, b) => a + b, 0) / 1001;
    expect(mean).toBeCloseTo(1, 1);
  });

  it('grows more firs the colder it is, all along: stands of both, never a belt of one then of the other', { timeout: 60_000 }, () => {
    planet();
    for (let warm = -12; warm < 20; warm++) expect(firShare(warm, 0)).toBeGreaterThan(firShare(warm + 1, 0));
    // (Where the taiga begins, some -1 °C, most of the woods' trees are its own already; none, but for a few, in the warmest.)
    expect(firShare(-1, 0)).toBeGreaterThan(0.8);
    expect(firShare(FIRS.warm, 0)).toBe(0);
    expect(firShare(4, 0.4)).toBeGreaterThan(firShare(4, -0.4));
    // (As its trees have it: in warm woods few are firs, some everywhere.)
    const { trees } = round(...WOODS_AT.woods, 2);
    const firs = trees.filter((t) => nameOf(t.tree) === 'spruce').length / trees.length;
    expect(firs).toBeGreaterThan(FIRS.few / 2);
    expect(firs).toBeLessThan(0.9);
    expect(COVERS.filter((c) => (GROVES as readonly string[]).includes(c)).length).toBe(GROVES.length);
  });

  it('leaves the gate, its DHD and where the kawoosh comes out clear, whatever the chart', () => {
    planet();
    const gate = latticeOf(mapWayTo([0, 1, 0]));
    const b = { face: gate[0], i: Math.floor(gate[1] / BLOCK), j: Math.floor(gate[2] / BLOCK) };
    // (A tree in every cell of its block: those left out are only those round it.)
    const raw = new Uint32Array(BLOCK * BLOCK * RAW);
    for (let k = 0; k < BLOCK * BLOCK; k++) raw.set([((k % BLOCK) << 8) | 128 | (Math.floor(k / BLOCK) << 24) | (128 << 16), 0, 200 | (3 << 8), 1], k * RAW);
    const stands = atGate(b)!;
    const left = stood(b.face, b.i, b.j, gathered(raw, stands));
    expect(left.length).toBeGreaterThan(BLOCK * BLOCK - 400);
    expect(left.length).toBeLessThan(BLOCK * BLOCK - 10);
    for (const t of left) {
      expect(Math.hypot(t.x, t.z)).toBeGreaterThan(3.6 + 0.49 * t.reach);
      expect(Math.hypot(t.x + 4.1, t.z - 4.6)).toBeGreaterThan(1.5 + 0.49 * t.reach);
      const [wide, long] = [KAWOOSH.wide + KAWOOSH_MARGIN + t.reach, KAWOOSH.long + KAWOOSH_MARGIN + t.reach];
      expect(Math.abs(t.x) > wide - 0.01 || t.z > long - 0.01 || t.z < -t.reach + 0.01, `${t.x}, ${t.z}`).toBe(true);
    }
    // (The same ones with the chart elsewhere; and none asked of a block far from it.)
    recentre({ x: 900, z: 700 });
    expect(gathered(raw, atGate(b)).words.length / WORDS).toBe(left.length);
    expect(atGate({ ...b, i: b.i + 3 })).toBeNull();
  });

  it('keeps a block in three numbers a tree, patch by patch, as its maker wrote it', () => {
    const raw = new Uint32Array(BLOCK * BLOCK * RAW);
    const floats = new Float32Array(raw.buffer);
    const wrote = new Map<number, { y: number; size: number; tree: number; leaves: number; south: number; lies: number }>();
    for (let k = 0; k < 5000; k++) {
      const h = drawOf(cellHash(1, k, 7), 5);
      const [ci, cj] = [h & 255, (h >>> 8) & 255];
      const at = (cj * BLOCK + ci) * RAW;
      const place = ((ci << 8) | ((h >>> 16) & 255) | (cj << 24) | ((h >>> 24) << 16)) >>> 0;
      // (Whose leaves it has and which half's seasons, how its ground lies, how thick its wood is: told as they are.)
      // (Which of the pool it is.)
      const [grove, south, lies, tree] = [(h >>> 5) % GROVES.length, (h >>> 9) & 1, (h >>> 7) & 0xffffff, drawOf(h, 1) % (FOREST_KINDS.length * AGED)];
      raw.set([place, 0, ((h % 121) | (tree << 7) | ((grove | (south << GROVE_BITS)) << LEAVES_AT)) >>> 0, ((lies << 8) | 1) >>> 0], at);
      floats[at + 1] = 300 * Math.sin(ci / 40) + cj;
      for (const was of [...wrote.keys()]) if (((was >>> 8) & 255) === ci && was >>> 24 === cj) wrote.delete(was);
      wrote.set(place, { y: floats[at + 1]!, size: (h % 121) * SIZE_STEP, tree, leaves: CONIFERS.includes(nameOf(tree)) ? EVERGREEN : grove + south * GROVES.length, south, lies });
    }
    const t = gathered(raw);
    expect(t.words.length / WORDS).toBe(wrote.size);
    for (let p = 0; p < PATCHES; p++) {
      const [ci, cj] = patchCorner(p);
      for (let k = t.ends[p]!; k < t.ends[p + 1]!; k++) {
        const [place, kept] = [t.words[WORDS * k]!, t.words[WORDS * k + 1]!];
        const is = wrote.get(place)!;
        const lies = t.words[WORDS * k + 2]!;
        expect([leavesOf(kept, lies), southOf(lies), lies & 0xffffff]).toEqual([is.leaves, is.south, is.lies]);
        expect((place >>> 8) & 255).toBeGreaterThanOrEqual(ci);
        expect((place >>> 8) & 255).toBeLessThan(ci + PATCH);
        expect(place >>> 24).toBeGreaterThanOrEqual(cj);
        expect(place >>> 24).toBeLessThan(cj + PATCH);
        expect(Math.abs(footOf(t, kept) - is.y)).toBeLessThan(0.01);
        expect(bigOf(kept)).toBeCloseTo(is.size, 6);
        expect(treeOf(kept)).toBe(is.tree);
        // (Its tile holds its foot.)
        const tile = Math.floor(p / (PATCHES / TILES));
        expect(is.y).toBeGreaterThanOrEqual(t.tiles[2 * tile]! - 1e-3);
        expect(is.y).toBeLessThanOrEqual(t.tiles[2 * tile + 1]! + 1e-3);
      }
    }
    expect(t.ends[PATCHES]).toBe(wrote.size);
    // (Every turn, and as light as dark.)
    const turns = [...wrote.keys()].map(turnOf);
    expect(Math.min(...turns.map((a) => a[0]))).toBeLessThan(0.1);
    expect(Math.max(...turns.map((a) => a[0]))).toBeGreaterThan(6.1);
    expect(turns.reduce((s, a) => s + a[1], 0) / turns.length).toBeCloseTo(0.99, 1);
    expect(gathered(new Uint32Array(BLOCK * BLOCK * RAW)).words.length).toBe(0);
  });

  it("tells the graphics card the processor's own rule: its numbers the same", () => {
    for (const n of [SHORE.toFixed(1), SIZE_STEP, SIZES[0], SIZES[1]]) expect(GROWN_FS, String(n)).toContain(String(n));
    // (Its cells, as many as its world has: worldGlsl.ts.)
    expect(GROWN_FS).toContain('u_face * cells_');
    expect(worldNumbers()).toMatchObject({ cells_: CELLS, fineCells_: CELLS * FINE, cellAngle_: CELL_ANGLE, perAngle_: 1 / CELL_ANGLE });
    for (const of of [ROOF_FS, UNDER_FS]) for (const n of [ROOM.least, ROOM.most, ...CROWN_AT]) expect(of).toContain(String(n));
    expect(UNDER_FS).toContain(String(ROOM.trunk));
    for (const w of WAYS) for (const n of [w.thickets, w.old, w.mothers, w.more, w.near, w.nearUnder, w.under, w.gaps, ...w.kinds]) expect(GROWN_FS).toContain(String(n));
    for (const n of AT_STAGE.flat()) expect(GROWN_FS).toContain(String(n));
    expect(TREE_OF_GLSL).toContain(String(SIZE_STEP));
    for (const of of [GROWN_FS, TREE_OF_GLSL]) for (const n of [CLIMB.steps, CLIMB.level]) expect(of, String(n)).toContain(n.toFixed(1));
    for (const n of [FIRS.few, FIRS.field, FIRS.warm.toFixed(1)]) expect(GROWN_FS, String(n)).toContain(String(n));
    // (The finest level its terrain is drawn at is the land it stands on: none of it faded.)
    expect(LEAF).toBeGreaterThanOrEqual(16);
    expect(GROWN_FS).toMatch(/bool own_ = i == 0 \|\| i > 4;/);
    expect(GROWN_FS).toMatch(/own_ \? 0\.0 : 70\.0/);
  });
  it('gives a roof tree that finds no room its place below, under the one that took it', () => {
    interface Cell extends Would<Cell> { at: [number, number] }
    const W = 2 * BORDER + 2, of = (at: [number, number], order: number, reach: number, age: number, lower = 0, or: Cell | null = null): Cell => ({ hash: 7, order, age, reach, lower, else: or, at });
    const big = of([0, 0], 0.1, 5, OLD), young = (lower: number) => of([3.5, 0], 0.5, 1, YOUNG, lower);
    const stand = (cells: Record<number, Cell>, k: number) => storeys<Cell>(W, (n) => cells[n] ?? null, (a, b) => Math.hypot(a.at[0] - b.at[0], a.at[1] - b.at[1]))(k);
    const [a, b] = [BORDER * W + BORDER, BORDER * W + BORDER + 1], small = (lower: number) => of([3.5, 0], 0.5, 4, GROWN, 0, lower ? young(lower) : null);
    expect(stand({ [a]: big, [b]: small(4) }, a)).toBe(big);
    expect(stand({ [a]: big, [b]: small(4) }, b)).toMatchObject({ age: YOUNG, lower: 4 });
    // (Where none may grow under a crown, none; alone, it stands in the roof.)
    expect(stand({ [a]: big, [b]: small(8) }, b)).toBeNull();
    expect(stand({ [a]: big, [b]: small(0) }, b)).toBeNull();
    expect(stand({ [b]: small(4) }, b)).toMatchObject({ age: GROWN });
    // (Nor by a trunk; and no crown over it where the big one is dead.)
    expect(stand({ [a]: big, [b]: { ...small(4), else: of([1, 0], 0.5, 1, YOUNG, 4) } }, b)).toBeNull();
    expect(stand({ [a]: { ...big, age: DEAD }, [b]: small(8) }, b)).toMatchObject({ age: YOUNG });
  });

  it('opens its stands at their own times, thickens them round their mothers, and draws each kind as often as it is there (treeStands.ts)', () => {
    const hash = (i: number, j: number, draw: number) => drawOf(cellHash(2, i, j), draw), n = 4000, places = Array.from({ length: n }, (_, k) => [2000 + (k % 80) * 7.3, 9000 + Math.floor(k / 80) * 7.1] as const);
    for (const w of WAYS) {
      const stages = places.map(([x, y]) => stageAt(w, x, y, hash(Math.floor(x), Math.floor(y), 9), hash)), share = (s: number) => stages.filter((t) => t === s).length / n;
      expect(share(0)).toBeCloseTo(w.thickets, 1);
      expect(share(2)).toBeCloseTo(w.old, 1);
      // (They move the trees about, and make no more of them.)
      const kin = places.map(([x, y]) => kinAt(w, x, y, hash));
      expect(kin.reduce((s, k) => s + k.thick, 0) / n).toBeGreaterThan(0.9);
      expect(kin.reduce((s, k) => s + k.thick, 0) / n).toBeLessThan(1.1);
      const kinds = places.map(([x, y], k) => chosen(cellHash(3, k, 5), { way: w, stage: 1, kin: kin[k]!, kept: 1, wood: 1, groves: hash(Math.floor(x / 40), Math.floor(y / 40), 3) / 2 ** 32, jungle: false, low: false, kindBy: (u) => Math.floor(u * 4), waysOf: () => [0.5, 0.5, 1] }, drawOf).roof).filter((k) => k >= 0);
      for (const kind of [0, 1, 2, 3]) expect(kinds.filter((k) => k === kind).length / kinds.length, `${kind}`).toBeCloseTo(0.25, 1);
    }
    expect(ageAt(0, 0.1, 0, 0.9, 0.01, 0.03)).toBe(YOUNG);
    expect(ageAt(2, 0.9, 0, 0.9, 0.01, 0.03)).toBe(OLD);
    expect(ageAt(2, 0.9, 0, 0.02, 0.01, 0.03)).toBe(ANCIENT);
    expect(kindIn(3 * AGED + 2)).toBe(3);
  });
});

/** A way of the gate's frame in the map's. */
function mapWayTo(d: readonly [number, number, number]) {
  const { turn } = planet();
  return [0, 1, 2].map((c) => turn[c]! * d[0] + turn[3 + c]! * d[1] + turn[6 + c]! * d[2]) as unknown as readonly [number, number, number];
}
