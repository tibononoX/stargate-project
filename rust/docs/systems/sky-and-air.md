# Sky and air

## Job

The sky behind the land, and the air between the eye and the land.
**Not its job**: who works out where stars and moons are, and every number it is given ([a sky at an hour](a-sky-at-an-hour.md)); the land's own light ([land](land.md)).

## Owns

- `draw/shaders/no_air.wgsl`
- `draw/shaders/pass/air.wgsl`
- `draw/shaders/pass/sky.wgsl`
- `draw/shaders/pass/sky_corners.wgsl`

Their sums are in `draw/shaders/made/`: today's ([today's shaders](todays-shaders.md)).

**Door**: the passes `air` and `sky`; in a shader, `airAt` and `airTo`.

Door sum: `4fd0bfc1`

## In and out

In: the air's pictures that a view brings (how the sky looks, what it lets through), the frame's numbers. Out: the air's far picture, kept from frame to frame; the view whole.

## How it is built

`air`: a picture of 96 ways round, 64 distances, 20 heights, twice (the light, what is let through), drawn again only as the eye climbs. `sky`: where no land is, its four samples made one at its end.

## What is modular

A world with no air takes `no_air.wgsl` in the place of both its modules: `programs.txt`.

## What must hold

- The air's picture is drawn before any pass reads it: `each_pass_reads_what_is_already_made`.

## Why so

One picture of the air for all the land, in place of the sum at each pixel: today's way, kept.

## Cost

2026-12-17, 2560 x 1440: the sky 2.8 ms at 1 km up, 0.6 at 37 km, 1.3 over a moon.

## State

Works. The sky's own small pictures still come from today's game with the view (phase 3 makes them).
