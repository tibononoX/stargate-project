# Grass

## Job

The grass a world's ground grows: near, blades round the eye, patch by patch; farther, cards of painted tufts. Begun: so far, what the processor makes of it, the patch of ground its tufts stand on.

**Not its job**: the ground's own colour and relief ([ground](ground.md)); the tuft among the things, a model ([things drawn](things-drawn.md)); where trees and things stand ([where things stand](where-things-stand.md)).

## Owns

- `world/src/turf.rs`
- `world/tests/turf.rs`

**Door**: `turf::Turf` (`new`, `patch`: a patch's numbers, none while its ground's squares are not there), `PATCH`, `BLOCK`, `NUMBERS`; `turf::pack_covers` (a square's covers in the two numbers its tufts read).

Door sum: `e1f24a4b`

## In and out

In: a world placed, the chart, its squares of land as they come (`worlds::Squares`). Out: a patch's 48 numbers, as the card's tufts read them (today's `TUFT_VS`: `a_patch` to `a_g9`): its corner on the chart and its middle's height; how its places map onto a grid of six by six heights (the grid's place = ab0 + A (x - x0, z - z0): A's columns, then ab0), then those heights, row by row; its covers at its four corners, packed in two numbers.

## How it is built

Today's `land.ts` `groundPatch` and `turf.ts` `make`: a patch is four metres a side on the chart, its corner a whole number of patches from the chart's middle. Its heights are the corners of the finest pieces' grid round it (the same grid one walks on: [a moment](a-moment.md), `Under::floor`), each read by the ground's rule (`Ground::bed`), so that its grass stands on the very triangles the land is drawn by; where those corners are too many (near a corner of the map's cube, where its steps shrink) or lie on two faces, the ground itself every fifth of the patch's side.

Its covers at its corners are read by a rule of the ground's own (`world/rules/ground.wgsl` `groundCovers`, [ground](ground.md): today's `coversAt`): each cover's share, their borders as soft as the choosing field changes over the patch's width; bare rock in a hot springs' field and where water bars grass; how far north the place is; how many of its woods' trees are left. A corner is read once a chart and shared by the four patches round it. They are packed as today's `packCovers`: the two covers that have the most of the square, how far north it is and how thinned its woods, and how much of the first at each corner, in 31sts.

## What is modular

Another size of patch: `PATCH`. What a patch tells its tufts: its 48 numbers, which the card's program reads by place.

## What must hold

- A patch's grid of heights is its ground: its middle read off its grid's triangles is within centimetres of its middle's own height (2 cm round world 3000's gate): `a_patch_of_grass_has_its_ground`.
- A place's covers as the grass reads them are today's at 384 places of eight worlds, but for the few whose cover is another: `a_world_s_ground_is_today_s` ([worlds](worlds.md)).
- A square's covers are packed as today's, to the number, in its middle and at a place of it (200 made-up squares): `a_squares_covers_are_packed_as_today_s`, where today's answers are at hand.

## Why so

On the processor, as today: a patch's ground is the land's rule read at a few dozen places, which the card would have to work out again for every tuft.

## Cost

86 µs a patch on one thread (256 patches round a gate in 22 ms).

## State

Begun on 2026-12-20: the patch and its covers. Not yet (plan, part 06, step h, 4): the tufts' numbers worked out by the card, the blades, the cards farther off.
