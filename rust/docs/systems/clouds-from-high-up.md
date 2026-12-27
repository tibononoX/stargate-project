# Clouds from high up

## Job

A world's clouds as one sees them from orbit or from very high, with their shade on the land, from its weather's map. Behind the weather's switch, off by itself. [The weather's plan, 07 and weather 4](../../../docs/rust-weather-plan/12-phases.md).
**Not its job**: what the weather is ([weather and wet ground](weather-and-ground.md)); the map it reads ([its map on the card](the-weathers-map.md)); clouds seen from under or among them (weather 5 and 6).

## Owns

- `draw/src/clouds.rs`, `draw/src/clouds/shapes.rs`
- `draw/shaders/clouded.wgsl`, `draw/shaders/pass/clouds.wgsl`
- `desk/src/clouded.rs`

**Door**: `draw::clouds`: `Block`, `Clouds`; `shapes`: `SIDE`, `made`; `Scene::clouds_put`, `clouds_has`, `clouds_failed`, `clouds_gone`, `clouds_told`. `desk::clouded`: `Clouded` (`on`); `Flown::clouds_beat`.

Door sum: `00000000`

## In and out

In, each frame: the moment, the eye's way on its world's map and its height; the weather's map; the finished land's depth; the air's sum from high up. Out: one pass over the frame's colour. Switched by `--weather`, or by the order `weather on`.

## How it is built

**One pass over the finished frame, by its depth** (`pass/clouds.wgsl`, before what is seen through): a pixel's way meets the ball the clouds lie on; what is nearer than that (a peak, the jumper) keeps them off. The land under them is dimmed by what they hide and by their shade; the air before them is never dimmed.

**How much of a place they cover is the map's word; where in it they lie, the shapes'** (`clouded.wgsl`): a block of four noises, each evened (`shapes.rs`), so that one cut at a cover leaves that cover. Three sizes: masses (610 km), heaps (83), edges (11). As a pixel grows too wide for them, the plain cover takes their place. Low clouds lie in cells, middle ones in sheets, towers in heaps; the high ones' streaks are a mean of five places down the wind.

**Between the map's two hours** each is carried along its wind aloft to now, the two laid over each other by how near they are.

**Their light** is the land's own (`starLitAt`, at their height), so their tops are lit past the day's edge. How much they send back goes by how thick they are and how high the sun is; heaps have a bright side and a dim one, by how their tops rise towards the sun.

**Its making**: the shapes, then a world's weather, on threads; the map's six faces, one a frame. They come in over 1.5 s once the map is whole. Off, or on a world without air: the map and the shapes leave the card.

## What is modular

A kind of cloud is a share in `Cloud_.covers`, a top in `Block.tops`, a thickness in `thickness_`. A world's own: its tops by how deep its air is, its thickness by its pressure, how much of its weather's cover it has the water for (`wet`).

## What must hold

- With the switch off nothing runs and nothing is kept on the card: `When::Clouded`, `clouds_gone`.
- A cover cut out of the shapes covers what it says, `a_cover_cut_out_of_it_covers_what_it_says`; no seam where the block is laid again, `it_goes_on_past_its_sides`.
- No streak made by stretching the globe's own coordinates along a wind that turns: that marbles, which the owner wants none of.

## Why so

A pass of its own, not the air's sum as the plan had it: the frame's other programs are left as they are, so the switch off costs nothing and changes no look, and the clouds may be seen early.

## Cost

Not timed yet. On the card, while on: the weather's map (143 MB) and the shapes (some 10 MB).

## State

Written on 2026-12-27; **not built, not looked at, not timed yet**. Seen from 18 km up, whole from 45. Not there: clouds on worlds beside this one and on dots; what they hide of the sun's glare and of the stars at the edge.
