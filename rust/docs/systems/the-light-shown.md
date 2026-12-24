# The light shown

## Job

From the light the scene's programs work out to the screen's numbers: the eye's night sight, its curve, the screen's encoding, the noise; and the switch between the two ways it is done ([the plan](../../../docs/rust-plan/15-the-new-light.md)).
**Not its job**: how open the eye is ([the air's light](the-airs-light.md)); the edges ([smooth edges](smooth-edges.md)); what the light is.

## Owns

- `draw/src/light.rs`
- `draw/shaders/pass/tone.wgsl`
- `draw/shaders/pass/smoothLight.wgsl`
- `draw/shaders/pass/raysLight.wgsl`

**Door**: `Scene::new_light`, `Scene::light_turned`, `Scene::lacks_with`; in the shaders, `made/globe.wgsl`: `inLight`, `asSeen`, `dithered`, `shown`, `painted`, `paintedOver`

## In and out

In: light, in the eye's own units (1: what an eye so open sees near white), from every program that draws into the scene. Out: `View`, the screen's numbers. The switch: `--new-light`, F1 in a development build; one number of the frame's block, `fr.u_light.x`, written by the scene over what each moment tells.

## How it is built

- **Off** (the game's own, till the owner's yes): each program ends in the screen's numbers (`asSeen` is `shown`), the scene's picture holds them, `smooth`, `rays` and `shafts` go on as they did.
- **On**: `asSeen` gives the light back, `dithered` holds it between 0 and 60,000 (16-bit floats end at 65,504); `smoothLight` smooths the edges, `raysLight` spreads the sun's light, `tone` gives it all to the screen: the sea it is seen through, the curve, the encoding, the sun in the eye, the noise.
- **The night's blue-grey (`rodded`) is each program's in both**: it is a light for a light, and a program alone knows how much more light a lamp-lit pixel truly holds (`lampSeen_`).
- **What is mixed in the screen's numbers** (the sky from up high, another world's, the gate's and its DHD's glow) calls `shown`, mixes, then `painted`: the light that is shown so, the curve and the encoding undone (0.01 of 255 on the mean, 1.8 at worst; white comes back as 9.2). What is laid over the rest by its cover: `paintedOver`.
- Both ends' programs are made as the game opens; F1 waits for those it turns to.

## What is modular

A new program that only lights ends in `dithered(asSeen(light))` and is right in both. The curve and the encoding are two functions: a screen of another kind needs only the second.

## What must hold

- Light is given to the screen in one place, but for the programs named: `one_pass_gives_the_light_to_the_screen`.
- All that is drawn is held to what the picture holds: `all_that_is_drawn_is_held_to_what_the_picture_holds`.
- Each end of the list is whole by itself: `each_of_its_two_ends_is_whole`.
- In a world, at dusk and by a flashlight at night: no number without end or below nought, the same picture within 1 of 255 on the mean with no edge smoothed, and today's to the last bit once turned back: `the_light_is_given_to_the_screen_at_the_end`.

## Why so

- A switch by a number, not by two programs: nothing is compiled twice, and it turns while one looks.
- The scene's picture is of floats in both: that is what keeps today's look while the work goes on.

## State

Step L2a of the plan. What is still painted, or mixed in the screen's numbers with the switch on: L2b and L2c.
