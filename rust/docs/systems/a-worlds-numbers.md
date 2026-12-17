# A world's numbers

## Job

The one block that every rule of land reads of a world, on the card and by the processor, filled from its seed, its body and its planet's map; and its own trees, as far as those numbers need them: which species fills each kind's place, how big, how it stands among others, how many grow ancient or stand dead.
**Not its job**: where a tree stands ([where things stand](where-things-stand.md)); what it looks like.

## Owns

- `world/src/numbers/*`
- `world/tests/numbers.rs`

**Door**: `of`, `with`, `trees`, `Whose`; `WorldTrees`, `roles_of`, `species_of`, `unlike`; `covers_of`, `cell_areas`; `forms_of`, `bulges_of`.

Door sum: `902ff646`

## In and out

In: `Whose` (a seed, an environment, its star system, its body) and its `GlobeMap`, made. Out: `given::World_`, 976 bytes, as `world/rules/world.wgsl` has it. Any thread; made once a world.

## How it is built

1. `covers_of`: the cover that has most of each cell of the map.
2. `roles_of`: in some nine thousand cells, which kinds the trees' own rule grows there; so each kind's share of the world's trees and the climate it has.
3. `species_of`: for each kind some are drawn for that climate and that world, the one that fills its place best is kept (the most shade, the first on open ground, the most unlike the others). Over twenty, the rarest take the species of the likest.
4. `tree_rows`, then the rest of the block from the body, the map's kit and its craters.

## What is modular

- A number more: in `world.wgsl`, in a hole or at its end, then in `with`: the compiler asks for it. Before that, [the recipe](../recipes/a-number.md).
- A kind of tree: in `Kind`, at its end, what it asks in `ASKS`, where it grows in `Spot::kind`; the card's own rule with it.

## What must hold

- The blocks of the eight kept worlds are today's, all 976 bytes: `the_numbers_of_a_world_are_today_s`.
- Of 66 worlds (four without plants), every cell's cover, every kind's place, every species, every size: `the_plants_of_a_world_are_today_s`.

## Why so

- `weights.rs` gives shares of 32 bits and not one answer: the map's warmth is in tenths of a degree, so cells stand right on a border, and which cover is taken there hangs on how halves are added. `biome_at` ([the gate's place](the-gates-place.md)) settles them otherwise, as its own rule does.
- `Kind`'s rule is the shaders' too (`world/rules/made`): today's has it twice as well. Asked here of a whole world and not of a cell.

## Cost

2026-12-17, one core, a map of 96 cells a face: 7 to 9 ms with its trees, 6 µs without plants.

## State

Works. Of a species, only what these numbers and the choice need: its size, its ways, its form, its habit, what its leaves and its bark are. Left for the phase of plants: its boughs' numbers (lead, angles, years), its fronds, needles and spires, its colours, its leaves through the year, its ages, and all that grows and meshes a tree. Also left: a world's autumn, its bark's tint and its flowers' colours (`forms.ts`).
