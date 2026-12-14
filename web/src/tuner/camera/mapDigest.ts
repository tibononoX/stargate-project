// A world's map in a few numbers (docs/TERRAIN_RULES.md section 9: a test "compares it with a stored copy of a few worlds' maps, so a change that
// moves the land says so"): what it is made of in plain figures, then a sum of each set of its numbers: its first level's as they are kept, what its
// finer levels are made from (its rivers' beds and patterns, its lake districts, its marks of deep time: rounded, so that an engine's last digit
// never tips a sum), and a few finer tiles' (the processor's, globeMap.ts tileOf: its highest land's, its biggest river's, and where it has them a
// fan's, a lake district's and a mark of deep time's). test/terrainStored.test.ts keeps a copy of a few worlds'; `digestOf` from the console says
// whether a browser makes the same land as another (section 9: the same for everyone). Pure.
import { seededPlanet, starSystem } from '@stargate/shared';
import { CHANNELS, faceWay, globePlan, levelSize, tileOf, TILE, TILE_SIDE, WET, type TileKey } from './globeMap.ts';
import { WATER } from './water.ts';

/** A sum of a set of numbers as they are kept (FNV-1a over their bytes): eight hex digits. */
export function sumOf(values: ArrayBufferView): string {
  const bytes = new Uint8Array(values.buffer, values.byteOffset, values.byteLength);
  let h = 0x811c9dc5;
  for (let i = 0; i < bytes.length; i++) h = Math.imul(h ^ bytes[i]!, 0x01000193);
  return (h >>> 0).toString(16).padStart(8, '0');
}
/** The same of numbers rounded to so many a unit (whole numbers: the same in every engine). */
const rounded = (values: ArrayLike<number>, per = 1) => sumOf(Int32Array.from(values, (v) => Math.round(v * per)));

export type MapDigest = {
  /** What it is made of, in plain figures: a change says which moved. */
  world: Record<string, string | number>;
  /** A sum of each set of its numbers: its first level's, what its finer levels are made from, a few finer tiles' land and water. */
  sums: Record<string, string>;
};

/** The tile of a level a cell of the first level lies in. */
function tileAt(size: number, cell: number, level: number): TileKey {
  const [face, j, i] = [Math.floor(cell / (size * size)), Math.floor(cell / size) % size, cell % size];
  const T = levelSize(level) / TILE;
  // (The cell's middle. With 32 cells a face that is inside a tile at levels 2 and 3; at level 4 it is the corner four tiles share, 12 i + 6
  // exactly, and this takes the one past it: whole numbers in binary, the same tile on every machine.)
  return { level, face, i: Math.min(T - 1, Math.floor(((i + 0.5) / size) * T)), j: Math.min(T - 1, Math.floor(((j + 0.5) / size) * T)) };
}

/** A seed's world's map, digested: its first level `size` cells a face (small, for speed: its rules are the same at any size; the game's is 96). */
export function digestOf(seed: number, size = 32): MapDigest {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  const body = system.planet;
  const { map, plan } = globePlan(env, seed, body, system.star.age, size);
  const n = size * size * 6;
  const one = (from: Float32Array, per: number, k: number) => Float32Array.from({ length: n }, (_, c) => from[c * per + k]!);
  const heights = one(map.cells, CHANNELS, 0);
  // Its highest land and its biggest river's cell (the first of each, by its cell's number; a world without a river: its first cell).
  let [highest, lowest, land, peak, river] = [-Infinity, Infinity, 0, 0, 0];
  for (let c = 0; c < n; c++) {
    const h = heights[c]!;
    if (h > highest) [highest, peak] = [h, c];
    lowest = Math.min(lowest, h);
    if (h <= 0) continue;
    land++;
    if (map.water[c * WATER + 2]! > map.water[river * WATER + 2]! || heights[river]! <= 0) river = c;
  }
  const { shapes, marks, valleys } = plan;
  const kinds = new Map<string, number>();
  for (const v of plan.volcanoes) kinds.set(v.kind, (kinds.get(v.kind) ?? 0) + 1);
  const world: MapDigest['world'] = {
    seed,
    biome: env.biome,
    regime: body.regime,
    'first level, cells a face': size,
    'sea share': plan.land.sea,
    'sea level, m': Math.round(plan.level),
    'land, cells': land,
    'highest, m': Math.round(highest),
    'lowest, m': Math.round(lowest),
    plates: plan.plates.length,
    continents: plan.plates.filter((p) => p.continent).length,
    'heat, Earth 1': Number(plan.heat.toFixed(3)),
    volcanoes: [...kinds].sort().map(([kind, count]) => `${count} ${kind}`).join(', ') || 'none',
    'tropics, degrees': Number(plan.tropics.toFixed(2)),
    jets: plan.jets,
    'ice ages': plan.history.iceAges,
    'climate age': plan.history.climate,
    'river mouths': shapes.mouths.length,
    fans: shapes.fans.length,
    'marks of deep time, cells of each': marks.cells.join(' '),
    'lakes with old shorelines': marks.basins,
    'rivers in canyons': marks.canyons,
    megafloods: marks.floods,
  };
  const sums: MapDigest['sums'] = {
    heights: sumOf(heights),
    warmth: sumOf(one(map.cells, CHANNELS, 1)),
    rain: sumOf(one(map.cells, CHANNELS, 2)),
    mountains: sumOf(one(map.cells, CHANNELS, 3)),
    water: sumOf(map.water),
    'water drawn': sumOf(map.wet),
    climate: sumOf(map.climate),
    // What its finer levels alone read: a change to one moves every finer tile that reads it, wherever the tiles below happen to lie.
    'rivers’ beds, m': rounded(valleys.bed),
    'rivers’ patterns': sumOf(shapes.pattern),
    'lake districts': sumOf(shapes.district),
    'lake districts’ lakes, thousandths': rounded(shapes.lakeShare, 1000),
    'hollows filled, dm': rounded(plan.settled, 10),
    'valleys’ steps, m': rounded(marks.step),
    canyons: sumOf(marks.canyon),
    'benches, m and thousandths': rounded(plan.benches, 1000),
    'loess, inselbergs and scablands, thousandths': rounded(plan.mantle.map((v, k) => (k % 4 === 3 ? 0 : v)), 1000),
    'continents’ stands, m': rounded(one(plan.mantle, 4, 3)),
  };
  // Its finer tiles: two every world has, three where it has what they show (the first cell of each, by its number).
  const firstOf = (has: (c: number) => boolean) => {
    for (let c = 0; c < n; c++) if (has(c)) return c;
    return -1;
  };
  const tiles: [name: string, cell: number, level: number][] = [
    ['its highest land’s tile, level 2', peak, 2],
    ['its biggest river’s tile, level 4', river, 4],
    ['a fan’s tile, level 3', firstOf((c) => shapes.fanOf[c]! >= 0), 3],
    ['a lake district’s tile, level 3', firstOf((c) => shapes.district[c]! > 0 && shapes.lakeShare[c]! > 0), 3],
    ['a mark of deep time’s tile, level 3', firstOf((c) => marks.domes[c]! > 0 || marks.scab[c]! > 0 || marks.bench[c]! > 0), 3],
  ];
  for (const [name, cell, level] of tiles) {
    if (cell < 0) {
      world[name] = 'none';
      continue;
    }
    const key = tileAt(size, cell, level);
    const water = new Float32Array(TILE_SIDE * TILE_SIDE * WET);
    const tile = tileOf(plan, map, key, water);
    world[name] = `face ${key.face}, ${key.i}, ${key.j}`;
    sums[`${name}: land`] = sumOf(tile);
    sums[`${name}: water`] = sumOf(water);
  }
  // (Where its first cell looks: a cube map laid out otherwise is another map.)
  world['its first cell’s way'] = faceWay(0, 0.5 / size, 0.5 / size).map((v) => v.toFixed(4)).join(' ');
  return { world, sums };
}
