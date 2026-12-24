# A world on the card

## Job

A world drawn whole by what each moment tells: its air's tables, the sky's picture, the northern lights, its ground's textures made by the card, and what comes back of them.
**Not its job**: the passes of a frame ([the frame list](frame-list.md)); its land ([the land on the card](the-land-on-the-card.md)); what a moment is ([a moment](a-moment.md)).

## Owns

- `draw/src/whole.rs`
- `draw/src/tables.rs`
- `draw/src/aurora.rs`
- `draw/src/paint.rs`
- `draw/src/rings.rs`
- `draw/src/globed.rs`
- `draw/src/sunseen.rs`
- `draw/src/counted.js`
- `draw/shaders/pass/sunseen_corners.wgsl`
- `draw/shaders/pass/sunseen.wgsl`
- `draw/src/shafts.rs`
- `draw/shaders/shafts.wgsl`
- `draw/shaders/pass/rays.wgsl`
- `draw/shaders/pass/shafts.wgsl`
- `draw/shaders/rings.wgsl`
- `draw/shaders/pass/ring.wgsl`
- `draw/shaders/pass/many.wgsl`
- `draw/shaders/pass/skylight.wgsl`
- `draw/shaders/pass/skyview.wgsl`
- `draw/shaders/pass/aurora.wgsl`
- `draw/shaders/pass/over.wgsl`
- `draw/shaders/pass/paint.wgsl`
- `draw/shaders/pass/halve.wgsl`
- `draw/shaders/pass/globed.wgsl`
- `desk/tests/rings.rs`

Their sums are today's: `made/pass_many` and so on ([today's shaders](todays-shaders.md)).

**Door**: `Scene::over`, `Scene::stars`, `Scene::told`, `Scene::sent`, `Scene::beside` (other worlds' scenes' colours and depths, up to `scene::BESIDE`, `Scene::as_drawn`, laid in before its sky, the nearest pixel by pixel: [a world flown over](a-world-flown-over.md)), `Scene::beside_airs` (which of its sky's planets each is, for the ring of its air), `Scene::new_beside` (one drawn only to be laid into another's: its colour and its depth, none of `pictures::NOT_BESIDE` nor the passes that read or write them, an airless world's sky none; `Pictures::new`'s `lean`; its land lean: no pages, no grass's lists, till `Scene::whole_land`, [the land on the card](the-land-on-the-card.md)), `Scene::take_over` (one drawn beside made whole as the one drawn, its land too, what the one before kept of its frames handed to it), `Scene::painted`, `Scene::kept_ground`, `Scene::tiles_painted` (for timings), `Scene::ground_anew`, `Scene::globe`, `Scene::globe_read`, `Scene::globe_kept` (its ground as another world's is kept), `Scene::bake_elsewhere` (another world's ground baked by its program), `Scene::sky_grounds` (the sky's bodies' grounds put in its places); `shafts::told`, `shafts::made_blind`, `shafts::Block`, `shafts::SCREEN`, `shafts::topology`; `sunseen::SunSeen` (`new`, `ask`, `counting`, `draw`, `copy`, `sent`, `back`; `seen`), `sunseen::spots_of`, `sunseen::in_window`, `sunseen::POINTS`; `Tables`, `Aurora`, `Paint`, `Globed` (`new`, `bake`, `cube`, `read`, `kept`; `FORMAT`, `SIDE`, `SMALL`, `LEAST`, `levels`), `SkyGrounds` (`new`, `put`), `mean_of` (what a ground's faces reflect on the mean), `Rings` (`new`, `beat` (told whether none of the land is waited for), `anew`, `whole`, `read`, `painted`), `rings::By`, `rings::Over` (how high the eye is, how narrow a pixel), `rings::Under` (which pieces lie round it: `told`, `seen`); in a shader `ringFor`, `ringColour`, `ringShape`, `ringMore`, `ringHigh`, `ringOpen`; told: `--rings`.

Door sum: `129f5d06`

## In and out

`Scene::over` takes an `Over` once. Each beat: `Scene::land`, then `told` with its `Moment` and its shade, `draw`, and, the frame sent, `sent`: what has come back goes into `over.back`, some beats late, never waited for.

## How it is built

- Once a world: `many` (the light scattered many times, 32 by 32), then `skylight` (what the sky sends down, 64 by 16), read back for the land's light. Each is drawn with a picture of one point in its own place: nothing reads what it draws into.
- Each beat: `skyview`, the sky all round, 256 by 128, its upper and lower halves' mean light read back every six beats: the eye opens by it. `aurora`, at half the window's size, if the eye could see it; the sky adds it, and `over` lays it on the land from above it.
- **How much of the sun's disc is seen** (`sunseen.rs`, today's sunSeen.ts; the owner, 2026-12-21: its glare was laid over the woods as if they were not there, as it was over today's gate before it was measured): sixteen points over the disc (a sunflower's, out to 0.85 of its radius, round the middle of what is seen of it), drawn at the end of the pass `dots`, once all that stands is drawn, at the depth nothing drawn has, an occlusion query each; asked again once the last is read, a frame or two later. The share of them seen, each reading taken whole (today's took 0.6 of each: a sun gone behind the leaves was still told some thousandths seen, frames after, and its glare drew a sun where none was), is `Back.sun_seen`: the glare in the eye and the sun's veil are held to it (`world::moment::light`). Its points out of the window: not asked, as it was last seen; nor far under the horizon (`Moment.sun`, 0).
- **The sun in the eye** (`shafts.rs`; the owner, 2026-12-21: "Some weird glare still happens, make its light behave realistically"), laid over the view once all is drawn and smoothed, before it is kept or shown (the passes `rays` and `shafts`, `Res::Shafts`): its **glare**, the light scattered in the eye itself, so over all that is before it alike, at each point by its own way, each sun's (the frame's `glareAt`, its numbers as the frame tells them, the sun's held to how much of it is seen), toned and laid as a screen as the sky laid it. Every pass made from today's worked it out itself, the trees' and the things' at their corners, and it was spread over each triangle: near the sun it climbs as 10/θ³, and a leaf's card was lit whole where one corner was near it, pale patches in the shapes of crowns with the sun hidden, a veil in the shape of a fir's branches before it. They are now told it as none (`made_blind`: `u_glare`'s fourth and the other suns' `u_sunsGlare` zeroed in the blocks the card holds, the world's `Frame` as today's). Its **light through what stands before it** (today's sunShafts.ts and its numbers): the bright sky round the sun in the view spread toward the sun, 32 steps, at a quarter of the size (`pass/rays.wgsl`), as strong as `Moment.shafts` (world::sky::given `Sky::shafts`: the sun's colour through the air to the eye, its brightest 1, by what the clouds, an eclipse and the mist leave, times 2.2), while the sun is over the planet's edge and no farther out of the window than 0.6 of it. Neither is drawn where it has nothing to lay.
- The ground's textures: eleven materials, two ways each, 512 points a side, a layer a beat with its nine half sizes; each layer's mean read back, and from then on they are drawn with.
- **Its ground from afar, for the star map** (`globed.rs`, today's maps/groundWorker.ts): once a world, at its first beat, the six faces of a cube, 512 points a side (today's GROUND_SIDE), painted one under the other by `pass/globed.wgsl` and copied into a cube. Each point is the land's own colour there as from high up (`groundAt` of `made/globe`, the far planet's: its covers, its seas by their depth, its ice, its snow and its season), unlit, its height its map's with its relief as a point some kilometres wide sees it. Its faces are by the map's frame, as today's (`u_toMap` turned back to the land's). The star map lays it on the ball of the world one is on ([the screens](screens.md)). The other worlds' are baked by the same program (`Scene::bake_elsewhere`): that world's map on cubes (`ground::map_cubes`), its numbers and its frame bound in the place of this world's, its finer tiles left out, its faces halved to 128 a side (512 for the one drawn big in the sky) into a cube of their own with its smaller copies down to 8 (`Globed::kept`), kept by desk/src/afar.rs for the map and the sky. The sky's bodies read them as today's (`u_planetGrounds`, six layers a place, 128 a side, and `u_planetNear`, the finer one's, 512): Every ground baked holds its heights in its alpha (`pass/globed.wgsl`: over its sea, a share of its highest land, `top_` of the world's block; the sea 0), read only by the sky's lighting of a near planet's relief. `SkyGrounds` copies each kept cube into its place on the card, once, as it comes; its pictures are made the first time one comes, the groups bound again then. One program for every world's ground from afar: what it gains, every world gains at once. Since 2026-12-22 (9b, h), what today's surface.ts did better, in it and not in a program of the map's own, so that the map and the sky never part from the land: its coasts, lakes and snow, ice and bare rock lines mixed by how much its ground rises within a texel, not by the texel's width, and as wide again as what makes them changes from one texel to the next (half the change across one, `dpdxFine` and `dpdyFine` of its height, its map's height and its summer's warmth), so a texel wide where they cross, never stairs (`world/rules/fromHigh.wgsl` `bakeWide_`; with the high look, in a branch of its own: with `--old-look` the bake is today's to the bit). The bake alone: the far land drawn live keeps its own widths. Its smaller copies are still halved in bytes, not in light as today's mipsOf (left out: it would change the sky's balls with `--old-look` too).

**The near ground, kept** (`rings.rs`; plan, part 08, 3; a tile painted while some of the land was still waited for may have holes in it, where a fine piece was not there yet: it is marked, and painted again once the land is whole, `Scene.land_whole`: left as it was it stayed white for good, as seen when the jobs' threads were busy growing trees, 2026-12-20): what the ground looks like at a place hangs on the place and the season, not on the frame. So it is painted once, from straight above, into six rings round whoever walks, each twice as wide and half as fine (4 m each way at 3.9 mm a point, to 128 m at 12.5 cm), 2,048 points a side: its colour, how its bumps tilt and stand and how deep, how wet it is, how much of a wood stands over it. They are made the first time the eye is within 50 km of the land (`Scene::ground_rings`, `rings::MADE_FROM`; some 320 MB with the tiles they are laid from): a world's scene made ahead and drawn beside one's own never has them.
- **Painted by the land's own passes**: a tile of 512 points is seen from above (`pack` told another way of seeing, into a small picture of its own), then coloured by today's near program, stopped once the ground has its colour (`made/ring_paint`, made by `nearPacked.mjs`): no light, no air, nothing that hangs on the eye. Each tile is laid from the few pieces that lie under it (`rings::Under`; every one drew all of them, some two thousand). Four tiles a frame as one comes to a place, two as one goes on (no more than eight waiting), the finest ring's and the nearest first.
- **Only what can be seen from so high** (`rings::Over`, 2026-12-23): a ring whose points are finer than half the narrowest pixel of the ground right under the eye is not painted (at 2,560 across: the finest from some 23 m up, the next from 47, the third from 93), and none is from higher than the 130 m they are read to. Flying low, the finest rings had asked for new tiles faster than they could be painted, so four were painted at every frame for nobody to see: 10 ms of 20 over a moor, 60 m up at 60 m/s. What stands up nearer the eye and asks for an unpainted ring (a cliff's top) is worked out where it is seen, never read from a coarser one, and so is all that asks for it as one comes down, till it is whole again: the shader is told such a ring by the width of its points under 0. The picture is the same to the bit.
- **Each tile at its own place of the chart**, wrapped round its ring's picture: as one walks only the tiles that come in at a ring's edge are painted; all of them again once the chart is laid anew (`flown.rs` `chart_laid`: a jump had the last place's ground shown at the new one, 2026-12-23); the shader is told the widest part of each ring that is whole (`Ring::held`). A tile is painted only once it lies wholly where the land's finer pieces are (`Land::clear`, `Scene.land_clear`); till then its ground is worked out where it is seen (painted from none it was blank, a grey disc before the gate as one arrived: ticket 92): `a_tile_waits_for_its_land` (`draw/src/rings.rs`).
- **Read** (`rings.wgsl`, in `made/near_kept`, the near kinds' colour): the finest ring that holds the place and whose points are no finer than half the pixel's narrow way, along its long way by the sampler; its depth stepped through the kept height, one reading a step. None for the place (over 130 m off, ground steeper than 45 degrees, or than 35 where its bumps are over 9 cm deep, as scree's, round the gate's berm and the rocks' lips, not painted yet): worked out as before. Up to 35 degrees at first: a steeper slope was painted anew every frame, three quarters of what a snow slope cost on foot (rust-plan/13, "What costs most"); its bumps lean up and down as well, kept beside its colour. (Steep scree would run twice as fast so, but its stones lose the faint doubles they have when painted anew, and their cracks are softer: the owner's to choose.) Round a rock, only where its lip of soil may be met (`lipMet`), not all of its square of 2 m. Where a ring is read, the place's covers and its ground's own tones are not worked out at all: they are in what is kept. But by its water: its season, its snow and its wet ground are asked there, never their tones (`tonesToo_`).
- **Its crevices see less of the sky** (`ringOpen`; rust-plan/13, N4): four ways from a point, the higher of two places along each hides some of it. Only while its bumps are wider than a pixel, and over its mean (`ringOpenMean`: 0.996 for bumps 2 cm deep, 0.93 for 14), so that the ground is as light on the whole.
- **Each ring is the mean of the finer one** (rust-plan/13, N1), so that no line shows where one gives way to the next: at three places each is within 0.3 % of it (2026-12-23). Its bumps' mean is lower than they are, though, and what is seen through their depth lies a hair aside: the finer gives way point by point across a hundred points, not along a line (`ringChance`; ticket 98: a thin straight line on snow). They reach 130 m, no farther: past it the land's colour hangs on how one looks at it (its crowns hide its floor by the slant), which a picture painted from above cannot keep.

## What is modular

A table more: a row in `ALL` (`tables.rs`), its picture's name in `bound.wgsl`, its row in `programs.txt`.
A texture of the ground more: its branch among those of `u_paint_material == k` in `world/rules/made/inputs.wgsl` (what `made/groundPaint.wgsl` paints by; `pass/paint.wgsl` only calls it), and one more in `LAYERS` (`world/src/moment/mod.rs`), which sets how deep `u_ground` is and how many means `u_groundMeans` holds (`draw/src/paint.rs`). Both files are today's, moved as they are: [today's shaders](todays-shaders.md).

## What must hold

- A ring holds the widest part of it painted whole, each tile at its own place: `a_ring_holds_the_widest_part_painted_whole`.
- A ring is left unpainted only where the ground under the eye asks for none of it: `from_high_up_only_what_is_seen_is_painted`; a tile misses none of the pieces under it: `a_tile_is_laid_from_the_pieces_under_it`.
- The shade in the ground's crevices leaves it as light on the whole, within 1.5 %, smooth soil or gravel: `the_shade_in_its_crevices_leaves_the_ground_as_light` (desk/tests/rings.rs).
- Each ring's points are, block by block, as light and of the same colour as the finer one's over the same ground: `a_ring_is_the_mean_of_the_finer_one` (desk/tests/rings.rs).
- Walking a hundred metres, the ground kept on the way is the ground painted afresh: `the_ground_kept_on_the_way_is_the_ground_painted_afresh`.

- The ground's textures are today's, all sizes: `the_ground_s_textures_are_today_s`.
- A number of 16 bits is read right: `numbers_of_16_bits`.
- Its ground from afar is baked once it is drawn whole, its land's many colours, never black, its edges crisp and never stairs (over 20,000 pairs of texels over 48 of 255 apart, no more than 40 in 1,000 of them a hard step): `the_ground_from_afar_is_baked` (its faces left in `rust/out/globe-3000.rgba`, 512 x 3072).
- Its sky is today's, day, dusk and night: `whole_worlds_are_drawn_as_today`. The northern lights flow: theirs is held by `whole.mjs` (`aurora`).

## Why so

**Kept as players see it, though it is a fault**: the browser's Direct3D compiler drops a factor in three of the ground's cracks (earth, gravel, mud: `t (3 - 2 t)` for `t t (3 - 2 t)`), so they are fainter than written. `tools/today/places.ts` (`asSeen`) writes them so. Phase 10 may take the written ones.

## Cost

The near ground kept, 2026-12-20, 2560 x 1440, Direct3D 12, the land's ms: standing 8.7 to 4.05 on world 3000 (3.4 to 3.6 elsewhere on it and on two other worlds, 2.95 on a cold one); 300 m up, out of the rings' reach, 7.1. Of the 4.05: `pack` 1.3, the colour 2.25, the rest 0.5. 250 MB on the card (six rings of 2,048: two pictures of four bytes a point and one of two), 22 MB a tile laid, four of them. A ring's sixteen tiles are painted in four frames.

2026-12-17: the tables and the sky's picture under 0.3 ms (guessed, not timed apart); the textures 22 beats. Reading the sky's picture back: 0.1 ms of the processor's, one beat in six.

## State

Works. Other planets are drawn as plain balls: their grounds (`u_planetGrounds`, `u_planetNear`) come with the worlds near the eye, phase 5. **The near ground kept**: works. Its picture is the one worked out at each pixel to the eye, blade for blade; by number 1.7 to 3.3 of 255 from it on average (a blade's edge a part of a pixel aside): for the owner's eyes. Painted again, all of it, as the season turns, once its year has turned by a thousandth (`Scene::ground_anew`, called by `desk/src/flown.rs`: on the shortest year, 8 hours, every 29 s); not yet as the ground gets wet, since the weather is not moved yet; a tile keeps the land's detail of where one stood as it came in (0.065 of 255 against all painted afresh, after a hundred metres); where one ring gives way to the next the ground is a little sharper on one side; in a view of today's and over 130 m the old way still runs; the two programs are compiled together, the old way's and the rings'.
