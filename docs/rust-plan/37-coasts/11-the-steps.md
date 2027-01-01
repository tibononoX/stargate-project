# 11. The steps

Part of [the coasts' plan](../37-coasts.md), **a proposal, nothing built**. Thirteen steps, CO1 to CO13. One family is finished before the next; each ends with something the owner can look at in an open copy; each has its budget and says what is timed. Hours are guesses [M]. Files are from `rust/`. The design they build: [part 9](09-the-design.md), [part 10](10-cliff-arch-needle.md).

| | What one sees at its end | Hours | Budget; what is timed | Waits on |
|---|---|---|---|---|
| **CO1** | **Each world's own beach**: tan, white, black, grey sand, shingle, cobbles, by its rock, its life and its lava; steep or flat by its grain; a storm ridge where the sea is rough | 10 to 16 | No more than today. **The shore's cost timed for the first time**, on a beach with and without it | Nothing |
| **CO2** | **A chalk cliff at the sea, whole**: white, upright, its flint rows, grass to its lip, its crests and hanging valleys, white falls and a flint bank at its foot | 20 to 32 | 1.5 ms where it fills the view, a tenth more of a coastal tile's making; timed from its foot and from the air | Nothing; the better for CO1's shingle |
| **CO3** | **The other stones' sea cliffs**, one at a time: limestone's steps, sandstone's bands, basalt's columns, slate's blades, granite's castles; clay that slides; an old cliff grown over behind its plain | 14 to 24 | As CO2 | CO2 |
| **CO4** | **Headlands and bays**: the cliff's line goes in and out by its hard and soft bands; a beach in each bay, bare rock at each point; coves | 12 to 20 | Nothing more | CO2 |
| **CO5** | **The needle, the stack, the arch, the stump**, of the cliff's own beds, off the headlands that would have them | 22 to 36 | 0.3 ms a headland; a second of one job's thread to make one | CO2, CO4; a day's trial first |
| **CO6** | **Where sea caves are**: a dark mouth in the cliff from 3 km, the notch along its foot, a cleft, a blowhole's eye in the land; and the tunnel through a thick headland. **With the caves' C9**, which makes the cave itself | 10 to 16 here | As a cave | CO2; C9 |
| **CO7** | **A low rocky shore**: the platform at the sea's level, its pools, its bands of colour by height; skerries off it | 10 to 16 | 0.3 ms | CO3 |
| **CO8** | **Quiet shores**: salt marsh with its creeks (a first one waits on a branch), a mangrove fringe in warm seas, bare flats on a dead world, a white salt flat on a hot dry one | 14 to 22 | 0.3 ms; the trees are the plants' own | Nothing |
| **CO9** | **Sand's great forms**: a barrier with its lagoon, a bar across a bay's mouth, a spit | 12 to 20 | Nothing more | CO1 |
| **CO10** | **Drowned coasts**: branching inlets where rivers' valleys meet the sea, a belt of skerries before an ice-cut coast; the line as crooked as its kind is on the Earth | 14 to 24 | A world's making: 0.2 s more at the most | Nothing; rivers' plan |
| **CO11** | **Cold shores, and each world by what it is**: the ice wall along a frozen beach, pushed-up ridges; every rule read from the world's table (pull, air, tide, locked, life) and looked at on six unlike worlds | 8 to 14 | Nothing more | CO1 to CO4 |
| **CO12** | **What lies on a shore**: driftwood where the world has trees, the weed line, beach rock in warm seas, white streaks under ledges where birds would nest | 8 to 14 | 0.1 ms | CO1; the plants |
| **CO13** | **Shown**: a flight along a chalk coast, a walk from the plateau down a hanging valley to the beach, through the arch and into the cave; six worlds' beaches side by side | 4 to 6 | | The others |

**158 to 260 hours** [sum]. **The owner's own words (beaches, cliffs, Étretat, caves) are CO1 to CO6: 88 to 144.** The first thing to look at after 10 to 16 hours, the first chalk cliff after 30 to 48.

## Why this order

- **CO1 first**: the most for its hours. The sand is built; its colour, grain and stones are numbers and a few lines, on half of all coasts of every world.
- **CO2 before CO3**: one stone whole before the others, as the canyons did with granite. Chalk first because it is the owner's example and the simplest wall there is: upright, one tone, level lines.
- **CO4 after the cliff, before the needle**: a needle stands off a headland; there must be headlands.
- **CO5 and CO6 together or one after the other**: they share the beds' table and the caves' field.
- **CO7 to CO12 wait for nobody and for no one another**; each is a family of its own.

## Each step

**CO1. Each world's own beach.** `world/rules/shoresSeen.wgsl` (the sand's tone from its world's block, not its own text), `shores.wgsl` (`shoreFace_` by the grain told; a storm ridge), `world/src/numbers/grounds.rs` (the beach's sand a world: colour, grain, how much shingle), the ground's stones laid on it (`stonePlaces.wgsl`), `rules/src/palette/land.rs`; the coast's table begun (`world/src/map/coasts.rs`: rock at the coast, life, lava, tide). The measure goes in the repository (`scripts/coasts/`). **Checked by**: a test that no dead world has white or pink sand, that lava's coast is black; in an open copy six beaches, each from 300 m, 30 m and one's feet; **a timing, alone**, of one beach view with the shore's rules and without.

**CO2. A chalk cliff at the sea.** A trial of a day first: the cut line alone, plain paint, one coast from the air and from 5 km. Then `world/rules/seaCliffs.wgsl` (new: how far the sea cut, the wall on the canyons' rule, the land behind kept at its own height, the ramp and the falls at its foot), `made/relief.wgsl` `shored` (not on a cliffed shore), `made/pieces.wgsl` `landAt`, `rockWalls.wgsl` (chalk's cut and tones: great flat panels, rows of dark knobs, a brown cap), `made/cover.wgsl` (grass to the lip, none on the face), `world/src/map/coasts.rs` (which coasts are chalk). **Checked by**: tests: no wall under four points wide; a bed level along 2 km of cliff; no cliff on a coast told sheltered; the stored lands made again (`terrainStored.test.ts`' kin), the commit saying what moved. The `teeth` tool. In an open copy: the cliff from the air, from 5 km at sea, from the beach, from its lip, down a hanging valley. **A timing, alone.** Moves the coast, by up to 2 km on such worlds.

**CO3. The other stones.** `rockWalls.wgsl` and `seaCliffs.wgsl` by the stone: what each leaves at its foot (a platform, boulders, a beach, mud), how far each was cut. Clay and loose beds get no wall: the slips' own forms ([badlands](../20-the-ground/26-badlands.md)). A dead cliff: the same wall lain back and grown, behind a raised beach (`map/marks.rs`). One stone at a time, each looked at near, far and from the air.

**CO4. Headlands and bays.** `seaCliffs.wgsl` (the bands of hard and soft rock, their way from the plates' edge there), `shores.wgsl` (`shoreLand_`: sand where the line goes in, none at a point). **Checked by**: the measure again: the line's crookedness between 100 m and 10 km against [part 2](02-ours-measured.md)'s; in an open copy a bay from each of its headlands.

**CO5. Needle, stack, arch, stump.** The trial: one needle's plain triangles beside a canyon wall, drawn by the wall's own pixels. Then `forms/src/caves/build.rs` (the beds' table told for a coast, by height over the sea), a new `forms/src/stands/` (column, fin, fin with a hole, as fields; `nets.rs` at 1 m, 0.5 m and rough), `world/src/shore/stands.rs` (new: which headlands, which forms, in what order out to sea), `draw/src/` (drawn with the rocks or the caves, by the trial), `sim/src/met.rs` (stood on, walked under). **Checked by**: tests: the same to the bit twice; a bed at one height on cliff and needle; none on a sheltered, soft or dead-rock coast. In the Ascended Editor's Model Viewer, then in an open copy from 3 km, 300 m and its foot. **A timing, alone**, a headland in view.

**CO6. Where sea caves are.** `world/src/caves.rs` (`cave_of`: a third kind, in a wall, at the sea; `fits`), `seaCliffs.wgsl` (the notch's shade, the cleft), the wall's pixels (the dark mouth before the cave is made), CO5's placing for the tunnel. **C9 makes the kind** (`forms/src/caves/`), World - Water the sea in it.

**CO7 to CO12**: as the table; each begins by reading what [the shore](../20-the-ground/32-shore.md) already worked out for it (marsh, platform and pools are its steps 5 and 6).

## Whose is whose

| What | Whose | Said to them when |
|---|---|---|
| Surf, run-up, the wet sand's own drying, white at a cliff's foot and round a stack, the swell in a cave, a blowhole's jet, curling waves on a steep beach, tides | **World - Water** (WA7, WA13, WA10, WA12) | CO1 (the beach's slope and grain it breaks on), CO2 (a wall at the water), CO6 |
| The sea cave itself; formations, light and water in caves | **World - Better land** (C9, C14, C15, C17) | CO5, CO6 |
| The rattle of shingle drawn back, the boom in a cave, surf by the beach's kind, wind on a cliff top, birds on ledges | **Game - Sound** | CO1, CO2, CO6 |
| Cliff-top turf and tufts on ledges, dune grass, marsh plants, mangroves, driftwood's trunks, weed | **World - Plant generator** | CO2, CO8, CO12 |
| Spray carried inland in a gale, sea fog on cold coasts, salt haze | **World - Weather** | CO11 |
| A gate on a cliff's top or by an arch | [Where gates stand](../29-where-gates-stand.md) | CO2, CO5 |
| The rivers' mouths, deltas, drowned valleys | **World - Rivers and lakes** | CO10 |
