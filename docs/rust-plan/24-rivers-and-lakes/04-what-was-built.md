# Rivers and lakes, 4: what was built

Part of [rivers and lakes](../24-rivers-and-lakes.md). What each step came to, where it went another way than [part 3](03-what-to-do.md), its figures, and what the next step needs. By World - Rivers and lakes.

## RW1, the water on its own line (2026-12-26)

**The water's top is its river's bed as told, its bank over it.** All that is laid on the land gives way to that line (`rules/lined.wgsl`, called by `landAt`, `overAt`, `mereAt`, `glacierTrough`). What each part does: [relief](../../../rust/docs/systems/relief.md).

It went ten ways beside the plan's three rules:

1. **The rolling land by a river is let be by how high the place stands over its stream** (`streamed`), not by its height less the river's own (rule 3 as written). Such a valley needed the rolling land at the river's nearest point: four noises more a point. The height over the stream is told by the tile already, near and far alike, and gives the same valley.
2. **The beds were told wrong too**, which no walk had shown before the water kept to them. A map's river has a height a cell, 104 km wide, mixed evenly: where a range or a coast ends within a cell, its line hung hundreds of metres over the land (4 % of the cells it crosses on world 3000 by over 100 m). The rule's fill cannot mend that: filled, it made plateaus at the mountains' feet and land in the sea; not filled, dikes. So the beds come down at their source, to the land the tiles' own rule has there (`tiles/beds.rs`, `tile.wgsl` `bareAt`), falling all the way. Once a world.
3. **A stream's bed likewise**, by four places along it; one whose land lies far under what it would run into has no water.
4. **Streams crossed over one another**: two of cells side by side know nothing of each other. The higher one now runs into the lower (`twigs/beside.rs`), and begins again beyond.
5. **A small lake dammed the river by it**: a district's lake (`tiles/lakes.rs`) stands a quarter up its own ground, whatever runs through it, and lifted a river's bed to its bank, in a gorge by 195 m. Its water now stands no higher than the river runs there (`lines_by`).
6. **Two streams near each other could have the same number**, a hash's, and each was told the other's bed. The number now says where its cell lies (`Spot::number`).
7. **A river's line between its tile's cells is a curve**, and by a tile's edge it was gone on past where it holds: it dipped, and rose a metre again. There it now goes straight on (`threeCells_`).
8. **A stream could be longer than its cells tell of**: a square's cell knows the streams of the cells round it, and one that ran further ended in nothing, in a gorge of its own. Each now goes by its neighbours to a river its own cell tells of (`Children::shortened`, `Spot::tells`).
9. **A stream hung over another's deep valley**, not crossing it: 1 stream in 26 by over 3 m, a few by hundreds. It now runs to that valley's brink, down its side in a gully, over its floor and into that river, as a hanging valley does (`beside.rs` `hung_over`), and begins again beyond.
10. **Past its mouth a river's line ran straight on**, for the river it joins to be reached as that one wanders: where that one bent away, a dead arm was left, up to a kilometre long, its end a metre higher than its mouth. It is now as high as the river it joins, and gone where that one turns away (`tileRivers.wgsl` `pastIt_`).

The short steep climbs (part 2, "cause not found") were 2, 4 and 6, and brooks that ran before their line was held (`HELD_`, `SHOWN_`: the valley opens first, then the water shows).

| Walked (`examples/rivers`, 60 places a world, over 100 m up) | Rivers | Fall | Climb | Uphill | Stretches that come back up by over 0.5 m | The worst |
|---|---|---|---|---|---|---|
| World 3000 before | 2,366 km | 8,952 m | **2,902 m** | 18.1 % | 91 of 98 | 164.6 m |
| World 3000 now | 2,825 km | 13,975 m | **1 m** | 0.0 % | 1 of 136 | 0.6 m |
| World 66 before | 2,400 km | 6,813 m | **1,949 m** | 15.4 % | 74 of 80 | 132.6 m |
| World 66 now | 2,237 km | 3,378 m | **0 m** | 0.0 % | **0 of 79** | 0.2 m |

(The one of 0.6 m is the walk's: at a confluence it turned from one river up into the other.)

**How far the tiles' own land lies under a river's line**, where one crosses it: on world 3000 by over 0.5 m in 1.1 % of the cells, 3 m in 0.5 %, 10 m in 0.3 %, 30 m in 0.2 %; on world 66 in 0.2, 0.1, 0.1 and 0.0 %. So the tile's rule need not fill as it cuts; the near land lays up what is left (`laidUp_`). In the hollows of lakes with no way out it was 85 % of the cells, half of them by over 10 m: mended by RW2.

**Dikes**: fewer than before by the water, more a kilometre off, where a greater river's valley lies by. The land's lower side lies under the water by over 5 m, 300 m off its banks, in 1.7 % of the places on world 3000 (3.0 % before) and in 0.7 % on world 66 (1.0 %); 1,000 m off in 7.6 % (5.5 %) and 8.2 % (3.4 %).

**The land is as hilly as it was**, though one place is flatter now and another steeper: how far its heights lie off their mean (rms), within 1, 4 and 15 km of places spread over the land, was 28, 59 and 91 m on world 3000 and is 29, 59 and 84 m; on world 66 29, 69 and 106 m, now 31, 66 and 103 m (314 and 142 places).

**What it costs** (timing turns, 2026-12-26, RTX 4060 Ti, 2560 × 1440, world 3000). The rules themselves nothing: the same land drawn with and without them at five places, 0.03 ms apart at the most (`--tries`). What stands in view changed with the land: over eleven river places seen from 150 m up, the land takes the card 10.3 ms on average for 9.3 before, none over 14.5; two of them 3 to 4 ms more, trees and ground where a bare wall filled the view. Flying low (120 m up, 60 m/s): 17.9 to 18.1 ms a beat along one river for 17.8 to 18.3, 14.9 to 15.7 along another for 10.4, the same trees. A square is made as fast as before (its lists 0.4 to 1.6 ms, its rule 3.1 to 5.2); a world is ready to stand on half a second later (1.3 s for 0.8), each river's bed asked of its land.

**The streams' own test** (`beside.rs` `no_stream_goes_over_another`, 268 cells of world 3000's map, 27,609 streams' ends): 123 end in none, 24 where none is told; 137 hang over another's valley by over 3 m (988 before the ninth), 36 by over 10 m.

**For RW2**: nothing of the above. **For RW3** (its fall, its speed): a river's bed is now straight between its piece's ends as `Chord` has them (`bed_a`, `bed_b`), four pieces a map's cell; a piece's fall over its length is its slope, no more to be worked out from the land. **For RW5**: the beds that come down by hundreds of metres within a cell are where falls and rapids belong: `Beds::new` knows each one (what it took off).

## RW2, no river up a dry hollow (2026-12-26)

**What was wrong**: a hollow is flooded to its rim first, and each place's water sent that way. Where the air takes more than comes in, the lake shrinks and has no way out, but its dry land kept its ways: up to the rim, as wide a river as all that came in, on beds level with the lake.

**Now** the hollow's dry land is drained again once its lake has shrunk (`map/water.rs` `turns`): from the lake's shore outward, each place to the lowest beside it nearer the lake; what flows and what is carried is added again on the way down, and ends in the lake. A lesser hollow on the way is filled level with its way out, as rivers do. These rivers have beds of their own (`map/valleys.rs` `cut`), no more level with the lake.

**Each river runs on to its water.** It ended where it left its last cell of the map, halfway to the lake's: some 50 km short of a lake that had shrunk; seen from orbit, in a pool in its own valley, dry land between it and the lake. On world 3000 300 of 338 rivers into lakes with no way out ended on dry land, and 74 of 84 into the others. Now it goes on to the middle of the lake's cell, under its water, as a river already did past its mouth into the sea (`tiles/chords.rs` `Cutter::chords`, its beds `tiles/beds.rs`): down with the land, at the lake's level where the lake begins; of a lake gone dry, to its lowest ground.

**No stream left over its ground there.** Three things lowered the land once its streams were laid, and cut it from under them: the old shorelines' steps, up to 60 m high, a megaflood's channels, and the lake's own hollow. Each now fades out towards the bed of the stream whose valley a place is in (`rules/tile.wgsl` `letCut_`, `filledAt`, `markedAt`): the steps stay on the slopes. Where the stream is down at its lake's level its banks go under with the rest: it ran on for kilometres through the shallows on a spit of its own. In these hollows the tiles' land lies under a river's line by over 0.5 m in 1.2 % of the cells for 82 % before, by over 10 m in none for 77 %. Lakes to look at: `rivers <threads> <world> lakes` (`world/examples/rivers`) lists them.

Held by `tests/closed_lakes.rs` over six worlds: 400 such lakes, 7,514 places of dry land in their hollows, 1,886 of them filled; no river goes over a rim, none ends on dry land, no bed lies under the next one down. On the map as it was it failed at the first lake asked: a river from 819 m up to 840.

`tests/rivers.rs` `every_river_reaches_its_lake` holds that all 732 of world 3000's rivers that end in a lake go on to its middle, at its level, never climbing nor stopping on the way; `no_stream_is_left_over_its_ground`, that round 24 of them in hollows with no way out hardly a stream lies over 3 m above its ground, and that the land there is a number everywhere (a cut of nothing beside a stream's very bed made none, a dark square some 5 km wide in a river, till it was seen from above).

**For RW6** (lakes' shores): every river now reaches its lake's shore, wherever that is laid: a mouth belongs where its line first meets the level. The river out of a lake still begins half a map's cell from it.

## RW3, a river tells how it runs (2026-12-26)

Nothing is seen of it yet, and no land moved. For any place, `Ground::runs` (`worlds/ground.rs`) answers with the river nearest it (`Runs`): how far off its middle, which side of it, how deep, its fall, its speed, how far its water has still to go, how tight its bend is and which bank is the inside.

- **How far along** is told as how far is left to go, to the sea or to the middle of a lake with no way out, through the lakes on the way: so it is one number from a stream into its river and on, with no jump where they meet. The map's rivers' once a world (`tiles/beds.rs` `to_go`), a stream's from the nearest place on the one it joins (`tiles/twigs.rs` `lay`), kept in each piece (`Chord::far`). Where a lower stream cuts one in two, the upper part may jump by some hundred metres.
- **Its fall** is its piece's, end to end. Kept with the distance, a number a river, in a new kind of the map's squares (`TileNumbers::runs`, `tileRivers.wgsl` `runsKept`): no room was left in the others. Some 9 MB more on the card for 128 squares, which nothing reads there yet.
- **Its speed** is Manning's (part 3), its bed rougher the steeper it is, never faster than its own waves (`rules/runs.wgsl` `speedOf_`). Held up level by a lake or the sea it still moves on, as down a centimetre a kilometre.
- **Its bend** is read off the river as it is drawn, at seven places as far apart as it is wide (12 to 260 m).
- **Another way than part 3**: it is asked apart, not kept in `Here`, which is read far more often than anything needs a river's run.

| Walked, 60 places a world | World 3000 | World 66 |
|---|---|---|
| Rivers | 2,582 km | 2,298 km |
| Nearer their end by | 2,458 km (the line on the map is shorter than its bends) | 2,276 km |
| Farther again on the way down, at the most | 15 m | 5 m |
| Fall walked, fall told | 7,068 m, 7,076 m | 3,381 m, 3,439 m |
| Speed, falling under 0.3 m a km | 0.36 m/s | 0.31 m/s |
| 0.3 to 1 | 0.81 | 0.66 |
| 1 to 3 | 1.19 | 0.97 |
| 3 to 10 | 1.47 | 1.41 |
| 10 to 30 | 2.13 | 2.24 |
| Inside of the bend told right, 3 to 6 widths round; 6 to 12; 12 to 30 | 99 %; 97 %; 90 % | 98 %; 95 %; 87 % |

Bends are told some 1.4 times as tight as walked over six widths, half of them between 1 and 1.9: enough for which bank and how strongly, not for a radius. Where it is told wrong is mostly where one bend turns over into the next. Held by `a_river_tells_how_it_runs` (`tests/rivers.rs`).

**For RW4**: the card has `runs` in the squares' seventh kind but the near land reads no square: a piece's points keep their rivers in three numbers (`made/rivers.wgsl` `riversKept`, read by `riversAt` in `made/inputs.wgsl`), full. The near passes that draw water are `pass_near`, `near_packed`, `near_kept` and `pass_colour` (`waterOver`, then `seaWaved`, whose waves go by `wavesAt` in `sea.wgsl` and know no river: that is where a river's own ripples go, by its distance and its place across). The slower water by the banks is `speedOf_` with the depth there.
**For RW5**: the fall kept goes up to some 1 m/m; `Runs::fall` tells where a rapid belongs. **For [river flats](../20-the-ground/35-river-flats.md)**: `Runs::inside`, as many widths as the bend's radius has, over 0 on the inside.

## RW4, the water runs (2026-12-26 and 27)

Taken here as the plan's page counts it, on the owner's word that evening; the water's remaking has no page yet. No land moved. How it is made: [the sea as it is seen](../../../rust/docs/systems/the-sea-seen.md), "A river runs".

- **Its ripples, its streaks of foam and its shine slide downstream**, fastest in the middle, slack by the banks; a lake lies still, and one turns into the other at its mouth. Lanes of rough and smooth water some 4 m wide lie along it.
- **White water** comes where it runs nearly as fast as its own waves could: a hundredth of it at half that, a third as it breaks, soft at its edges, torn into streaks along the stream.
- **Another way than part 3**: carried along for 2.5 s and begun again, by its speed, not by its distance along and across: a river's distance runs up to thousands of km, too large for a card's numbers, and two rivers that meet have two.
- **What went wrong first**, not to be done again: `near_kept` draws the near land in the game (the kinds of tile 4 to 12 in `programs.txt`), not `pass_colour` alone; the way taken from how the distance changes in a cell cut the ripples along straight lines.
- **Its price**: 0.2 to 0.5 ms a frame at 2560 × 1440 with a river filling the lower half of the view, on the owner's card (RTX 4060 Ti; 2026-12-27, timed alone); its first form was 1.6 to 2.6 ms. What was dear: the foam's noise (each `groupsAt` some 0.15 ms; `flowField_` is a quarter of it), two waves a size in place of one, and each pixel's way worked out where no river lay. Each part's price is found by versions of the shaders timed in one run (`rust/tools/today/tries.mjs`, `--tries=`).
- **Its test**: `desk/tests/sea.rs` `a_brook_s_water_runs_downstream`: of two pictures an eighth of a second apart, the later is the earlier moved downstream. Its brook and the river of the two tests beside it move with the land: found anew by `world/examples/rivers` and `waters.rs`.

**For RW5**: how swift a pixel's river is comes out of `flowSwift_` (`world/rules/flow.wgsl`), its white water out of `flowSeen_`; how fast each river runs at a piece's points is kept by `lastRuns_` (`made/pieces.wgsl`), told by `runsBy_` for the map's rivers and by its bed's fall for a stream. A step in the bed must be cut in the bed's own height (`tiles/twigs/` and `rules/made/rivers.wgsl` `waterOn`), then told to `runs`. Taken up with it: a stream seen from 1500 m that passes straight over another's valley, world 3000, 42.31984 N 136.99035 E (merging, 2026-12-27; `twigs/beside.rs`, one of the 137 left by RW1).

## RW5, rapids and falls (2026-12-27)

How it is made: `world/rules/steps.wgsl` `stepped_`, called by `landAt` (`made/pieces.wgsl`) once its rivers' lines are laid (`linedWater`).

- **A river's line is gathered into steps by its own height alone**: at so many metres over the sea, a lip. So its water never climbs, two rivers that meet have the same steps there, the tiles need not know of them, and the near land, the walker's and the card's are one rule. The water stands at its line or under it, never over: no dike above a fall, a gorge below it.
- **How high, how far apart**: by its fall and its width (part 3's table): fords some 6 widths apart, steps of a brook 2.5, falls where it runs down a wall. Two sizes at a time, of `STEP_LEAST_` times three, so that they are not all alike.
- **A step's face** (`stepFace_`): a brook's a small drop; a wide river's a long white chute, one in five a true fall (the owner's third choice: white water first, true falls at few places); from some 350 m a km all of them falls.
- **Level from bank to bank** (the owner, 2026-12-27, of the first pictures: "water rising on the side"). Two causes. A step's lip was bowed upstream in its middle, so a chute was half a pipe: no lip is any more, and a fall's is broken only where the land's points can tell it. And a river's line is told by the map's cells, straight across the river as the map has it, not as it bends on the land (the map is read aside, the bends aside again, on a cube's face): a lip lay aslant, and the water climbed one bank. Now each place takes the line its river has in its middle, straight across from there, worked out from how both grow over the cells (`fallBy_`, `cellsGrow_`): near steep rivers alone. Of 648 steep ones of world 3000, one in ten leant by over 97 mm a metre: now by over 38.
- **A true fall** comes over its lip level and is steepest at its foot (`stepDrops_`); a chute the other way round, out level into its pool.
- **A tall fall lay there glassy, with no white**: a point tells its pixels of the two rivers nearest it alone, and a young one was put up to 3 km further off than it is, so the fall's own river was told by none. Now it is as near as it is from where its water shows (`waterThere`, `made/inputs.wgsl`).
- **No stream on a wall** (the owner, the same day: "Why does this one looks higher up than the rest of the terrain?"). A river brings the land down to its line from the further off the higher that land stands over it, and a deep one so took the hillside from under a stream on the side of its valley, but for that stream's own bed. Now each holds the land beside it as far as the other would pull it off its line (`lined.wgsl` `broughtTo_`). Of world 3000's mountain streams 3.4 in a hundred stood over 5 m over the land 30 m off, 1.8 over 20 m: now 1.5 and 0.4; the worst of world 66 558 m, now 8.
- **Its look waits for [the water made anew](../28-water.md)** (the owner, 2026-12-27: "check the new water plan to see if it has stuff you could use right now, else you can limit work on water visuals"). Nothing of it can be used yet: it is not begun, and all but its waves waits for a pass of the water's own (WA3), which then calls a river's white water and ripples as they are. So no more is done here to the foam than long threads down a rapid; RW5 to RW9 are the water's heights, its bed and its shores.
- **Its water**: faster down the face, slack in the pool, the pool deeper under the fall (`stepRuns_`, `stepPools_`); its white water follows from its speed (`flow.wgsl`).
- **Where to look**: `world/examples/rivers`, `… 8 3000 steep 40`: how much of the mountains' rivers is as steep as each kind asks, and the widest of each. On world 3000 57 % of them fall by over 15 m a km, 13 % by over 65.
- **Its tests**: `tests/steps.rs` (the rule alone: its water never climbs, its steps are as its fall and its width, eight places answer as one); `tests/rivers.rs` `no_river_climbs` as before (1,272 km walked on world 3000: 3,414 m down, 0.0 up) and `no_stream_stands_on_a_wall`.
- **Its price**, timed alone at 2560 × 1440 on the owner's card, RW4's build against this one (which holds the others' work since too), each view twice: the whole land's frame by a gentle rapid 16.2 ms and 16.4, a great river 12.7 and 13.0, a steep one 15.6 and 15.4, under a fall 11.2 and 11.4. The first start after a change makes its shaders in more time: the longest 26 s for 20, timed once.

**Left**: a few places where two rivers run beside each other at heights far apart (the worst 83 m, world 3000, 2.16030 S 48.11454 E); a brook's lip in triangles from a metre or two off, as wide as the land's points lie apart there. **For the sound**: a river's speed where it falls is in `stepRuns_` (how many times steeper than its line), which `Ground::runs` does not tell yet. **For the water made anew**: a river's water, its bed and its steps are told by `landAt`, near and far alike; its white is `flowSeen_`'s. **For RW6**: a lake's level and its land are one rule in the tiles (`rules/tile.wgsl` `filledAt`), and the river out of it begins half a map's cell off (`tiles/chords.rs` `chords`, `tiles/beds.rs`).

## RW6, a lake's shore (2026-12-27)

A great lake was its map's cells, 26 km wide on world 3000, drawn with soft corners: a box, or a zigzag of them. How it is made now: `world/rules/tile.wgsl` `shoredAt`, by `cube.wgsl` `lakeRound` (how much of a lake is round a place, its level, how deep it is on the whole), on a world's own land alone.

- **Where its water ends**: `SHORE_` of it round a place, moved in and out by bays and capes of four sizes (`baysAt`), and by the land: up its streams' valleys, off its ridges. So a valley that comes down to it is drowned, and a cape's end may be an island. A cell's very middle is always its water: that is where its rivers lead.
- **The land beside it keeps its own height** from a tenth of a cell off its shore; its floor deepens from the shore on. All of it is lowered alike, its streams' beds too, which are laid after it.
- **The river out of it leaves level with it** (`tiles/beds.rs`, `tiles/chords.rs`): its line begins in the lake's middle, under its water, and falls no more than 3 m till it is past the shore. It began half a cell off. Where it runs lower than the lake it runs in a gorge through the rim, the land between over them both.
- **Not done as part 3 has it**: the way out is where the map's water leaves the lake's cell, not the lowest place of its rim as it is drawn. The rim is laid round it instead.
- **No river drawn on under a lake** (`made/rivers.wgsl` `drowned_`): one ran on to the lake's middle, a dark line on its water from high up.
- **What went wrong first**, not to be done again: anything by the nearest stream's height (`v_foot`, `letCut_`) jumps where another stream is the nearest, and cuts the land in squares. The levels hold a square's cells to their parent's mean once the rule is done (`tiles/levels.rs` `hold`): it let a rim down under its water, and laid what a shore left on the few cells beside it. A shore takes none of it now, and it fades towards a lake (`Room::ashore`). A megaflood's channels, cut after the lakes, are kept off them.
- **Its price** (2026-12-27, timed alone, 2560 × 1440, the owner's card, world 3000, each view twice): `drowned_`, the one step a frame has more, none: the same build with and without it, a great river's land 15.4 and 15.5 ms, a steep one's 12.0 and 11.9, a lake from 1,200 m 12.1 and 12.1. Those run at 61 to 63, 81 to 83 and 67 to 69 frames a second. The build before RW6 had 72 to 75, 61 to 63 and 80, but it lacks the others' work since, and other land stands in view: what the shores change there was not told apart.
- **Its tests**: `world/tests/shores.rs`, worlds 3000 and 201: `a_lake_s_shore_is_its_land_s` (water by over a metre over what is beside it: 0.2 % of world 3000's shore, none of world 201's; 0.94 of their cells under water; 14 and 5 times as long a shore as one square lake's), `a_lake_s_river_begins_in_its_water` (16 of 16).

**Left**: Streams that stand over 5 m over the land beside them: 0.7 % of world 3000's mountains' (1,896 places), 1.4 % of world 201's. A crater's lake that touches a great one is cut where they meet (20 S 83.5 W): RW7. A lake 9 m over the sea beside a deep of 1,300 m (world 3000, 7.6 S 4.4 W) ends in a few places at no land; it is not seen from 60 km up nor from 1,200 m. **For RW7**: a great lake keeps small ones off for a tenth of a cell from its shore (`besideOf`, `g_lake.x`). **For RW8** (its water high and low): `shoredAt` has a lake's level and its floor in one place; how far it may rise is its rim's 20 m, less at its river. **For the water made anew**: how deep a lake is on the whole is `lakeRound`'s third number.

## Rivers that still climbed on other worlds (2026-12-27)

Better land walked other worlds than 3000 and found rivers that climbed: world 4 by up to 12.9 m, 14 by 11.9, 66 by 1.6. Three causes, none of them the lakes':

- **By one it runs into** (12.9 and 1.6 m): a river came to the other's line from 220 m off its bed on, whatever that one's width. Beside a steep one it went down and up with it, and by its steps a whole step at once. Now within that one's own width, 10 m at the least, 220 at the most (`world/rules/lined.wgsl` `JOINS_`).
- **By a small lake that stands high over it** (11.9 m): the lake raises the beds of the rivers kept in its cells, and the near land reads a bed over nine cells. A lake now stands no higher than the rivers within 2.2 cells of it, too (`world/src/tiles/lakes.rs` `BY_IT`): some of those beside a river lie lower, or are none.
- **By low land beside it** (8.3 m): its line came down with land that lay 60 m under it and up again after. That rule (`LIFTS_`) is gone; the land is laid up to the line instead. Land over 5 m under a river's water 100 m off its bank, tried on world 4: 7.4 % of places in place of 6.9.

**Checked**: some 60 places walked each on worlds 4, 14, 66 and 3000. World 4's worst is 1.1 m (32.77165 N 32.46290 E, a dip of one pace where a brook crosses another river's bed on its way to its own), 14's 0.6 twice, 66's 0.1, 3000's 0.4. The four places are in `world/tests/rivers.rs` `no_river_climbs_where_one_did`. Looked at in an open copy, before and after.

**Streams on walls, counted over more places** (Better land, 2026-12-27; over 5 m over the land 30 m off): world 3000 1.3 % of 16,300 (the 0.7 % above was a lucky sample of 1,896), 114 1.0, 53 1.5, 1 0.6, 2 0.8, 7 1.1, 11 1.3. **World 14 11.4 %**, over 64 places: a fault of its own, not looked into yet; to be done before RW8.

**Found after, by Better land** from 150 places of world 3000: river 295, below.

## Rivers that were none (2026-12-27)

Two rivers ran into another out of nothing, by 21.536 N 23.825 E on world 4, one of them some 50 m wide. A cell keeps on which side of a river it lies; past a corner sharper than a right angle the nearest of the river is the corner itself, and the line of the piece before it, gone on straight, has a place on another side than the line of the piece after it. Two cells side by side so told have the river between them, for the near land, wherever they lie.

- **Now** each piece of a river tells on which side of it all lies past each of its ends (`tiles/chords.rs` `outer`, `Chord::turns`; told by `tiles/twigs.rs` `lay` and `feed`, where a stream's next piece is known), and `rules/tileRivers.wgsl` `riverKept` goes by it. Only sums made once with a square: nothing in a frame.
- **Checked** on 48 squares of world 4, cells side by side with a river on either hand and none within six tenths of a cell: 212 of 11,838 before, 26 of 11,641 after. The test: `world/tests/rivers.rs` `a_river_told_on_either_hand_lies_between`. Looked at in an open copy, before and after: those two are gone. No kept answer moved.
- **Not to be tried again**: a cell's distance held to how far its neighbours lie, in the near land (`waterThere`): it cut real rivers off. The two pieces of a corner looked for in a cell's lists: far off only one of them is in them.

**The one in the meadow itself** (21.5355 N 23.8245 E) was another thing: a true stream, 31, drawn 200 m past its mouth. A stream goes on straight past its mouth, for the river it runs into to be reached as that one wanders, and ends across it. This one runs into 756 at that sharp corner, from out there: it came to no other bank. Such a one now goes on under that river, on its bed (`Chord::under`, `whole`), and is none within a cell or so (`rules/tileRivers.wgsl` `riverKept`). As long as it was one for 800 m, its own falls stood 2 m off those of the river it lay under.

**River 295** (world 3000, 37.9052 N 34.9722 W; 33 m up) came down between two great rivers, 545 and 899, that run side by side for some 60 km to one mouth, one 90 m over the other 100 m off it: each had its bed by its own land. Now of two that come into one cell of the map the one stands over the other by no more than a twentieth of what lies between them (`tiles/beds.rs` `side_by_side`, `BESIDE`).

- **Checked**: `no_river_climbs_where_one_did`, that place among them: 0.12 m up at the most in 15.7 km; the meadow's 0.00. Seven river tests, `lakes`, `place`; before the last change (how soon the hidden end is none) `edges`, `shores`, `map`, `numbers`, `rules`, `sky_hours`, `steps` too. Again on the land come down to its great rivers (rust-plan/25, ER1): 0.03 m and 0.01, none over 0.04; three of the gates' kept places moved, made again. Looked at in an open copy, before and after, and on that land.
- **Moved with it**: a small lake some 300 m from the meadow is no more; why was not looked into.

**No valley ends in a wall** (ticket 203, 2026-12-28): along some valleys the land stood in square steps up to 224 m high. Three causes, each a place where the land let go of a river at once: its bends were read only where one was met without them (`made/pieces.wgsl` `landAt`: read always now, one more reading of the map for a point with no river near); the land was brought to a line from up to 3 km off, a river being told only some 1.6 km round (`lined.wgsl` `reaches_`); a stream was told by the nine cells round its own, and some end past them (`tiles/lists.rs` `around`). By `world/examples/walls`, 120 places on each of four worlds: world 28 27 walls to 9, 3000 4 to 2, 27 16 to 6, 12 8 as before; those left are gullies of badlands and deserts and a sand sea's edge, 2 to 12 m high. World 27's were another thing, no river's: a frozen plain with summers over 18 °C ended at once along that line (`forms.wgsl` `formsTold_`). The tests: `world/tests/rivers.rs` `no_valley_ends_in_a_wall`, `world/tests/steps.rs` `a_frozen_land_ends_by_degrees`.

**Left**: a brook's first 20 m at its source, 1.2 m up (48.84579 S 35.03757 W, world 3000).

## RW7, small lakes: craters', valleys', mountains' (2026-12-29)

**What the player sees**: a round lake inside the rim of a wet crater or caldera; tarns in mountains the ice has left, a stream running out; lakes in such valleys, with streams in and out. Every small lake's shore is a curve now, the ones there before too: they were polygons, a corner at each of the map's cells.

- **How**: `tiles/lakes/kinds.rs`: `gather_kinds` (which may stand), `level_of` (how high the water; none where nothing holds one), `spills` (a bowl's lowest way out), `bed_by` (the rivers' beds by them); laid by `tiles/lakes.rs`. How many tarns and valley lakes: `map/shapes.rs` `tarns`. The shore's curve: `made/pieces.wgsl` `lakeShore_`.
- **None** in a volcano that erupts, in a crater a river over 60 m wide runs through or close by, nor where today's glaciers still reach. Old lava may lie into a crater's lake (world 3000, 3.6 S 85.8 W): let be.
- **How many**: on the squares the test reads (worlds 3000, 4, 7, 2500), 16 craters', 14 valleys', 253 tarns, those all on world 7. Of 24 worlds counted on 2026-12-28 with a looser rule, 5 had tarns, 17 a wet crater.
- **What it costs** (world 7, by itself, one core): a finest square in mountains 37.3 ms with them, 33.4 without; by craters 22.9 and 21.3; the third level 75.5 and 61.7, 37.8 and 32.8. Made on the side, nothing added to a frame.
- **What went wrong on the way**: a square told lakes that do not touch it, by land it had no rivers of: two mends and some pictures went to lakes that were never there. A test that counts what is told asks too whether it is laid where it says (`in_its_middle`). Dark pools in the grass by a tarn are a bog's (`wetGround.wgsl` `poolOf`), not the lake's.
- **A great river 210 m over a hill** (ticket 211, 2026-12-29; world 3000, 55.45 S 69.50 W): a district's lake stood at 672 m over a river at 458 and had raised its land and its bed. A place knows its three nearest rivers alone, and streams hid the great one from the few places a lake asks. A lake wider than two of the finest cells now looks for them all over it, a place each three cells (`tiles/lakes.rs` `lowest_in`), and stands no higher than the lowest; none where that leaves too little water, and no crater's where the hidden one is over 60 m wide. The new rain had only moved the streams. Of the 24 craters' lakes of the test 23 are left, of 8 valleys' 7, all 256 tarns; how many of the districts' lie lower was not counted. The river now falls from 459 to 454 m over 16 km; its place is in `no_river_climbs_where_one_did`.
- **What still climbs** (150 places of world 3000, 403 stretches, before the craters' lakes came back): 21 m by 44.311 S 3.001 W, a brook that ends in a flat 40 m over the river beside it, not looked into further; two of 1.1 and 0.6 m, one of 0.6. The 9.7 m the test tells by 50.86 S 83.30 E is none: the walk turned up the other of two that meet.
- **Next, found by it and in hand**: rivers climb by the great craters, up to 965 m at once (worlds 3000, 7, 2500, 14, 1, 114, counted 2026-12-29). Their beds were told by a land without its craters, `Bare`: level at the plain's height over a bowl 900 m deep. Being mended: a great crater a map's river runs through is only as deep as that river leaves it, its ring of hills kept (`tiles/bowls.rs`; advised, easily undone: a great lake in each would be the other way); a volcano's smaller one holds a lake (`level_of`).
- **Left of RW7**: ponds behind a moraine, old bends beside a wandering river (both by the near rule, `rules/meres.wgsl`), a crater's lake that touches a great one (world 3000, 20 S 83.5 W). Once Better land's glaciers' valleys (ER4) are in: count the tarns again and place them by where a glacier began and ended.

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
