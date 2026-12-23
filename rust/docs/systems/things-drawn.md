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
- `draw/src/sown.rs`
- `draw/shaders/fungi.wgsl`
- `draw/shaders/shrubs.wgsl`
- `draw/shaders/chollas.wgsl`
- `draw/shaders/remains.wgsl`
- `draw/shaders/herbs.wgsl`
- `draw/shaders/pass/sown_early.wgsl`
- `draw/shaders/sown/kinds.wgsl`
- `draw/shaders/sown/near.wgsl`
- `draw/shaders/sown/far.wgsl`
- `draw/shaders/sown/shade.wgsl`
- `draw/shaders/pass/sown_corners.wgsl`
- `draw/shaders/pass/sownFar_corners.wgsl`
- `draw/shaders/pass/sownShade_corners.wgsl`
- `draw/src/stones.rs`
- `draw/shaders/stones/*`
- `draw/shaders/pass/stones_corners.wgsl`
- `draw/shaders/pass/stones.wgsl`
- `draw/shaders/pass/stoneFar_corners.wgsl`
- `draw/shaders/pass/stoneShade_corners.wgsl`
- `draw/shaders/pass/stonePainter.wgsl`

**Door**: `Scene::grain` (the rocks' grain given: its two blocks with their smaller ones), `strewn::GRAIN`, `strewn::LOTS` (the most lots a list of them may have, one a model: its room, made once); `Scene.things` (`Things`): `put` (a kind's model: its corners, its `Triangles`, which programs draw it, `Drawn`), `has`, `lie` (those lying this frame, by lots of a kind), `count`; `Lain`, `Lot`; the pass `things`, its two programs (`things`: rocks, stones, the tuft; `plant`: the plants, each kind's own numbers in the trees' list from `trees::PLANTS_AT` on; `specks`: those past their models' reach, by their pictures). Their pictures (`specks.rs`): `Scene::thing_pictured` (a kind's, painted into its layer: its own numbers, `made::Painted`, its ball), `Scene::things_specks` (what the specks are told, `made::Specks`), `Scene::things_pictures`; `Scene.far_things` (`specks::Tiles`): `put`, `gone`, `show`, `count`; `specks::Specks` (the pictures themselves), `specks::Far` (a thing far off), `FRAMES`, `PX`, `SIZES`, `LIST`, `NAMES`, `OWN`, `painted`. A world's own kinds (`sown.rs`): `sown::AT`, `TAKEN`, `ours` (whether a kind is one of them), `MANY`, `BLOCK`, `Kinds` (their block), `Turned`, `Scene::sown_told`, `Scene.sown_far` (those far off, by the tile), their programs `sown`, `sownFar`, `sownShade`. A world's stones (`stones.rs`): `BLOCK`, `ROWS`, `FORMS`, `Level`, `Kinds`, `slot` (a form's model at a level), `Scene::stones_told`, `Scene.stone_far`, their programs `stones`, `stoneFar`, `stoneShade`, `stonePainter`; `specks::Paints` (which paints a kind's pictures).

Door sum: `d9a97667`

## In and out

In: the rocks' grain (`forms::rocks::grain`); a kind's corners, nine numbers each, and which makes each triangle; the things lying (`Lain`: its foot and size; its turn, light and ground's slope; its kind, its cover with its half of the planet and how snow lies there, its year's warmth), sorted by kind.

## How it is built

A thing's model is drawn by today's own program for it (`things-model`, through `tools/today/modules.mjs`: `made/pass_things*`, `made/strewn`): a corner is its place, its way out and its colour (the world's by number, or a rock's own three numbers); a thing lying is told with it (its foot and size; its turn, its light, its ground's slope; its kind, its cover and how snow lies there, its year's warmth). The program lays the model on its ground, sinks a rock into it, paints a rock by its grain and its bedrock's beds, tints a plant by its cover's tones, lays the season's snow on it, and lights it as the land. Sixteen values at the most go from a corner to its pixels: some share one (`Lain`). The rocks' grain is two blocks read round every way (`grained`), a point each till it is given.

Who puts them there is a world flown over ([its page](a-world-flown-over.md): `desk/src/quarry.rs`, `desk/src/lying.rs`): the world's stones made on a job's thread with the grain's blocks, put on the card with the tuft's model as they come; each beat the big things and the small ones of the tiles near (`world::strewn`) that are in view and near enough to be a model (its ball, the sphere round it, at least so many pixels across: 22 for most; 10 for the tuft, the white flowers and the spike, thin and poorly pictured; 36 for what stands in closed beds, reeds, cattails, papyrus and pencil roots; 48 for what carpets the ground, berry shrubs and lichen) listed, sorted into a draw a kind. Where each lies on the chart is worked out with its tile, on the jobs' threads, for the chart it was asked on, and kept with it (`Onto`; here only for a tile made for another chart, or all at once): worked out each beat for each thing, for the view and again for the sun's maps, it took some 7 ms of each frame (17,000 things held round the eye, the owner's flight, 2026-12-21). Its beat's parts are timed for the developer's panel (`what lies: ...`). What the frame tells the program is the moment's (`world/src/moment/things.rs`: the rocks' paint by bedrock, how much grows on them, which side is shaded at this latitude, a metre's pixels, the eye's frame for the look's noises).

The 32 plants are drawn by a program of their own (today's `things-plant`: `made/pass_plant*`; `shaders/plants.wgsl`, `pass/plant*.wgsl`), a tree's but for where it stands: a plant's corner is as its maker leaves it (twelve numbers), it lies as any thing does, and its kind's own numbers (its bark, its crown, its year's look now in each half of the planet, its flowers in its world's colour) are read in the trees' list after the trees' own, told again as the season goes on (`desk/src/sprigs.rs`: the models made on the rocks' job, each corner told once; the small plants in their fewer faces, today's `FEWER`). The frame tells it the world's leaves against the flora's (`u_leaves`, `Seasons::leaves`).

Past where its model is drawn a thing is drawn by its pictures (the program `specks`, in the same pass; today's `things-speck`, `made/pass_specks*`, `made/specked`): a square turned to the eye, as wide as its ball is seen, at its ball's near side's depth, each pixel read off the three pictures round the eye's way and lit as the model is; it fades in where the model gives way, and out as it gets under a pixel or nears the end of its kind's reach (3 km for the big ones, 250 m for the small: told with each thing). Today's text reads a thing off the card's own lists; here the processor tells it whole (`tools/today/modules.mjs` `GIVEN_SPECKS`), and its point is a square of four corners, as a tree's dot is. The pictures (`specks.rs`): a layer a kind, 8 by 8 ways of 32 px, five sizes, painted once a world on the card, four times as fine then made smaller (the trees' `mean4`, `mean2`): a rock, a stone or the tuft by `painter` (with the rocks' grain), a plant by `sprigged` (today's `things-painter`, `things-plant-picture`), each side's own numbers in a list (`paintsOf`). Who tells: `desk/src/quarry.rs` paints two kinds a beat once the models are on the card; `desk/src/specked.rs` keeps the tiles of the things far off, the big ones' and the small ones', each made on a job's thread and kept on the card, moved onto the chart now as the trees' tiles are (`Tiles::moved`), shown while in view ([a world flown over](a-world-flown-over.md)).

**A world's own kinds** (the plant maker's, docs/plant-maker-plan/08, slice 2 on: its low cacti first): kinds 43 to 63 of a thing's word, after today's 43, and those of today's a family has taken (`sown::TAKEN`: 17, the mushroom; 0, 18, 22, 24, 34, 35, the bushes; the 22 small plants), made from the world's seed, so that no table of today's (`SCALES`, `BALLS`, `PAIRS`, `SIZED`, `u_plantLooks`, 43 long, read past their end as kind 42) can tell them. They are drawn by programs of their own beside today's, which leave them alone (`Drawn`; a tile's far ones in a list of their own): `sown` (their models, `pass/sown_corners` with `sown/near`, a copy of `made/pass_plant_corners`' body, painted and lit by today's plants' pixels, `pass/plant`), `sownFar` (their pictures, `sown/far` from `made/pass_specks_corners`, its pixels today's `pass/specks`), `sownShade` (in the sun's maps, `sown/shade` from `made/pass_plantshade_corners`, its pixels `pass/plantshade`). What differs from today's is read from their block (`sownKinds`, `sown/kinds.wgsl`, filled by the world: `desk/src/sown.rs`): each kind's ball and scale, how it is turned (any way; a barrel's tip to the sun's side, away from the shade `u_shady`; a prickly pear's faces east and west), within its spread (a logistic draw of its own turn), and its look far off now; its year, its skin and its crown in the trees' list after today's plants' (`PLANTS_AT` + its kind); its pictures in the things' layers, at its kind's (`quarry::LAYERS`). A kind its world has not has its ball 0, and is drawn nowhere. A kind with a season (the mushrooms, slice 4) stands by each one's own number under the share of its year now (`sownNow`): from its first autumn rains to its first frosts where the year's warmth swings, the same share all year where it does not (between 2 and 8 °C either way, some of each), none in frost nor under snow.

Their depth is drawn first (`sown_early`, in the trees' `early` pass, the same pixels giving no colour), then they are lit in the trees' own pass where theirs is the nearest: a bush is a heap of cut-outs, each pixel lit once. A bush's leaf is a tree's spray cut by its own leaf's numbers and its stems a tree's bark (materials 55 and 56), which the plants' pixels had not: `shrubs.wgsl`, put in the made text by `tools/today/lean.mjs`, near, in their pictures and in the sun's maps. A small plant's frond, leaf, head and whorl are cards cut by its kind's numbers (`herbs.wgsl`, materials 60 to 63, put in the same way). A cholla's joints, their coat of spines and their fruit are cut and painted by its kind's numbers (`chollas.wgsl`, materials 69 to 71, asked before the small plants': a wider test there took them). A bush's kind, and a cholla's, is several plants, each with a model whole and a middle one of its own (`Own::plants`; the eight slots of the stones' forms, `stones::slot`): which plant one lying is goes by its own chance (`Sown::stand`). Whole from 150 pixels across, its middle one under 120, between the two both, each at its share of the pixels' chances (`sownShown`); its shadow by the middle one. What it is told adds to its kind: 64 for a middle level, 128 for a plant the wind has shaped, which is turned to the lee of the wind the world always has where the eye is (`sownKinds.lee`, `bend::lee_on`, told as it turns). Its pictures are the grown one's. How many pixels across its model still is, and as which of today's kinds the snow and the cold hide it, are each kind's own (`sownKinds.ways`): the world lists its models to the width where the picture has wholly come in (`sownGiven`, `Sown::reach`), so nothing goes undrawn between. A kind of the world's own has its colours made for its star: the tint the world lays over today's green plants (`u_leaves`) is not laid over them.

**A world's own stones** (the plant maker's slice 5; `desk/src/stones.rs`): kinds 1 to 8, 11, 12 and 50 to 55 (`forms::things::STONES`), by programs of their own. Their models are in slots past the kinds (`stones::slot`: a kind's four forms, three levels each); which form one is, by a chance of its own. Whole down to 130 pixels across, its middle level from there, each giving way to the other over 25 pixels by the same dither (`stoneLess_`, `desk::stones::LEVELS`), its pictures under 22. Their block (`stoneKinds`, `stones/kinds.wgsl`: nine rows a kind) tells their ball, colour, grain, beds, how each comes to lie on its slope (`stoneLaid_`, the same as `sim::met::laid`) and its skin; `stones/paint.wgsl` paints them: patches, beds and cracks, flecks and pits, its rubbed edges, furrows and dark runs down it, ice's scratches, a desert's varnish, salt, lichens of its rock's two colours, moss by its cover; then its ground's colour at its foot. Marks run straight, never round it in waves.

Their shadows: what is big within a sun's map's reach is drawn into it after the trees, its depth alone (the programs `rockshade`, `plantshade`, `sownShade` and `stoneShade`, a stone by its middle level near, by its rough copy far: today's `things-model-depth` and `things-plant-depth`, told no focal, so that a thing is its model there however far the eye is); in the near map the ferns and the stones over 0.45 m within 50 m too, in the far one only what is wider than 0.9 m ([trees drawn](trees-drawn.md), "Their shadows": `Scene::trees_shade_near`, `trees_shade_far` take them; `desk/src/lying.rs` `cast` lists them).

## What is modular

A kind of thing: its model and its number; nothing here.

## What must hold

- With nothing lying, the frame is as before: `whole_worlds_are_drawn_as_today` (in `desk`).

## Why so

Today's own program, as the trees': what it paints is what today's game paints.

## Cost

A world's own kinds' pictures: a layer of 256 by 256, five sizes, two pictures (colour, ways): 0.70 MB a layer, four layers 2.8 MB, on every world (made once with the scene). Their block 1.3 KB. Not yet timed on the card.

On the ground at 2560 x 1440 (Direct3D 12): rocks, stones and plants by their models 0.17 ms; with their specks 0.41; the whole pass with the grass's blades and cards 0.77.

## State

2026-12-20: a world's rocks and stones, the grass tuft and the 32 plants lie drawn near, where today's do (the ground view beside today's taken with all it draws: the same stones at the same places, a bush and shrubs where today's stand), and past their models' reach by their pictures (stones and rocks far among the trees); the `things` pass takes 0.41 ms at 2560 x 1440. The small plants and the specks are not yet compared closely with today's: today's grass hides most of them in the picture taken with all it draws. They throw their shadows (tried with things made five times as big: the shadows fall from them as the trees' do). Not yet: a thing hidden behind hills or thick woods is still drawn where it is in view.

2026-12-22: a world's own kinds drawn by programs of their own (`sown`, `sownFar`, `sownShade`): its low cacti, then its mushrooms, both seen in the game where the world's own lists stand them. The mushrooms throw no shadow (small things but the ferns and the reeds throw none). That night its bushes (slice 6), seen in the engine: every form close, and the world's own on a heath, a savanna, a wood's edge and in a jungle of world 3000; not timed. On 2026-12-23 those bushes were made again, four plants a kind, each with its middle level: every form's four seen in the engine, in the open, and the world's own on a heath, a savanna and a wood's edge of world 3000 and in a cold desert of world 2018; not timed yet. After it its small plants (slice 7), seen in the engine: every form close, and the world's own in the meadows of world 374 and a savanna and a jungle of world 2018; not timed.

2026-12-22, later: a world's own stones in place of today's rocks and stones (slice 5), seen in the engine close and on three grounds of two worlds; not timed. Things shown apart (the Ascended Editor's) have no snow on them and are in the sun's maps from the first frame.
