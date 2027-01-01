# Rivers and lakes, 5: small lakes, volcanoes, craters

Part of [rivers and lakes](../24-rivers-and-lakes.md), after [part 4](04-what-was-built.md). RW7, and what was found and mended on its way. By World - Rivers and lakes.

## RW7, small lakes: craters', valleys', mountains' (2026-12-29)

**What the player sees**: a round lake inside the rim of a wet crater or caldera; tarns in mountains the ice has left, a stream running out; lakes in such valleys, with streams in and out. Every small lake's shore is a curve now, the ones there before too: they were polygons, a corner at each of the map's cells.

- **How**: `tiles/lakes/kinds.rs`: `gather_kinds` (which may stand), `level_of` (how high the water; none where nothing holds one), `spills` (a bowl's lowest way out), `bed_by` (the rivers' beds by them); laid by `tiles/lakes.rs`. How many tarns and valley lakes: `map/shapes.rs` `tarns`. The shore's curve: `made/pieces.wgsl` `lakeShore_`.
- **None** in a volcano that erupts, in a crater a river over 60 m wide runs through or close by, nor where today's glaciers still reach. Old lava may lie into a crater's lake (world 3000, 3.6 S 85.8 W): let be.
- **How many**: on the squares the test reads (worlds 3000, 4, 7, 2500), 16 craters', 14 valleys', 253 tarns, those all on world 7. Of 24 worlds counted on 2026-12-28 with a looser rule, 5 had tarns, 17 a wet crater.
- **What it costs** (world 7, by itself, one core): a finest square in mountains 37.3 ms with them, 33.4 without; by craters 22.9 and 21.3; the third level 75.5 and 61.7, 37.8 and 32.8. Made on the side, nothing added to a frame.
- **What went wrong on the way**: a square told lakes that do not touch it, by land it had no rivers of: two mends and some pictures went to lakes that were never there. A test that counts what is told asks too whether it is laid where it says (`in_its_middle`). Dark pools in the grass by a tarn are a bog's (`wetGround.wgsl` `poolOf`), not the lake's.
- **A great river 210 m over a hill** (ticket 211, 2026-12-29; world 3000, 55.45 S 69.50 W): a district's lake stood at 672 m over a river at 458 and had raised its land and its bed. A place knows its three nearest rivers alone, and streams hid the great one from the few places a lake asks. A lake wider than two of the finest cells now looks for them all over it, a place each three cells (`tiles/lakes.rs` `lowest_in`), and stands no higher than the lowest; none where that leaves too little water, and no crater's where the hidden one is over 60 m wide. The new rain had only moved the streams. Of the 24 craters' lakes of the test 23 are left, of 8 valleys' 7, all 256 tarns; how many of the districts' lie lower was not counted. The river now falls from 459 to 454 m over 16 km; its place is in `no_river_climbs_where_one_did`.
- **What still climbs** (150 places of world 3000, 403 stretches, before the craters' lakes came back): 21 m by 44.311 S 3.001 W, a brook that ends in a flat 40 m over the river beside it, not looked into further; two of 1.1 and 0.6 m, one of 0.6. The 9.7 m the test tells by 50.86 S 83.30 E is none: the walk turned up the other of two that meet.
- **Left of RW7**: ponds behind a moraine (by the near rule, `rules/meres.wgsl`; old river bends are, below), a crater's lake that touches a great one (world 3000, 20 S 83.5 W). The tarns and the valleys' lakes were placed anew on 2026-12-30: [below](#the-lakes-old-ice-left-2026-12-30); the counts above are those of before.

## Rivers on volcanoes (ticket 214, 2026-12-29)

A volcano's sides stood as plumb walls kilometres high on worlds 7 and 114. Its rivers' beds were told by the land without its volcanoes: a river ran at its plain's height under a cone 13 km high, and its valley was cut down through it.

- **How now**: `tiles/cones.rs` `Cones` knows which volcanoes stand by each of the map's cells and how high they lift the land. Beds are told by the land with them (`tiles/beds.rs` `Bare`; their craters filled for the great rivers). A great river is led round one that stands in its way, no further than a river wanders by itself (`Cones::round`), and where it still runs over one its bed goes by the land there, asked every 800 m (`Beds::steps`), not straight over the map's 25 km. Its valley's floor there is no wider than itself (`stepped`): it had the flood plain of a level land.
- **Streams and great rivers** run down a volcano's side in a gully of 60 m at the most (`GULLY`), up to 240 where old ice came down it (`gully_of`): in 60 m today's ice stood out as a slab with walls of its own. **Streams**: none runs across its side (`aslant`), under it (`over`), nor over one too narrow for streams (`narrow`).
- **Counted** by `examples/rivers`, `… cones 40`, the cells beside a river whose land stands over 1,500 m over it: world 7 141,899 before and none now, world 114 6,378 and none, 4 16,452 and none, 1 1,751 and none, 3000 61 and none.
- **What it costs** (timed alone, no window, each twice alike; the same build with its rivers told by the land without volcanoes, and with them): world 7 opens in 0.30 s for 0.27, 3000 in 0.36 for 0.34. A square of land by a volcano, one core: the third level 56.7 ms for 54.6 and 43.6 for 38.3, the finest 31.2 for 31.0 and 19.1 for 16.5; by great craters more, the third 30.5 for 19.4 and 36.3 for 26.7, the finest 20.9 for 14.0 and 24.8 for 18.5. Made on the side, nothing added to a frame.
- **Left**: land over 700 m above a river at 1.9 % of the cells by one on world 7's volcanoes, 1.0 % on world 4's, the worst 1,431 m (world 7, 39.031 N 114.184 E): not looked at.
- **What was wrongly thought**: that craters laid 77,559 cells of world 7 far under their river: `rules/tile.wgsl` `bareAt` had raised a sea floor to the sea's top before the volcano was added, so a volcano that stands in the sea had its rivers 2,900 m too high. That a river of world 114 ran slantwise: it ran over the top of a small steep one. That a place each 4 km was enough for a great river's bed: a shore between two of them was missed, and the river stood 200 m over its lake and drew the shore up with it (world 4, 29.287 N 76.820 E).

## Small lakes in the air (ticket 223, 2026-12-29)

On world 14 round lakes stood up to 107 m over the land beside them (16.458 S 141.450 E), a cylinder with teeth. The near land's smallest lakes take their height at their middle, where no river was known, and a stream's valley was then cut down through them.

- **How now**: such a lake asks for the river nearest its middle, read with its bends as the land reads it (`rules/meres.wgsl` `mereRiver_`), and stands as that river leaves the land. Its shore draws back where the river would pull it down, till none of it is left (`MERE_CLEAR_`).
- **Counted** at the six places of `tests/meres.rs` `none_of_its_smallest_lakes_stands_in_the_air`: points in such lakes 1,477 before and 1,032 now; over 3 m in the air at five of the six before (the worst 82 m), at none now (1.5 m). World 3000's, which no stream reaches, are as they were. Looked at on world 14, from near and from 60 km.
- **What it costs**: one reading of the map more for a point by such a lake, as its land is made (`mereAt`, by `landAt` alone): nothing in a frame; how much longer that land takes was not timed.

## Rivers by great craters (2026-12-29)

Rivers climbed by what fell from the sky, on all six worlds walked: their beds were told by the land without those craters (`Bare`), so a river ran level at its plain's height over a bowl up to 1 km deep, and its water went down to the floor and up again. In the game: rivers on flat-topped banks hundreds of metres high, and pits with a sharp edge.

- **How now**: a great crater that one of its map's rivers runs through is only as deep as that river leaves it (`tiles/bowls.rs` `Bowls::filled`), as a river fills with what it carries what it runs into; one that none runs through keeps all its depth. Its ring of hills is as it was, though none is seen from the air round a filled one (worlds 114 and 3000, looked at by day). Of 47 on world 3000, 16 are as deep as made, 23 over half as deep, two under a tenth; of 100 on world 114, 16, 23 and one. All that reads a crater reads it so filled (`lists.rs`, `Cutter::bare`, the Planet Viewer's `fiery.rs`).
- **A choice, easily undone**: a great lake in each would be the other way; filling was taken as the simpler. For lakes, `Bowls::filled` is let be and `lakes.rs` told of them.
- **A volcano's crater**: over 12 km half wide (`GREAT`) it is one of these; a smaller one that a map's river runs through holds a lake, even in a dry land (`lakes/kinds.rs` `level_of`): one more on seven worlds (world 7, 38.067 N 132.426 E).
- **Counted**, by a walk written for it and not kept (`tests/rivers.rs` `no_river_climbs_by_a_great_crater` keeps a part of it), stretches that climb by over half a metre and the worst, before and now:

| World | Before | Worst, m | Now | Worst, m |
|---|---|---|---|---|
| 3000 | 12 of 87 | 928 | 0 of 99 | none |
| 7 | 4 of 75 | 107 | 0 of 62 | none |
| 2500 | 20 of 238 | 887 | 8 of 267 | 27 |
| 14 | 11 of 70 | 305 | 1 of 114 | 1 |
| 1 | 15 of 272 | 262 | 8 of 297 | 10 |
| 114 | 17 of 142 | 965 | 9 of 157 | 2 |

- **What it costs** (timed alone, no window, each twice alike, the same build with none of it and with it): world 7 opens in 0.37 s for 0.33, 3000 in 0.44 for 0.39; a square of land is made as fast; nothing in a frame.
- **On a world without water none is filled** (mended 2026-12-30): where water would run is told there too, and 209 of the 259 craters of a small moon came out too shallow, its near land up to 1,833 m off its shape. `tests/rock.rs` told it; it had not been run for this piece.
- **What went wrong on the way**: filled at first in four rounds, a crater in a low plain was left up to 370 m too deep: land under the sea is told as the sea's top (`bareAt`), so a pit looked as shallow as its plain is high. And rivers side by side were held to one another twice, each time lower. Some 500 beds a world came down, up to 750 m, and a bank by a river 45 m lower stood 20 m in 12 (world 3000, 25.140 S 162.213 W), which `no_valley_ends_in_a_wall` caught. Now each crater's depth is tried at a tenth first. That bank is 17.6 m in 12 now, 13.5 with no crater told: the beds are settled once more than before, and steep pieces at a coast, whose lines `settle` had left over their land, come down further (415 beds of 120,896 on world 3000).
- **Left**: the 27 m of world 2500 (63.992 S 160.699 W, a river 330 m wide, a kilometre from its end). It is no crater's: the land as the beds read it stands 380 m over the river's line there, and what is laid lies up to 45 m under that line, so something cut after the valleys lowers it (`rules/tile.wgsl`, after `carvedAt`); not found yet. The brooks, 6 m on world 114 and 10 on world 1: their land is asked at four places alone (`twigs.rs` `ASKED`), and dips under their line between two; looked at on world 114's only.

## Old river bends (2026-12-30)

Where a slow river cut through the neck of a bend and left it: a pool in a horseshoe beside it, open towards it.

- **How now**: `rules/oldBends.wgsl`, small lakes of a lattice of their own that `rules/meres.wgsl` `mereAt` lays where there is no other. As wide as their river, turned on 3.2 to 5.2 of its half widths, on its flood plain alone (12 to 16 half widths off its bank at most, on land up to 4.5 to 7.5 m over it), level with it, 0.3 m under its line. Low, wet ground inside; one in three silted up, a wet floor with no water. None by a river under 16 m wide, by one of many threads, where two meet, on steep or frozen land, nor on a world without small lakes.
- **Counted** from above, 160 squares of land of some 100 km on each of worlds 3000, 1, 14 and 7: 23 squares have one or a piece of one, nine of them a good horseshoe. More of them need the wide flood plains of [the river flats](../20-the-ground/35-river-flats.md).
- **Tested** (`tests/rivers.rs` `an_old_bend_lies_level_with_its_river`), at five places: level to 0.08 m, 0.2 to 0.4 m under their river, no closed ring, the land by them no steeper than the same land without them. Looked at in the game at the same five. World 7's (10.0676 S 81.3221 E) is a scrap some 100 m long.
- **What it costs** (timed alone, no window, each twice alike): a point of land by such a pool is worked out in 16.7 millionths of a second for 14.1 on world 1, 19.8 for 17.8 on world 7; by a river with none 20.4 for 19.2; by world 3000's gate the same. It is spent as land is made, nothing in a frame.
- **What went wrong on the way**: the map tells the sea's level some 200 km inland, over dry land, and half the river country was taken for water. A step of up to 3.6 m stood round world 3000's: not its bank, but the ground's small bumps, calmed by the water and given back over 9 m; now over 60 (`mereShore`). Pools told which of two stays by the river's width where one stood, and were cut along lines; now by their lattice alone.
- **Left**: frozen plains' small lakes (`thaw.wgsl`) still keep off coasts by that same inland sea level. The pools are turquoise beside a dark blue river: the game's own rule for shallow water, let be.

## The lakes old ice left (2026-12-30)

Tarns and valleys' lakes stood where an ice sheet had lain at the sea's level: seven of nine worlds had none. Now they stand by the glaciers of the ice age themselves, whose snow line and tongues' ends Better land's valleys keep (`map/ice.rs` `line_of`, in `plan.valleys.ice`).

- **How now**: which mountains may have any, by whether they stood over that snow line (`map/shapes.rs` `tarns`). How high each may stand (`lakes/kinds.rs` `band_of`): a tarn where a glacier began, from 700 m under the snow line up (`HOLLOWS`); a valley's where one ended, from 60 m under the end of its tongue to 650 m over it (`DAMS`), behind the rock it had pushed; neither as high as today's tongues still come. A world with no ice age has none (4, 1 and 66 of the nine).
- **Counted** by where the old ice lay, some 300 squares a world:

| World | Valleys' lakes | Tarns |
|---|---|---|
| 3000 | 4 | 53 |
| 7 | 2 | 48 (235 before, most of them too high) |
| 2500 | 3 | 39 |
| 8 | 4 | 83 |
| 9 | 5 | 30 |
| 14 | 1 | 0, not looked into: it is still cold |

- **Tested** (`tests/small_lakes.rs`, five worlds): none where no glacier began or ended, no water over what is beside it, none dry in its middle, the same from the square beside. **Looked at** from the air on worlds 3000, 8 and 2500: in their valleys or under walls of rock, a stream in and out.
- **What it costs** (timed alone, no window, each twice alike, one core, squares by glaciers' valleys): with the rule as first built, world 3000's third level 126 ms a square for 114 and its finest 49 for 49; world 8's 471 for 308 and 148 for 110. The two worlds open as fast. Then those that cannot stand were left out sooner (below); how much of it that wins back is still to be timed. Made on the side, nothing added to a frame.
- **What went wrong on the way**: a lake to be is given room before it is known whether one can stand there, and the streams all round it are worked out: on world 8 squares by glaciers' valleys took half as long again for lakes that never came. One whose land lies too low for it, or whose cell's river runs too high, is now left out before (`gather_kinds`): the same lakes to the last one.
- **The gates to test on** (`world/src/tried/gates.tsv`): none is listed for Mediterranean ground any more. World 100129's now stands on ice, and none of the first 900 seeds searched from 100000, of the five kinds of world likeliest to have it, stands on that ground.
- **Left**: new small ponds behind ridges of rubble, in the near land (`rules/meres.wgsl`). It knows today's glaciers alone (`rules/glaciers.wgsl` `glacierAlong`): it needs how much colder the ice age was as a number of the world, and small lakes let into mountains (`MERE_MOUNTAINS_`).
