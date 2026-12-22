# Grass

## Job

The grass a world's ground grows: near, blades round the eye, patch by patch, in its ground's colour, bending in the wind and under whoever walks there; farther, as far as 750 m, cards of painted tufts in rings each twice as far out.

**Not its job**: the ground's own colour and relief ([ground](ground.md)); the tuft among the things, a model ([things drawn](things-drawn.md)); where trees and things stand ([where things stand](where-things-stand.md)); which kinds a world grows and where, made with its block ([a world's numbers](a-worlds-numbers.md), `numbers::grass`).

## Owns

- `forms/src/grass/mod.rs`
- `forms/src/grass/genes.rs`
- `forms/src/grass/paint.rs`
- `forms/src/grass/stems.rs`
- `forms/src/grass/seen.rs`
- `forms/tests/grass.rs`
- `world/tests/salts.rs`
- `world/src/turf.rs`
- `world/tests/turf.rs`
- `world/src/moment/meadow.rs`
- `draw/src/grass.rs`
- `draw/shaders/tufts.wgsl`
- `draw/shaders/pass/tufts.wgsl`
- `draw/shaders/pass/blades.wgsl`
- `draw/shaders/pass/blades_corners.wgsl`
- `draw/src/meadow.rs`
- `draw/shaders/pass/cards.wgsl`
- `draw/shaders/pass/cards_corners.wgsl`
- `draw/shaders/grass/grasses.wgsl`
- `draw/shaders/grass/tuft.wgsl`
- `draw/shaders/grass/blade_corners.wgsl`
- `draw/shaders/grass/blade_pixels.wgsl`
- `draw/shaders/grass/card_corners.wgsl`
- `draw/shaders/grass/card_pixels.wgsl`

**Door**: the far cards' pictures of a world's kinds of grass (`forms::grass`): `card_pictures` (kind k's `PER_KIND` at k × `PER_KIND` on, from its genes and its own seed), `card_sizes` and `smaller` (the pictures with their smaller ones), `KINDS` (`Kind`), `EACH`, `WIDE`, `HIGH`, `PER_KIND`; what a kind is seen as far off, measured on them: `seen_of`, `SLANTS`; today's nine, a yardstick, and for the desk till each world's own kinds are wired: `GRASSES` (`Row`, `genes`), `todays`. A world's own kinds' genes (`forms::grass::genes`, the plant maker's slice 1): `Grass` (`rows`: its eight rows of the world's block, `within`), `Family`, `Habit`, `Section`, `Head`, `RANGES` (`Ranges`), `TALLEST`, `MOST`, `ROWS`. `turf::Turf` (`new`, `patch`: a patch's numbers, none while its ground's squares are not there), `PATCH`, `BLOCK`, `NUMBERS`; `turf::pack_covers` (a square's covers in the two numbers its tufts read); `turf::ring` (`Ring`: a ring of the far grass), `Turf::cell` (a cell of it: its cards), `turf::CARD` (the eight numbers a card is told in), `CARDS_FROM`; what the frame tells the grass, the moment's own `meadow::Meadow` (`read`: the climate at the grass's own chart's middle, read again each time that chart is laid anew, every 6 km, since 2026-12-22, when it was the gate's alone; `give`: inside `world::moment`). On the card (`draw::meadow`): `Scene.meadow` (`Meadow`: `cell`, `tell`, `count`), `Scene::meadow_pictured`, `Scene::grass_seen` (each kind's seen shares, measured on its pictures, written into its rows of the world's block), `meadow_cell`, `meadow_told`; `RINGS`, `ACROSS`, `CELLS`, `CARDS`, `meadow::CARD` (a card's bytes on the card), `WORKED`, `each`, `first`, and the lists' names. On the card (`draw::grass`): `Scene.grass` (`Grass`: `give`, `tell`, `given`, `count`), `Scene::grass_given` (a tuft's blades, bent and plain, and the table of a patch's tufts, once), `Scene::grass_told` (the patches in view this frame, by bands); `TUFTS`, `PATCHES`, `ROOM`, `MANY`, and the lists' names. On the desk, [a world flown over](a-world-flown-over.md)'s `turfed::Turfed` and `meadowed::Meadowed`.

Door sum: `88c044a5`

## In and out

In: a world placed, the chart, its squares of land as they come (`worlds::Squares`). Out: a patch's 48 numbers, as the card's tufts read them (today's `TUFT_VS`: `a_patch` to `a_g9`): its corner on the chart and its middle's height; how its places map onto a grid of six by six heights (the grid's place = ab0 + A (x - x0, z - z0): A's columns, then ab0), then those heights, row by row; its covers at its four corners, packed in two numbers.

## How it is built

Today's `land.ts` `groundPatch` and `turf.ts` `make`: a patch is four metres a side on the chart, its corner a whole number of patches from the chart's middle. Its heights are the corners of the finest pieces' grid round it (the same grid one walks on: [a moment](a-moment.md), `Under::floor`), each read by the ground's rule (`Ground::bed`), so that its grass stands on the very triangles the land is drawn by; where those corners are too many (near a corner of the map's cube, where its steps shrink) or lie on two faces, the ground itself every fifth of the patch's side.

Its covers at its corners are read by a rule of the ground's own (`world/rules/ground.wgsl` `groundCovers`, [ground](ground.md): today's `coversAt`): each cover's share, their borders as soft as the choosing field changes over the patch's width; bare rock in a hot springs' field and where water bars grass; how far north the place is; how many of its woods' trees are left. A corner is read once a chart and shared by the four patches round it. They are packed as today's `packCovers`: the two covers that have the most of the square, how far north it is and how thinned its woods, and how much of the first at each corner, in 31sts.

**Near, blades** (today's `camera/turf.ts` `Turf`). The desk (`turfed.rs`) keeps the patches within 32 m of the eye, made as they come within reach (3 ms of them a beat at the most, the nearest first), and each beat tells the card those in view, in three bands by how far their middle is: to 11 m, to 20 m, to 32 m. The card then works out every tuft's numbers, once a frame, in a pass of its own before the things are drawn (`pass/tufts.wgsl`, a compute pass where today's game keeps a vertex shader's outputs; the text is today's `TUFT_VS` through the translator): 512 tufts a patch from a table (where each stands in its patch, its turn, its order: `seededRandom(5151, 3)`), each on its patch's grid of heights, of its cover's grass (its square's first or second cover by its place between the corners), in its ground's colour there (its cover's tone now, its meadow's, its dry patches', the tone of the ground's textures under its root), none on bare rock, snow, a wood's floor nor by the sea, fewer the farther. Sixteen numbers a tuft, in a list the blades then read one a tuft (`pass/blades*.wgsl`, today's `things-blades`): six blades a tuft (`seededRandom(5152, 3)`), bent ones in the first band, plain triangles farther, leaning with the wind and away from whoever walks there, a seed stem here and there. Where a blade fades (coming, going, thinning out) today's game covers some of a pixel's samples; with one sample a pixel here, a pixel of it is there or not, as many as it is faded.

What the frame tells them is the moment's (`moment/meadow.rs`): the climate at the grass's own chart's middle, read again each time that chart is laid anew (every 6 km; until 2026-12-22 once, at the gate) (`u_here`: its summer, its rain, how much colder a metre up, its dry edge), how much colder than its summer it is now (`u_drop`), the wind (`u_wind`: steady and light while a world has no weather, phase 7), who walks (`u_whoAt`: the eye's place on its ground on foot, nowhere in flight), the ship parked by the gate (nowhere: there is none yet), the world's grass colour (`u_grass`, the sky's). Where a tuft is, for its chance and its gusts, is told on the grass's own chart (`Under.grass`, `u_unrolled` the way from the chart now to it), laid anew only 6 km on: as the chart is laid anew every 1.5 km, no blade changes.

**The far cards' pictures** (`forms/src/grass/paint.rs`, `stems.rs`; today's `grassCards.ts` `cardPictures`, `stemsOf`, their rules kept), painted by the processor for each kind of grass, from its genes and its own seed (the plant maker's salts 6010 to 6012 with it, a picture's own by `seed_in`): four kinds of picture (one for each ring of cards: a patch one to eight metres wide seen from the side, one to eight rows of tufts), eight of each, 32 pictures of 128 by 64 texels a kind, kind k's at the card's layers k × 32 on; four bytes a texel (its blades' brightness, how far up its blade it is, how straw, each times its cover, and that cover). Its tufts stand by its habit: some in bunches (three a row in a picture of one row, fewer the more rows), a sod's spread evenly, a mat's wide and splayed, cushions in tight domes. Its blades by its genes: as many of a tuft's six as show; as wide as its width (wider the farther, as the near ones'); flat ones as wide as they look turned as they are (twisted, the more along them) and narrowing over their last `taper`, a keel's and a sedge's three edges less foreshortened, bristles and a rush's stems even to a point; leaning, the long soft ones drooping (by their length cubed over their stiffness); its dead ones straw, rolled; its seed stems' heads by their form (open and tight panicles, spikes, fingers, one-sided spikes, plumes, a sedge's dark spike, a rush's cluster under its tip, cotton), awned as it is. Each blade's edges worked out along two lines a texel high (today's four: as many as 32 pictures in some 16 ms allow); nothing over a picture's sides, no head past 0.96 of its height; each picture as bright on the whole. Till each world's own kinds are made, the desk paints today's nine as genes (`todays`), their layers 288 as before.

**What a kind is seen as far off** (`seen.rs` `seen_of`; the cards read today's nine's `SEEN0_` to `SEEN2_` till the world's block carries each kind's), measured on its pictures of the third ring, those its cards wear where they melt into its ground's colour: how much of that colour and of straw, at three slants of the eye, for the world's block (`Grass::rows`). As many cards cross a ray as stand there, as wide and as deep as they are drawn for the kind's thickness, bunches and height; each is met where its picture covers past the cut, as often as it does, and is then the colour the card gives it (its brightness, straw by its share); the tops of its blades the more, the more slanting the eye and the deeper the sward. Two numbers a slant are fitted to today's nine as the game showed them (grassSeen.ts, 2026-12-16): today's own pictures come within 0.028 of it.

**Far, cards** (today's `grassCards.ts` `FarGrass`). Past 32 m the grass is cards: squares turned to the eye, each a patch of painted tufts, in five rings (from 32, 64, 128, 256 and 512 m, each ending where the next begins, the last at 750 m), a ring's cells twice as wide as the last's (8 m in the first) and its cards twice as wide, so that as much grass stands on its ground at any distance for the same cost. The desk (`meadowed.rs`) keeps each ring's cells round the eye, 17 across at the most, each in the place its rows put it (one that comes takes the place of one left behind), made a few a beat, the rings taking turns, each one's nearest first (3 ms a beat). A cell is the processor's (`Turf::cell`): its ground read at 5 or 9 places a side, its covers at 2 or 4, then 256 cards (168 past the first ring), each anywhere in its share of the cell, on its ground, with its slope there and its one cover (most cells have but one: the rest of their places are left unread). The card works a cell's cards' numbers out once (the near tufts' pass, told they are far ones: `pass/tufts.wgsl` `far`), and again when the year has moved or the ground's textures have come; a cell told waits till a frame is really drawn. Those in view are drawn, side by side cells together (`pass/cards*.wgsl`, today's `things-cards`): each card with one of its grass's pictures for its ring, leaning with the gusts, coming and going between rings a part of each pixel at a time; a pixel of it under 0.45 of cover is left out (today's own cut where a pixel has one sample). What a ring is told (where it comes and goes, its pictures, how deep its patches) is in one block for all five: a card's ring is read off its width.

**Its programs' code** is today's game's as `tools/today/modules.mjs` made it, moved out of `draw/shaders/made/` into ours on 2026-12-22, nothing drawn changed, so that the plant maker's slice 1 can make it anew (the made ones are in its `TAKEN`, no longer written): `grass/grasses.wgsl` what the passes share (the nine grasses' numbers, which of them a tuft is of by its cover, how blades and cards are lit and how much of straw a card is seen as; `made/grassy` before), `grass/tuft.wgsl` a tuft's numbers (what its ground leaves shown cut out of its `main_` into a function of its own, to keep it under 100 lines), `grass/blade_corners.wgsl` and `grass/blade_pixels.wgsl` a blade's, `grass/card_corners.wgsl` and `grass/card_pixels.wgsl` a card's, each run by its pass (`pass/tufts.wgsl` and the four others). Past the cards and from high up, the grass's colour on the land is `grassed`, a rule of the ground's (`world/rules/grassSeen.wgsl`, [ground](ground.md)).

**A world's own kinds** (the plant maker's slice 1, 2026-12-22; docs/plant-maker-plan/02-grasses.md). Each kind's numbers are eight rows of the world's block (`grassKinds_`, forms::grass::genes `Grass::rows`), each cover's four slots beside them (`grassSlots_`: a kind, its share, the summers it grows in) and its kind under trees (`grassShade_`). A tuft takes its kind in `grassKindOf` (`grass/grasses.wgsl`): under its trees, as much as its wood is, its cover's shade kind; elsewhere one of its cover's slots whose summers hold its own (edges soft over some 3 °C), picked by their shares off a noise some 3 m across, so that kinds grow in patches; none where no kind grows (a world without one: today's views, whose blocks end before the grass). Its height, thickness and bunches are its kind's, its tint on its cover's plants' tone; its blades take their seed stems, dead share, width, lean, taper (today's meadow's narrowing by a taper of 0.3), twist, straw and heads' colours and how many of a tuft's six show from the same rows; a card its layer (its kind × 32), its seen shares and its straw. Past the cards, `grassed` (`world/rules/grassSeen.wgsl`) sees each grassy cover present at a pixel as its slots' kinds by their shares at that summer, with their own straw.

## What is modular

Another size of patch: `PATCH`. What a patch tells its tufts: its 48 numbers, which the card's program reads by place.

## What must hold

- A patch's grid of heights is its ground: its middle read off its grid's triangles is within centimetres of its middle's own height (2 cm round world 3000's gate): `a_patch_of_grass_has_its_ground`.
- A place's covers as the grass reads them are today's at 384 places of eight worlds, but for the few whose cover is another: `a_world_s_ground_is_today_s` ([worlds](worlds.md)).
- A kind's 32 pictures are the same by its genes and its seed, to the byte, painted whole or a part at a time: `a_kind_s_pictures_are_the_same_by_its_seed`; two seeds of the same genes apart (over a tenth of their texels' cover a quarter apart): `two_seeds_of_the_same_genes_are_apart`; bunches against a sod and bristles against flat blades apart: `habits_and_sections_are_apart`.
- No head is cut off at a picture's top, whatever its form and awns: `no_head_is_cut_off_at_the_top`; nothing over its sides: `nothing_over_a_picture_s_sides_nor_top`.
- A kind's 32 pictures are painted in 16 ms at the most on one thread (the middle of 18 kinds; timed by the test): `thirty_two_pictures_a_kind_are_painted_quickly`.
- Today's nine, given as genes, are seen far off within 0.04 of what the game showed of them (2026-12-16): `today_s_nine_as_genes_are_seen_as_today`.
- The grass's salts (6000 to 6019, docs/plant-maker-plan/01) are written only in its files and each once, none of them outside the block: `the_plant_maker_s_salts_are_its_families_own`.
- A square's covers are packed as today's, to the number, in its middle and at a place of it (200 made-up squares): `a_squares_covers_are_packed_as_today_s`, where today's answers are at hand.

## Why so

On the processor, as today: a patch's ground is the land's rule read at a few dozen places, which the card would have to work out again for every tuft.

The far cards' pictures are no longer today's, since 2026-12-22 (the owner: "It's a full rework": a world's own kinds replace today's nine fixed grasses): each kind's are painted from its genes and its own seed, no more from the fixed seeds 5153 and 5154; `the_grass_s_pictures_are_today_s` went with them. Today's nine, given as genes, are kept as a yardstick of the painter and of what a kind is seen as: today's own painter with other seeds than its own comes as far as 0.06 from what was read on screen of it, so 0.04 is held, not 0.03.

## Cost

86 µs a patch on one thread (256 patches round a gate in 22 ms). A kind's 32 pictures: some 9 ms on one thread (the middle of 18 kinds, 13 at the most, timed on 2026-12-22 with other work running), today's nine's 288 some 0.09 s; 16 kinds at the cap some 0.15 s. On the card, at 2560 x 1440 on the ground: the things' pass with the blades 0.68 ms (0.41 without), 0.77 with the cards too.

## State

2026-12-20: the blades near are drawn, as today's (the ground view beside today's taken with all it draws: the same grass, its seed heads, its bare patches, as far as 32 m). The cards farther off are drawn too (the meadow goes on among the trees, as today's). The grass throws no shadow in the sun's maps, as today's; its depth alone, which today's game draws for what stands before the gate's lights, comes with the gate. Not yet: a cell's ground is not handed on from its neighbours (each reads its own) and its covers' slopes are the ground's rule's own, not read off its big forms 8 to 32 m apart; the tufts' pass is not timed apart yet (it runs before the things' pass, outside the frame's list); the chart's move (`u_unrolled`) is told as none.
2026-12-22: its programs' code and `grassed` are ours, moved as they were (above): the same pictures to the byte.
2026-12-22: the shaders read each world's own kinds from its block (above), and the grass's climate is its own chart's.
2026-12-22: the far cards' pictures are painted from a kind's genes and its own seed, and what it is seen as far off is measured on them; the desk (`meadowed.rs`) paints its world's own kinds (`Mapped::grass`) on a job's thread, measures each one's seen shares and writes them into its rows of the block on the card (`Scene::grass_seen`); a world where no grass grows paints none.
