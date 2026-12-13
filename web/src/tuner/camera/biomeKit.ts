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
  /** A bare ground's one tone, from its own world (cover.ts `seasonsOf`): `earth`, its rock's soil, grey where its air has no oxygen to redden it; `dust`, its
   * own fine ground; `basalt`, its own rock, dark. None for a cover painted after the 2D game's biome. */
  paint?: 'earth' | 'dust' | 'basalt';
};

export const BIOME_ROWS = [
  { name: 'ice', after: { biome: 'ice' }, wooded: 0, grassy: 0, damp: 0, tall: 0, colour: [236, 240, 244], game: 'ice', rough: 0.001, rocky: 0.12, soil: 0 },
  { name: 'bare rock', after: { biome: 'rocky' }, wooded: 0, grassy: 0, damp: 0, tall: 0, colour: [124, 116, 104], game: 'rocky', rough: 0.05, rocky: 1.5, soil: 0 },
  // (Their winters without the 2D game's snow on them, 'polar' and 'snowbound': snow lies where it is cold enough then, glTrial.ts coversHere.)
  { name: 'tundra', after: { biome: 'tundra', seasons: ['summer', 'fall', 'lakes', 'lakes'] }, wooded: 0, grassy: 1, damp: 0.25, tall: 0, colour: [128, 120, 92], game: 'tundra', rough: 0.03, rocky: 1.2, soil: 1 },
  { name: 'taiga', after: { biome: 'taiga', seasons: ['spruce', 'larch', 'thaw', 'thaw'] }, wooded: 1, grassy: 1, damp: 0.15, tall: 0, colour: [38, 74, 64], game: 'taiga', rough: 1, rocky: 1, soil: 1 },
  { name: 'woods', after: { biome: 'forest', seasons: ['mixed', 'autumn', 'winter', 'spring'] }, wooded: 1, grassy: 1, damp: 0, tall: 0, colour: [44, 92, 44], game: 'forest', rough: 1, rocky: 1, soil: 1 },
  { name: 'meadows', after: { biome: 'plains' }, wooded: 0, grassy: 1, damp: 0, tall: 0.6, colour: [104, 144, 72], game: 'plains', rough: 0.03, rocky: 1, soil: 1 },
  // (The plains' grass dried towards its soil: cover.ts `seasonsOf`.)
  { name: 'steppe', after: { biome: 'plains' }, wooded: 0, grassy: 1, damp: 0, tall: 0.35, colour: [158, 156, 92], game: 'plains', rough: 0.02, rocky: 1, soil: 1 },
  { name: 'savanna', after: { biome: 'savanna', seasons: ['green', 'dry', 'dry', 'green'] }, wooded: 0.25, grassy: 1, damp: 0, tall: 0.6, colour: [170, 144, 80], game: 'savanna', rough: 0.1, rocky: 1, soil: 1 },
  { name: 'jungle', after: { biome: 'jungle' }, wooded: 1, grassy: 1, damp: 0.55, tall: 0, colour: [24, 84, 34], game: 'jungle', rough: 1.5, rocky: 1, soil: 1 },
  { name: 'desert', after: { biome: 'desert' }, wooded: 0, grassy: 0, damp: 0, tall: 0, colour: [206, 172, 112], game: 'desert', rough: 0.005, rocky: 1, soil: 1 },
  // The kits' grounds (docs/biomes-plan/02, "A world's kit"; 04, "Worlds that are not Earths"): where nothing grows on a world with water, its plants' place
  // (an early Earth: earth, scree and mud under its rain); on a world without water, its ground by its past, not its climate: its old high ground over
  // the lowest third of its land, the palest; its old lava plains, dark, under it.
  { name: 'bare earth', after: { biome: 'rocky' }, wooded: 0, grassy: 0, damp: 0.2, tall: 0, colour: [112, 106, 96], game: 'rocky', rough: 0.02, rocky: 1.3, soil: 0, paint: 'earth' },
  { name: 'high ground', after: { biome: 'rocky' }, wooded: 0, grassy: 0, damp: 0, tall: 0, colour: [162, 150, 134], game: 'rocky', rough: 0.01, rocky: 1.4, soil: 0, paint: 'dust' },
  { name: 'lava plain', after: { biome: 'rocky' }, wooded: 0, grassy: 0, damp: 0, tall: 0, colour: [74, 70, 66], game: 'rocky', rough: 0.03, rocky: 1, soil: 0, paint: 'basalt' },
] as const satisfies readonly BiomeRow[];

export type BiomeName = (typeof BIOME_ROWS)[number]['name'];
/** A row by its name. */
export const rowOf = (name: string): BiomeRow | undefined => (BIOME_ROWS as readonly BiomeRow[]).find((r) => r.name === name);
/** One of its fields, cover by cover. */
export const fieldOf = <K extends keyof BiomeRow>(key: K): Record<BiomeName, BiomeRow[K]> =>
  Object.fromEntries((BIOME_ROWS as readonly BiomeRow[]).map((r) => [r.name, r[key]])) as Record<BiomeName, BiomeRow[K]>;
