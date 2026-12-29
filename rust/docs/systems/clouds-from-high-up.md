# Clouds from high up

## Job

A world's clouds as one sees them from orbit or from very high, with their shade on the land, from its weather's map. Behind the weather's switch, on by itself since 2026-12-27 (the owner). [The weather's plan, 07 and weather 4](../../../docs/rust-weather-plan/12-phases.md).
**Not its job**: what the weather is ([weather and wet ground](weather-and-ground.md)); the map it reads ([its map on the card](the-weathers-map.md)); clouds seen from under or among them (weather 5 and 6).

## Owns

- `draw/src/clouds.rs`, `draw/src/clouds/shapes.rs`
- `draw/shaders/clouded.wgsl`, `draw/shaders/pass/clouds.wgsl`
- `desk/src/clouded.rs`, `desk/src/clouded_balls.rs`
- `desk/tests/clouds.rs`

**Door**: `draw::clouds`: `Block`, `Clouds`; `shapes`: `SIDE`, `PARTS`, `part`, `made`; `Scene::clouds_put`, `clouds_has`, `clouds_drawn`, `clouds_failed`, `clouds_from`, `clouds_gone`, `clouds_told`. `desk::clouded`: `Clouded` (`on`); `Flown::clouds_beat`. `desk::clouded_balls`: `Cloudy`, `Picture`, `Home`; `Afar::cloudy_of`, `home_beat`, `home_ball`.

Door sum: `0e0fd899`

## In and out

In, each frame: the moment, the eye's way on its world's map and its height; the weather's map; the finished land's depth; the air's sum from high up. Out: one pass over the frame's colour. Switched off by `--no-weather` or `--clear`, or by the order `weather off`; off too in the tests' own starts (`From::default`).

## How it is built

**One pass over the finished frame, by its depth** (`pass/clouds.wgsl`, before what is seen through): a pixel's way meets the ball the clouds lie on; what is nearer than that (a peak, the jumper) keeps them off. The land under them is dimmed by what they hide and by their shade; the air before them is never dimmed.

**How much of a place they cover is the map's word; where in it they lie, the shapes'** (`clouded.wgsl`): a block of four noises, each evened (`shapes.rs`), so that one cut at a cover leaves that cover. Four sizes: masses (610 km), groups (227), heaps (83), edges (11). **The map is read over some 60 km** (its own patches end within a point of it: cut out of those, the clouds were plates with rims), and a cloud is thin at its edge and thicker inwards (`Cloud_.deep`), its light with it. As a pixel grows too wide for the shapes, the plain cover takes their place. Low clouds lie in cells, middle ones in sheets, towers in heaps; the high ones' streaks are a mean of five places down the wind.

**Combed by their wind** (the owner, 2026-12-29, with a video of a year of the Earth's clouds: `earth-clouds-a-year`, tags Clouds, Space): the map tells the wind that turns round each low (picture 4), and the sheets' shapes are averaged over five
short steps along it (`combed_along_`), those at the ends lighter; steps as long as what they average leave ribs. Not where the wind is under 3 m/s or no sheet lies; their shade on the land by three steps (seven looked the same, 0.6 ms dearer). Fibres of two widths, 133 km near and 590 far, one giving way to the other as a pixel grows from 1.5 to 7 km (`far_`): a width that grew with the
pixel bent them into rings round the eye, like the grain of wood. **From as far, a sheet is thinner where there is less of it**, not the same sheet in more pieces: the shapes are pressed to their middle (`calm`) and some of the plain cover laid in (`veil`), so little
cover there is a faint veil and much of it whole. Fair weather's heaps are a haze there, towers a few round heads.

**Between the map's two hours** each is carried along its wind aloft to now, the two laid over each other by how near they are.

**Their light** is the land's own (`starLitAt`, at their height), so their tops are lit past the day's edge. How much they send back goes by how thick they are and how high the sun is, and **what they do not send back goes through** (`letThrough_`), down to the land and up again: a thin cloud greys no ice under it; heaps have a bright side and a dim one, by how their tops rise towards the sun.

**Worlds beside this one** have the same pass in their own scenes (`Ahead::clouded`). As the ship goes over to one, its clouds are the frame's at once, and those of the world left go with its map to the scene that draws it beside (`clouds_from`): none made again.

**Worlds that are balls in the sky** (and in the star map) have theirs laid into the picture of their ground, on a job's thread (`clouded_balls.rs`): the ground's faces read back once, their weather asked at 128 points a face, the 512 a face of a big ball cut by the shapes as they are from afar, combed and thin at their edges as those are (`Under::shape`). Again each hour of their weather, a minute of ours. The sky's program knows nothing of it. The map draws the world one is on with that world's own ground, which has none: as the map opens, that ground is copied and its clouds laid in the same way (`Home`).

**Its making**: the shapes, in 16 parts, then a world's weather, on threads; the map's six faces, one a frame. They come in over 1.5 s once the map is whole. A driven copy's `wait settled` waits for them. Off, or on a world without air: the map and the shapes leave the card.

## What is modular

A kind of cloud is a share in `Cloud_.covers`, a top in `Block.tops`, a thickness in `thickness_`. A world's own: its tops by how deep its air is, its thickness by its pressure, whether it has any (`any`: an air, and rain somewhere).

## What must hold

- With the switch off nothing runs and nothing is kept on the card (`When::Clouded`, `clouds_gone`), `they_come_with_the_switch_and_go_with_it`.
- Nearer than a pixel of 1.5 km, a cover cut out of the shapes covers what it says, `a_cover_cut_out_of_it_covers_what_it_says`; no seam where the block is laid again, `it_goes_on_past_its_sides`.

## Why so

A pass of its own, not the air's sum as the plan had it: the frame's other programs are left as they are, so the switch off costs nothing and changes no look, and the clouds may be seen early.

No streak is made by stretching the globe's own coordinates along a wind that turns: that marbles, which the owner wants none of.

## Cost

2.05 ms a frame at 2560 × 1440 in its test's view, from 2,500 km (the pass 1.95 ms; the land 7.68 ms without, 9.73 with; 117 frames a second, then 94), RTX 4060 Ti, 2026-12-27, `desk/tests/clouds.rs` in a `--timing` turn. Off, or lower than 18 km: nothing. Each world drawn beside with its own adds its own pass, not timed. On the card, while on: the weather's map at 256 points a face (143 MB at 512: from high up it is read coarser than either) and the shapes (some 10 MB), for this world and for each drawn beside.

## State

Built and looked at from 9,000 to 60 km on worlds 3000 and 24 on 2026-12-27. Since weather 2c each climate has its own share, and each kind its own look: heaps, sheets, streaks, anvils. Seen from 18 km up, whole from 45. Bodies and stars behind them at the world's edge are hidden, the pass being laid over the finished sky. Not there: the sun's glare dimmed by them (weather 5, where it is seen from under them).
