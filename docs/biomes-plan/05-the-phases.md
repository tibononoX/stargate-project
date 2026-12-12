# 05. The phases

Part of [the biomes plan](../BIOMES_PLAN.md). Nothing is built yet. One phase at a time, each on the owner's OK, each ending on the same shots before
and after, its figures, and a "Done" written here. Times and costs are **estimates**: a session is about an evening of work, some 15 to 18 of them
in all; milliseconds are the owner's card's at 1600 by 900, measured when the phase is built and held to the share given.

| Phase | What you will see | Card | Time | Waits on |
|---|---|---|---|---|
| 0 | Nothing new in the land; every biome a click away, and its share of each world | 0 | Half a session | Nothing |
| 1 | Mars red, lava worlds black, crystal and dry worlds bare, alien worlds alien: a third to a half of all worlds (B1) | 0 ms | 1 to 2 | The grass's rework; B1, B2 |
| 2 | Twelve new grounds with their seasons: a fifth of an Earth-like world's land | 0.15 ms | 2 | 1 |
| 3 | Lakes, salt flats and gravel that stay when one comes near | 0.1 ms | 2 | 1 (for their rows) |
| 4 | Marshes, swamps, bogs, mangroves; green ribbons through deserts | 0.1 ms, 4.5 MB | 2 | 3 |
| 5 | Acacias, palms, olives, larches...; trees that turn and shed their leaves | As now | 4: a session a batch | The land up close's one placement (its part 10, phases 3 and 5) |
| 6 | Lava fields, ash, old flows, hot springs | 0.1 ms near one | 1 to 2 | 4 |
| 7 | The five alien kinds of life, lit at night | As now | 2 | 5 |
| 8 | Crystal lands, Titan, Io | As now | 1 to 2 | 3, 6 |

Phases 2 and 3 can be swapped. The land keeps its heights all through, but inside lakes, and on the worlds B1 gives plants, whose rain changes.

## Phase 0: a list, and how much of each

Builds:
- the names: part 04's list for the 2D game, in a list of its own in `environment.ts` (never in `VARIANTS`), each with its nearest look;
- `web/scripts/biomeShares.ts`, from the two scripts this plan was counted with: each cover's share of the land, today's and the plan's chain, by kind
  of world, beside Earth's (rule 5.2); a test on a dozen seeds;
- the shares in the 3D planet viewer, beside its climates';
- in Play in 3D's "On the planet": a list of the biomes this world has, each taking one to its nearest place; in the Biome explorer, "In 3D" opens a
  world and a place for each biome.

Checked: the shares of part 01 found again; every biome of the list reached by a click, or said absent from that world.

## Phase 1: every world its own

Builds:
- the table (`biomeKit.ts`) with today's ten rows moved in unchanged, everything that names a cover reading it (part 02); one rule on foot, at the
  gate, on the viewer's map and from space;
- the kits: no ice or snow without water; no plant, grass or tree where none can live (B1), soil and rock in their weathering's colour (the rules'
  section 7, with oxygen's); a Mars's poles; the alien families' grounds and pigments in their niches (B2), without Earth's trees or flowers;
- sound and steps by the same table: no rustling leaves where there are none.

Checked: on an Earth-like world the same picture as before, pixel for pixel but from space; before and after, on foot, 1 km up and from space, the
same colours at each: worlds 161 (a Mars), 126 (airless), 13 (rock, no water), 107 (a Titan), 33 (lava, no oxygen), 17 (crystal), and one of each alien
family (8 fungal, 118 frond, 16 lantern, 114 floaters, 30 spires); over 360 worlds, no plant on a world without life, no snow on one without water.

Touches `glTrial.ts`, `turf.ts` and the land's own grass colours: after the grass's rework has landed.

## Phase 2: the climate's own biomes

Builds:
- part 02's rows of the climate, on the processor and the card alike: mediterranean, thorn scrub, sand sea, stony and cold desert, shrub steppe,
  polar desert, heath, temperate rainforest, alpine meadow, monsoon and cloud forest; the beach;
- each in its four seasons; the moss; where sand gathers (salt 2094); patches where fire or wind decides and not the climate (salt 2091);
- today's plants on them: a row whose own trees are missing keeps few or none till phase 5, never a wrong one more;
- the grass's two covers at 5 bits each (part 02).

Checked: shares on 30 Earth-like worlds against Earth's, within half to twice; the covers the same on both sides at the shots' places; each new
biome shot in its four seasons, on foot and from 1 km; its borders with its neighbours against the "never" list (docs/land-up-close-plan/01); the
card's time before and after, in one short run. Over its share: each piece told which rows it can have (part 02).

## Phase 3: water and salt that stay

The terrain plan's phase 9, "water at one's feet", for what the map already has.

Builds:
- the land's maker reading the tiles' water: lakes flat at their level over their beds, rivers wide enough for the map, their gravel, the salt of
  closed basins and its wet season; the sea's water drawn on them; ice on them in winter;
- the shore where one wades in, as at the sea's; steps in the water and on the crust; the crust's and the ice's textures.

Checked: world 3000's salt lake from 600 km to a man's height, no disc round the player at any; its shoreline the same from each; the heights the
same on both sides; nothing moved outside the lakes; the pieces' time to make.

Left to the land up close's phase 7: the streams under a kilometre or so. Rivers seen near are then few, and wide.

## Phase 4: wet ground

Builds: how wet each place is, in the tiles and at each vertex; marsh by its zones, swamp, the two bogs, mangrove, salt marsh; ribbons and oases;
sand where dry rivers left it; mud laid; reeds and cattails as the grass is drawn.

Checked: the zones in order out of the water; a ribbon as wide as its valley's floor; wetlands a few % of the land (Earth 8 %); bogs only where part
04 says; the same on both sides; half a millisecond more a tile at most.

## Phase 5: plants of their own, and the trees' year

In four batches, each shown on the 3D models page before it stands anywhere (B5):
- **the trees' year**, on the trees there are: leaves in the season's colour with the paint under them, bare branches in winter. First tried with
  the same pictures, their leaves thinned by the season, so that nothing more is kept in memory;
- **5a, dry and warm**: acacia, baobab, olive, stone pine, cypress; cacti, thorn and grey shrubs, heather, termite mounds;
- **5b, the tropics and the shore**: tall buttressed trees, palms, mangrove, tree fern, bamboo, big leaves, dune grass, driftwood;
- **5c, cold and wet**: larch, pine, willow, poplar, swamp cypress; dwarf shrubs, cotton grass, lilies, cushion plants.

Checked: every cover with trees of its own; four species in memory at most as one flies across a world; no tree seen swapping; the frame's time.

## Phase 6: fire

Builds: each volcano's flows, with their dates, as ground; ash; plants coming back on them; lava that glows, lighting what is round it; hot springs, their
terraces, rings, steam and geysers.

Checked: only round volcanoes that are there; old flows green in the wet tropics and black in deserts; no light without its source; no flicker.

## Phase 7: alien life

Builds: the five families' plants in 3D, from the 2D game's own shapes; their glow at night, which lights the ground by them; their year; their sound, by
the place as everything else.

Checked: each family on three worlds, day and night, in its seasons; no plant of Earth's beside them.

## Phase 8: the strange worlds

Builds: crystal lands (B6), their shards and glass; Titan's organic sand, ice pebbles and methane lakes; Io's sulphur; the hot worlds' lava plains.

Checked: one world of each, on foot and from space.

## Every phase also

Its CPU and GPU rules compared; its own tests only (the full check before a push); docs/LAYOUT.md's lines; docs/GROUNDS.md when a ground is new; the
"?" texts that speak of biomes; the journal. A new tool goes in the hub.
