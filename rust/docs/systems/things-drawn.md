# Things drawn

## Job

What lies and grows among the trees, on the card and in the picture, each world's own: stones, bushes, small plants, low cacti, mushrooms, what is left on its ground; by their models' corners near, by a small picture of each farther off.
**Not its job**: their models ([rocks made](rocks-made.md), [plants made](plants-made.md)); where they lie ([where things stand](where-things-stand.md)); the trees ([trees drawn](trees-drawn.md)).

## Owns

- `draw/src/strewn.rs`
- `draw/shaders/things.wgsl`
- `draw/shaders/plants.wgsl`
- `draw/src/sway.rs`
- `draw/shaders/sway.wgsl`
- `draw/shaders/foot.wgsl`
- `draw/shaders/pass/plant.wgsl`
- `draw/src/specks.rs`
- `draw/shaders/specks.wgsl`
- `draw/shaders/pass/specks.wgsl`
- `draw/shaders/painted.wgsl`
- `draw/shaders/pass/painter_corners.wgsl`
- `draw/shaders/pass/sprigged.wgsl`
- `draw/shaders/pass/sprigged_corners.wgsl`
- `draw/shaders/pass/rockshade.wgsl`
- `draw/shaders/pass/plantshade.wgsl`
- `draw/src/sown.rs`
- `draw/shaders/fungi.wgsl`
- `draw/shaders/shrubs.wgsl`
- `draw/shaders/chollas.wgsl`
- `draw/shaders/remains.wgsl`
- `draw/shaders/herbs.wgsl`
- `draw/shaders/blooms.wgsl`
- `draw/shaders/pass/sown_early.wgsl`
- `draw/shaders/sown/kinds.wgsl`
- `draw/shaders/sown/near.wgsl`
- `draw/shaders/sown/far.wgsl`
- `draw/shaders/sown/shade.wgsl`
- `draw/shaders/sown/opens.wgsl`
- `draw/shaders/shade_under.wgsl`
- `draw/shaders/pass/under_corners.wgsl`
- `draw/shaders/pass/under.wgsl`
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
- `draw/src/looks.rs`
- `draw/shaders/pass/look.wgsl`

**Door**: `Scene::grain` (the rocks' grain given: its two blocks with their smaller ones, put on the card by `strewn::Grain::of`, on whichever thread; with it `ship::SOFT`, the noise of what lies on metal), `strewn::GRAIN`, `strewn::LOTS` (the most lots a list of them may have, one a model: its room, made once); `Scene.things` (`Things`): `put` (a kind's model, `strewn::Model::of` on whichever thread: its corners, its `Triangles`, which programs draw it, `Drawn`), `has`, `lie` (those lying this frame, by lots of a kind), `count`; `Lain`, `Lot`; the pass `things`; each kind's own numbers are in the trees' list from `trees::PLANTS_AT` on. Their pictures (`specks.rs`; room for them made aside, `specks::Room`, `Scene::has_things_room`, `Scene::things_room`; the rocks' own, `looks::Room`): `Scene::thing_pictured` (the orders for a kind's, painted into its layer, closed by a job as [a tree's](trees-drawn.md) are: its own numbers, `made::Painted`, its ball), `Scene::things_specks` (the window's size, told those seen by their pictures), `Scene::things_pictures`; `specks::Tiles` (the things far off, by the tile): `put`, `gone`, `show`, `count`; `specks::Specks` (the pictures themselves), `specks::Far` (a thing far off), `FRAMES`, `PX`, `SIZES`, `LIST`, `NAMES`, `OWN`, `painted`. A world's own kinds (`sown.rs`): `sown::AT`, `MANY`, `BLOCK`, `Kinds` (their block), `Turned`, `Scene::sown_told`, `Scene.sown_far` (those far off, by the tile), their programs `sown`, `sownFar`, `sownShade`. A world's stones (`stones.rs`): `BLOCK`, `ROWS`, `FORMS`, `Level`, `Kinds`, `slot` (a form's model at a level), `Scene::stones_told`, `Scene.stone_far`, their programs `stones`, `stoneFar`, `stoneShade`, `stonePainter`; `specks::Paints` (which paints a kind's pictures); `sway` (`Scene::supple_told`, `LIST`, `BYTES`).

Door sum: `c43f4d96`

## In and out

In: the rocks' grain (`forms::rocks::grain`); a kind's corners (a stone's nine numbers each, the others' twelve) and which makes each triangle; the things lying (`Lain`: its foot and size; its turn, light and ground's slope; its kind, its cover with its half of the planet and how snow lies there, its year's warmth), sorted by kind.

## How it is built

A thing's model is drawn whole for each one lying: a corner is as its maker leaves it (its place, its way out, its colour or its material's numbers), a thing lying is told with it (`Lain`: its foot and size; its turn, its light, its ground's slope; its kind, its cover and how snow lies there, its year's warmth). The program lays the model on its ground, paints it by its kind's own numbers, lays the season's snow on it, and lights it as the land. Two sets of programs, a stone's and the others', told apart by `Drawn`: a list of either reads the same corners' layout and binds its own block. Until 2026-12-23 a third set was today's game's (its rocks, its grass tuft, its 32 plants, the same on every world): gone since every kind is its world's own.

Who puts them there is a world flown over ([its page](a-world-flown-over.md): `desk/src/quarry.rs`, `desk/src/lying.rs`): the world's stones and its own kinds made on a job's thread with the grain's blocks, put on the card as they come; each beat the big things and the small ones of the tiles near (`world::strewn`) that are in view, not hidden behind hills or thick woods (`desk/src/sight.rs`, `Sight::shows`), and near enough to be a model (its ball, the sphere round it, at least so many pixels across: each kind's own, `sown::Turned`'s ways, `stones::LEVELS`) listed, sorted into a draw a kind. Where each lies on the chart is worked out with its tile, on the jobs' threads, for the chart it was asked on, and kept with it (`Onto`; here only for a tile made for another chart, or all at once): worked out each beat for each thing, for the view and again for the sun's maps, it took some 7 ms of each frame (17,000 things held round the eye, the owner's flight, 2026-12-21). Its beat's parts are timed for the developer's panel (`what lies: ...`). What the frame tells the program is the moment's (`world/src/moment/things.rs`: the rocks' paint by bedrock, how much grows on them, which side is shaded at this latitude, a metre's pixels, the eye's frame for the look's noises).

Past where its model is drawn a thing is drawn by its pictures (the programs `sownFar` and `stoneFar`, in the same pass): a square turned to the eye, as wide as its ball is seen, at its ball's near side's depth, each pixel read off the three pictures round the eye's way and lit as the model is (`made/specked`); it fades in where the model gives way, and out as it gets under a pixel or nears the end of its kind's reach (3 km for the big ones, 250 m for the small: told with each thing). The pictures (`specks.rs`): a layer a kind, 8 by 8 ways of 32 px, five sizes, painted once a world on the card, four times as fine then made smaller (the trees' `mean4`, `mean2`): a plant by `sprigged`, a stone by `stonePainter` with the rocks' grain (`Paints`), each side's own numbers in a list (`paintsOf`). Who tells: `desk/src/quarry.rs` paints two kinds a beat once the models are on the card; `desk/src/specked.rs` keeps the tiles of the things far off, the big ones' and the small ones', each made on a job's thread and kept on the card, moved onto the chart now as the trees' tiles are (`Tiles::moved`), shown while in view and not hidden ([a world flown over](a-world-flown-over.md)).

**A world's own kinds** (the plant maker's, docs/plant-maker-plan/08): low cacti, mushrooms, bushes, small plants, what is left on its ground (stumps, driftwood, uprooted and termites' mounds), made from the world's seed: the kinds of a thing's word that are no stone's, 0 to 42 as the rules number them, and 43 to 63 (its low cacti; those shown apart, `desk/src/sown.rs` `SHOWN` on). Their programs: `sown` (their models, `pass/sown_corners` with `sown/near`, painted and lit by `pass/plant`'s pixels), `sownFar` (their pictures, `sown/far`, its pixels `pass/specks`), `sownShade` (in the sun's maps, `sown/shade`, its pixels `pass/plantshade`). What they are is read from their block (`sownKinds`, `sown/kinds.wgsl`, filled by the world: `desk/src/sown.rs`): each kind's ball and scale, how it is turned (any way; a barrel's tip to the sun's side, away from the shade `u_shady`; a prickly pear's faces east and west), within its spread (a logistic draw of its own turn), and its look far off now, a flower's heads apart from its leaves (`sownHeads_`: its pictures hold where they are, its plant's sort colours them, as many as are open, half of it by night where they close), near each from its bud to whole, and shut by night (`sown/opens`); its year, its skin and its crown in the trees' list (`PLANTS_AT` + its kind); its pictures in the things' layers, at its kind's (`quarry::LAYERS`). A kind its world has not has its ball 0, and is drawn nowhere. A kind with a season (the mushrooms, slice 4) stands by each one's own number under the share of its year now (`sownNow`): from its first autumn rains to its first frosts where the year's warmth swings, the same share all year where it does not (between 2 and 8 °C either way, some of each), none in frost nor under snow.

Their depth is drawn first (`sown_early`, in the trees' `early` pass, the same pixels giving no colour), then they are lit in the trees' own pass where theirs is the nearest: a bush is a heap of cut-outs, each pixel lit once. A bush's leaf is a tree's spray cut by its own leaf's numbers and its stems a tree's bark (materials 55 and 56), which the plants' pixels had not: `shrubs.wgsl`, put in the made text by `tools/today/lean.mjs`, near, in their pictures and in the sun's maps. A small plant's frond, leaf, head and whorl are cards cut by its kind's numbers (`herbs.wgsl`, materials 60 to 63, put in the same way). A cholla's joints, their coat of spines and their fruit are cut and painted by its kind's numbers (`chollas.wgsl`, materials 69 to 71, asked before the small plants': a wider test there took them). A bush's kind, and a cholla's, is several plants, each with a model whole and a middle one of its own (`Own::plants`; the eight slots of the stones' forms, `stones::slot`): which plant one lying is goes by its own chance (`Sown::stand`). Whole from 150 pixels across, its middle one under 120, between the two both, each at its share of the pixels' chances (`sownShown`); its shadow by the middle one. A small plant of flowers on stems is one plant, at those two levels as well, changed at half those widths (`Own::nearer`, told in `sownKinds.ways`); one that only closes a field is drawn no farther than its own `Lying::far`. What it is told adds to its kind: 64 for a middle level, 128 for a plant the wind has shaped, which is turned to the lee of the wind the world always has where the eye is (`sownKinds.lee`, `bend::lee_on`, told as it turns). Its pictures are the grown one's. How many pixels across its model still is, and as which of today's kinds the snow and the cold hide it, are each kind's own (`sownKinds.ways`): the world lists its models to the width where the picture has wholly come in (`sownGiven`, `Sown::reach`), so nothing goes undrawn between. A kind of the world's own has its colours made for its star: the tint the world lays over today's green plants (`u_leaves`) is not laid over them.

**What grows moves in the wind** (`sway.wgsl`; docs/plant-maker-plan/21-the-wind.md, 2026-12-23): in the corners of the trees and of a world's own kinds near, a point is seen moved from where it stands at rest, by the grass's own wind and gusts (`u_wind`): its leaves most, each spray turned about where it is held (its card's `u`), its boughs less, by how far out they reach, its trunk hardly unless it is as thin as a sapling's (`supple.rs` `gives`; the owner, 2026-12-27), each as much as its kind is supple (`forms::flora::supple`), told by its place in the trees' list (`Scene::supple_told`, 8 KB a world; not told: still). It is painted, lit and shaded at rest, and the sun's maps have it at rest: shadows stay still. Their pictures farther off are moved as a whole, less and less from 110 to 170 m, still past that. How fast it goes along the wind is told in the picture's fourth channel (`swift.wgsl`, [smooth edges](smooth-edges.md)), which no other program writes but the land's (`frame::kept_swift`).

**The ground is darker under what grows** (the program `under`, 2026-12-25; docs/rust-plan/22-how-plants-look, PL3): after the scene, before the gate's lines, each of a world's own kinds drawn by its model lays a shade on the ground the depth holds under it: as much as its own pictures seen from above cover there, ragged as they are, at most 0.7, and only of the sky's share of the light, so that it is faint in full sun and plainer in shade. Never an oval. A bush's own leaves keep their light too: `pass_plant` reads what its corners carry (`keptOf_`, [plants made](plants-made.md)), the far pictures a half of it in their ways' fourth number. Each leaf of a bush has a tone of its own, one in seventeen worn at its tip, a fold and faint veins near (`sprayLeaf_`, by formula: no painted sheet).

**What stands takes its ground on its foot** (`foot.wgsl`; docs/rust-plan/20, G14, 2026-12-24): one rule for the stones, the trees' trunks, what grows and what a wood leaves, the gate and its DHD. Its ground's own colour, read under it from the coarsest kept ring (`groundKept_`), lies in the low places of the thing's own skin first (a stone's by its picture's height, a bark's by its dark, the gate's by how shut in it is), on what stands out last, so that it thins out up it by that skin's grain; specks thrown higher, a wash of its hue, its dust (`footed_`). Leaves take none.

**A world's own stones** (the plant maker's slice 5; `desk/src/stones.rs`): kinds 1 to 8, 11, 12 and 50 to 55 (`forms::things::STONES`), by programs of their own. Their models are in slots past the kinds (`stones::slot`: a kind's six forms, three levels each); which form one is, by a chance of its own; every other one its form's mirror image (`stoneLaid_`). Far off all of a kind are one of its forms, of middling depth (`Stone::afar`). Whole down to 130 pixels across, its middle level from there, each giving way to the other over 8 pixels by the same dither (25 until 2026-12-24: one stood there in dots for as long as one stood still) (`stoneLess_`, `desk::stones::LEVELS`), its pictures under 22. Their block (`stoneKinds`, `stones/kinds.wgsl`: eight rows a kind) tells their ball, colour, how each comes to lie on its slope (`stoneLaid_`, the same as `sim::met::laid`) and its skin (`stones/dressed.wgsl`: furrows and dark runs down it, ice's scratches, a desert's varnish, salt), its lichens and its moss; until their pictures are there they are plain, in their own colour. Marks run straight, never round it in waves.

**What they wear** (`draw/src/looks.rs`; docs/plant-maker-plan/23-rocks-painted-better.md): twenty-three looks of nine rocks and of ice, and the trees' five barks and their leaves' five insides beside them ([trees drawn](trees-drawn.md)), each a file of `draw/shaders/stones/looks/<rock>/`, a freshly broken and a worn picture each; which a kind wears is [its maker's](rocks-made.md) (`rocks::looks`). Those a world's kinds wear alone (`desk/src/dress.rs`), and where things live its lichens' and its moss's two each, are painted into an array of their own (`u_looks`, 512 points a side, 1.4 MB a layer with its half sizes), each by a program made for it alone (`look.<rock>.<letter>` in `programs.txt`, `Alone`), a layer a beat; a kind's tenth row then says which are its own, and `stones/dressed.wgsl` dresses it: `faced.wgsl` lays its rock's picture (a broken stone's face by face with chips off its edges, a worn or lumpy one's from three sides; beds, bands and rinds drawn straight through the stone), `grown.wgsl` what grows on it, lichens, then moss, whose pictures' height says what comes first, so that little or much grows from the same one. Its two mosses' colours are its world's own (`forms::pigment::mosses`). The painter of its far pictures does the same, with nothing growing; `stones/far.wgsl` lays its moss's colour over it. `stones/seated.wgsl` seats it, near and far: its ground's own colour, read from the kept rings, in a thin ragged line at its foot and as dust on what faces up.

**What is of ice** (`stones/ice.wgsl`; docs/rust-plan/20, 15, I5): flat broken faces cut through it at two sizes, as wide as it is big; its two pictures on the same stone, broken and eaten by frost; the years' beds straight through what stands. Light comes through it blue, the longer its way the bluer, only where the sun reaches the ice before it (`icedLight_`, by `falls`). What fell of it is of its ground's colour, the smaller the more, its dust on its flat tops: the owner's rule for all that breaks off ice.

Their shadows: what is big within a sun's map's reach is drawn into it after the trees, its depth alone (the programs `sownShade` and `stoneShade`, a stone by its middle level near, by its rough copy far: told no focal, so that a thing is its model there however far the eye is); in the near map the ferns and the stones over 0.45 m within 50 m too, in the far one only what is wider than 0.9 m ([trees drawn](trees-drawn.md), "Their shadows": `Scene::trees_shade_near`, `trees_shade_far` take them; `desk/src/lying.rs` `cast` lists them).

## What is modular

A kind of thing: its model and its number; nothing here. A rock's look: its file in `draw/shaders/stones/looks/<rock>/`, its line in `programs.txt`, its number in `forms::rocks::looks::PAINTED` and which stones wear it (`worn_by`).

## What must hold

- Each look is a program that binds nothing of its own and is none of a frame's: `a_look_is_a_program_of_no_frame`. No stone wears a picture that is not painted yet: `each_kind_is_told_its_pictures_once_they_are_painted` (in `desk`).

## Why so

Each kind is its world's own, so what it is comes from a block the world fills, never from a table in a shader's text ([a number](../recipes/a-number.md)). Its light, its snow and its haze are the trees' and the land's, today's: what differs is what it is. Today's models left on 2026-12-23 (the plan's step p3-12, the owner's "Yes, finish it"), in one commit that can be undone alone.

## Cost

A world's own kinds' pictures: a layer of 256 by 256, five sizes, two pictures (colour, ways): 0.70 MB a layer, four layers 2.8 MB, on every world (made once with the scene). Their block 1.3 KB. Not yet timed on the card.

On the ground at 2560 x 1440 (Direct3D 12): rocks, stones and plants by their models 0.17 ms; with their specks 0.41; a field of flowers stood in, 0.9 to 1.7 more (2026-12-27); the whole pass with the grass's blades and cards 0.77.

## State

Every thing is drawn by its world's own kinds or its stones, near by its model and past its model's reach by its pictures. A world's own kinds are drawn by programs of their own (`sown`, `sownFar`, `sownShade`): its low cacti, its mushrooms, its bushes (four plants a kind, each with its middle level), its small plants, what is left on its ground. A world's own stones are drawn by theirs (`stones`, `stoneFar`, `stoneShade`).

A thing out of the view, or hidden behind hills or thick woods, is left out: its model (`desk/src/lying.rs`) and its tile far off (`desk/src/specked.rs`) both ask the sight (`desk/src/sight.rs`).

The mushrooms throw no shadow (small things throw none, but the ferns, the reeds, a small termites' mound and the stones over 0.45 m). What each kind costs a frame: docs/plant-maker-plan/22-what-it-costs.md. Things shown apart (the Ascended Editor's) have no snow on them and are in the sun's maps from the first frame.

Not yet: a world's own kinds' pictures are not timed on the card.
