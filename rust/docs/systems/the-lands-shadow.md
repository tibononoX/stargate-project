# The land's shadow

## Job

Hills shading the land: when their shadow is drawn again, of which pieces, how it is seen from the light and looked up from the eye.
**Not its job**: the shadows of what stands on the land (phase 4); how a pixel reads it (`made/light`, today's `landOpen`).

## Owns

- `world/src/pieces/shade.rs`
- `draw/src/shade.rs`
- `draw/shaders/pass/shade_corners.wgsl`

**Door**: `pieces::shade::Shade` (`beat`, `moved`: the chart laid anew, the map drawn moved with it, its points held where they were; `quarters`, `see`, `draws`), `By`, `SIDE`; `draw::shade::Shade` (`new`, `draw`).

Door sum: `c5893759`

## In and out

In: the light's way and brightness, the eye, the ground under it. Out: the numbers `u_landSee` and `u_landShaded`; and, some beats, a list of quarters for the card to draw again as its light sees them.

## How it is built

- One picture, 2048 points a side, 40 km round the ground under the eye; its box is held to its own points, so its edges stay where they are as one goes.
- Drawn again once the eye has gone 1.5 km, once broader pieces have come, when its light begins or ceases to shine, but a quarter of a second after the last time at the soonest; or as the sun has turned enough to move a mountain's shadow by a point, once no broad piece is waited for, 0.03 s after the last at the soonest (`WAITS`). From high up it fades, and is gone at 200 km.
- Its pieces: those there already, none finer than some 30 m between points, whether the eye sees them or not.

## What is modular

Its reach and its side: the constants of `shade.rs`, and `bound.wgsl`'s reader takes them from the picture.

## What must hold

- What is under the eye is in its middle, what is towards the sun nearer: `a_place_under_the_eye_is_in_its_middle`.
- A low sun's view (`late`) is today's: `whole_worlds_are_drawn_as_today`.

## Why so

Drawn seldom, not each frame: the sun goes slowly, and its 2,000 quarters cost some 0.3 ms.

## Cost

Not told apart yet: in the frames where it is drawn.

## State

Works: `late` 0.017 of 255 from today's.
