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

**Door**: `Scene::grain` (the rocks' grain given: its two blocks with their smaller ones), `strewn::GRAIN`; `Scene.things` (`Things`): `put` (a kind's model: its corners, its `Triangles`, whether it is a plant), `has`, `lie` (those lying this frame, by lots of a kind), `count`; `Lain`, `Lot`; the pass `things`, its two programs (`things`: rocks, stones, the tuft; `plant`: the plants, each kind's own numbers in the trees' list from `trees::PLANTS_AT` on).

Door sum: `200b8f22`

## In and out

In: the rocks' grain (`forms::rocks::grain`); a kind's corners, nine numbers each, and which makes each triangle; the things lying (`Lain`: its foot and size; its turn, light and ground's slope; its kind, its cover with its half of the planet and how snow lies there, its year's warmth), sorted by kind.

## How it is built

A thing's model is drawn by today's own program for it (`things-model`, through `tools/today/modules.mjs`: `made/pass_things*`, `made/strewn`): a corner is its place, its way out and its colour (the world's by number, or a rock's own three numbers); a thing lying is told with it (its foot and size; its turn, its light, its ground's slope; its kind, its cover and how snow lies there, its year's warmth). The program lays the model on its ground, sinks a rock into it, paints a rock by its grain and its bedrock's beds, tints a plant by its cover's tones, lays the season's snow on it, and lights it as the land. Sixteen values at the most go from a corner to its pixels: some share one (`Lain`). The rocks' grain is two blocks read round every way (`grained`), a point each till it is given.

Who puts them there is a world flown over ([its page](a-world-flown-over.md): `desk/src/quarry.rs`, `desk/src/lying.rs`): the world's ten rocks made on a job's thread with the grain's blocks, put on the card with the tuft's model as they come; each beat the big things and the small ones of the tiles near (`world::strewn`) that are in view and near enough to be a model (its ball some 22 px across; 10 for what is thin) listed, sorted into a draw a kind. What the frame tells the program is the moment's (`world/src/moment/things.rs`: the rocks' paint by bedrock, how much grows on them, which side is shaded at this latitude, a metre's pixels, the eye's frame for the look's noises).

The 32 plants are drawn by a program of their own (today's `things-plant`: `made/pass_plant*`; `shaders/plants.wgsl`, `pass/plant*.wgsl`), a tree's but for where it stands: a plant's corner is as its maker leaves it (twelve numbers), it lies as any thing does, and its kind's own numbers (its bark, its crown, its year's look now in each half of the planet, its flowers in its world's colour) are read in the trees' list after the trees' own, told again as the season goes on (`desk/src/sprigs.rs`: the models made on the rocks' job, each corner told once; the small plants in their fewer faces, today's `FEWER`). The frame tells it the world's leaves against the flora's (`u_leaves`, `Seasons::leaves`).

## What is modular

A kind of thing: its model and its number; nothing here.

## What must hold

- With nothing lying, the frame is as before: `whole_worlds_are_drawn_as_today` (in `desk`).

## Why so

Today's own program, as the trees': what it paints is what today's game paints.

## Cost

Not measured: nothing is drawn with it yet.

## State

2026-12-20: a world's rocks and stones and the grass tuft lie drawn near, where today's do (the ground view beside today's taken with all it draws: the same stones at the same places). Not yet (plan, part 06, step h, 3): the plants are drawn too (the ground view: a bush and shrubs where today's stand; small ones are hidden by today's grass in the picture it is compared with); their pictures and specks farther off (a thing is gone past its model's reach), their shadows.
