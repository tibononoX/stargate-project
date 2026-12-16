// What one world's shaders have that another's don't: its planet's radius, and what follows from it (worldBlock.ts works it out). Handed over in one block
// that every program reads, never written into their sources: so the sources are the same whatever the world, and the browser, which keeps the programs it has
// compiled by their sources, has any world's ready once it has had one (2026-12-12: a world never opened before took 25 to 40 s, most of it spent compiling
// 24 of its 45 programs again for one number; docs/WORMHOLE_PLAN.md). ANY NUMBER OF A WORLD'S OWN GOES THROUGH HERE or through a uniform, never `${...}`
// in a shader (test/worldPrograms.test.ts).
// No set-up: a uniform block is at binding 0 unless told otherwise, and the block's numbers are bound there for the whole context. This file imports
// nothing, so that every shader's part may take it.

/** The block's numbers, in their order in it (GLSL's std140: a vec3 begins a row of four); `int`: whole ones. */
export const WORLD_NUMBERS = [
  /** Its radius, m; twice it. */
  ['R_', 'float'],
  ['twiceR_', 'float'],
  /** The cells a radius of the noise its map is read aside by (globeMap.ts WARP); of its rolling land's widest (place.ts midOf). */
  ['warpK_', 'float'],
  ['midK_', 'float'],
  /** Where in its noise its rolling land is read (place.ts midShift). */
  ['midAt_', 'vec3'],
  /** The cells a radius of how cut its land is (place.ts CUT). */
  ['cutK_', 'float'],
  /** On a world with one face for ever to its sun, the place under it (climate.ts sunwardOf), and 1; else 0. */
  ['sunward_', 'vec3'],
  ['locked_', 'float'],
  /** 100 m under its ground, the radius 1 (the way through its air ends there). */
  ['globeUnder_', 'float'],
  /** How far past its edge a quarter's points are, by its bend (terrain.ts OVERLAP), at the cube's whole face. */
  ['bentBy_', 'float'],
  /** How far apart its pieces' points are, at the whole face, m. */
  ['spacing_', 'float'],
  /** The trees' cells (treePlaces.ts): one's angle, how many a radian; how many a face's side has, and of the small things' (thingPlaces.ts). */
  ['cellAngle_', 'float'],
  ['perAngle_', 'float'],
  ['cells_', 'int'],
  ['fineCells_', 'int'],
  /** What it can have (kit.ts KitNumbers): 1 without liquid water, 1 without plants; without water, the summer under which its caps lie, °C, and the height over its
   * sea's level over which its old high ground lies, m. */
  ['kit_', 'vec4'],
  /** How red its weathered ground is, 0 to 1 (kit.ts rustOf: none without oxygen); under what height its old seas' floors lie, m over its sea's level. */
  ['rust_', 'float'],
  ['oldSea_', 'float'],
  /** Which of its plants' forms it has (forms.ts FORM_BITS); how much taller its trees stand than on the Earth. */
  ['forms_', 'int'],
  ['tall_', 'float'],
  /** The ground pushed up round the gate's legs and the DHD (bulges.ts Bulges): how high and wide at the gate, at the DHD; how ragged, its shapes, how much
   * narrower inside the ring, how much higher on one face; where its noise is read. */
  ['bulge_', 'vec4'],
  ['bulgeLook_', 'vec4'],
  ['bulgeShift_', 'float'],
  /** Its craters (craters.ts CraterWorld): its ground's ages, Gyr (its old crust's, its plains', the height over its sea that parts them, m, its sea floors');
   * its bombardment, the air's cut (km), its wear (km a Gyr), 1 on ice; its complex size, km; its seed in their hashes. */
  ['craterAges_', 'vec4'],
  ['craterRule_', 'vec4'],
  ['craterComplex_', 'float'],
  /** Its seed in its craters' hashes (craters.ts saltOf). */
  ['craterSalt_', 'int'],
  /** How much of an old crater's bowl what its ground carries has filled (craters.ts FILLS). */
  ['craterFill_', 'float'],
  /** Each kind of tree, its world's own species (worldTrees.ts): how far its grown crown stands for, m (treePlaces.ts reachOfKind); the shade it bears, whether it comes first on open ground, how
   * much of it stands in the roof. And of one, how many are ancient, how many stand dead, two kinds to a row. */
  ['treeOwn_', 'vec4', 32],
  ['treeElders_', 'vec4', 16],
] as const satisfies readonly (readonly [string, 'int' | 'float' | 'vec3' | 'vec4', number?])[];

export const WORLD_GLSL = `
#ifndef WORLD_ONCE
#define WORLD_ONCE
layout(std140) uniform World_ {
${WORLD_NUMBERS.map(([name, kind, many]: readonly [string, string, number?]) => `  highp ${kind} ${name}${many ? `[${many}]` : ''};`).join('\n')}
};
#endif
`;
