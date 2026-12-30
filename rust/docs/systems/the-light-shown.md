# The light shown

## Job

From the light the scene's programs work out to the screen's numbers: the eye's night sight, its curve, the screen's encoding, the noise ([the plan](../../../docs/rust-plan/15-the-new-light.md)).
**Not its job**: how open the eye is ([the air's light](the-airs-light.md)); the edges ([smooth edges](smooth-edges.md)); what the light is.

## Owns

- `draw/src/light.rs`
- `draw/shaders/pass/tone.wgsl`, `draw/shaders/pass/tone_corners.wgsl`
- `draw/src/glow.rs`
- `draw/shaders/squeeze.wgsl`
- `draw/shaders/glowing.wgsl`
- `draw/shaders/pass/glowFrom.wgsl`
- `draw/shaders/pass/glowDown.wgsl`
- `draw/shaders/pass/glowUp.wgsl`
- `draw/shaders/glows.wgsl`
- `draw/shaders/northern.wgsl`
- `desk/tests/light.rs`

**Door**: `Scene::glow_as`, `Scene::glows`, `Scene::squeeze_as`, `Scene::squeezes`, `Scene::much`, `Scene::much_as`, `Scene::much_told` (`glow::Much`, `turned`: F2); in the shaders, `made/globe.wgsl`: `asSeen`, `dithered`, `shown`, `painted`, `paintedOn`, `paintedOver`; `glows.wgsl`: `glows_`, `lampStrong_`.

Door sum: `6e9328a4`

## In and out

In: light, in the eye's own units (1: what an eye so open sees near white), from every program that draws into the scene. Out: `View`, the screen's numbers. By hand: `--glow`, F2 in a development build (how much of the glow, how much the range is squeezed).

## How it is built

- **The scene's picture holds light** (the game's own since the owner's yes of 2026-12-25; till then each program gave the screen's numbers by itself, and a switch turned the one into the other): `asSeen` gives the light back, `dithered` holds it between 0 and 60,000 (16-bit floats end at 65,504); `smooth` smooths the edges, `rays` spreads the sun's light, `tone` gives it all to the screen: the sea it is seen through, the curve, the encoding, the sun in the eye, the noise.
- **The night's blue-grey (`rodded`) is each program's**: it is a light for a light, and a program alone knows how much more light a lamp-lit pixel truly holds (`lampSeen_`).
- **What is mixed is mixed in light** (since L2b): the planet's air over the sky (`globeOver`, `throughAir`), the aurora from above (`over`, added), the sun's glare and rays (`tone`, added), the worlds beside (each turned to this eye's opening: `Besides`), the far trees' dots, the gate's lines.
- **What glows is laid past the eye's night sight**: added after `asSeen`, with its colours, for it is seen as it is painted.
- **What glows gives off its own light, never lit from outside** (`glows.wgsl`; the owner, 2026-12-25: "it should clearly emit light"; "Don't touch the color of the event horizon itself"; "No shadow should show on the event horizon"): the event horizon, the kawoosh, the chevrons, the DHD's keys and dome are as bright as they are painted by night, twice that by day (`BY_DAY_`, measured beside a clip of the show), their colours their painting's. (A chevron's and a key's glass is lit by the day besides, in its lamp's colours.) What they cast on the land is told apart (`sim/src/gate_light.rs` `DIMMED`): from L2c till then they were drawn by it, and by day the pool was a dull blue.
- **The northern lights are shown stronger than they are** (`northern.wgsl`; the owner, 2026-12-25): thirteen times (`STRONGER`, `world/src/sky/northern.rs`), held under white, never greyed by the night sight. What they cast on the land is as much stronger as the picture shows them (`northern::shown`), no more, and falls under their ring wherever it is, from its side ([a sky at an hour](a-sky-at-an-hour.md)).
- **The glow** (since L2e, `glow.rs`, timed as `glow`, just before `tone`): what the screen cannot give of a light is scattered round it as the eye scatters it, by the sun's glare's own law; the suns left out, whose glare is `sunInEye_`. (While but a part of a sun is over the world's edge, what is bright beside it glows still, its own sliver no more than the rim does, `SLIVER_`: left out with it, the rim had a dark smudge there.) A point alone, thousands of times white, glows as one of `POINT_` times it, and the glow is read round a ring (`tone.wgsl` `glowAt_`, `glowUp.wgsl`): a bright star stood in a small square of light. Whether a light is such a point is told by what is seven pixels round it too (since 2026-12-30): by one of the picture's own points alone, a small lamp that filled it whole was not held, and had a box of light on it.
- **The range of light is squeezed** (`squeeze.wgsl`, since 2026-12-29; [the plan's part 10](../../../docs/rust-plan/15-the-new-light/10-the-range-of-light.md)): one opening of the eye cannot show a dark cabin and the land in the day outside it. `tone` tells a broad part of the view far brighter than the eye is set for by less, all of it by as much, so that its detail and its colours stay. How bright what is alike round a pixel is, is read from the glow's pictures, which keep the mean of the light's logarithm in their fourth (`u_broad`); across an edge nothing is taken, or there was a halo along it. Under its beginning (`SQUEEZED_FROM_`) nothing changes at all, nothing dark is lifted, nothing small is touched. The glow is of the light so squeezed, as the last frame's pictures have it.
- **What is scattered in the eye** (the sun's glare, its rays, the glow) is laid by `tone` over all that is seen, after the curve and by its law, each colour lifting its own and lowering none: summed before the curve, which keeps a bright light's hue, a red sun's glare took the green out of the sky round it (a pink ring round a pale disc, on Chulak, 2026-12-24).
- **What white is** (`whitened_`: [the suns in a sky](the-suns-in-a-sky.md)): `tone` turns all it is given part of the way from the colour of what lights the day to white, before the curve, the glare, the glow and the rays with it; never for more of a colour than the coolest true star lacks (`LEAST`): under a sun with no blue at all, lamps and dusk were pure blue. The suns' glare is in rays and held (`sunVeil_`) by the same page's rule.
- **The picture kept from frame to frame** follows the eye as it opens (since L2d, `Smooth::open`): what was kept is told by how much.
- **What is still painted** (the rays' colour) is mixed in the screen's numbers, then `painted`: the light that is shown so, the curve and the encoding undone (0.01 of 255 on the mean, 1.8 at worst; white comes back as 9.2). What is laid over the rest by its cover: `paintedOver`; what is added to it: `paintedOn`, none where it is painted black (the encoding shows all light under 0.0008 as black: that much was added over a whole view).
- **The picture is of floats** (`Res::Colour`, 16 bits a colour), so all that draws into it is made for that.

## What is modular

A new program that only lights ends in `dithered(asSeen(light))` and is right. The curve and the encoding are two functions: a screen of another kind needs only the second.

## What must hold

- Light is given to the screen in one place, but for the programs named: `one_pass_gives_the_light_to_the_screen`.
- All that is drawn is held to what the picture holds: `all_that_is_drawn_is_held_to_what_the_picture_holds`.
- In a world, at dusk and by a flashlight at night: no number without end or below nought; the glow and the sun in the eye darken nothing; the open gate gives off its light by day, its colours its painting's: `the_light_is_given_to_the_screen_at_the_end`.

## Why so

- One picture of light, not each program's own numbers for the screen: what is mixed, smoothed, spread and laid over the rest then adds as light does, and one place says how it is shown.

## Cost

2026-12-24, 2560 x 1440, RTX 4060 Ti, Direct3D 12. Over the game before it: 0.25 to 0.6 ms more, 1.1 in the mountains: the glow 0.15 to 0.21, `smooth` 0.27 to 0.33, `rays` 0.31, `tone` 0.08 to 0.30, in place of an older `smooth` (0.20 to 0.32) and rays; the colour pass 0.2 to 0.55 more, its picture of floats twice as wide.

## State

Steps L2a to L2e of the plan. What is shown comes from [the light that falls](the-light-that-falls.md) (L3a).
