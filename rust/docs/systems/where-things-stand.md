# Where things stand

## Job

Which cells of the planet's lattice have a tree, a rock, a bush, a tuft or a flower, of what kind, how big and how old, and where its foot is.
**Not its job**: what they look like; drawing them; which the gate keeps off.

## Owns

- `world/rules/places.wgsl`
- `world/rules/roof.wgsl`
- `world/rules/under.wgsl`
- `world/rules/lies.wgsl`
- `world/rules/boundLists.wgsl`
- `world/rules/placeLists.wgsl`
- `world/rules/fires.wgsl`
- `world/rules/treePlaces.wgsl`
- `world/rules/bamboo.wgsl`
- `world/rules/stonePlaces.wgsl`
- `world/rules/stonesUnder.wgsl`
- `world/rules/clusters.wgsl`
- `world/rules/iceStands.wgsl`
- `world/tests/clusters.rs`
- `world/tests/stones_under.rs`
- `world/rules/bushPlaces.wgsl`
- `world/examples/fields.rs` (where a world's fields are and in flower, as views)
- `world/rules/herbPlaces.wgsl`, `world/rules/fields.wgsl`, `world/rules/fieldsSeen.wgsl` (flower fields; how they are seen from afar)
- `world/rules/thingSizes.wgsl`
- `world/src/patch/trees.rs`
- `world/src/patch/around.rs`
- `world/src/patch/stand.rs`
- `world/src/grown.rs`
- `draw/src/sprouts.rs`, `draw/shaders/pass/sprouts.wgsl` (the same by the card, for the far trees), `desk/tests/common/woods.rs`
- `world/tests/grown.rs`
- `world/tests/places.rs`
- `world/src/woods.rs`
- `world/src/strewn.rs`
- `world/tests/strewn.rs`
- `world/tests/thick.rs`
- `world/tests/after_bushes.rs`
- `world/tests/bamboo_stands.rs`
- `world/tests/woods.rs`
- `world/tests/snow_on_trees.rs`
- `world/src/bend.rs`
- `world/tests/bend.rs`

**Door**: `world::places`, `roof`, `under`, `lies`: their `State`, then `grownCell`, `roofCell`, `underCell`, `liesCell` of (a, b), each leaving four whole numbers in `o`, the last 0 where nothing stands. What they are given: `world::patch::Globe` (a planet with its gate placed) and `patch::trees::give` (a square of it). The trees standing near an eye, read apart: `woods::Woods` (`hold`, `wants`, `put`, `tile`, `standing`, `tiles` (the same by the tile), `kept` (every tile kept, asked for last or not), `lying` (how those of a tile that lie are laid along the land from end to end, its squares read once; none while the land there is not at its finest), `lean_on` (that rule alone, today's `trees/lay.ts` `leanOn`); `lows`: a tile's ground at its lowest in each of its 16 patches, `PATCH`, `PATCHES`, what hides what is behind it; `round`: the tiles within reach of a place, the nearest first; `tile`: one tile's trees, for a thread of its own; `held`: a number that changes as tiles are made); what lies among them, read apart the same way: `strewn::Strewn` (`new` for big things or small ones, `hold`, `wants`, `put`, `away`, `lying`, `tiles` (the same by the tile), `round`, `tile`, `tile_into`, `held`; its tiles' lists have their room from the first, a tile made asks for no memory), `Lying` (`way`, `on` a chart; its kind, its size, its cover, its year's warmth, how snow lies there), `Standing` (`way`, `on` a chart; its turn, its light, a chance of its own, how thick its wood is round it, how full its wood is there), `draw_of`, `AGES`; `trunk_of`: how thick one of the pool's trunk is at its foot (its world's own species' of its kind, else `numbers::kinds::TRUNK` by hand, at its age: today's `footOfTree`), what whoever walks bumps into. All of it at once: `patch::stand::Maker::make`, a tile and what its world is read by (`worlds::Ground::hold_for`, `read`). How each tree bends for good: `bend::bend` (a `Tree` and its neighbours' places on the chart within `NEAR`: a `Bend`, its way on the chart, the tan of its lean, how much its windward side is shorn and its wind's way), `Here` (`of` a world once, `tree` for one `Standing` on a chart, of a `Habit`, `Habit::of` one of the pool; `round`, what is the same for the trees round a place, a `Round`: its sun's side, its wind's way, its map's height; `with`, a tree by it), `bend::tile` (a tile's trees' bends at once, by its middle's `Round`, its neighbours past its edges mirrored over it), `sun_side` and `lee_of` (on its map's frame); `grown::Grown` (a world's, `Placed::grown`: what grows in a square of cells, worked out once for the trees', the things' and the caves' tiles that read it) and `grown::Grower` (a maker's hand on it: `trees`, `make`, `squares`).

Door sum: `6a4176a5`

## In and out

In: a square of 64 cells' numbers (`Frame`: its middle, its map's places, its noises' cells, all told from its middle), the world's (`World_`), the map and its finest squares by place (`Map_` and four lists). Out: per cell its place in it, its foot's height (a float's bits), its size and kind, how its ground lies.

## How it is built

- Trees: each cell says what would grow there (`places`), eight cells more all round. Then no tree stands under one that comes before it (`roof`, three more all round), then the lower storey in its gaps (`under`).
- What would grow in a cell is worked out once, as a cell of its own tile, whoever asks (`grown.rs`, since 2026-12-31): by blocks of 8 by 8 cells, those of the last 192 tiles kept (12 MB), read by the tile, by its neighbours for their rims and by what lies big there. Before, a tile worked out 6,400 cells for its 4,096. Two threads never wait for each other: what another is at is left to the last, then worked out again if it is still not there. **For the far trees the card works it out** (`draw::sprouts`, since 2027-01-01; docs/rust-plan/14-finishing-the-game/far-trees-on-the-card.md): a tile and its rim by the tile's own numbers (`Grower::tell`, `told`), copied back some beats later without any waiting, the rest done by the job as before (`Woods::tile_of`). What it finds is never lent nor kept on the disk: the near trees, which one bumps into, are the processor's.
- Big things: what may lie there (`places`), then clear of the trees and of one another (`lies`). Small ones: `places` alone, on cells four times narrower.
- A tile reads its world's finest squares round it (`Lattice::reads`, `Lattice::finest`): on a small moon, fewer levels, four squares read at most.
- Near an eye (`woods.rs`): the tiles within reach, each made once and kept while the eye is near (its squares those of any tile that read them before, `Mapped::square`: some 33 ms a tile, 2026-12-23, 27 of them the rule of what grows, five times the land's height a cell; `hold` makes them at once, for whoever waits for all of them; as one goes, `wants` names the nearest missing, a thread of the jobs makes it with woods of its own, `tile`, and `put` holds it: a beat makes none itself; asked `UnderTheFeet`, before the far tiles and the land, `Ahead`: asked with them, a near tile waited behind a dozen far ones and was seen coming in whole, the owner, 2026-12-21); each cell that holds a tree read apart: where it is among its face's cells (16 bits each way across its block), its foot (a float's bits, over the gate's ground), its size (7 bits, hundredths), which of the pool (9 bits: its kind times seven and its age), the south's seasons (a bit), its ground's climb along its face's two ways (a byte each), its turn and its light (its own draw). `Standing::on` lays it on a chart and turns its climbs into slopes along the chart's x and z. On the gate's own world those its gate keeps off are left out (its ring, its DHD, where the kawoosh comes out and 2 m more, the jumper parked by it: half a tree's crown over their edges, none of it in front of the gate; its crown as its world's species has it, by its age). Not yet: those across a face's edge. Nothing stands where [the Tel'tak](the-teltak.md) lands by a gate (`TELTAK`).
- How each tree bends for good (`bend.rs`, docs/seeded-trees-plan/10), worked out once as its tile comes, never a frame: toward the open, away from its neighbours within 12 m as one over their distance, by how lopsided they stand and how many (at most 5° a broadleaf, 2° a conifer, 8° a palm or a tree fern); its sun's side, `sin |lat|` of 2° toward the equator (on a world locked to its sun, 4° toward the point under it), as much less as its habit's and none under a closed roof; its place's lasting wind (`lasting`: the one wind, [its page](weather-and-ground.md), its mean over the year, so that a monsoon that turns about bends little), 0.7 of it over land as rough as trees stand on, in the Earth's air (as fast as pushes as hard in its own), up to twice on a ridge over its map's cell, more by its shore, broken by its wood: nothing under 3 m/s, 25° to the lee and its windward side 0.6 shorn at 9 m/s; a palm within 6 m of the sea's level 10° to 30° down its slope, one in four not. Added as the tips' offsets, at most 35°. A cactus and a dead tree stand as they are.
- What lies among them near an eye (`strewn.rs`): the same for the big things (rocks, bushes, stumps, shrubs: tiles of 358 m) and for the small ones (ferns, stones, tufts, flowers: of 90 m, their cells four times narrower): each cell that holds one read apart (its kind and its size, `forms::things`; its cover and its half of the planet; its year's mean warmth and half its swing; how snow lies there; how its ground climbs; how wooded it is), laid on a chart as a tree is; made as the trees' tiles are, `hold` at once, `wants` and `put` round a thread of the jobs (`UnderTheFeet`, as the trees'), so that a beat makes none itself (made in the beat, the two lists' tiles took some 90 ms of each frame flying fast, the owner's, 2026-12-21), and none asked from higher over the ground than they reach (`away`: none listed then, those held kept); on the gate's own world, none in the gate's room (its ring, its DHD, where the kawoosh comes out, the parked jumper: a big one by the room it keeps, a small one by 15 cm).
- The rules are today's shaders, put in our language by `tools/today/places.ts` and `modules.mjs`: their parts are in `world/rules/made/`. Where trees and things stand and what each is (`treePlaces.wgsl`), how big each thing grows (`thingSizes.wgsl`): ours since 2026-12-22, taken whole from the made text to grow each world's own kinds (the plant maker's slice 2, its path B, the owner: "why would we write something only to replace it after?"); today's lines kept as they were, the generator leaving them out of what it makes since. So is the clearing of what lies big (`lies.wgsl`, its pass taken whole, `TAKEN` in `modules.mjs`), for the room each world's own kinds take. A world's low cacti (docs/plant-maker-plan/04-cacti.md), the things' kinds from 43 on, by its block's rows ([a world's numbers](a-worlds-numbers.md)): on a desert (cover 9) a share of its grey shrubs' cells are its big kinds (barrel, cholla, pads), drawn by its cell's own number that `ofCover` reads (`cactusOf`), kept as the grey shrub would be and of the same share of its size, so that no other thing moves; one whose coldest season is colder than it lives through (by the warmth its cell keeps) is the grey shrub again as what lies big is cleared (`cactusWarm`); a share of its tussocks' cells, empty on a world with the cacti, its globes, kept 0.6 but on bare rock, none colder than they live through (`cactusKept`). None where its block has none (today's), nor on a world without life, nor off a desert. The processor reads their sizes and room from the block (`numbers::cacti`). A world's mushrooms (docs/plant-maker-plan/05-mushrooms.md), kinds 17 and 47 to 49, by its block's rows: in a wood each cell where today's one mushroom would stand holds one of its wood's kinds, of the same share of its size (`fungusOf`, `fungusKept`); in moist grass, where today has none, some of the same cells a meadow's kind; and rings, in cells nothing else lies in (`ringed_`, by a pair in `lean.mjs` where a cell is first given up): a square of 64 small cells, some 90 m, has at the most one, 2 to 15 m in radius, all of one kind. None where its block has none, off their covers, nor on a world without life. `boundLists` stands in for the card's textures: lists, so that the processor reads the same.

- **A world's own stones** (`stonePlaces.wgsl`, docs/plant-maker-plan/13-stones-lying-and-drawn.md): each cell, big or small, draws a number of its own (its hash's third, apart from what else it would hold) and holds a stone where that is under what its kinds' laws have there: by its block's five rows a kind, the covers each lies on, and its pattern (in stony stretches; more on a slope, for the bedrock; on slopes and under them; on a river's gravel; by the sea; in frost's rings some 4 m wide; a fresh crater's throw; evenly). None on ground over 45°. Its kind by its share, its size by four knots of its law, on seven bits by its logarithm. Each lies anywhere in its cell, a small one over its edges too (kept inside, they stood in rows: the owner, 2026-12-24); of two small ones that would lie in one another the smaller is left out (`patch/stand.rs` `apart`), but across a tile's edge. What else would lie in a stone's cell gives way to it; nothing else moves.

- **Stones on a slope lie where it is painted stony** (`stoneThere_`, by `stony_` of [the ground](ground.md)'s soils.wgsl and `scree_` of [the shapes water makes](water-s-shapes.md); rust-plan/13, N5): from some 20° up, and under its hard layers' cliffs, where before a slope's steepness alone told. Those of a river's bed lie on its gravel, as before.
- **A world's own bushes** (`bushPlaces.wgsl`, docs/plant-maker-plan/16-bushes-as-built.md): in the cells of today's six (0, 18, 22, 24, 34, 35), by its block's two rows a kind. Nearly every big cell nothing else takes is offered to a tall one (`takes`: 0.1 a m², a cell's 31), the first three tenths of these keeping what takes a bush's place and is none (a jungle's big leaves, bracken, driftwood, a desert's cacti, all of whose cells keep one where it rains enough; ticket 206); where the bush of one of the others does not stand after all, a jungle's leaves, a dry evergreen wood's bracken or a beach's driftwood may (`afterBush_`, since 2026-12-29: the three tenths alone had left them a third as thick); the small cells' berries and heather, and the tufts a heath gives up, are its cover's low kind; a bog's heather too. Kept (`bushKept_`) by how thick its kind and its cover stand, its soil, patches, its bearing of shade; a savanna's in its trees' clumps and round its mounds, a desert's by its rain; none on bare rock, off its covers, nor on a world without life; none higher than its summer lets it (`bushTop_`: 15 cm where the warmest season is at 5 to 7 °C, two metres to 12). Those that spread by their roots gather in thickets, as many in all (`thicketAt_`, `thicketKept_`), each filled with young ones round its bushes (`filled`, `strewn.rs`). A cactus too cold where it stands is the desert's tall bush again, or nothing.

- **Which trees the winter lets stand** (`treePlaces.wgsl`, the same in `world/src/numbers/kinds.rs`; docs/rust-plan/22-how-plants-look/09, twenty points): palms over 2 to 6 °C in the coldest season, olives over 2 to 4, baobabs over 10 to 14, a desert's columns by what its world's bears (`columnKept_`), pines on the drier side of a wood and on its ridges, laurels and tree ferns in a rainforest with no winter, no tree at all where the growing season is under some 6 °C.
- **A world's own small plants** (`herbPlaces.wgsl`, docs/plant-maker-plan/17-small-plants-as-built.md): each cell is asked what it holds as today's was, and today's number is a part, which its cover's own kind takes (`herbOf_`, by its block's `herbHere_`); none takes it, none stands. A big cell in seven that may have a bush is a tall herb's or bracken's on woods, meadows, tussock moor, temperate rainforest and green ribbons (`herbBig_`). Kept (`herbKept_`) as its part always was, as thick as its kind stands, or by its kind's law: a creeper on a wood's floor or a sward, in patches; a rosette on dry open ground; a tall herb where the soil is deep and wet; bracken where woods thin out.
- **Fields of flowers** (`fields.wgsl`, docs/plant-maker-plan/27): stretches of open ground 100 to 500 m across, as many as the world's seed has (`fields_` of its block), where nearly every small cell takes its cover's own flower (`fieldHere_`: one of four parts, in bands that mix where they meet), told by 3 in what its cell lies on (`lies`); `strewn.rs` sets four to eleven more round each, the smaller the more (`about`, the woods' floor's too). The grass is low there (`grass/tuft`), and past the plants' reach the ground and the grass take their colour that day (`fieldsSeen.wgsl`, `u_fields`).

- **Where stones gather** (`clusters.wgsl`, 2026-12-24; docs/rust-plan/20, small stones): ragged groups 2 to 6 m wide, read at a place by its way on the globe alone, so that the solid stones and the painted ones find the same ones: how many small ones there and how many large, of as many as their law has (the mean 1: `stones_gather_and_are_as_many`), how near a group's middle is and the way to it. The solid ones are placed by it, but the wind's pavement, frost's and ice's: each cell asks it before its land is read. As many as before, whatever the ground: the nearer it is to full, the less they gather (`stoneGathered_`).

- **Where ice stands** (`iceStands.wgsl`, docs/rust-plan/20, 15, I5): towers where there is air, the sun's blades where there is none, in crowds some 30 to 60 m wide, read at a place by its way on the globe alone (`iceCrowd_`), the bound a cell is asked by before its land is; then by how its land breaks the ice (`iceBreaks_`: a steep fall, a tongue's snout, seldom on a sheet; on an airless world by wide fields alone). What broke off them lies among them and some 20 m round, its smallest bits in the ground's paint, by the same rule. What a kind may be on ice is told apart (`stoneIce_`), so that no other cover's cells are read for it; none on any other ground.

- **The stones too small to be things** (`stonesUnder.wgsl`, docs/rust-plan/20, small stones): how a kind lies over a place (`stoneLies_`: its patches, its slope, its gravel, a crater's throw, the sea's edge) is one rule for its things and for what its ground is painted with; `stonesUnder_` gives the share of the ground under the large, the middle and the small ones there, and how round. The near ground's paint lays them so (`draw/shaders/ground/stones_laid.wgsl`).

## What is modular

A kind more, or where it grows: its row in its kind's own list (`numbers::cacti`, `fungi`, `bushes`, `creeping`, `stones`), and its rule in `world/rules`.

## What must hold

- A tile asked whether it is within reach is one of the list's, and none is missing from it: `a_tile_within_reach_is_one_of_the_list_s`.
- A jungle's big leaves, bracken and driftwood stand where no bush does, no bush the fewer for it: `what_stands_in_a_bush_s_place_stands_where_no_bush_does`.
- Bushes that spread gather, as many as before: `bushes_that_spread_gather_and_are_as_many`; young ones fill a thicket and nothing else: `a_thicket_is_filled_and_nothing_else_is`.
- The rule answers eight cells as one: `a_world_s_mushrooms_take_the_old_one_s_and_empty_cells_alone`, at each of its tiles.
- A ground's small stones as its kinds have them, on ice its own broken bits alone, a river's worn round: `a_ground_is_painted_with_the_stones_too_small_to_be_things`; none lost by gathering: `a_ground_loses_no_stone_by_gathering_them`.
- A tile's rim is as its own rule would have it, a few cells in a thousand apart at the most, by the last bits; asked again, the same: `a_rim_is_as_its_tile_would_have_it`.
- The card's far trees are the processor's, but one in some hundreds on the edge of a rule, each on the same ground: `the_card_s_far_trees_are_the_processor_s`.
- Round world 3000's gate a wood stands, each tree's foot on its ground: `the_trees_near_a_gate_stand_on_its_ground`.
**One stands where it should not?** Ask `grown`, `storeys`, `clear` of `stand.rs` for that cell in turn, as `world/tests/places.rs` does for a tile of any world.
- A tree at a wood's edge leans out to the open, under 5°: `at_a_woods_edge_a_tree_leans_out_to_the_open`; in a closed wood barely: `in_a_closed_wood_a_tree_barely_leans`.
- A lone tree at 60° leans toward the equator by 2° sin 60°: `a_lone_tree_leans_to_the_equator_by_its_latitude`.
- No wind under 3 m/s, at 9 m/s 25° to the lee and 0.6 shorn, much less in a thick wood: `the_wind_bends_and_shears_as_it_grows`; that wind the one wind's mean over the year, never more than it blows: `trees_bend_by_the_one_wind`.
- A palm by the sea leans 10 to 30° out over it, one in four not: `a_palm_by_the_sea_leans_out_over_it`; the same tree the same, never over 35°: `the_same_tree_bends_the_same_and_never_over_the_most`.
- A world's low cacti take a desert's grey shrubs and tussocks alone, every other cell as it was but those within two cells of one as what lies big is cleared; none off a desert, none colder than it lives through, none in the other size's cells (the eight worlds, given four kinds): `low_cacti_take_a_desert_s_grey_shrubs_and_tussocks_alone`.
- A world's mushrooms take the plain mushroom's cells and empty ones alone, every other cell as it was, none off their covers, some in rings (the eight worlds, given four kinds): `a_world_s_mushrooms_take_the_old_one_s_and_empty_cells_alone`; on world 3000, counted as the game lists them, 25 a hectare on the mean in woods, 29 in meadows: `mushrooms_stand_in_their_own_woods_and_meadows`.
- A world's small plants only on covers where they take a part, in their own size's cells, each of a size its kind has, two worlds: `small_plants_stand_in_their_own_covers`.
- Fields of flowers on 2 to 14 % of a world's open ground by its seed, fewer in deserts, none off open ground: `some_worlds_have_few_fields_and_some_many`; more flowers round each, near its foot: `a_field_s_flowers_meet`.
- A world's bushes only on their own covers and in their own size's cells, each of a size its kind has, under 150 tall and 2,500 low a hectare, two worlds: `bushes_stand_in_their_own_covers`.
- A world's stones as many on each ground as their laws have them, at the caps at the most, none under its least size or in the other size's cells, two worlds: `stones_lie_as_many_and_as_big_as_their_laws_have_them`.
- Round world 3000's gate, what is big within 150 m and small within 40 m lies on their ground (4 cm at most), each of a kind and a size its rules allow, none in the gate's room: `the_things_near_a_gate_lie_on_its_ground`.

## Why so

Everything that stands is the planet's, by its place: gone and come back to, it is the same. So it is never kept on the disk, only made again.

The low cacti and the mushrooms are held against the same world without them: what they take is then seen, cell by cell.

## Cost

2026-12-17, one thread, by eight: some 10 to 17 ms a square of 64 cells with its border, 360 m across. Today the card does it, and is read back some beats later.

## State

Works, from the Rust's own map (`world::patch::trees::give`, 10 µs a square). On eight worlds, of 14,149 trees none is missing or added and 3 are of another age; of 37,060 big things 73 stand or not where today's do not or do, of 21,277 small ones 4: each on the edge of a rule. Near ones are the processor's; the far trees the card's since 2027-01-01, still to be timed both ways.
