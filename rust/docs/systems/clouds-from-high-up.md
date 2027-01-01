# Clouds from high up

## Job

A world's clouds as one sees them from orbit and from very high, and far off from anywhere, with their shade on the land, from its weather's map. Behind the weather's switch, on by itself since 2026-12-27 (the owner). [The weather's plan, 07 and weather 4](../../../docs/rust-weather-plan/12-phases.md).
**Not its job**: what the weather is ([weather and wet ground](weather-and-ground.md)); the map it reads ([its map on the card](the-weathers-map.md)); clouds with a thickness, seen from near or flown through ([the clouds near](the-clouds-near.md)).

## Owns

- `draw/src/clouds.rs`, `draw/src/clouds/shapes.rs`, `draw/src/clouds/columns.rs`
- `draw/shaders/clouded.wgsl`, `draw/shaders/cloud_met.wgsl`, `draw/shaders/pass/clouds.wgsl`, `draw/shaders/pass/cloudCast.wgsl`
- `desk/src/clouded.rs`, `desk/src/clouded_before.rs`, `desk/src/clouded_balls.rs`, `desk/src/clouded_home.rs`
- `desk/tests/clouds.rs`

**Door**: `draw::clouds`: `Block`, `Clouds`, `Laid` (one world's put on the card by a job, no scene's yet); `shapes`: `SIDE`, `COARSE`, `PARTS`, `part`, `whole_of`, `coarser`; `columns`: `Columns` (the windows of [the clouds near](the-clouds-near.md)); `Scene::clouds_put`, `clouds_has`, `clouds_drawn`, `clouds_failed`, `clouds_from`, `clouds_gone`, `clouds_told`, `clouds_late` (its map still to be made finer round the eye), `clouds_wait` (what of it and of its passes is not there, in words). `desk::clouded`: `Clouded` (`on`); `Flown::clouds_beat`. `desk::clouded_balls`: `Cloudy`, `Picture`; `Afar::cloudy_of`. `desk::clouded_home`: `Home`; `Afar::home_beat`, `home_or`.

Door sum: `67a59955`

## In and out

In, each frame: the moment, the eye's way on its world's map and its height; the weather's map; the finished land's depth; the air's sum from high up. Out: one pass over the frame's colour, and one before it at half the size. Switched off by `--no-weather` or `--clear`, or by the order `weather off`; off too in the tests' own starts (`From::default`).

## How it is built

**One pass over the finished frame, by its depth** (`pass/clouds.wgsl`, before what is seen through): a pixel's way meets the ball the clouds lie on; what is nearer than that (a peak, the jumper) keeps them off. The land under them is dimmed by what they hide and by their shade; the air before them is never dimmed.

**What else it asks of them is worked out at half the size** (`pass/cloudCast.wgsl`, `u_cloudCast`, since 2026-12-30): their shade on what stands there, by the depth of every other pixel each way, and how high their tops stand towards the sun, which lights their sides. Both are softer than a pixel (the shade is read no finer than the pixel or 60 m, the next tops 4 km off) and were some 60 of the 110 picture reads a pixel had from 2,500 km. The clouds' own cover is still each pixel's. `castAt_` takes the four points round a pixel that are as far off as it is, within a tenth or 60 m; at an edge where none is, it works the shade out itself. What both passes ask, where a way meets the sheet and the shade, is said once (`cloud_met.wgsl`).

**How much of a place they cover is the map's word; where in it they lie, the shapes'** (`clouded.wgsl`): a block of four noises, each evened (`shapes.rs`), so that one cut at a cover leaves that cover. Four sizes: masses (610 km), groups (227), heaps (83), edges (11). **The map is read over some 60 km** (its own patches end within a point of it: cut out of those, the clouds were plates with rims), and a cloud is thin at its edge and thicker inwards (`Cloud_.deep`), its light with it. As a pixel grows too wide for the shapes, the plain cover takes their place. Low clouds lie in cells, middle ones in sheets, towers in heaps; the high ones' streaks are a mean of five places down the wind.

**Combed by their wind** (the owner, 2026-12-29, with a video of a year of the Earth's clouds: `earth-clouds-a-year`, tags Clouds, Space): the map tells the wind that turns round each low (picture 4), and the sheets' shapes are averaged over five
short steps along it (`combed_along_`), those at the ends lighter; steps as long as what they average leave ribs. Not where the wind is under 3 m/s or no sheet lies; their shade on the land by three steps (seven looked the same, 0.6 ms dearer). Fibres of two widths, 133 km near and 590 far, one giving way to the other as a pixel grows from 1.5 to 7 km (`far_`): a width that grew with the
pixel bent them into rings round the eye, like the grain of wood. **From as far, a sheet is thinner where there is less of it**, not the same sheet in more pieces: the shapes are pressed to their middle (`calm`) and some of the plain cover laid in (`veil`), so little
cover there is a faint veil and much of it whole. Fair weather's heaps are a haze there, towers a few round heads.

**Between the map's two hours** each is carried along its wind aloft to now, the two laid over each other by how near they are.

**From near they are one flat sheet** (the owner, 2026-12-29: "a placeholder flat version of the ones you have from space right now, set high up, just to have some shadow and cloud coverage over the land initially"): 6 km up (`SHEET`, `desk/src/clouded.rs`), it rises to where the clouds from space lie as the eye goes from 18 to 45 km (`SINKS`), and fades within 1,200 m of the eye (`THROUGH`), so that no edge is flown through. Seen from under it (`under` in `pass/clouds.wgsl`) a thin cloud is pale and a thick one grey, by slow degrees: as much brighter as a thin one truly is, it drew a pale line round every dark middle. They are lost in the sky's own colour from 50 to 200 km off (`LOST_`). None is drawn under water.

**Their shade from near** (`SHADED_`): a thick cloud over the sun takes up to 0.55 of the light on all that stands there, by its cover and its thickness, for from the ground 0.6 of what the clouds hide from far off darkened the land by a tenth and was not seen. One gives way to the other as a pixel goes from 0.3 to 1.5 km. It is laid on the finished land, so the sky's own light on it is dimmed too.

**The sun behind them**: `Clouded::before` (`clouded_before.rs`) asks the weather at the eye (`AtEye::of`: what lies towards the sun and overhead, what falls, its fog) on a thread, each 0.02 h of weather, and gives it to `Sky::weather`: the glare and the rays go by it (`Hour::before`). Clear while no clouds are drawn.

**A low sun on them** (the owner, 2026-12-29: "I'd enjoy having more vibrant clouds during sunset and sunrise, to really give that orange vibe on the ground and sky"): under a sun lower than some 17° (`LOW_SUN_`) their undersides show its light by themselves, more of it where they are thin and towards it (`LIT_`), its colour deepened (`DEEPER_`: blue most, green a little; all alike it was coral red, not orange), gold round the sun; and the sky's blue on them gives way. The land under them has it too, as much as they cover overhead: `Hour::under` (`Sky::under_clouds`, world/src/sky/light.rs, the same three numbers' twins), added to what the sky gives it, near and far: each low sun's, where there are two. By their star's own colour through their own air: a red sun's are red. Not from far off: a world's evening edge is as its light is.

**Their light** is what the land has (`starLitAt`), at their height, so their tops are lit past the day's edge; but each sun's and each moon's by its own height (`throughOf_`, `backOf_`, a light at a time): `starLitAt` tells one way for the strongest alone, and where the last of the sun gave way to the moon the clouds had a straight edge, and the two tables a dusk is read from are held 16,384 times as bright (`FAINTS_`), or its last light came down in stairs, each an edge as straight (ticket 227). How much they send back goes by how thick they are and how high the sun is, and **what they do not send back goes through** (`letThrough_`), down to the land and up again: a thin cloud greys no ice under it; heaps have a bright side and a dim one, by how their tops rise towards the sun.

**Worlds beside this one** have the same pass in their own scenes (`Ahead::clouded`). As the ship goes over to one, its clouds are the frame's at once, and those of the world left go with its map to the scene that draws it beside (`clouds_from`): none made again.

**A thin one always sends some light back** (`sentBack_`): of what goes on ahead at its droplets (0.86) none counts as lost to a light higher than 42 degrees; counted, till 2026-12-31, the sum came under nought there, and thin clouds lay as dark stains on the land under a giant overhead.

**Worlds that are balls in the sky** (and in the star map) have theirs laid into the picture of their ground, on a job's thread (`clouded_balls.rs`): the ground's faces read back once, their weather asked at 128 points a face, the 512 a face of a big ball cut by the shapes as they are from afar, combed and thin at their edges as those are (`Under::shape`), by the shapes' smaller sizes (`shapes::coarser`), four times coarser yet for what is combed: finer, it came out as fine lines side by side. Again each hour of their weather, a minute of ours. The sky's program knows nothing of it. The map draws the world one is on with that world's own ground, which has none: as the map opens, that ground is copied and its clouds laid in the same way (`Home`).

**Its making**: the shapes, in 16 parts, and their smaller sizes, then a world's weather, on threads (the smaller sizes on the window's own until 2026-12-31: it stood still meanwhile as a world's clouds first came); the map's six faces, one a frame. They come in over 1.5 s once the map is whole. A driven copy's `wait settled` waits for them. Off, or on a world without air: the map and the shapes leave the card.

## What is modular

A kind of cloud is a share in `Cloud_.covers`, a top in `Block.tops`, a thickness in `thickness_`. A world's own: its tops by how deep its air is, its thickness by its pressure, whether it has any (`any`: an air, and rain somewhere).

- **Near the eye its towers are the showers themselves** (`Clouded::round`, up to 15 km high, gone by 60): each is born, drifts and dies where the weather has it; farther and higher the map's cover cut by the shapes. The sun is hidden by them too (`clouded_before.rs`).

## What must hold

- With the switch off nothing runs and nothing is kept on the card (`When::Clouded`, `clouds_gone`), `they_come_with_the_switch_and_go_with_it`.
- Nearer than a pixel of 1.5 km, a cover cut out of the shapes covers what it says, `a_cover_cut_out_of_it_covers_what_it_says`; no seam where the block is laid again, `it_goes_on_past_its_sides`.

## Why so

A pass of its own, not the air's sum as the plan had it: the frame's other programs are left as they are, so the switch off costs nothing and changes no look, and the clouds may be seen early.

No streak is made by stretching the globe's own coordinates along a wind that turns: that marbles, which the owner wants none of.

## Cost

2.05 ms a frame at 2560 × 1440 in its test's view, from 2,500 km (the pass 1.95 ms; the land 7.68 ms without, 9.73 with; 117 frames a second, then 94), RTX 4060 Ti, 2026-12-27, `desk/tests/clouds.rs` in a `--timing` turn. Off: nothing. By height, the pass alone, then frames a second with and without, the same card and size, world 3000, 2026-12-29: on foot at its gate 2.01 ms (77, 92), in its wood 1.39 (92, 107), 60 m up looking at the sky 0.48 (131, 142), at 2.5 km 0.35 (82, 84), at 12 km 0.65 (78, 83), at 900 km 1.71 (122, 157), at 2,500 km 4.42 (71, 108): dearest where the globe fills the picture. With the showers themselves near the eye, over a stormy land (2.7 N, 79.2 W), the same day: 200 m up 1.36 ms (123, 148), 13 km up 1.81 (66, 76), both timed before their edges were torn (`torn_`, `clouded.wgsl`), not since; all the showers of one eye, some 20,000, are born on a thread in 20 ms. Each world drawn beside with its own adds its own pass, not timed. On the card, while on: the weather's map at 256 points a face (143 MB at 512: from high up it is read coarser than either) and the shapes (some 10 MB), for this world and for each drawn beside.
- On 2026-12-30, whole as it is (the showers, the place's own, the weather at the eye), nine views of world 3000 at 2560 × 1440 with and without: 0.5 to 2 ms from the ground to 900 km (over a stormy land 1.4 ms at 200 m, 1.8 at 13 km), 5.3 ms from 2,500 km, looking down; the slowest view 65 frames a second (76 without), none under 60.

## State

Built and looked at from 9,000 to 60 km on worlds 3000 and 24 on 2026-12-27. Since weather 2c each climate has its own share, and each kind its own look: heaps, sheets, streaks, anvils. Bodies and stars behind them at the world's edge are hidden, the pass being laid over the finished sky. From the ground, 2.5 and 12 km and at sunset: looked at on world 3000 on 2026-12-29. Not there, left to weather 5: any thickness, clouds mirrored in water, the land's light turned grey under a deck, the eye opening for it.
