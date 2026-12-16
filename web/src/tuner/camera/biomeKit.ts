// Play in 3D's biomes, a row each (docs/biomes-plan/02, "One table, a row a biome"; phase 1): what each one is painted after, how wooded and how grassy
// it is, how its ground sounds, its colour on the planet viewer's map and the 2D game's biome a gate there stands in. Everything that names a cover reads
// it from here (cover.ts, hearing.ts, place.ts, system/made.ts); a new biome is a row, its line in the chain (cover.ts `coverWeights`) and its plants.
// The order of the rows is the covers' own (cover.ts COVERS: the shaders' `cw0_` and on). Pure.
import type { Biome, Variant } from '@stargate/shared';

/**
 * Its warmest season under so many °C, its ground is bare: the Earth's polar deserts, stones and earth over most of them even where it is flat, their
 * plants too few to see (docs/terrain/sources.md S142); tundra over it. One number for the land on foot, its grass, from space and on the maps.
 */
export const BARE_UNDER = 3;

export type BiomeRow = {
  /** Its name, the same in the viewer, the explorer, the debug figures and at the gate. */
  name: string;
  /** What it is painted after, one a season: the 2D game's biome and its looks (summer, autumn, winter, spring) where it has them, read for its tones and
   * for its ground's sound (cover.ts `coverGround`); read, never changed (the 2D game is a separate game). */
  after: { biome: Biome; seasons?: readonly [Variant, Variant, Variant, Variant] };
  /** How much of it is wooded, its trees standing (treePlaces.ts); how much of its open ground grows grass (its tufts, turf.ts; its texture, glTrial.ts). */
  wooded: number;
  grassy: number;
  /**
   * How its trees stand (docs/biomes-plan/10, phase 6b; land.ts woodBy): under one roof with the gaps of fallen trees, `closed` 1, or in the woods' groves
   * and glades of old, 0 (none given: those). Its gaps open where their noise is over `over` (5.9 % of the land at 0.74, 3.1 at 0.78, none over 1: a
   * savanna's trees all standing apart), `fine` the jungle's smaller ones (1) or the woods' (0); `byLand` more on its ridges and fewer on its valleys'
   * floors, `bySun` more on its slopes facing the equator (less than 0: the cold's woods, which do better there).
   */
  stand?: Stand;
  /** How wet its ground is underfoot, its litter and soil (0 to 1); how far up the legs its grass comes where thickest, 1 to the knees (hearing.ts). */
  damp: number;
  tall: number;
  /** Its colour on the planet viewer's map, as the 3D planet's tones. */
  colour: readonly [number, number, number];
  /** The 2D game's biome a gate standing there is in (place.ts `gameBiome`; salt and a dry summer aside). */
  game: Biome;
  /** How rough it is to the wind: its roughness length, m, as wind engineering's tables have them (hearing.ts: its shelter). */
  rough: number;
  /** How many rocks lie on it, 1 the most covers' (thingPlaces.ts); whether flowers, tufts and bushes grow on it, whatever its climate (its soil). */
  rocky: number;
  soil: number;
  /**
   * How much of its floor its dwarf shrubs (berry shrubs) and its pale lichen take where its climate lets them (thingPlaces.ts; the biomes plan's part 08: the
   * taiga's floor of moss and berry shrubs, lichen where its trees stand apart, no grass).
   */
  shrubs: number;
  lichen: number;
  /** A bare ground's one tone, from its own world's rock (cover.ts `bareTone`): `clay`, the soil its rain wears its rock to; `stone`, its rock broken by the
   * frost; `seabed`, an old sea's pale clay, gypsum and salt; `dust`, its old high ground's fine ground; `basalt`, its lava plains; `reg`, a stony desert's
   * gravel, dark with its varnish; `shore`, a beach's sand of its own rock. None for a cover painted after the 2D game's biome. */
  paint?: 'clay' | 'stone' | 'seabed' | 'dust' | 'basalt' | 'reg' | 'shore';
  /** Its own tones where no 2D look has them (part 02's `tones`): its `after`'s, its plants', its canopy's and its soil's each times these, all year. */
  tint?: readonly [plants: V3, canopy: V3, soil: V3];
  /** How much of its plants are straw in each season (summer, autumn, winter, spring), where its 2D look has no seasons: a dry summer's year. */
  straw?: readonly [number, number, number, number];
  /** Its plants' tone in each season (summer, autumn, winter, spring) times these, where its 2D look has no seasons: a heath's purple at summer's end. */
  year?: readonly [V3, V3, V3, V3];
};
type V3 = readonly [number, number, number];

/** How a cover's trees stand (`stand`). */
export type Stand = { closed: number; fine: number; over: number; byLand: number; bySun: number };
/** The woods' groves and glades of old: every cover's that says nothing of it. */
export const GROVES_OF_OLD: Stand = { closed: 0, fine: 0, over: 1, byLand: 0, bySun: 0 };

export const BIOME_ROWS = [
  { name: 'ice', after: { biome: 'ice' }, wooded: 0, grassy: 0, damp: 0, tall: 0, colour: [236, 240, 244], game: 'ice', rough: 0.001, rocky: 0.12, soil: 0, shrubs: 0, lichen: 0 },
  { name: 'bare rock', after: { biome: 'rocky' }, wooded: 0, grassy: 0, damp: 0, tall: 0, colour: [124, 116, 104], game: 'rocky', rough: 0.05, rocky: 1.5, soil: 0, shrubs: 0, lichen: 0.3 },
  // (Their winters without the 2D game's snow on them, 'polar' and 'snowbound': snow lies where it is cold enough then, glTrial.ts coversHere. The taiga's floor
  // moss, berry shrubs and lichen, no grass: part 08.)
  { name: 'tundra', after: { biome: 'tundra', seasons: ['summer', 'fall', 'lakes', 'lakes'] }, wooded: 0, grassy: 1, damp: 0.25, tall: 0, colour: [128, 120, 92], game: 'tundra', rough: 0.03, rocky: 1.5, soil: 1, shrubs: 0.6, lichen: 0.5 },
  { name: 'taiga', after: { biome: 'taiga', seasons: ['spruce', 'larch', 'thaw', 'thaw'] }, wooded: 1, grassy: 0, damp: 0.15, tall: 0, colour: [38, 74, 64], game: 'taiga', rough: 1, rocky: 1, soil: 1, shrubs: 1, lichen: 1, stand: { closed: 1, fine: 0, over: 0.78, byLand: 0.1, bySun: -0.15 } },
  { name: 'woods', after: { biome: 'forest', seasons: ['mixed', 'autumn', 'winter', 'spring'] }, wooded: 1, grassy: 1, damp: 0, tall: 0, colour: [44, 92, 44], game: 'forest', rough: 1, rocky: 1, soil: 1, shrubs: 0.15, lichen: 0, stand: { closed: 1, fine: 0, over: 0.74, byLand: 0.12, bySun: 0.2 } },
  { name: 'meadows', after: { biome: 'plains' }, wooded: 0, grassy: 1, damp: 0, tall: 0.6, colour: [104, 144, 72], game: 'plains', rough: 0.03, rocky: 1, soil: 1, shrubs: 0, lichen: 0 },
  // (The plains' grass dried towards its soil: cover.ts `seasonsOf`.)
  { name: 'steppe', after: { biome: 'plains' }, wooded: 0, grassy: 1, damp: 0, tall: 0.35, colour: [158, 156, 92], game: 'plains', rough: 0.02, rocky: 1, soil: 1, shrubs: 0, lichen: 0 },
  { name: 'savanna', after: { biome: 'savanna', seasons: ['green', 'dry', 'dry', 'green'] }, wooded: 0.25, grassy: 1, damp: 0, tall: 0.6, colour: [170, 144, 80], game: 'savanna', rough: 0.1, rocky: 1, soil: 1, shrubs: 0, lichen: 0, stand: { closed: 1, fine: 0, over: 2, byLand: 0, bySun: 0 } },
  { name: 'jungle', after: { biome: 'jungle' }, wooded: 1, grassy: 0, damp: 0.55, tall: 0, colour: [24, 84, 34], game: 'jungle', rough: 1.5, rocky: 1, soil: 1, shrubs: 0, lichen: 0, stand: { closed: 1, fine: 1, over: 0.76, byLand: 0.06, bySun: 0.05 } },
  // (Most deserts stone and gravel, their sand in seas of their own: the plan's phase 3, part 08; a stony one's steps on stone.)
  { name: 'desert', after: { biome: 'rocky' }, wooded: 0, grassy: 0, damp: 0, tall: 0, colour: [176, 150, 118], game: 'desert', rough: 0.005, rocky: 1, soil: 1, shrubs: 0, lichen: 0, paint: 'reg' },
  // The kits' grounds (docs/biomes-plan/02, "A world's kit"; 04, "Worlds that are not Earths"): where nothing grows on a world with water, its plants'
  // place, badlands (bare clay its rain cuts into gullies: their shape waits on the land up close), frost-broken stone where it is cold; on a world
  // without water, its ground by its past, not its climate: its old high ground over the lowest third of its land, the palest; its old lava plains,
  // dark, under it; the floors of its old seas, where it has air, in its lowest tenth.
  { name: 'badlands', after: { biome: 'rocky' }, wooded: 0, grassy: 0, damp: 0.2, tall: 0, colour: [150, 128, 104], game: 'desert', rough: 0.02, rocky: 1, soil: 0, shrubs: 0, lichen: 0, paint: 'clay' },
  { name: 'high ground', after: { biome: 'rocky' }, wooded: 0, grassy: 0, damp: 0, tall: 0, colour: [162, 150, 134], game: 'rocky', rough: 0.01, rocky: 1.4, soil: 0, shrubs: 0, lichen: 0, paint: 'dust' },
  { name: 'lava plain', after: { biome: 'rocky' }, wooded: 0, grassy: 0, damp: 0, tall: 0, colour: [74, 70, 66], game: 'rocky', rough: 0.03, rocky: 1, soil: 0, shrubs: 0, lichen: 0, paint: 'basalt' },
  { name: 'frost-broken stone', after: { biome: 'rocky' }, wooded: 0, grassy: 0, damp: 0, tall: 0, colour: [138, 136, 132], game: 'rocky', rough: 0.03, rocky: 1.8, soil: 0, shrubs: 0, lichen: 0, paint: 'stone' },
  { name: 'dried sea bed', after: { biome: 'saltflat' }, wooded: 0, grassy: 0, damp: 0, tall: 0, colour: [204, 196, 178], game: 'saltflat', rough: 0.002, rocky: 0.3, soil: 0, shrubs: 0, lichen: 0, paint: 'seabed' },
  // A desert's sand seas, in its driest (cover.ts ERG): dunes, hardly a stone, nothing growing.
  { name: 'sand sea', after: { biome: 'desert' }, wooded: 0, grassy: 0, damp: 0, tall: 0, colour: [222, 186, 118], game: 'desert', rough: 0.003, rocky: 0.05, soil: 0, shrubs: 0, lichen: 0 },
  // The first metres over the sea, on a world with water (cover.ts BEACH: part 03): sand of its own rock, dune grass, palms on warm shores, pines behind cold
  // ones (part 08), driftwood; on a world without plants its sand alone. Its steps and its sounds a sand sea's (the sea's its own: hearing.ts shoreNear).
  { name: 'beach', after: { biome: 'desert' }, wooded: 0.1, grassy: 0, damp: 0.1, tall: 0, colour: [226, 212, 176], game: 'beach', rough: 0.01, rocky: 0.1, soil: 0, shrubs: 0, lichen: 0, paint: 'shore' },
  // The cold and dry lands (phase 6; part 03): polar desert, the summers under 3 °C of the low land (cover.ts POLAR; bare rock stays the mountains'): dark
  // scree, lichen on its stones, a cushion of moss now and then. Cold desert, a desert whose year is under 12 °C (COLD_DESERT): scree and grey-brown earth,
  // grey shrubs all alike, tufts apart. Tussock moor, too cold for trees but with hardly a season (MOOR): tussocks over black peat, cushions, giant rosettes
  // on the hot belt's high moors.
  { name: 'polar desert', after: { biome: 'rocky' }, wooded: 0, grassy: 0, damp: 0.2, tall: 0, colour: [112, 104, 92], game: 'tundra', rough: 0.03, rocky: 1.8, soil: 0, shrubs: 0, lichen: 0.6, paint: 'stone' },
  { name: 'cold desert', after: { biome: 'rocky' }, wooded: 0, grassy: 0, damp: 0, tall: 0, colour: [150, 140, 120], game: 'desert', rough: 0.006, rocky: 0.8, soil: 1, shrubs: 0, lichen: 0.1, paint: 'reg' },
  { name: 'tussock moor', after: { biome: 'heath' }, wooded: 0, grassy: 0, damp: 0.6, tall: 0, colour: [118, 110, 70], game: 'heath', rough: 0.02, rocky: 0.8, soil: 1, shrubs: 0.2, lichen: 0.1 },
  // The mild coasts (phase 7; parts 03, 07, 08). The evergreen forest, closed woods whose winters stay over 4 °C (cover.ts EVERGREEN_WOODS): the summer woods'
  // tones all year, its crowns the darkest round ones there are, glossy; laurels on its wet side over ferns, gums on its dry side, more sky than leaf, over
  // bracken and tussocks; tree ferns in its gullies (treePlaces.ts EVERGREEN_BY). No 2D biome of its own: a gate there stands in the game's forest.
  { name: 'evergreen forest', after: { biome: 'forest', seasons: ['mixed', 'mixed', 'mixed', 'mixed'] }, wooded: 1, grassy: 0.5, damp: 0.2, tall: 0, colour: [30, 72, 42], game: 'forest', rough: 1.2, rocky: 1, soil: 1, shrubs: 0, lichen: 0, stand: { closed: 1, fine: 0, over: 0.74, byLand: 0.12, bySun: 0.2 }, tint: [[0.92, 0.96, 0.92], [0.74, 0.84, 0.8], [0.9, 0.88, 0.86]] },
  // The mediterranean, dry summers and mild wet winters (cover.ts MEDITERRANEAN): the 2D game's maquis, its year the other way round, straw all summer, green
  // again from the autumn's rain, under trees that keep their leaves; stone pines near the sea, olives on stony slopes, holm oaks in the valleys and on shaded
  // sides, a cypress here and there (treePlaces.ts mediterraneanOf), apart, the sunny side open; maquis, lavender, cistus, tussocks between pale stones.
  { name: 'mediterranean', after: { biome: 'mediterranean', seasons: ['maquis', 'maquis', 'maquis', 'maquis'] }, wooded: 0.35, grassy: 1, damp: 0, tall: 0.3, colour: [128, 124, 78], game: 'mediterranean', rough: 0.3, rocky: 1.3, soil: 1, shrubs: 0, lichen: 0.1, stand: { closed: 1, fine: 0, over: 0.7, byLand: 0.3, bySun: 0.3 }, straw: [0.85, 0.35, 0, 0.1], tint: [[1, 1, 1], [0.88, 0.97, 0.9], [1, 1, 1]] },
  // Heath and moor, mild, wet and windy, open to the wind (cover.ts HEATH): the 2D game's heather moor, purple at summer's end, brown all winter, green
  // shoots in spring; heather in cushions, gorse, bracken, tough grass over peat, boulders through it; a wind-bent hawthorn, a birch or a juniper alone in
  // a gully (treePlaces.ts heathOf).
  { name: 'heath and moor', after: { biome: 'heath', seasons: ['moor', 'moor', 'moor', 'moor'] }, wooded: 0.02, grassy: 0.5, damp: 0.45, tall: 0.4, colour: [104, 82, 74], game: 'heath', rough: 0.04, rocky: 1.4, soil: 1, shrubs: 0, lichen: 0.3, stand: { closed: 1, fine: 0, over: 0.5, byLand: 0.6, bySun: 0 }, year: [[1, 1, 1], [1.22, 0.86, 1.22], [1.06, 0.86, 0.74], [0.94, 1.08, 0.88]] },
  // The temperate rainforest, cool coasts the westerlies soak (cover.ts RAINFOREST): moss everywhere, green all year, the summer woods' tones darker and bluer;
  // giant firs going up out of sight over young hemlocks (the spruce), a mossy maple now and then (treePlaces.ts rainforestOf), ferns to the waist, fallen
  // trunks.
  { name: 'temperate rainforest', after: { biome: 'forest', seasons: ['mixed', 'mixed', 'mixed', 'mixed'] }, wooded: 1, grassy: 0.3, damp: 0.75, tall: 0, colour: [24, 62, 50], game: 'forest', rough: 2, rocky: 1, soil: 1, shrubs: 0, lichen: 0, stand: { closed: 1, fine: 0, over: 0.78, byLand: 0.1, bySun: 0 }, tint: [[0.82, 0.98, 0.84], [0.7, 0.82, 0.86], [0.8, 0.8, 0.78]] },
  // Wet ground (phase 8; parts 04 and 13, docs/flora/16): what the water in its ground makes of it (wetGround.ts), in that module's order. Marsh: reeds and cattails out
  // of the water, then sedges, then wet meadow, willows and alders a step above it; green, straw all winter; black mud between. Swamp forest: swamp cypresses
  // standing in black water, trees of the roof and palms on their props where it is hot. Bog: moss, cotton grass and heather over black peat, brown
  // pools, a few sick pines. Mangrove: its trees on their arching roots in the mud between the tides. Salt marsh: grey-green grass flat as a table, red
  // in autumn. Green ribbon: grass under poplars and willows along a dry land's water, palms where it is hot.
  { name: 'marsh', after: { biome: 'plains' }, wooded: 0.5, grassy: 1, damp: 0.9, tall: 0.9, colour: [98, 124, 62], game: 'swamp', rough: 0.1, rocky: 0.05, soil: 1, shrubs: 0, lichen: 0, tint: [[0.86, 0.98, 0.74], [1, 1, 1], [0.56, 0.5, 0.44]], straw: [0.05, 0.4, 0.85, 0.35] },
  { name: 'swamp forest', after: { biome: 'swamp', seasons: ['cypress', 'cypress', 'cypress', 'cypress'] }, wooded: 0.7, grassy: 0, damp: 1, tall: 0, colour: [46, 70, 40], game: 'swamp', rough: 1, rocky: 0.05, soil: 1, shrubs: 0, lichen: 0, stand: { closed: 1, fine: 0, over: 0.72, byLand: 0, bySun: 0 }, tint: [[1, 1, 1], [1, 1, 1], [0.8, 0.76, 0.7]] },
  { name: 'bog', after: { biome: 'heath', seasons: ['bog', 'bog', 'bog', 'bog'] }, wooded: 0.12, grassy: 0.5, damp: 0.9, tall: 0.2, colour: [112, 92, 58], game: 'heath', rough: 0.02, rocky: 0.1, soil: 1, shrubs: 0.3, lichen: 0.2, stand: { closed: 1, fine: 0, over: 0.6, byLand: 0, bySun: 0 }, tint: [[1, 1, 1], [1, 1, 1], [0.5, 0.42, 0.36]], year: [[1, 1.02, 0.9], [1.22, 0.82, 0.72], [1.05, 0.92, 0.8], [1, 1, 0.9]] },
  { name: 'mangrove', after: { biome: 'swamp', seasons: ['mangrove', 'mangrove', 'mangrove', 'mangrove'] }, wooded: 1, grassy: 0, damp: 1, tall: 0, colour: [38, 78, 44], game: 'swamp', rough: 0.8, rocky: 0.02, soil: 1, shrubs: 0, lichen: 0, stand: { closed: 1, fine: 0, over: 0.8, byLand: 0, bySun: 0 }, tint: [[1, 1, 1], [1, 1, 1], [0.8, 0.8, 0.82]] },
  { name: 'salt marsh', after: { biome: 'plains' }, wooded: 0, grassy: 1, damp: 0.8, tall: 0.7, colour: [128, 134, 92], game: 'swamp', rough: 0.03, rocky: 0.02, soil: 1, shrubs: 0, lichen: 0, tint: [[1, 0.98, 1.02], [1, 1, 1], [0.6, 0.58, 0.56]], straw: [0.12, 0.2, 0.75, 0.3], year: [[1, 1, 1], [1.28, 0.8, 0.82], [1, 1, 1], [1, 1, 1]] },
  { name: 'green ribbon', after: { biome: 'plains' }, wooded: 0.6, grassy: 1, damp: 0.2, tall: 0.5, colour: [86, 122, 52], game: 'plains', rough: 0.4, rocky: 0.3, soil: 1, shrubs: 0, lichen: 0, stand: { closed: 1, fine: 0, over: 0.62, byLand: 0, bySun: 0 }, tint: [[0.9, 1, 0.78], [1, 1, 1], [0.6, 0.6, 0.48]] },
  // What fire lays, whatever its climate (the biomes plan's phase 9; fire.ts fireShares): bare lava, and bare ash, the same here
  // (told apart by cover.ts ASH: there is room for no more covers, land.ts COVER_ROOM); lava its first plants are on. Their own paint over these: firePaint.ts.
  { name: 'fresh lava', after: { biome: 'rocky' }, wooded: 0, grassy: 0, damp: 0, tall: 0, colour: [46, 43, 44], game: 'rocky', rough: 0.05, rocky: 0.15, soil: 0, shrubs: 0, lichen: 0, paint: 'basalt' },
  { name: 'old lava', after: { biome: 'plains' }, wooded: 0.4, grassy: 0.35, damp: 0.1, tall: 0.3, colour: [82, 90, 62], game: 'rocky', rough: 0.15, rocky: 0.5, soil: 0.45, shrubs: 0.3, lichen: 0.35, tint: [[0.86, 0.94, 0.8], [0.95, 1, 0.9], [0.36, 0.34, 0.36]] },
] as const satisfies readonly BiomeRow[];

export type BiomeName = (typeof BIOME_ROWS)[number]['name'];
/** A row by its name. */
export const rowOf = (name: string): BiomeRow | undefined => (BIOME_ROWS as readonly BiomeRow[]).find((r) => r.name === name);
/** One of its fields, cover by cover. */
export const fieldOf = <K extends keyof BiomeRow>(key: K): Record<BiomeName, BiomeRow[K]> =>
  Object.fromEntries((BIOME_ROWS as readonly BiomeRow[]).map((r) => [r.name, r[key]])) as Record<BiomeName, BiomeRow[K]>;
