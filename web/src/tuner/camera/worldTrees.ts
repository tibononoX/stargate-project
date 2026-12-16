// The trees of a world of Play in 3D, each a species of its own (docs/seeded-trees-plan/09-into-the-game.md; the owner, 2026-12-16: "replace all the trees in play 3d"). Which kind of tree
// stands where is still treePlaces.ts's to say: a kind is a place to fill ("the wood's that bears shade", "the cold's conifer"), and here each world fills it: its climate,
// read off the world's map where its rule puts it; then a species grown for that climate and that world (trees/species.ts), of no more than what the place asks. Pure.
import type { Environment, PlanetBody, StarSystem } from '@stargate/shared';
import { CROWN_AT, GROWN } from '../trees/ageing.ts';
import { unlike } from '../trees/cast.ts';
import { OPEN, treeWorldFrom } from '../trees/realWorld.ts';
import { seedIn, speciesOf, type Species, type Want } from '../trees/species.ts';
import { markOf, type Four, type TreePlace, type TreeWorld } from '../trees/world.ts';
import { edgeOf } from './climate.ts';
import { COVERS, FIRS, firShare, TAIGA_FIRS, WOODED, type Cover } from './cover.ts';
import { cellAreas, coversOf, offMaps, OFF_MAPS } from './coverMap.ts';
import { CHANNELS, type GlobeMap } from './globeMap.ts';
import { FOREST_KINDS, kindAt, type ForestKind } from './treePlaces.ts';

/** The kinds no species fills: the standing dead, an age of every tree now; the bamboo and the cactus, no trees, by their own makers until the rest of what grows is made from a seed (phase 7). */
export const NO_KIND: readonly ForestKind[] = ['snag'];
export const HAND_MADE = ['bamboo', 'columnCactus'] as const satisfies readonly ForestKind[];
/** Which of its maker's three ages (trees/kinds.ts AGES) one of those stands for at an age of the pool's: no half-grown one of them is, nor a dead one. */
export const ageMade = (age: number) => [0, 1, 1, 2, 2, 1, 1][age]!;
type Filled = Exclude<ForestKind, 'snag' | (typeof HAND_MADE)[number]>;

/**
 * What each place asks of the species that fills it: its kind, then, for the broad ones, how it is picked among some (`most`: the one that bears the most shade, the one that comes first on open
 * ground, the one most unlike those already there; none: the first). In this order: a wood's main trees first, the others unlike them.
 */
const ASKS: Record<Filled, Want & { most?: 'shade' | 'first' | 'unlike' }> = {
  beech: { kind: 'broad', giant: false, most: 'shade' },
  oak: { kind: 'broad', giant: false, most: 'unlike' },
  birch: { kind: 'broad', giant: false, most: 'first' },
  spruce: { kind: 'spire' },
  larch: { kind: 'larch' },
  pine: { kind: 'pine', flat: false },
  // (Where the woods end at their cold limit: a third as high, their seeds' own otherwise.)
  dwarfPine: { kind: 'pine', tall: 0.3 },
  blossom: { kind: 'broad', tall: 0.42, giant: false, flat: false, column: false },
  acacia: { kind: 'broad', flat: true, bottle: false },
  bushTree: { kind: 'broad', tall: 0.55, giant: false, flat: false, bottle: false, most: 'unlike' },
  baobab: { kind: 'broad', bottle: true },
  canopyTree: { kind: 'broad', giant: false, flat: false, most: 'shade' },
  giant: { kind: 'broad', giant: true, flat: false, column: false },
  palm: { kind: 'palm' },
  treeFern: { kind: 'fern' },
  mossyTree: { kind: 'broad', tall: 0.55, giant: false, flat: false, column: false, mossy: true },
  giantRosette: { kind: 'forked', tall: 0.7 },
  laurel: { kind: 'broad', keeps: true, giant: false, flat: false },
  gum: { kind: 'broad', keeps: true, giant: false, flat: false, most: 'unlike' },
  olive: { kind: 'broad', tall: 0.6, keeps: true, giant: false, flat: false },
  stonePine: { kind: 'pine', flat: true },
  cypress: { kind: 'cypress' },
  giantFir: { kind: 'spire', tall: 1.5 },
  mossMaple: { kind: 'broad', giant: false, flat: false, column: false, mossy: true },
  willow: { kind: 'broad', weeps: true, giant: false, flat: false, column: false },
  poplar: { kind: 'broad', column: true, giant: false },
  swampCypress: { kind: 'larch', planks: true },
  mangrove: { kind: 'broad', tall: 0.5, stilts: true, keeps: true, giant: false, flat: false, column: false },
};
/** How many are asked for where one is picked; how many more, for those that won't do. */
const AMONG = 6, SPARE = 3;
/** A kind that is less of a world's trees than this may be red all year. */
const RARE = 0.01;
/** At most so many species a world (docs/seeded-trees-plan/05): over that, the kinds it has the fewest of take the species of the one most like them. */
const MOST = 20;

/** One kind's place in a world: how much of its trees it is, where it grows on the whole. */
type Role = { share: number; place: TreePlace };
const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));

/** Where each kind grows on a world, its climate there: every so many of the map's cells asked which kinds its rule grows there, each cover that is on no map beside those it lies by. */
export function rolesOf(map: GlobeMap, forms: number): Map<ForestKind, Role> {
  const covers = coversOf(map), areas = cellAreas(map.size), every = Math.max(1, Math.round(covers.length / 9000));
  const shares = new Float64Array(COVERS.length);
  for (let c = 0; c < covers.length; c++) if (covers[c]! >= 0) shares[covers[c]!]! += areas[c]!;
  // (Nor any of those that lie by water, or by fire, on a world without: forest.ts.)
  const beside = map.kit.noWater < 0.5 && map.kit.noPlants < 0.5 ? offMaps(shares, map.fires.length > 0).filter((c) => WOODED[c] > 0) : [];
  type Sum = { w: number; mean: number; swing: number; rain: number; term: number; least: number; open: number };
  const sums = new Map<ForestKind, Sum>();
  const U = 10;
  const ask = (c: number, cover: Cover, weight: number) => {
    const o = c * CHANNELS, [high, mean, rain] = [map.cells[o]!, map.cells[o + 1]!, map.cells[o + 2]!], [swing, term, least] = [map.climate[o]!, map.climate[o + 1]!, map.climate[o + 2]!];
    const wets = rain / edgeOf(mean, term), firs = cover === 'taiga' ? TAIGA_FIRS : cover === 'woods' || cover === 'marsh' || cover === 'bog' ? clamp(firShare(mean, 0), FIRS.few, 1 - FIRS.few) : 0;
    for (let k = 0; k < U; k++) {
      const u = (k + 0.5) / U, giant = cover === 'jungle' && k === 0 ? 0 : 1;
      // (Half its places a valley's, half a ridge's; some where the wood is thin at its limit.)
      const kind = FOREST_KINDS[kindAt(u, giant, cover, firs, mean, wets, k % 5 === 0 ? 0.2 : 1, 0.8, mean + swing, Math.max(5, high), k % 2, 1 - (k % 2), forms)]!;
      const s = sums.get(kind) ?? { w: 0, mean: 0, swing: 0, rain: 0, term: 0, least: 0, open: 0 }, w = weight / U;
      sums.set(kind, { w: s.w + w, mean: s.mean + w * mean, swing: s.swing + w * swing, rain: s.rain + w * rain, term: s.term + w * term, least: s.least + w * least, open: s.open + w * (OPEN[cover] ?? 0.5) });
    }
  };
  for (let c = 0; c < covers.length; c += every) {
    if (covers[c]! < 0) continue;
    const cover = COVERS[covers[c]!]!;
    if (WOODED[cover] > 0 || cover === 'desert' || cover === 'tussock moor') ask(c, cover, areas[c]!);
    for (const b of beside) if (!OFF_MAPS[b]!.length ? WOODED[cover] > 0 : OFF_MAPS[b]!.includes(cover)) ask(c, b, 0.02 * areas[c]!);
  }
  const all = [...sums.values()].reduce((s, v) => s + v.w, 0) || 1, out = new Map<ForestKind, Role>();
  for (const [kind, s] of sums) out.set(kind, { share: s.w / all, place: placeOf(s.mean / s.w, s.swing / s.w, s.rain / s.w, s.term / s.w, s.least / s.w, s.open / s.w) });
  return out;
}

/**
 * A place's four moments from what a map keeps of it: its year's mean and half its swing, °C; its rain, m a year; what its rain's season adds to its dry edge (climate.ts seasonTerm: 0.28 all in
 * summer, 0.14 even, 0 all in winter); its driest moment, as a year's rate. What its air could dry up: some twice its dry edge (the two measure the same; measured over climate.ts's own).
 */
export function placeOf(mean: number, swing: number, rain: number, term: number, least: number, open: number): TreePlace {
  const by = clamp((term - 0.14) / 0.14, -1, 1), dry = Math.min(rain, Math.max(0, least)), wet = Math.max(0, 2 * rain - dry);
  // (Its driest moment in its winter, its summer, or either by the season's own sign; the two between share the rest.)
  const [summer, winter] = by >= 0 ? [rain + by * (wet - rain), rain + by * (dry - rain)] : [rain - by * (dry - rain), rain - by * (wet - rain)];
  const warmth: Four = [mean + swing, mean, mean - swing, mean], rains: Four = [summer, rain, winter, rain];
  return { warmth, rain: rains, drying: Math.max(0.25, 2 * edgeOf(mean, term)), wind: 3, open };
}

/** A world's trees: the species of each kind it grows; how far the grown one's crown reaches, m, and how thick its trunk is at its foot, by FOREST_KINDS' order (0: none of it there). */
export type WorldTrees = { world: TreeWorld; species: Partial<Record<ForestKind, Species>>; shares: Partial<Record<ForestKind, number>>; reach: Float32Array; foot: Float32Array; /** Of a hundred: how many are ancient, how many stand dead. */ ancient: Float32Array; dead: Float32Array };

export function treesOf(map: GlobeMap, forms: number, seed: number, env: Environment, system: StarSystem, body: PlanetBody): WorldTrees {
  const world = treeWorldFrom(env, system, body), roles = rolesOf(map, forms), species: WorldTrees['species'] = {}, shares: WorldTrees['shares'] = {};
  const n = FOREST_KINDS.length, out = { reach: new Float32Array(n), foot: new Float32Array(n), ancient: new Float32Array(n), dead: new Float32Array(n) };
  const taken: Species[] = [], sizes = (kind: ForestKind) => {
    const own = species[kind]!, at = FOREST_KINDS.indexOf(kind), { foot, bottle } = own.genes;
    out.reach[at] = reachOf(own);
    out.foot[at] = foot * (bottle ? 1 + 5 * bottle : 1);
  };
  for (const [kind, { most, ...want }] of Object.entries(ASKS) as [Filled, (typeof ASKS)[Filled]][]) {
    const role = roles.get(kind);
    if (!role) continue;
    const at = FOREST_KINDS.indexOf(kind);
    // (Its own seeds: another world's another tree, the same at each visit. Never one red all year where it is many: a third of a jungle was blood-red.)
    const drawn = Array.from({ length: (most ? AMONG : 1) + SPARE }, (_, k) => speciesOf(seedIn(seed + 1, 64 * at + k), role.place, world, want));
    const plain = role.share < RARE ? drawn : drawn.filter((s) => s.colours.guise !== 'red'), some = (plain.length ? plain : drawn).slice(0, most ? AMONG : 1);
    const worth = (s: Species) => (most === 'shade' ? s.ways.shade : most === 'first' ? s.ways.first : 0) + (taken.length ? 0.25 * Math.min(4, ...taken.map((t) => unlike(s, t))) : 0);
    const own = some.reduce((a, b) => (worth(b) > worth(a) ? b : a));
    species[kind] = own;
    shares[kind] = role.share;
    taken.push(own);
    const mark = markOf(world, role.place);
    sizes(kind);
    out.ancient[at] = (want.kind === 'palm' || want.kind === 'fern' ? 0.004 : role.place.open > 0.6 ? 0.02 : 0.007) * (1 + 1.5 * mark.mossy) * (1 - 0.85 * mark.burnt);
    out.dead[at] = (want.kind === 'palm' || want.kind === 'fern' ? 0.015 : 0.04) * (1 + 0.5 * mark.mossy) * (1 - 0.75 * mark.burnt);
  }
  // (Too many: those it has the fewest of share another's, of the same sort, the likest.)
  const sort = (kind: ForestKind) => ASKS[kind as Filled].kind, rarest = (Object.keys(species) as ForestKind[]).sort((a, b) => shares[a]! - shares[b]!);
  for (const kind of rarest.slice(0, Math.max(0, rarest.length - MOST))) {
    const like = (Object.keys(species) as ForestKind[]).filter((k) => sort(k) === sort(kind) && !rarest.slice(0, rarest.length - MOST).includes(k));
    if (!like.length) continue;
    species[kind] = species[like.reduce((a, b) => (unlike(species[b]!, species[kind]!) < unlike(species[a]!, species[kind]!) ? b : a))]!;
    sizes(kind);
  }
  // (The two by hand, as they have stood.)
  for (const [kind, reach, foot] of [['bamboo', 3.9, 0.4], ['columnCactus', 0.9, 0.3]] as const) if (roles.has(kind)) [out.reach[FOREST_KINDS.indexOf(kind)], out.foot[FOREST_KINDS.indexOf(kind)], shares[kind]] = [reach, foot, roles.get(kind)!.share];
  return { world, species, shares, ...out };
}
/** How far a species' grown tree reaches from its trunk, m. */
export const reachOf = (s: Species) => s.genes.wide / 2 / CROWN_AT[GROWN]!;
