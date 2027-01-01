# The land on the card

## Job

A world's map and squares put on the card; its pieces made there, each into its slot; the pages of their finer relief.
**Not its job**: which ([the land's pieces](the-lands-pieces.md)); drawing the land in the window ([land](land.md)).

## Owns

- `draw/src/ground.rs`
- `draw/src/squares.rs`
- `draw/src/pages.rs`
- `desk/src/allowed.rs`
- `draw/shaders/finer.wgsl`
- `draw/shaders/pass/make.wgsl`
- `draw/shaders/pass/make_heights.wgsl`
- `draw/shaders/pass/make_fine.wgsl`
- `draw/shaders/pass/make_slopes.wgsl`
- `draw/shaders/pass/pages.wgsl`
- `draw/shaders/pass/pages_corners.wgsl`
- `world/rules/north.wgsl`

Its maker's rule is today's: `made/pass_maker`.

**Door**: `desk::allowed::Allowed` (`given`, `counted`, `learns`, `most`, `shadow_waits`), `Scene::land` (each beat: squares put on the card, pieces and pages made), `Scene::lacks_land` (whether what makes them, `MADE_WITH`, is not there yet: told to its `Land` before each beat, which asks for none till then), `Scene::live` (a view's land made here; in a scene drawn beside another's, `Scene::new_beside`, without its pages), `Scene::whole_land` (its pages, its grass's lists and room for all its pieces made, once they may be wanted; what it lacks for it made on a job's thread first, `Scene::whole_asked` and `WholeAsked::make`, then put in its place, `Scene::whole_given`: 1 ms in a frame, not 66), `Scene::room_for` (its pieces' lists made longer, what they held kept, in the beat its land's room grew: `Land::room`); `Ground` (`new`: its pages all, or one alone, room for so many pieces; `squares`, `make`, `pages`), `Makes`, `MOST`, `SQUARES`, `map_cubes` and `MAPS` (a world's map on the card's cubes: another world's too, its ground baked from afar); `Pages` (`new`, for as many as its land holds, `make`), `WHICH`; in a shader `finer_`, and `slopesKept_`, `freshKept_` of `bound.wgsl`.

Door sum: `79583156`

## In and out

In: a `Placed`, its `Squares`, the lists `making` and `paging`. Out: the pictures and lists the land's programs bind: `u_map`, `u_water`, `u_climate`, `u_tiles`, `u_where`, `u_atlas`, `u_slopes`, `u_pages`, `u_rises`, `u_fresh`. False where a program is still missing. Through `Scene::land`. `u_water`'s fourth number, none on the map, holds its lake districts' share of lake, as less than nothing, for what is seen of their lakes from too high for them to be drawn (`world/rules/fromHigh.wgsl` `pondsOnMap`; read as none everywhere else).

## How it is built

- Squares: each slot's layers written as its square comes, its place told in `u_where`, a byte a place.
- A piece, three steps, each a pass that draws all the frame's pieces at once and writes a list (until 2026-12-31 they were run, `dispatch`: wgpu then has the card wait after each piece of each step): `heights` (35 by 35, its own and its parent's), `fine` (67 by 67, and its rivers), `slopes` (65 by 65); worked out in `making`, copied into its slot: 16 a frame as one plays (`MOST`), 48 in one that nobody sees (`MOST_HURRIED`, what there is room for). Lists lie piece after piece.
- A page: the quarter's own grid drawn flat over it (`pages_corners`), or from high up a piece's four, a fourth of it each (`Paging::parts`), each point the slopes its mesh does not hold (`finer_`) and how much higher the land stands than it, once a half size, as a pixel that wide would see it. 16 bits a way, 16 the height; on a world without air, beside it, how fresh its craters are, 8 bits.
- **What a frame may make of it** (`desk/src/allowed.rs`, ticket 258): 16 pieces, 4 pages, 131,000 places baked for afar and 4 tiles of the near ground at the most, each its own number, and the land drawn again for its own shadow as soon as 30 ms have gone by. All that at once is more than some cards can do in a frame. So what one of each takes is learned from the card's own times (`Laps::pieces`, `paged`, `shadows`, `tiles`, `baked`: a stretch a kind, with how many it made); while all of it fits beside what is drawn, in a sixtieth of a second, each has its most; where it does not, every kind's is less by the same share, of what was lately asked for, 5 ms of it a frame at the least, and the shadow waits longer. Not on a loading screen, nor in a picture without a window: all their most. How many of each were made is in a run's log (`land`, [the profiler](profiler.md)).
- The height is laid in the packed picture, metres, for the covers, the snow's line and the rock's (`fromHigh.wgsl` `finerHere`): read from the piece's own page, and as it turns into its parent from its parent's: a page higher up lies over a coarser mesh, and told hills tens of metres off. A piece just too fine for a page takes its parent's as far as it has turned into it: nothing of its own shows. 60,000 where neither is there (the three coarsest depths; a page not made yet), and then the pixel works it out itself, as every pixel did before 2026-12-23. Its way north is told by one number there, not two, to make room (`north.wgsl`).
- `pack` reads them by a pixel's width along the chart's axes, as today measures it; from the parent's page as it turns into it.

## What is modular

What a page keeps: a number more in `Finer`, a texture in `pages.rs`, its reader in `bound.wgsl`.

## What must hold

- A card that keeps up makes all it ever did; one that falls behind makes less a frame, never none, and all of it again once it has room: `a_card_that_keeps_up_makes_all_it_ever_did`, `one_that_falls_behind_makes_less_a_frame_and_never_none`, `all_its_most_again_once_the_card_has_room`, `dear_shadows_are_drawn_less_often`.
- The ground seen from high up has all its pages: `the_ground_seen_from_high_up_has_all_its_pages`.

## Why so

- Slopes are kept, not colours: those hang on the season and on what is near; they cost little once the slopes are there.
- The three coarsest depths, wide on the screen from space, have no page: one would be coarser than a pixel. `coarse` works their relief out where it is seen, in a pass over the window: in their own drawing, so heavy a program ran again along each small triangle's edges, 2.8 ms more; in the others' program, its mere presence slowed them all by 2.5.
- Today's relief turns from a piece's into its parent's by the pixel; two pages mixed do not, quite: the mixing (`pow 0.7`), the pages' points a pixel (1.2) and the rays' sharpness (0.7 of a size) are those nearest today's, tried on a moon.

## Cost

2026-12-17, RTX 4060 Ti, 2560 x 1440, ms for the land, before pages and with them: 37 km up 13.2 and 8.3; a moon from 12 km 17.2 and 4.6; 1 km 7.9 and 7.2. Pages: 542 MB on a world with air, 634 without (2026-12-23: 256 points a side, slopes 361, heights 181, the freshness of its craters 92 more); none in a scene drawn beside another's till they may be wanted (`Land::pages_soon`; seed 107's moons wanted none from 300 km over their ground). A world there with all it needs, its programs kept: 1 to 1.5 s.

## State

Works. A moon's small craters are up to 3 of 255 from today's in 99.9 % of pixels, 4 by Vulkan.
