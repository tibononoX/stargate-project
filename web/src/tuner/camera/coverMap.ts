// A world's biomes as Play in 3D paints its land near one (cover.ts; docs/biomes-plan/05, phase 0): which cover a cell of its map's first level is,
// how much of its land each covers beside the Earth's (the terrain rules' 5.2), the nearest cell of each, and what kind of world it is. Read by the
// planet viewer (system/made.ts), Play in 3D's Debug tab and web/scripts/biomeShares.ts. Pure.
import { surfaceTemperature, type Environment, type PlanetBody } from '@stargate/shared';
import { BEACH, COVERS, coverClimate, coverWeights, N_COVERS, type Cover } from './cover.ts';
import { FIRE_COVERS } from './fire.ts';
import { groundKind, kitOf } from './kit.ts';
import { CHANNELS, faceWay, neighboursOf, type GlobeMap, type V3, WET } from './globeMap.ts';

/** How much of the sphere each cell of a face of so many cells a side stands for (a face's corners are smaller on it), the whole sphere 1. */
const AREAS = new Map<number, Float32Array>();
export function cellAreas(size: number): Float32Array {
  const kept = AREAS.get(size);
  if (kept) return kept;
  const one = new Float64Array(size * size);
  let all = 0;
  for (let j = 0; j < size; j++)
    for (let i = 0; i < size; i++) {
      const [x, y] = [(2 * (i + 0.5)) / size - 1, (2 * (j + 0.5)) / size - 1];
      all += one[j * size + i] = 1 / (1 + x * x + y * y) ** 1.5;
    }
  const areas = new Float32Array(6 * size * size);
  for (let f = 0; f < 6; f++) for (let k = 0; k < size * size; k++) areas[f * size * size + k] = one[k]! / (6 * all);
  AREAS.set(size, areas);
  return areas;
}

/** A cell's way from the planet's middle, in its map's frame. */
export const cellWay = (size: number, c: number): V3 => faceWay(Math.floor(c / (size * size)), ((c % size) + 0.5) / size, ((Math.floor(c / size) % size) + 0.5) / size);

/**
 * Covers narrower than a map's cell, never on its maps: a beach (cover.ts BEACH), along every coast of a world with water; its wet ground (wetGround.ts), by its
 * lakes, its rivers and its quiet coasts. Each with the covers of the map beside which it lies (none: any).
 */
export const OFF_MAPS: Partial<Record<Cover, readonly Cover[]>> = {
  beach: [],
  marsh: ['woods', 'meadows', 'savanna', 'jungle', 'evergreen forest', 'mediterranean', 'heath and moor', 'temperate rainforest', 'taiga'],
  'swamp forest': ['woods', 'jungle', 'savanna', 'evergreen forest'],
  bog: ['taiga', 'tundra', 'woods', 'heath and moor', 'temperate rainforest'],
  mangrove: ['jungle', 'savanna'],
  'salt marsh': [],
  'green ribbon': ['steppe', 'desert', 'cold desert', 'savanna', 'sand sea'],
  // (What fire lays, by its live volcanoes: fire.ts.)
  'fresh lava': [],
  'old lava': [],
};
export const NOT_ON_MAPS = Object.keys(OFF_MAPS) as readonly Cover[];
/** Those a world with water has, its plants or not, by the covers its map has (`coverShares`); fire's where it has live volcanoes (`live`). */
export const offMaps = (shares: ArrayLike<number>, live = true): Cover[] => NOT_ON_MAPS.filter((c) => (live || !(FIRE_COVERS as readonly string[]).includes(c)) && (!OFF_MAPS[c]!.length || OFF_MAPS[c]!.some((by) => shares[COVERS.indexOf(by)]! > 0)));
/** The cover the 3D world paints a cell with, its share there the most (cover.ts `coverWeights`, its choosing field even), as an index of `COVERS`; -1 under the sea. */
export function coverOfCell(map: GlobeMap, c: number, weights: Float32Array = new Float32Array(N_COVERS)): number {
  const o = c * CHANNELS;
  // (Under its sea, none; a world without water has no sea, its lowest land under its datum too.)
  // (Nor is a hollow lower than its sea under it: globeMap.ts SEA_OVER.)
  if (map.cells[o]! <= 0 && map.kit.noWater < 0.5 && !(map.wet[c * WET]! < -0.5)) return -1;
  const half = map.climate[o]!;
  // (A beach is narrower than a cell: none on the maps, cover.ts BEACH; its height counts only for a world without water, its kit.)
  const above = map.kit.noWater > 0.5 ? map.cells[o]! : Math.max(map.cells[o]!, BEACH.top + 2 * BEACH.soft);
  coverWeights(coverClimate(map.cells[o + 1]! + half, map.cells[o + 2]!, half, map.climate[o + 1]!, map.climate[o + 2]!, map.cells[o + 3]!), 0, 0, weights, map.kit, above);
  let most = 0;
  for (let k = 1; k < N_COVERS; k++) if (weights[k]! > weights[most]!) most = k;
  return most;
}

/** Every cell's cover (`coverOfCell`), worked out once a map. */
const KEPT = new WeakMap<GlobeMap, Int8Array>();
export function coversOf(map: GlobeMap): Int8Array {
  const kept = KEPT.get(map);
  if (kept) return kept;
  const weights = new Float32Array(N_COVERS);
  const covers = Int8Array.from({ length: map.cells.length / CHANNELS }, (_, c) => coverOfCell(map, c, weights));
  KEPT.set(map, covers);
  return covers;
}

/** A map's covers as its worker worked them out (mapClient.ts: docs/ONE_SYSTEM_PLAN.md phase 3), kept for it unless they already are. */
export const keepCovers = (map: GlobeMap, covers: Int8Array): void => void (KEPT.has(map) || KEPT.set(map, covers));

/** Whether a map's covers are worked out (on the page, or kept from its worker). */
export const coversHeld = (map: GlobeMap): boolean => KEPT.has(map);

/** How much of its land each cover is, 0 to 1, by `COVERS` (all 0 on a world of sea alone). */
export function coverShares(map: GlobeMap): Float64Array {
  const [covers, areas] = [coversOf(map), cellAreas(map.size)];
  const shares = new Float64Array(N_COVERS);
  let land = 0;
  for (let c = 0; c < covers.length; c++) {
    if (covers[c]! < 0) continue;
    shares[covers[c]!] = shares[covers[c]!]! + areas[c]!;
    land += areas[c]!;
  }
  return land > 0 ? shares.map((v) => v / land) : shares;
}

/** How mountainous a cell may be for its own cover to be painted at its middle as surely as on a plain (its hills and ranges raise its land there). */
export const FLAT = 0.15;
/**
 * The cell of a cover nearest a way (the map's frame), among those whose neighbours are all of it, on a plain, where there are some; then among those
 * whose neighbours are all of it: at a border, or in mountains, the land near one is painted as its neighbour as often (its climate read between the
 * cells, its own height, its choosing field). -1 where the world has none of it.
 */
export function nearestCover(map: GlobeMap, cover: number, from: V3): number {
  const covers = coversOf(map);
  const next = neighboursOf(map.size);
  const whole = (c: number) => {
    for (let e = 0; e < 8; e++) if (next[c * 8 + e]! >= 0 && covers[next[c * 8 + e]!] !== cover) return false;
    return true;
  };
  // (The nearest of each: on a plain inside it, inside it, anywhere.)
  const best = [-1, -1, -1];
  const close = [-2, -2, -2];
  for (let c = 0; c < covers.length; c++) {
    if (covers[c] !== cover) continue;
    const d = cellWay(map.size, c);
    const near = d[0] * from[0] + d[1] * from[1] + d[2] * from[2];
    const inside = near > close[1]! || near > close[0]! ? whole(c) : false;
    if (near > close[2]!) [best[2], close[2]] = [c, near];
    if (inside && near > close[1]!) [best[1], close[1]] = [c, near];
    if (inside && map.cells[c * CHANNELS + 3]! < FLAT && near > close[0]!) [best[0], close[0]] = [c, near];
  }
  return best.find((c) => c >= 0) ?? -1;
}

/**
 * The Earth's land by these covers, roughly (rule 5.2: WWF's ecoregions [S24], FAO's forests): forests 31 %, tropical 14, boreal 9, the rest
 * temperate (the woods', its evergreen forest with them); deserts and dry scrub 19, a fifth of them sand seas; savannas 14; ice 10; tundra 8; temperate grasslands 7,
 * its meadows and steppes together (`TOGETHER`); mediterranean scrub 2. Its bare rock is counted in the others; its wet land, some 8 % [S129], is on no map of ours (`OFF_MAPS`).
 */
export const EARTH_SHARES: Readonly<Record<Cover, number | null>> = { ice: 0.1, 'bare rock': null, tundra: 0.08, taiga: 0.09, woods: 0.08, meadows: 0.07, steppe: 0.07, savanna: 0.14, jungle: 0.14, desert: 0.15, badlands: null, 'high ground': null, 'lava plain': null, 'frost-broken stone': null, 'dried sea bed': null, 'sand sea': 0.04, beach: null, 'polar desert': null, 'cold desert': null, 'tussock moor': null, 'evergreen forest': null, mediterranean: 0.02, 'heath and moor': null, 'temperate rainforest': null, marsh: null, 'swamp forest': null, bog: null, mangrove: null, 'salt marsh': null, 'green ribbon': null, 'fresh lava': null, 'old lava': null };
export const TOGETHER: readonly Cover[] = ['meadows', 'steppe'];
/** The Earth's share of a cover in words, or nothing. */
export function earthWords(cover: Cover): string {
  const v = EARTH_SHARES[cover];
  if (v === null) return '';
  return `the Earth’s ${Math.round(v * 100)} %${TOGETHER.includes(cover) ? ', its meadows and steppes together' : ''}`;
}

/** What kind of world it is, by its air, its water and its life (the biomes plan's part 01: half the worlds are not Earths). */
export const KINDS = ['living', 'alien', 'microbes', 'lifeless', 'dry', 'hot', 'mars', 'titan', 'airless'] as const;
export type WorldKind = (typeof KINDS)[number];
export const KIND_NAMES: Readonly<Record<WorldKind, string>> = {
  living: 'with plants of the Earth’s kind',
  alien: 'alien life',
  microbes: 'microbes alone',
  lifeless: 'water, no life',
  dry: 'no liquid water',
  hot: 'hot and dry, no air to breathe',
  mars: 'a Mars',
  titan: 'a Titan',
  airless: 'airless',
};
export function kindOf(env: Environment, body: Pick<PlanetBody, 'life' | 'regime'>, life?: PlanetBody['life']): WorldKind {
  const { gases } = env.atmosphere;
  const warmth = surfaceTemperature(env);
  // (As its map has it: kit.ts, its water steam on a world of lava, its plants by its air and its water, the owner's B1.)
  const kit = kitOf(env, body, life);
  const wet = kit.water;
  const ground = groundKind(env);
  if (ground) return ground;
  if (!wet && gases.o2 < 0.1 && warmth > 60) return 'hot';
  if (!wet) return 'dry';
  if (kit.plants) return kit.alien ? 'alien' : 'living';
  return body.life === 'none' && life !== 'microbial' ? 'lifeless' : 'microbes';
}
export { COVERS };
