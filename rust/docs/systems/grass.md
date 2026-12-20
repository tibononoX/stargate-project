# Grass

## Job

The grass a world's ground grows: near, blades round the eye, patch by patch, in its ground's colour, bending in the wind and under whoever walks there; farther, cards of painted tufts (not yet).

**Not its job**: the ground's own colour and relief ([ground](ground.md)); the tuft among the things, a model ([things drawn](things-drawn.md)); where trees and things stand ([where things stand](where-things-stand.md)).

## Owns

- `forms/src/grass.rs`
- `forms/tests/grass.rs`
- `world/src/turf.rs`
- `world/tests/turf.rs`
- `world/src/moment/meadow.rs`
- `draw/src/grass.rs`
- `draw/shaders/tufts.wgsl`
- `draw/shaders/pass/tufts.wgsl`
- `draw/shaders/pass/blades.wgsl`
- `draw/shaders/pass/blades_corners.wgsl`

**Door**: the grasses and their far cards' pictures (`forms::grass`): `GRASSES` (`Grass`), `KINDS` (`Kind`), `card_pictures`, `EACH`, `WIDE`, `HIGH`, `PER_GRASS`, `LAYERS`. `turf::Turf` (`new`, `patch`: a patch's numbers, none while its ground's squares are not there), `PATCH`, `BLOCK`, `NUMBERS`; `turf::pack_covers` (a square's covers in the two numbers its tufts read). On the card (`draw::grass`): `Scene.grass` (`Grass`: `given`, `count`), `Scene::grass_given` (a tuft's blades, bent and plain, and the table of a patch's tufts, once), `Scene::grass_told` (the patches in view this frame, by bands); `TUFTS`, `PATCHES`, `ROOM`, `MANY`, and the lists' names. On the desk, [a world flown over](a-world-flown-over.md)'s `turfed::Turfed`.

Door sum: `aca9f267`

## In and out

In: a world placed, the chart, its squares of land as they come (`worlds::Squares`). Out: a patch's 48 numbers, as the card's tufts read them (today's `TUFT_VS`: `a_patch` to `a_g9`): its corner on the chart and its middle's height; how its places map onto a grid of six by six heights (the grid's place = ab0 + A (x - x0, z - z0): A's columns, then ab0), then those heights, row by row; its covers at its four corners, packed in two numbers.

## How it is built

Today's `land.ts` `groundPatch` and `turf.ts` `make`: a patch is four metres a side on the chart, its corner a whole number of patches from the chart's middle. Its heights are the corners of the finest pieces' grid round it (the same grid one walks on: [a moment](a-moment.md), `Under::floor`), each read by the ground's rule (`Ground::bed`), so that its grass stands on the very triangles the land is drawn by; where those corners are too many (near a corner of the map's cube, where its steps shrink) or lie on two faces, the ground itself every fifth of the patch's side.

Its covers at its corners are read by a rule of the ground's own (`world/rules/ground.wgsl` `groundCovers`, [ground](ground.md): today's `coversAt`): each cover's share, their borders as soft as the choosing field changes over the patch's width; bare rock in a hot springs' field and where water bars grass; how far north the place is; how many of its woods' trees are left. A corner is read once a chart and shared by the four patches round it. They are packed as today's `packCovers`: the two covers that have the most of the square, how far north it is and how thinned its woods, and how much of the first at each corner, in 31sts.

**Near, blades** (today's `camera/turf.ts` `Turf`). The desk (`turfed.rs`) keeps the patches within 32 m of the eye, made as they come within reach (3 ms of them a beat at the most, the nearest first), and each beat tells the card those in view, in three bands by how far their middle is: to 11 m, to 20 m, to 32 m. The card then works out every tuft's numbers, once a frame, in a pass of its own before the things are drawn (`pass/tufts.wgsl`, a compute pass where today's game keeps a vertex shader's outputs; the text is today's `TUFT_VS` through the translator): 512 tufts a patch from a table (where each stands in its patch, its turn, its order: `seededRandom(5151, 3)`), each on its patch's grid of heights, of its cover's grass (its square's first or second cover by its place between the corners), in its ground's colour there (its cover's tone now, its meadow's, its dry patches', the tone of the ground's textures under its root), none on bare rock, snow, a wood's floor nor by the sea, fewer the farther. Sixteen numbers a tuft, in a list the blades then read one a tuft (`pass/blades*.wgsl`, today's `things-blades`): six blades a tuft (`seededRandom(5152, 3)`), bent ones in the first band, plain triangles farther, leaning with the wind and away from whoever walks there, a seed stem here and there. Where a blade fades (coming, going, thinning out) today's game covers some of a pixel's samples; with one sample a pixel here, a pixel of it is there or not, as many as it is faded.

What the frame tells them is the moment's (`moment/meadow.rs`): the climate at the chart's middle, read once at the gate (`u_here`: its summer, its rain, how much colder a metre up, its dry edge), how much colder than its summer it is now (`u_drop`), the wind (`u_wind`: steady and light while a world has no weather, phase 7), who walks (`u_whoAt`: the eye's place on its ground on foot, nowhere in flight), the ship parked by the gate (nowhere: there is none yet), the world's grass colour (`u_grass`, the sky's).

**The far cards' pictures** (`forms/src/grass.rs`; today's `grassCards.ts` `cardPictures`, `stemsOf`), painted by the processor: nine grasses (a meadow's, an alpine turf, a wood's floor, an open woodland's, a steppe's, a savanna's, a tundra's, a wet meadow's, a salt marsh's), four kinds of picture each (one for each ring of cards: a patch one to eight metres wide seen from the side, one to eight rows of tufts), eight of each: 288 pictures of 128 by 64 texels, four bytes a texel (its blades' brightness, how far up its blade it is, how straw, each times its cover, and that cover). A picture's blades by the near ones' own rules (their width, their lean, their seed stems and their dead by their grass's numbers), those behind first, each one's edges worked out along four lines a texel high; each picture as bright on the whole.

## What is modular

Another size of patch: `PATCH`. What a patch tells its tufts: its 48 numbers, which the card's program reads by place.

## What must hold

- A patch's grid of heights is its ground: its middle read off its grid's triangles is within centimetres of its middle's own height (2 cm round world 3000's gate): `a_patch_of_grass_has_its_ground`.
- A place's covers as the grass reads them are today's at 384 places of eight worlds, but for the few whose cover is another: `a_world_s_ground_is_today_s` ([worlds](worlds.md)).
- The far cards' 288 pictures are today's to the byte: `the_grass_s_pictures_are_today_s`, where today's answers are at hand.
- A square's covers are packed as today's, to the number, in its middle and at a place of it (200 made-up squares): `a_squares_covers_are_packed_as_today_s`, where today's answers are at hand.

## Why so

On the processor, as today: a patch's ground is the land's rule read at a few dozen places, which the card would have to work out again for every tuft.

## Cost

86 µs a patch on one thread (256 patches round a gate in 22 ms). The 288 pictures: 0.14 s on one thread. On the card, at 2560 x 1440 on the ground: the things' pass with the blades 0.68 ms (0.41 without).

## State

2026-12-20: the blades near are drawn, as today's (the ground view beside today's taken with all it draws: the same grass, its seed heads, its bare patches, as far as 32 m). Not yet (plan, part 06, step h, 4): the cards farther off (past 32 m the ground is bare of grass), the grass's shadows; the tufts' pass is not timed apart yet (it runs before the things' pass, outside the frame's list); the chart's move (`u_unrolled`) is told as none.
