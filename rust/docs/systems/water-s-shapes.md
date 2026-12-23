# The shapes water makes

## Job

What water and frost cut into the land between the map's valleys and a stone's size: gullies down every slope, small ones running into large ones.
**Not its job**: the map's own valleys and rivers ([water and rivers](water-and-rivers.md)); hills, ranges, craters ([relief](relief.md)); what the ground is made of ([the ground](ground.md)).

## Owns

- `world/rules/gullies.wgsl`

**Door**: `gulliesOf` (which size, where, the slope there, a pixel's width; out: m over their mean and their own slope), called by `reliefOf` and `reliefSlopes` alone; `gullyUp_`, the way up, told by whoever asks for the relief (none told: no gullies).

Door sum: `4fd0bfc1`

## In and out

In: a place, a step from the eye, m; the slope the larger sizes gave the land there (`along_`); `world_.gullies_`. Out: m, and rise over run.

## How it is built

- Five sizes, some 1,240, 510, 235, 125 and 60 m from trough to trough, on five of the relief's own lattices with seeds of their own (3110 on). Each cell's corner holds a phase; round a place the eight corners' waves, lying across the slope, are mixed as turns (cosine and sine apart, then made one long), so that a trough bends into the next cell's rather than ending.
- Each size runs down the slope the larger ones left, the larger gullies' sides too: so small ones branch from large ones. The two widest are cut before the 860 m crests and the 620 m hills, the three finer after, so that they run down those too.
- Their way down turns over some width of a crest's top (`crestWide_`) and over a whole trough's foot (`gullyWay_`), never at once: at a sharp top the land itself had a step.
- A trough is sharp at its foot and round between: water cuts, the slope between creeps; rounder where soil is thick (`round_`). As deep as 0.18 to 0.24 of its width times the slope, none under a slope of 0.05, all from 0.32.
- As much land over its mean as under it, and each size gone once a pixel is too wide for it (`lost`): the land seen from far stands where it stood.
- They count in the slope that holds the finer sizes (`held_`): a gullied side is not made rough twice.

## What is modular

How deep each size is: `GULLY_DEEP_`; its lattice: `GULLY_LAT_`; how many troughs to a cell: `GULLY_TURNS_`. A world's share of them all: `numbers::gullies_of` (1 where it has water, 0.6 on a dry world under some air, none without air).

## What must hold

- Over 100 m, the land they cut rises and falls far less down the slope than across it, and stands as high on the whole: `gullies_run_down_the_slopes` (world/tests/today.rs).
- Their slopes, written out for the far light, are near their heights' own: `the_gullies_slopes_are_near_their_heights`.
- The card and the processor give the same land with them: `the_card_answers_as_the_processor` ("living with its ranges").
- Today's land has none (`Facts::ranges` off, `desk --old-look`): `the_relief_is_today_s`.

## Why so

rust-plan/13, step 6, N2: the land between the map's cells and a stone was random swells, with no way for water to leave it: dimples from 12 km, blobs of rock and grass from the ground. A true erosion needs a place's neighbours; the idea of waves that follow the slope gives its look at one point alone: Clay John's "Eroded Terrain Noise" (2018), taken further by Felix Westin (2023) and Rune Skovbo Johansen (blog.runevision.com, January and March 2026). Read as prose, their code not used: ours is in the planet's own space, with its slope written out, its mean kept.

## Cost

Processor: a point in the mountains 1,090 ns alone and 228 in eights, some three times what it was (347 and 78): `how_long_a_point_takes`. Card: with the rest of step 6, in the plan's [what was built](../../../docs/rust-plan/13-one-flow-from-space/what-was-built.md).

## State

Works. Against the land drawn by its heights alone (`--reference=heights`) over world 3000's mountains (22.7 N, 40.9 W, noon), 1 to 100 km: 0.56 to 2.25 by the parts' means, as before them (0.58 to 2.24).
Its far slopes are up to half off by the gullies' share alone at single points (their way down is taken as straight over a gully's width); not seen in the comparison above.
