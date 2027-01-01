# 1. What we have

Part of [the coasts' plan](../36-coasts.md), **a proposal, nothing built**. Read in the code and our docs on 2027-01-01 (rust-conversion at c84f1b633); paths are from `rust/`. Marks: [part 12](12-choices-risks-sources.md#marks). What it comes to when measured: [part 2](02-ours-measured.md).

## Three sizes, three places in the code

| Size | What is made | Where |
|---|---|---|
| **The map** (cells of some 100 km, the finest some 460 m) | Where the sea is, by the plates; shelves built by mud, a brink, reefs in warm living seas, low plains behind coasts that filled; raised beaches where ice pressed the land down; old shorelines round dried seas | `world/src/map/coasts.rs`, `sea.rs`, `stands.rs`, `marks.rs`; [terrain 2.14](../../terrain/2.14-coasts.md) |
| | River mouths by what wins there: the river (fingers), the waves (an arc), the tides (a funnel with islands), or drowned (an estuary); valleys cut down to the ice ages' low sea, 300 m deeper where ice cut them (a fjord), drowned since unless filled | `world/src/map/shapes.rs` `mouth`, `valleys.rs` `FJORD` |
| **The land's points** (2.4 m apart near the eye, twice that at each doubling of the distance) | `shored`: the land's hills fade toward the sea's level, a twenty-fifth left "for coves and skerries"; a beach 0.8 m high | `world/rules/made/relief.wgsl` |
| | **The sand shore, built on 2026-12-31 and 2027-01-01**: which shores are sand, in stretches of some km, none where the coast is steep (about half of all coasts); a flat top 2.1 m over the sea, 70 to 190 m deep, a dune with gaps, the face by the grain, the bed going down 1 in 46 to 1 in 7 | `world/rules/shores.wgsl`; [the shore](../20-the-ground/32-shore.md) |
| | Reefs, banks, tidal flats in the shallows (no flat where there is sand) | `world/rules/shallows.wgsl` |
| | **Walls of rock, on canyons only**: beds 96 m thick, a broken lip, heaps at the foot, walls four points wide at the least so that none has teeth | `world/rules/canyons.wgsl`; [the ground's part 41](../20-the-ground/41-cliffs.md) |
| **The pixel** | The sand's wet band, weed line, shells, paler and darker stretches, dune grass | `world/rules/shoresSeen.wgsl` |
| | A wall's blocks, beds and ledges, each stone its own cut and colour (granite slabs, basalt columns, slate sheets, sandstone and limestone beds); fallen boulders as solids the pixel's way meets | `world/rules/rockWalls.wgsl` |

## What stands or is hollow

| | | Where |
|---|---|---|
| **Rocks** | Each world's stones by its rock, as forms of 3,400 triangles at the most with their own light: boulders, towers (4 to 40 m), blades, outcrops, **arches (8 to 34 m foot to foot) and hollow walls (7 to 26 m)**, walked under and stood on | `forms/src/rocks/` (`arches.rs`, `ways.rs`, `kinds.rs`) |
| **Caves** | Lava tubes and limestone caves: two sheets (floor and roof), walls from a field with beds, cracks and fallen blocks in cells of 0.25 m, the hole in the land where it lies between floor and roof, light, walking, echo. **No sea cave**: a mouth must be 1 m over the sea and in a slope of 15 to 38° | `forms/src/caves/`, `world/src/caves.rs`; [the caves' plan](../27-caves.md) |
| **The water** | Real waves by wind, room, pull and air; the sea moved; water simulated within some 130 m, which breaks and runs up the sand (in since 2027-01-01). The shore's surf (WA7), curling waves (WA13) and tides (WA10, the owner's choice) are to come | [The water's plan](../28-water.md) |

## A world's facts a coast could go by

All worked out already, none read by the shore today but the first two [C]:

- Its climate by place (warm, frozen, dry), its plants, whether it has life (`kit.no_plants`, `no_water`).
- How fast the land climbs at a place, its relief left out (`canyons.wgsl` `canyonClimb_`).
- **Its rock: one bedrock a world**, of six (granite, basalt, sandstone, limestone, slate, quartz), and lava where its volcanoes poured (`rules/src/environment.rs` `rock_of`; `world/src/caves.rs` `lava_ran`). No chalk, no clay.
- **Its tide against the Earth's** (`rules/src/history.rs` `tides_of`), used for craters alone; the water's design has the sea rise and fall by it.
- Its pull, its air's weight, its age, its ice ages, how far its sea fell in them, whether one face is turned to its sun.
- Its plates' edges at each coast, how steeply the sea floor goes down there, how long that coast has been building (`stands.rs` `Shelf`).

## What was said of it this week

- **The owner, 2027-01-01, as Game - Rust conversion tells it**: "Don't bother too muhc with beaches or coastlines, we're looking into redoing it fully". That session stopped there: the sand shore stays as it is in the game; a first salt marsh is built but was never looked at, on its branch `claude/rust-game-marsh`; the rock platform and pools (the shore's step 6) are not begun.
- **The ground's cliffs** were to go to "outer bends, shores and troughs" after the canyons (part 41, C4): left.
- **The shore's own cost is not measured** ([the shore](../20-the-ground/32-shore.md)).

## So, before any measure

What the code says. The measure then showed that the land by the sea is not the same everywhere: [part 2](02-ours-measured.md).

| The owner asked for | We have |
|---|---|
| Different kinds of beach | One: sand of one tone with its dune, on half of coasts. Its slope goes by a grain; nothing else does |
| Sea cliffs, "like Etretat when expected" | **None made as such.** Walls of rock exist for canyons; no rule puts one at the sea. No chalk |
| Beach side caves | None can be: the caves' rule keeps them off the sea and out of walls |
| Coastlines | The map's: plates, shelves, mouths, fjords' depth. Between the map's finest cell and the beach's own width, nothing shapes the line but a twenty-fifth of the hills |
