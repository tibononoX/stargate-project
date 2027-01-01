# The land's shadow

## Job

Hills shading the land, and the air behind them: when their shadow is drawn again, of which pieces, how it is seen from the light and looked up from the eye.
**Not its job**: the shadows of what stands on the land (phase 4); how a pixel reads it ([the light that falls](the-light-that-falls.md), `landOpen`).

## Owns

- `world/src/pieces/shade.rs`
- `world/src/pieces/air_shade.rs`
- `draw/src/shade.rs`
- `draw/shaders/falls/airs.wgsl`
- `draw/shaders/pass/shade_corners.wgsl`

**Door**: `pieces::shade::Shade` (`beat`, `quarters`, `see`, `draws`, `waits`: how long at the least before it is drawn again as the eye goes on, over `WAITS`, `owes`: whether what is there is yet to be drawn again, for a picture that waits for it; owed, never drawn, while its land's `lacks`), `By`, `SIDE`; `pieces::air_shade::AirShade` (`on`, `beat`, `anew`; the same three), `SIDE`; `draw::shade`: `Shade` (`new`, `draw`), `LAND`, `AIR` (which picture, its side), `AIR_SEES`, `AirSees`; in the shaders `landInAir_`.

Door sum: `3a518e80`

## In and out

In: the light's way and brightness, the eye, the ground under it; when each piece was made, by the land's own clock (`Land::beat`'s: told by the moment's, seconds behind it as a world opens, its shadow came as many seconds late, till 2026-12-23). Out: the numbers `u_landSee` and `u_landShaded`; and, some beats, a list of quarters for the card to draw again as its light sees them.

## How it is built

- One picture, 2048 points a side, round the ground under the eye: 40 km each way near the ground, 1.4 times the eye's height from 29 km up, 2,600 km at the most (rust-plan/13, step 4: it stopped at 40 km and was gone by 200 km up, so a range seen from orbit at a low sun threw no shade). Its box is held to its own points, so its edges stay where they are as one goes, and told in the planet's own frame: on the chart, which is flat, what is 400 km off moves by a kilometre when it is laid anew.
- Drawn again once the eye has gone a fiftieth of its height (of 2 km at the least, `GONE`), any way, once it should reach otherwise (`OTHER`), as pieces come and while they turn from their parents' shape into their own, when its light begins or ceases to shine, or as the sun has turned enough to move a mountain's shadow by a point: 0.03 s after the last at the soonest. While pieces are waited for: a quarter of a second (`WAITS`). From 1,000 km up it fades, and is gone at 2,500 km, where the forms a pixel hides shade the land (`hiddenShade`).
- Its pieces: those there already, none finer than some 30 m between points, whether the eye sees them or not. What it lacks out of the eye's sight is made too, as fine as near the ground, once all in sight is and while there is room (`round.rs`, `shading`; one in sight as well counts once against the room, ticket 130). Where there is none, it asks for them less far each time it is drawn, till there is (`shade::asks`), coarser ones standing in past that; it is owed till it has all it asks for, so it is drawn no more once it has (till 2026-12-28 it asked for ever at some gates, drawn again four times a second; and still at world 7's, looking some ways, till the 29th: asked for as near as nothing, it asked for the coarsest pieces all the same, whose reach has no end, ticket 213): the mountains behind one threw the shade of whatever coarse shape the way there had left.
- Read three quarters of its point off the ground (`landOpen`), 30 m where it reaches 40 km, and held to the ground's own plane (`fallsBy_`; ticket 202, 2026-12-28: under a sun lower than some 35 degrees level land shaded itself, point by point, in small squares all over smooth snow, and all land was a little darker for it). The slope it is given is told in the eye's axes (`landFaced_`), and land the baked pages hold is read by its own slope, not as level as the sea is: a great crater's wall on a small moon was combed all over in fine stripes, as was the level land round it (ticket 299, 2027-01-01). The sea, level all over, reads it held to its own plane (`seaOpen`, `open_sea.wgsl` and the near kinds): under a low sun it lay in its own shade here and there, in triangles seen on its ice (ticket 91).

- **The far air's own** (`air_shade.rs`, `falls/airs.wgsl`; [the new light](../../../docs/rust-plan/15-the-new-light.md), L4a: in flight alone): a second picture, wider and coarser, 100 km each way at the least, twelve times the eye's height, 1,000 km at the most, of the pieces that are there, none asked for. Seen by the star alone, whatever lights the ground, and for as long as it lights the air before the eye. `landInAir_` lays, for each step of the `airLight` that comes next, how much of the star's own light the land lets through to it, asked at four places along the step; that share alone is taken from what the air scatters once. Asked by the far air's picture (`pass_air`) and by the far trees' dots, which sum their own air.

Left as it is: a shadow's edge has the teeth of the land's own grid, whose points from 60 km up stand some hundreds of metres apart: a steep rim steps from one to the next, and a wall the light runs along draws each step out long. Only finer pieces would mend that.

## What is modular

Its reach and its side: the constants of `shade.rs`, and `bound.wgsl`'s reader takes them from the picture.

## What must hold

- The frozen sea from 300 m under a low sun is as light all over, within 1 of 255: `the_frozen_sea_shows_no_floor_through_its_ice` (desk/tests/sea.rs).
- Smooth snow in a low sun is as light with it as without, within 0.05 of 255 (0.23 till 2026-12-28): `smooth_snow_in_a_low_sun_does_not_shade_itself` (desk/tests/sea.rs).
- With no land in sight it is not waited for: `a_sky_alone_keeps_nobody_waiting` (world/tests/pieces.rs); a loading screen stayed its longest, two minutes, for an eye turned away from its planet.
- Where the land takes nearly all the room (world 7's gate), it comes to an end whichever way one looks: `a_shadow_is_whole_whichever_way_one_looks` (world/tests/pieces.rs; ticket 213).
- What is under the eye is in its middle, what is towards the sun nearer: `a_place_under_the_eye_is_in_its_middle`; a place is at one place of it from any eye: `a_place_keeps_its_point_from_any_eye`.

## Why so

After a lost card its map, and the suns', are drawn again at once (`Over::shaded_anew`, ticket 144): the view stayed in shade till the sun had moved on.

Drawn seldom, not each frame: the sun goes slowly, and its 2,000 quarters cost some 0.3 ms.

## Cost

Not told apart yet: in the frames where it is drawn.

## State

Works: `late` 0.017 of 255 from today's.
