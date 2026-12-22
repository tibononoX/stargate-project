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
- `world/src/patch/trees.rs`
- `world/src/patch/stand.rs`
- `world/tests/places.rs`
- `world/tests/common/stand.rs`
- `world/tests/patch.rs`
- `world/src/woods.rs`
- `world/src/strewn.rs`
- `world/tests/strewn.rs`
- `world/tests/woods.rs`

**Door**: `world::places`, `roof`, `under`, `lies`: their `State`, then `grownCell`, `roofCell`, `underCell`, `liesCell` of (a, b), each leaving four whole numbers in `o`, the last 0 where nothing stands. What they are given: `world::patch::Globe` (a planet with its gate placed) and `patch::trees::give` (a square of it). The trees standing near an eye, read apart: `woods::Woods` (`hold`, `wants`, `put`, `tile`, `standing`, `tiles` (the same by the tile); `lows`: a tile's ground at its lowest in each of its 16 patches, `PATCH`, `PATCHES`, what hides what is behind it; `round`: the tiles within reach of a place, the nearest first; `tile`: one tile's trees, for a thread of its own; `held`: a number that changes as tiles are made); what lies among them, read apart the same way: `strewn::Strewn` (`new` for big things or small ones, `hold`, `wants`, `put`, `away`, `lying`, `tiles` (the same by the tile), `round`, `tile`, `tile_into`, `held`; its tiles' lists have their room from the first, a tile made asks for no memory), `Lying` (`way`, `on` a chart; its kind, its size, its cover, its year's warmth, how snow lies there), `Standing` (`way`, `on` a chart; its turn, its light, a chance of its own, how thick its wood is round it, how full its wood is there), `draw_of`, `AGES`; `trunk_of`: how thick one of the pool's trunk is at its foot (its world's own species' of its kind, else `numbers::kinds::TRUNK` by hand, at its age: today's `footOfTree`), what whoever walks bumps into. All of it at once: `patch::stand::Maker::make`, a tile and what its world is read by (`worlds::Ground::hold_for`, `read`).

Door sum: `f9329b65`

## In and out

In: a square of 64 cells' numbers (`Frame`: its middle, its map's places, its noises' cells, all told from its middle), the world's (`World_`), the map and its finest squares by place (`Map_` and four lists). Out: per cell its place in it, its foot's height (a float's bits), its size and kind, how its ground lies.

## How it is built

- Trees: each cell says what would grow there (`places`), eight cells more all round. Then no tree stands under one that comes before it (`roof`, three more all round), then the lower storey in its gaps (`under`).
- Big things: what may lie there (`places`), then clear of the trees and of one another (`lies`). Small ones: `places` alone, on cells four times narrower.
- A tile reads its world's finest squares round it (`Lattice::reads`, `Lattice::finest`): on a small moon, fewer levels, four squares read at most.
- Near an eye (`woods.rs`): the tiles within reach, each made once and kept while the eye is near (its squares made as it is: some 15 ms a tile; `hold` makes them at once, for whoever waits for all of them; as one goes, `wants` names the nearest missing, a thread of the jobs makes it with woods of its own, `tile`, and `put` holds it: a beat makes none itself; asked `UnderTheFeet`, before the far tiles and the land, `Ahead`: asked with them, a near tile waited behind a dozen far ones and was seen coming in whole, the owner, 2026-12-21); each cell that holds a tree read apart: where it is among its face's cells (16 bits each way across its block), its foot (a float's bits, over the gate's ground), its size (7 bits, hundredths), which of the pool (9 bits: its kind times seven and its age), the south's seasons (a bit), its ground's climb along its face's two ways (a byte each), its turn and its light (its own draw). `Standing::on` lays it on a chart and turns its climbs into slopes along the chart's x and z. On the gate's own world those its gate keeps off are left out (its ring, its DHD, where the kawoosh comes out and 2 m more, the jumper parked by it: half a tree's crown over their edges, none of it in front of the gate; its crown as its world's species has it, by its age). Not yet: those across a face's edge.
- What lies among them near an eye (`strewn.rs`): the same for the big things (rocks, bushes, stumps, shrubs: tiles of 358 m) and for the small ones (ferns, stones, tufts, flowers: of 90 m, their cells four times narrower): each cell that holds one read apart (its kind and its size, `forms::things`; its cover and its half of the planet; its year's mean warmth and half its swing; how snow lies there; how its ground climbs; how wooded it is), laid on a chart as a tree is; made as the trees' tiles are, `hold` at once, `wants` and `put` round a thread of the jobs (`UnderTheFeet`, as the trees'), so that a beat makes none itself (made in the beat, the two lists' tiles took some 90 ms of each frame flying fast, the owner's, 2026-12-21), and none asked from higher over the ground than they reach (`away`: none listed then, those held kept); on the gate's own world, none in the gate's room (its ring, its DHD, where the kawoosh comes out, the parked jumper: a big one by the room it keeps, a small one by 15 cm).
- The rules are today's shaders, put in our language by `tools/today/places.ts` and `modules.mjs`: their parts are in `world/rules/made/`. `boundLists` stands in for the card's textures: lists, so that the processor reads the same.

## What is modular

A kind more, or where it grows: in today's tables while today's game leads, and the modules made again ([leaving today's game](../recipes/leaving-todays-game.md)). Then here.

## What must hold

- The same things stand in the same cells as in today's game, the same kinds, on the same ground; eight cells answer as one: `trees_and_stones_stand_where_today_s_do`.
- The same from the seed alone, its map and its squares made here: `what_stands_by_a_seed_alone_is_today_s`.
- Round world 3000's gate a wood stands, each tree's foot on its ground: `the_trees_near_a_gate_stand_on_its_ground`.
- A square is given what today's is, from the Rust's own map: `a_tile_is_given_what_today_s_is`.

**One stands where it should not?** By layers, each test with today's own below it: the rule (`trees_and_stones_stand_where_today_s_do`), what it is given (`a_tile_is_given_what_today_s_is`), the squares (`a_tile_made_here_is_today_s`), the map (`the_maps_are_today_s`). The first that fails is at fault.
If it is the rule, ask `grown`, `storeys`, `clear` of `stand.rs` for that cell in turn. Another place or seed: add it in `tools/today/answers/samples.ts` and to the tests' `SEEDS`.
- Round world 3000's gate, 588 big things within 150 m and 521 small ones within 40 m lie on their ground (4 cm at most), each of a kind and a size its rules allow, none in the gate's room: `the_things_near_a_gate_lie_on_its_ground`.

## Why so

Everything that stands is the planet's, by its place: gone and come back to, it is the same. So it is never kept on the disk, only made again.

## Cost

2026-12-17, one thread, by eight: some 10 to 17 ms a square of 64 cells with its border, 360 m across. Today the card does it, and is read back some beats later.

## State

Works, from the Rust's own map (`world::patch::trees::give`, 10 µs a square). On eight worlds, of 14,149 trees none is missing or added and 3 are of another age; of 37,060 big things 73 stand or not where today's do not or do, of 21,277 small ones 4: each on the edge of a rule. Who makes a square, the processor or the card, is chosen by its cost with the land drawn (phase 3).
