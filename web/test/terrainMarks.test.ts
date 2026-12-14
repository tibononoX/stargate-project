// The marks of deep time (docs/TERRAIN_PLAN.md phase 8; src/tuner/camera/marks.ts; TERRAIN_RULES 3.9; the owner's decision 11: wherever a world's
// conditions make them): each where its conditions meet and nowhere else, on several worlds; a dried sea's gorges from facts made for it (no world
// here has one); what the finer levels draw of them.
import { describe, expect, it } from 'vitest';
import { KOPPEN } from '../src/tuner/camera/climate.ts';
import { CHANNELS, faceWay, levelSize, TILE, TILE_SIDE, tileOf, wayFace, WET, type GlobeMap, type GlobeSteps, type MapPlan } from '../src/tuner/camera/globeMap.ts';
import { BEACHES, CANYONS, DOMES, domesAt, DRIED, INSELBERGS, LOESS, marksOf, stepped, TERRACES, type MarkFacts } from '../src/tuner/camera/marks.ts';
import { tunedWorld } from '../src/tuner/camera/tuning.ts';
import { globeSteps } from '../src/tuner/camera/globeMap.ts';
import type { Water } from '../src/tuner/camera/water.ts';

/** Worlds with mild and strong ice ages, none (a low sea's phase, and level), no plates, frozen for good. */
const SEEDS = [3000, 7, 1, 42, 5, 99999];
const made = new Map<number, { map: GlobeMap; steps: GlobeSteps; plan: MapPlan }>();
const world = (seed: number) => {
  if (!made.has(seed)) {
    const { env, body, age } = tunedWorld(seed, {});
    made.set(seed, globeSteps(env, seed, body, age));
  }
  return made.get(seed)!;
};

describe('the marks of deep time', () => {
  it('leaves each only where its conditions meet', { timeout: 120_000 }, () => {
    const seen = new Array<number>(9).fill(0);
    for (const seed of SEEDS) {
      const { map, steps } = world(seed);
      const { marks: m, water: w, climate } = steps;
      const h = map.history;
      const iced = h.iceAges !== 'none';
      const bad: string[] = [];
      for (let c = 0; c < m.kind.length; c++) {
        const land = !w.ocean[c];
        const k = KOPPEN[climate.koppen[c]!] ?? '';
        // Terraces: only on a world whose sea fell, by a river, never in a canyon.
        if (m.step[c]! > 0 && !((iced || h.longSea !== 0) && land && w.flow[c]! >= TERRACES.flow && !m.canyon[c])) bad.push(`terrace ${c}`);
        if (m.step[c]! > 0 && (m.step[c]! < TERRACES.least || m.step[c]! > TERRACES.most)) bad.push(`terrace's step ${c}`);
        // A canyon: a big river, dry land over it, a high flat plateau.
        if (m.canyon[c] && !(w.flow[c]! >= CANYONS.flow && map.cells[c * CHANNELS + 2]! < CANYONS.rain + 0.05 && m.step[c]! < 0)) bad.push(`canyon ${c}`);
        // Benches: only with ice ages; a raised beach under its ice's old reach, from the sea up.
        if (m.bench[c]! > 0 && !iced) bad.push(`bench ${c}`);
        if (m.bench[c]! > 0 && !(m.benchTop[c]! > m.benchBase[c]! && m.benchStep[c]! > 0)) bad.push(`bench's levels ${c}`);
        if (m.kind[c] === 2 && m.benchTop[c] !== (h.iceAges === 'strong' ? BEACHES.strong : BEACHES.mild)) bad.push(`beach ${c}`);
        // Loess: on land plants hold, never a desert's own, never more than its most.
        if (m.loess[c]! > 0 && !(land && m.loess[c]! >= LOESS.least && m.loess[c]! <= LOESS.most && !['BWh', 'BWk'].includes(k))) bad.push(`loess ${c}`);
        // Inselbergs: warm and wet at least a season, far inside a continent, low and flat.
        if (m.domes[c]! > 0 && !(['Af', 'Am', 'Aw', 'Cw', 'Cfa'].includes(k) && (!steps.plates.length || steps.edge[c]! >= INSELBERGS.inside) && map.cells[c * CHANNELS]! <= INSELBERGS.under + LOESS.most)) bad.push(`inselberg ${c}`);
        // Scablands: strong ice ages only.
        if (m.scab[c]! > 0 && h.iceAges !== 'strong') bad.push(`scabland ${c}`);
        if (m.dried[c]! > 0 && !h.mayHaveDried) bad.push(`dried ${c}`);
      }
      expect(bad.slice(0, 5), String(seed)).toEqual([]);
      m.cells.forEach((v, k2) => (seen[k2] = seen[k2]! + (v > 0 ? 1 : 0)));
      // A world frozen for good, or with no water: none of them.
      if (h.climate === 'frozen' || h.climate === 'dry') expect(m.cells.slice(1).reduce((a, b) => a + b, 0), String(seed)).toBe(0);
    }
    // Among these worlds, each but the rarest is somewhere: terraces, raised beaches, old shorelines, loess, inselbergs, canyons, a megaflood.
    for (const k of [1, 2, 3, 4, 5, 6, 8]) expect(seen[k], String(k)).toBeGreaterThan(0);
  });

  it('cuts a dried sea’s rivers far under its level, only for a sea cut off from the ocean in a dry land', () => {
    // A row of cells: an ocean, land, a small sea of two cells, land; a river into the small sea.
    const n = 40;
    const ocean = new Uint8Array(n);
    for (let c = 0; c < 20; c++) ocean[c] = 1;
    [30, 31].forEach((c) => (ocean[c] = 1));
    const neighbours = new Int32Array(n * 2).fill(-1);
    for (let c = 0; c < n; c++) [neighbours[c * 2], neighbours[c * 2 + 1]] = [c > 0 ? c - 1 : -1, c < n - 1 ? c + 1 : -1];
    const into = new Int32Array(n).fill(-1);
    into[29] = 30;
    const water = { ocean, down: new Int32Array(n).fill(-1), into, flow: new Float32Array(n).fill(100), lake: new Int32Array(n).fill(-1), lakes: [], channels: new Float32Array(n * 4) } as unknown as Water;
    const facts = (rain: number, mayHaveDried: boolean): MarkFacts => ({
      ways: Array.from({ length: n }, (_, c) => [Math.cos(c / 40), 0, Math.sin(c / 40)] as const),
      neighbours,
      areaKm2: () => 10_000,
      ground: Float32Array.from(ocean, (o) => (o ? -500 : 300)),
      mountains: new Float32Array(n),
      rain: new Float32Array(n).fill(rain),
      summer: new Float32Array(n).fill(20),
      koppen: new Uint8Array(n),
      desert: () => false,
      dry: () => false,
      rotting: () => false,
      crust: new Float32Array(n).fill(1),
      edge: new Float32Array(n),
      water,
      glacial: new Uint8Array(n),
      iceLay: new Uint8Array(n),
      history: { climate: 'greenhouse', iceAges: 'none', iceReach: 0, seaFall: 0, longSea: 0, mayHaveDried, steadied: true } as MarkFacts['history'],
      windAt: () => [0, 0, 1],
      cellAt: () => 0,
      cellRad: 0.01,
    });
    const dried = marksOf(facts(0.2, true));
    expect(dried.dried[29]).toBeGreaterThanOrEqual(DRIED.deep);
    expect(dried.dried[29]).toBeLessThanOrEqual(DRIED.deep + DRIED.deepMore);
    expect(dried.kind[29]).toBe(7);
    // Wet land round it, or a world whose history has none: no gorge.
    expect(marksOf(facts(1.2, true)).dried[29]).toBe(0);
    expect(marksOf(facts(0.2, false)).dried[29]).toBe(0);
  });

  it('cuts a slope into level steps, and stands its domes where its lattice has them', () => {
    // Treads flat, risers in each step's last quarter; the same height at each step's foot.
    expect(stepped(0, 20)).toBe(0);
    expect(stepped(9, 20)).toBe(0);
    expect(stepped(15, 20)).toBe(0);
    expect(stepped(19, 20)).toBeGreaterThan(10);
    expect(stepped(40, 20)).toBe(40);
    expect(stepped(47, 20)).toBe(40);
    // Domes: none on cells too big to show them; some where its cells are small, never higher than its highest.
    const [G, m] = [800, 12_000];
    expect(domesAt(4, 0.3, 0.3, G, m * G, m * G, DOMES.shown)).toBe(0);
    let [most, some] = [0, 0];
    for (let k = 0; k < 4000; k++) {
      const r = domesAt(4, 0.3 + (k % 64) / (4 * G), 0.3 + Math.floor(k / 64) / (4 * G), G, m * G, m * G, 400);
      most = Math.max(most, r);
      if (r > 0) some++;
    }
    expect(some).toBeGreaterThan(20);
    expect(most).toBeGreaterThan(DOMES.low / 2);
    expect(most).toBeLessThanOrEqual(2 * (DOMES.low + DOMES.high));
  });

  it('lays its loess in the first level and the finer ones alike, and draws a canyon deep and narrow in its tiles', { timeout: 120_000 }, () => {
    // Loess: a finer level's cells stand as high as the first level has them, on the whole.
    const { map, plan, steps } = world(3000);
    let thickest = 0;
    for (let c = 0; c < steps.marks.loess.length; c++) if (steps.marks.loess[c]! > steps.marks.loess[thickest]!) thickest = c;
    expect(steps.marks.loess[thickest]).toBeGreaterThan(LOESS.least);
    const size = map.size;
    const [face, j, i] = [Math.floor(thickest / size / size), Math.floor(thickest / size) % size, thickest % size];
    const T = levelSize(1) / TILE;
    const tile = tileOf(plan, map, { level: 1, face, i: Math.min(T - 1, Math.floor(((i + 0.5) / size) * T)), j: Math.min(T - 1, Math.floor(((j + 0.5) / size) * T)) });
    let [sum, count] = [0, 0];
    const [ti, tj] = [Math.min(T - 1, Math.floor(((i + 0.5) / size) * T)), Math.min(T - 1, Math.floor(((j + 0.5) / size) * T))];
    for (let b = 1; b <= TILE; b++)
      for (let a = 1; a <= TILE; a++) {
        const d = faceWay(face, (ti * TILE - 1 + a + 0.5) / levelSize(1), (tj * TILE - 1 + b + 0.5) / levelSize(1));
        const [f2, s2, t2] = wayFace(d);
        if (f2 !== face || Math.floor(s2 * size) !== i || Math.floor(t2 * size) !== j) continue;
        sum += tile[(b * TILE_SIDE + a) * CHANNELS]!;
        count++;
      }
    expect(count).toBeGreaterThan(4);
    // (Within its relief and its valleys: its loess is in both, or the finer one would stand its thickness lower.)
    expect(Math.abs(sum / count - map.cells[thickest * CHANNELS]!)).toBeLessThan(450);
    // A canyon: in a tile over one of its cells, ground far under the plateau round it.
    const canyons = world(18);
    const at = canyons.steps.marks.canyon.findIndex((v, c) => v === 1 && canyons.map.cells[c * CHANNELS]! - canyons.steps.valleys.bed[c]! > 400);
    // (Every canyon it has is cut some way down: none where its river has no fall.)
    canyons.steps.marks.canyon.forEach((v, c) => v && expect(canyons.map.cells[c * CHANNELS]! - canyons.steps.valleys.bed[c]!, String(c)).toBeGreaterThan(100));
    expect(at).toBeGreaterThanOrEqual(0);
    const [cf, cj, ci] = [Math.floor(at / size / size), Math.floor(at / size) % size, at % size];
    const T3 = levelSize(3) / TILE;
    const water = new Float32Array(TILE_SIDE * TILE_SIDE * WET);
    const deep = tileOf(canyons.plan, canyons.map, { level: 3, face: cf, i: Math.min(T3 - 1, Math.floor(((ci + 0.5) / size) * T3)), j: Math.min(T3 - 1, Math.floor(((cj + 0.5) / size) * T3)) }, water);
    let [low, high] = [Infinity, -Infinity];
    for (let k = 0; k < TILE_SIDE * TILE_SIDE; k++) [low, high] = [Math.min(low, deep[k * CHANNELS]!), Math.max(high, deep[k * CHANNELS]!)];
    expect(high - low).toBeGreaterThan(300);
  });
});
