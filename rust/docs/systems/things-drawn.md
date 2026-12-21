# Things drawn

## Job

What lies and grows among the trees, on the card and in the picture: rocks, bushes, stumps, ferns, stones, flowers, by their models' corners near, by a small picture of each farther off.
**Not its job**: their models ([rocks made](rocks-made.md), [plants made](plants-made.md)); where they lie ([where things stand](where-things-stand.md)); the trees ([trees drawn](trees-drawn.md)).

## Owns

- `draw/src/strewn.rs`
- `draw/shaders/things.wgsl`
- `draw/shaders/pass/things.wgsl`
- `draw/shaders/pass/things_corners.wgsl`
- `draw/shaders/plants.wgsl`
- `draw/shaders/pass/plant.wgsl`
- `draw/shaders/pass/plant_corners.wgsl`
- `draw/src/specks.rs`
- `draw/shaders/specks.wgsl`
- `draw/shaders/pass/specks.wgsl`
- `draw/shaders/pass/specks_corners.wgsl`
- `draw/shaders/painted.wgsl`
- `draw/shaders/pass/painter.wgsl`
- `draw/shaders/pass/painter_corners.wgsl`
- `draw/shaders/pass/sprigged.wgsl`
- `draw/shaders/pass/sprigged_corners.wgsl`
- `draw/shaders/pass/rockshade.wgsl`
- `draw/shaders/pass/rockshade_corners.wgsl`
- `draw/shaders/pass/plantshade.wgsl`
- `draw/shaders/pass/plantshade_corners.wgsl`

**Door**: `Scene::grain` (the rocks' grain given: its two blocks with their smaller ones), `strewn::GRAIN`; `Scene.things` (`Things`): `put` (a kind's model: its corners, its `Triangles`, whether it is a plant), `has`, `lie` (those lying this frame, by lots of a kind), `count`; `Lain`, `Lot`; the pass `things`, its two programs (`things`: rocks, stones, the tuft; `plant`: the plants, each kind's own numbers in the trees' list from `trees::PLANTS_AT` on; `specks`: those past their models' reach, by their pictures). Their pictures (`specks.rs`): `Scene::thing_pictured` (a kind's, painted into its layer: its own numbers, `made::Painted`, its ball), `Scene::things_specks` (what the specks are told, `made::Specks`), `Scene::things_pictures`; `Scene.far_things` (`specks::Tiles`): `put`, `gone`, `show`, `count`; `specks::Specks` (the pictures themselves), `specks::Far` (a thing far off), `FRAMES`, `PX`, `SIZES`, `LIST`, `NAMES`, `OWN`, `painted`.

Door sum: `235e1024`

## In and out

In: the rocks' grain (`forms::rocks::grain`); a kind's corners, nine numbers each, and which makes each triangle; the things lying (`Lain`: its foot and size; its turn, light and ground's slope; its kind, its cover with its half of the planet and how snow lies there, its year's warmth), sorted by kind.

## How it is built

A thing's model is drawn by today's own program for it (`things-model`, through `tools/today/modules.mjs`: `made/pass_things*`, `made/strewn`): a corner is its place, its way out and its colour (the world's by number, or a rock's own three numbers); a thing lying is told with it (its foot and size; its turn, its light, its ground's slope; its kind, its cover and how snow lies there, its year's warmth). The program lays the model on its ground, sinks a rock into it, paints a rock by its grain and its bedrock's beds, tints a plant by its cover's tones, lays the season's snow on it, and lights it as the land. Sixteen values at the most go from a corner to its pixels: some share one (`Lain`). The rocks' grain is two blocks read round every way (`grained`), a point each till it is given.

Who puts them there is a world flown over ([its page](a-world-flown-over.md): `desk/src/quarry.rs`, `desk/src/lying.rs`): the world's ten rocks made on a job's thread with the grain's blocks, put on the card with the tuft's model as they come; each beat the big things and the small ones of the tiles near (`world::strewn`) that are in view and near enough to be a model (its ball, the sphere round it, at least so many pixels across: 22 for most; 10 for the tuft, the white flowers and the spike, thin and poorly pictured; 36 for what stands in closed beds, reeds, cattails, papyrus and pencil roots; 48 for what carpets the ground, berry shrubs and lichen) listed, sorted into a draw a kind. Where each lies on the chart is worked out with its tile, on the jobs' threads, for the chart it was asked on, and kept with it (`Onto`; here only for a tile made for another chart, or all at once): worked out each beat for each thing, for the view and again for the sun's maps, it took some 7 ms of each frame (17,000 things held round the eye, the owner's flight, 2026-12-21). Its beat's parts are timed for the developer's panel (`what lies: ...`). What the frame tells the program is the moment's (`world/src/moment/things.rs`: the rocks' paint by bedrock, how much grows on them, which side is shaded at this latitude, a metre's pixels, the eye's frame for the look's noises).

The 32 plants are drawn by a program of their own (today's `things-plant`: `made/pass_plant*`; `shaders/plants.wgsl`, `pass/plant*.wgsl`), a tree's but for where it stands: a plant's corner is as its maker leaves it (twelve numbers), it lies as any thing does, and its kind's own numbers (its bark, its crown, its year's look now in each half of the planet, its flowers in its world's colour) are read in the trees' list after the trees' own, told again as the season goes on (`desk/src/sprigs.rs`: the models made on the rocks' job, each corner told once; the small plants in their fewer faces, today's `FEWER`). The frame tells it the world's leaves against the flora's (`u_leaves`, `Seasons::leaves`).

Past where its model is drawn a thing is drawn by its pictures (the program `specks`, in the same pass; today's `things-speck`, `made/pass_specks*`, `made/specked`): a square turned to the eye, as wide as its ball is seen, at its ball's near side's depth, each pixel read off the three pictures round the eye's way and lit as the model is; it fades in where the model gives way, and out as it gets under a pixel or nears the end of its kind's reach (3 km for the big ones, 250 m for the small: told with each thing). Today's text reads a thing off the card's own lists; here the processor tells it whole (`tools/today/modules.mjs` `GIVEN_SPECKS`), and its point is a square of four corners, as a tree's dot is. The pictures (`specks.rs`): a layer a kind, 8 by 8 ways of 32 px, five sizes, painted once a world on the card, four times as fine then made smaller (the trees' `mean4`, `mean2`): a rock, a stone or the tuft by `painter` (with the rocks' grain), a plant by `sprigged` (today's `things-painter`, `things-plant-picture`), each side's own numbers in a list (`paintsOf`). Who tells: `desk/src/quarry.rs` paints two kinds a beat once the models are on the card; `desk/src/specked.rs` keeps the tiles of the things far off, the big ones' and the small ones', each made on a job's thread and kept on the card, moved onto the chart now as the trees' tiles are (`Tiles::moved`), shown while in view ([a world flown over](a-world-flown-over.md)).

Their shadows: what is big within a sun's map's reach is drawn into it after the trees, its depth alone (the programs `rockshade` and `plantshade`: today's `things-model-depth` and `things-plant-depth`, told no focal, so that a thing is its model there however far the eye is); in the near map the ferns within 50 m too, in the far one only what is wider than 0.9 m ([trees drawn](trees-drawn.md), "Their shadows": `Scene::trees_shade_near`, `trees_shade_far` take them; `desk/src/lying.rs` `cast` lists them).

## What is modular

A kind of thing: its model and its number; nothing here.

## What must hold

- With nothing lying, the frame is as before: `whole_worlds_are_drawn_as_today` (in `desk`).

## Why so

Today's own program, as the trees': what it paints is what today's game paints.

## Cost

On the ground at 2560 x 1440 (Direct3D 12): rocks, stones and plants by their models 0.17 ms; with their specks 0.41; the whole pass with the grass's blades and cards 0.77.

## State

2026-12-20: a world's rocks and stones, the grass tuft and the 32 plants lie drawn near, where today's do (the ground view beside today's taken with all it draws: the same stones at the same places, a bush and shrubs where today's stand), and past their models' reach by their pictures (stones and rocks far among the trees); the `things` pass takes 0.41 ms at 2560 x 1440. The small plants and the specks are not yet compared closely with today's: today's grass hides most of them in the picture taken with all it draws. They throw their shadows (tried with things made five times as big: the shadows fall from them as the trees' do). Not yet: a thing hidden behind hills or thick woods is still drawn where it is in view.
