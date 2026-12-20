# Trees drawn

## Job

A world's trees on the card and in the picture: each tree of its pool (a kind at an age) at two levels, those standing in view drawn by their corners on the land's colour, lit and painted by today's own shaders.
**Not its job**: growing and meshing a tree ([a tree grown](a-tree-grown.md), [meshed](a-tree-meshed.md)); where trees stand ([where things stand](where-things-stand.md)); drawing them from afar by their pictures, their dots, their shadows (to come: plan, part 06, the trees' steps f and g).

## Owns

- `draw/src/trees.rs`
- `draw/shaders/trees.wgsl`
- `draw/shaders/pass/trees.wgsl`
- `draw/shaders/pass/trees_corners.wgsl`
- `draw/shaders/pass/trees_early.wgsl`
- `draw/src/pictured.rs`
- `draw/shaders/bake.wgsl`
- `draw/shaders/means.wgsl`
- `draw/shaders/pass/bake.wgsl`
- `draw/shaders/pass/bake_corners.wgsl`
- `draw/shaders/pass/bake_twigs_corners.wgsl`
- `draw/shaders/pass/mean2.wgsl`
- `draw/shaders/pass/mean4.wgsl`

**Door**: `Scene::tree` (one of the pool: its two levels, its own numbers), `Scene::tree_told` (its numbers anew), `Scene.trees` (`Trees`): `stand` (those standing this frame, by runs), `has`, `count`; `Stood`, `Run`, `LIST`, `MOST`, `CORNER`. Their pictures (`pictured.rs`): `Scene::tree_pictured` (one of the pool's, into its layer), `Scene::trees_pictures`; `frame_at`, `FRAMES`, `PX`, `SIZES`, `FORMAT`.

Door sum: `aee62725`

## In and out

In: a tree as the game keeps it (`forms::mesh::packed`: 20 bytes a corner, which makes each triangle), its own numbers (`made::Tree`: its box, its leaf's and its bark's twelve each, its colours, its year's tones and shares for the north and the south), the trees standing (`Stood`: foot and size; turn, light, share of the dither; lying, half of the planet, slope; which of the pool), sorted by tree and level. Out: two passes of the frame, between the land's colour and the sky: `early`, their depth alone (their cut-outs and their share of the dither as they will be lit), then `trees`, lit where their own depth is the nearest (depth equal, not written): each pixel lit once, however many leaves lie behind it.

## How it is built

The shaders are today's (`made/flora`, `made/pass_trees*`: [today's shaders](todays-shaders.md)); `trees.wgsl` binds the pool's numbers as a list (`treesOf`) and each corner's and each standing tree's parts; a standing tree says which of the pool it is, and both stages read `tr` from the list by it. One draw a tree and level, its instances a stretch of one buffer. A corner is placed from the eye, as the land's are (`pass/trees_corners.wgsl`): today's forest took its places from the chart's middle.

Who puts them there is a world flown over ([its page](a-world-flown-over.md): `desk/src/pool.rs`, `desk/src/forest.rs`): its species by kind (`Mapped::trees`), two kinds that share one grown once; each at its seven ages asked of the pool's threads, the oldest first (`forms::mesh::tree::made(..).packed()`), put on the card as it comes. Each beat: the tiles near held ([where things stand](where-things-stand.md), `Woods`: one new tile a beat, all at once while a picture waits); each tree standing, from its ball's middle: left out past its middle level's reach or out of the view's four sides; its level by its size on the screen (`far = off * zoom / (size * seen_big)`, `zoom` 900 over a metre's pixels a metre away: in full under 15, faded into its middle level to 21, that to 54, faded out to 66 where its picture will take over); sorted by tree and level into runs. Its year's look (`Whole::look`, the north's and the south's) told again as the season moves.

A tree's pictures from all sides (`pictured.rs`, as today's `bakeImpostor`): the full tree drawn flat from 12 by 12 ways over the ground (`frame_at`), its ball filling each, by today's own program for it (`made/pass_bake*`, its pass 2; a side's numbers in a list, `bakesOf`, the draw's own number saying which), into two pictures: its colour and cover, and its surface (its way in the picture's frame, its depth in its ball, the light left in its crown). Its wood and leaves first; then its twigs as far as can be, drawn only where the depth is still as it was begun, each adding what it covers. Drawn four times finer each way, then each point the mean of sixteen (`mean4`) into the tree's layer, 32 points a side of a picture, and each half size from the one before (`mean2`). The pictures' rows are today's turned over: a tree's foot is in the first rows, as where today's are read. One tree's a call, as the pool comes onto the card (`desk/src/pool.rs`).

## What is modular

A level more: a slot of `Trees.made` and a `Run`'s word. Another thing drawn by corners with numbers of its own: as this, a list and a wrapper.

## What must hold

- With no tree put, the frame is the land's as before: `whole_worlds_are_drawn_as_today` (in `desk`).
- A beat of the forest asks for no memory: `a_beat_of_a_whole_world_asks_for_no_memory` (in `desk`).

## Why so

The pool's numbers in a list read by an index a tree carries, not a block bound at each draw: no binding changes between draws, and the same shader reads it in both stages.

## Cost

2026-12-20, 2560 by 1440, Direct3D 12, at world 3000's gate, some 120 trees in view, most at their middle level: `early` 2.25 ms, `trees` 1.34 ms (lit in one pass, every leaf: 11.6 ms). A world's pool is some 20 species at 7 ages, 76 ms each on one thread: waited for before a picture is taken; a tile of trees some 15 ms the beat it comes near.

## State

2026-12-20: world 3000's wood stands at its gate as in today's game, tree for tree (`node tools/today/whole.mjs ground`, then `node tools/today/compare.mjs ground out/ground-whole.rgba trees.rgba`: `out/ground-side.png`). Not yet (plan, part 06): their shadows and what the sun's maps shade of them; the trees past their middle level (pictures, dots: the far hills show bare of them); a young tree on dead ones, a lying one's slope from end to end; the two kinds by hand (bamboo, column cactus).
