# The shapes water makes

## Job

What water, ice and frost cut into the land between the map's valleys and a stone's size: the spurs of its mountains and the side valleys between them; gullies down every slope, small ones running into large ones; their fans on low flat ground; the cliffs of its hard layers of rock, with the slopes of fallen stones under them.
**Not its job**: the map's own valleys and rivers ([water and rivers](water-and-rivers.md)); hills, ranges, craters ([relief](relief.md)); what the ground is made of ([the ground](ground.md)).

## Owns

- `world/rules/gullies.wgsl`
- `world/rules/ledges.wgsl`

**Door**: `gulliesOf` (which size, where, the slope there, a pixel's width; out: m over their mean and their own slope), and `ledgesOf` (its height, how steep, how far along two soft lattices, a pixel's width; out: m, and how much steeper, a share), called by `laid_` (relief.wgsl) alone; `spursOf` (where, the way up the slope of its map's square there, how deep they are and how that grows as one climbs, a pixel's width; out: the same, and what the finer sizes run down), called by its `roughened_` alone; `gullyUp_`, the way up, told by whoever asks for the relief (none told: no gullies, no spurs).

Door sum: `4fd0bfc1`

## In and out

In: a place, a step from the eye, m; the slope the larger sizes gave the land there (`along_`); `world_.gullies_`, `world_.spurs_`. Out: m, and rise over run.

## How it is built

- Five sizes, some 1,240, 510, 235, 125 and 60 m from trough to trough, on five of the relief's own lattices with seeds of their own (3110 on). Each cell's corner holds a phase; round a place the eight corners' waves, lying across the slope, are mixed as turns (cosine and sine apart, then made one long, fading by one smooth sum where they cancel out), so that a trough bends into the next cell's rather than ending. The place's own turn and each axis's are the same for all eight, so they are worked out once and turned by (`turnedBy_`).
- Each size runs down the slope the larger ones left, the larger gullies' sides too: so small ones branch from large ones. The two widest are cut before the 860 m crests and the 620 m hills, the three finer after, so that they run down those too.
- Their way down turns over some width of a crest's top (`crestWide_`) and over a whole trough's foot (`gullyWay_`), never at once: at a sharp top the land itself had a step.
- A trough is sharp at its foot and round between: water cuts, the slope between creeps; rounder where soil is thick (`round_`), and as wide as what looks can hold: a mesh's points either side of a sharp foot drew it as a saw. As deep as 0.18 to 0.24 of its width times the slope, none under a slope of 0.05, all from 0.32.
- A fan: where the land is low among its hills and lies 2 to 8 % steep, a trough's line goes on as a low rise, a few metres over some hundreds, what the gully carried down.
- Hard layers: the land's own height is laid in layers of 52 m, and of 14 within those, each with its own hardness, tilted and bent by up to some 15 m in 100. On a slope over some 35 % (all of it from 67), a hard one's middle third stands up to four times as steep, its foot and its top lie back. Which show changes along the slope, so that a cliff is some hundred metres long, ends, and another begins higher or lower: no line runs round a hill (the owner's rule: no contour-line patterns). `cliff_` and `scree_` tell the ground's paint where the cliff is and where its stones fall.
- As much land over its mean as under it, and each size gone once a pixel is too wide for it (`lost`): the land seen from far stands where it stood.
- The mountains' side valleys and the spurs between them (`spursOf`; 9c, s; by the squares' own slope since rust-plan/18, A5): one size more of the same waves (`waveOf_`), 2.6 km from one to the next, down the sides of the ridges the map's squares have (`uphill_`: [relief](relief.md)). They are turned over: two sides meet in a sharp ridge, a valley's floor is round, as ice leaves it. Cut into the side, none standing over it. Seven tenths of what the place stands over its stream's bed (which goes from square to square no faster than a valley's side: [the tiles](tiles-of-the-map.md)), never as much as `world_.spurs_` (`numbers::SPURS`); none where the land lies flat nor on a ridge's very top, where the slope turns about, all of it from a slope of 0.4. The round hills of 1.9 km and under are a tenth of today's there (`hillsBy_`): these are what one saw over all its sides.
- Two things that spoiled them (2026-12-23). Wider spurs, 5.3 km: their way down turns within their own width, and they stood in petals round each peak and as the teeth of a comb along each range, from 55 to 150 km up. And rows of teeth along the ridges, near: thin fins, which a mesh's points hit or missed. A way down that swings from one side of a ridge to the other sweeps a wave that follows it. So the spurs go by the squares' own slope, which only turns about on a ridge, with waves that are the same turned about (`waveOf_`'s `even`), and there are none on its very top. The gullies have none on a spur's very ridge (`spurred_`), a third on a crest's (`calm_`), and take a little of its slope only: with more, a ridge seen from 2 m up stood as a saw. The hard layers' cliffs, whose faces are 5 to 20 m wide, are gone from a mesh whose cells cannot hold them (`lost(px, 0.3 * L)`): they stood as rows of dashes. How far a mesh's cell is from the land at its middle is held by a test (`today.rs`, `a_mesh_draws_no_teeth_on_the_mountains`). And a spur counts as steep on its top as on its sides in what holds the finer sizes (`gulliesSq_`), which stood whole along it.
- They count in the slope that holds the finer sizes (`held_`): a gullied side is not made rough twice.

## What is modular

The layers: `LAYER_`, and how many are hard, in `ledgesOf`. How deep each size is: `GULLY_DEEP_`; its lattice: `GULLY_LAT_`; how many troughs to a cell: `GULLY_TURNS_`, `SPUR_TURNS_`. A world's share of them all: `numbers::gullies_of` (1 where it has water, 0.6 on a dry world under some air, none without air).

## What must hold

- Over 100 m, the land they cut rises and falls far less down the slope than across it, and stands as high on the whole: `gullies_run_down_the_slopes` (world/tests/today.rs).
- Their slopes, written out for the far light, are near their heights' own: `the_gullies_slopes_are_near_their_heights`.
- The spurs' slopes too; they are cut into the mountains, and set their land 1.7 km apart by more: `the_spurs_slopes_are_near_their_heights_and_are_cut_into_the_land`.
- Hard layers stand as cliffs on steep slopes alone, over a small part of them, and leave the land as high on the whole: `hard_layers_stand_as_cliffs_on_steep_slopes`.
- No steps in the land, a few millimetres to a side: `the_land_has_no_steps` (it had thin tears of up to 1.7 m where a gully forked, its way switched at once from one sum to another, 2026-12-23).
- The card and the processor give the same land with them: `the_card_answers_as_the_processor` ("living with its ranges").
- Today's land has none (`Facts::ranges` off, `desk --old-look`): `the_relief_is_as_its_long_sums_have_it`.

## Why so

rust-plan/13, step 6, N2: the land between the map's cells and a stone was random swells, with no way for water to leave it: dimples from 12 km, blobs of rock and grass from the ground. A true erosion needs a place's neighbours; the idea of waves that follow the slope gives its look at one point alone: Clay John's "Eroded Terrain Noise" (2018), taken further by Felix Westin (2023) and Rune Skovbo Johansen (blog.runevision.com, January and March 2026). Read as prose, their code not used: ours is in the planet's own space, with its slope written out, its mean kept.

## Cost

Processor: a point in the mountains some 1,100 ns alone and 200 in eights (`how_long_a_point_takes`, the best of three runs with the machine at other work, 2026-12-23), 355 and 78 without them; 1,670 and 300 as first written, eight sines and cosines a size. A world settles as fast as before them (22 s, world 3000, 640 x 360). Card: with the rest of step 6, in the plan's [what was built](../../../docs/rust-plan/13-one-flow-from-space/what-was-built.md).

## State

Works. Against the land drawn by its heights alone (`--reference=heights`) over world 3000's mountains (22.7 N, 40.9 W, noon), 1 to 100 km: 0.56 to 2.25 by the parts' means, as before them (0.58 to 2.24).
Its far slopes are up to half off by the gullies' share alone at single points (their way down is taken as straight over a gully's width); not seen in the comparison above.
