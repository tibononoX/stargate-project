# The light shown

## Job

From the light the scene's programs work out to the screen's numbers: the eye's night sight, its curve, the screen's encoding, the noise; and the switch between the two ways it is done ([the plan](../../../docs/rust-plan/15-the-new-light.md)).
**Not its job**: how open the eye is ([the air's light](the-airs-light.md)); the edges ([smooth edges](smooth-edges.md)); what the light is.

## Owns

- `draw/src/light.rs`
- `draw/shaders/pass/tone.wgsl`
- `draw/shaders/pass/smoothLight.wgsl`
- `draw/shaders/pass/raysLight.wgsl`
- `draw/src/glow.rs`
- `draw/shaders/glowing.wgsl`
- `draw/shaders/pass/glowFrom.wgsl`
- `draw/shaders/pass/glowDown.wgsl`
- `draw/shaders/pass/glowUp.wgsl`
- `draw/shaders/glows.wgsl`
- `draw/shaders/northern.wgsl`
- `desk/tests/light.rs`

**Door**: `Scene::new_light`, `Scene::light_ready`, `Scene::light_turned`, `Scene::glow_as`, `Scene::glows`; in the shaders, `made/globe.wgsl`: `inLight`, `asSeen`, `dithered`, `shown`, `painted`, `paintedOn`, `paintedOver`; `glows.wgsl`: `glows_`, `lampStrong_`.

Door sum: `e791b14e`

## In and out

In: light, in the eye's own units (1: what an eye so open sees near white), from every program that draws into the scene. Out: `View`, the screen's numbers. The switch: `--old-light`, F1 in a development build (and `--glow`, F2: how much of the glow); one number of the frame's block, `fr.u_light.x`, written by the scene over what each moment tells.

## How it is built

- **Off** (`--old-light`, the game's own till the owner's yes of 2026-12-25; it leaves the game next): each program ends in the screen's numbers (`asSeen` is `shown`), the scene's picture holds them, `smooth`, `rays` and `shafts` go on as they did.
- **On** (the game's own since): `asSeen` gives the light back, `dithered` holds it between 0 and 60,000 (16-bit floats end at 65,504); `smoothLight` smooths the edges, `raysLight` spreads the sun's light, `tone` gives it all to the screen: the sea it is seen through, the curve, the encoding, the sun in the eye, the noise.
- **The night's blue-grey (`rodded`) is each program's in both**: it is a light for a light, and a program alone knows how much more light a lamp-lit pixel truly holds (`lampSeen_`).
- **What is mixed is mixed in light** (since L2b): the planet's air over the sky (`globeOver`, `throughAir`), the aurora from above (`overLight`, added), the sun's glare and rays (`tone`, added), the worlds beside (each turned to this eye's opening: `Besides`), the far trees' dots, the gate's lines. `lightOver` and `letThrough` are the two ways in one text: added and its true colours in light, a screen and mostly grey as today.
- **What glows is laid past the eye's night sight**: added after `asSeen`, with its colours, for it is seen as it is painted.
- **What glows gives off its own light, never lit from outside** (`glows.wgsl`; the owner, 2026-12-25: "it should clearly emit light"; "Don't touch the color of the event horizon itself"; "No shadow should show on the event horizon"): the event horizon, the kawoosh, the chevrons, the DHD's keys and dome are as bright as they are painted by night, twice that by day (`BY_DAY_`, measured beside a clip of the show), their colours their painting's. (A chevron's and a key's glass is lit by the day besides, in its lamp's colours.) What they cast on the land is told apart (`sim/src/gate_light.rs` `DIMMED`): from L2c till then they were drawn by it, and by day the pool was a dull blue.
- **The northern lights are shown stronger than they are** (`northern.wgsl`; the owner, 2026-12-25), the switch either way: seven times (`STRONGER`, `world/src/sky/northern.rs`), held under white, never greyed by the night sight. What they cast on the land is as much stronger, and falls under their ring wherever it is ([a sky at an hour](a-sky-at-an-hour.md)).
- **The glow** (since L2e, `glow.rs`, timed as `glow`, just before `tone`): what the screen cannot give of a light is scattered round it as the eye scatters it, by the sun's glare's own law; the suns left out, whose glare is `sunInEye_`.
- **What is scattered in the eye** (the sun's glare, its rays, the glow) is laid by `tone` over all that is seen, after the curve and by its law, each colour lifting its own and lowering none: summed before the curve, which keeps a bright light's hue, a red sun's glare took the green out of the sky round it (a pink ring round a pale disc, on Chulak, 2026-12-24).
- **What white is** (`whitened_`: [the suns in a sky](the-suns-in-a-sky.md)): `tone` turns all it is given part of the way from the colour of what lights the day to white, before the curve, the glare, the glow and the rays with it. The suns' glare is in rays and held (`sunVeil_`) by the same page's rule.
- **The picture kept from frame to frame** follows the eye as it opens (since L2d, `Smooth::open`): what was kept is told by how much.
- **What is still painted** (the rays' colour) is mixed in the screen's numbers, then `painted`: the light that is shown so, the curve and the encoding undone (0.01 of 255 on the mean, 1.8 at worst; white comes back as 9.2). What is laid over the rest by its cover: `paintedOver`; what is added to it: `paintedOn`, none where it is painted black (the encoding shows all light under 0.0008 as black: that much was added over a whole view).
- **The picture is of eight bits a colour with the switch off**, of floats with it on (`pictures::colour`), so the programs that draw into it are made for one end: the one the game opens with (`Trust::light`). F1 asks for the other's, for every world made ahead too, whatever for (`Flown::all_ahead`; `Scene::light_ready`: those another scene has are its own), and turns once they are there (`light_turned`); both are kept from then on. One that cannot be made is said, and the light left as it is.

## What is modular

A new program that only lights ends in `dithered(asSeen(light))` and is right in both. The curve and the encoding are two functions: a screen of another kind needs only the second.

## What must hold

- Light is given to the screen in one place, but for the programs named: `one_pass_gives_the_light_to_the_screen`.
- All that is drawn is held to what the picture holds: `all_that_is_drawn_is_held_to_what_the_picture_holds`.
- Each end of the list is whole by itself: `each_of_its_two_ends_is_whole`.
- In a world, at dusk and by a flashlight at night: no number without end or below nought, the same picture within 1 of 255 on the mean with no edge smoothed, and today's to the last bit once turned back: `the_light_is_given_to_the_screen_at_the_end`.

## Why so

- A switch by a number, not by two texts: one text is read, whichever end is drawn, and it costs 0.1 ms at the most.
- The picture was of floats in both till 2026-12-24: with the switch off that took more than the plan allowed (below).

## Cost

2026-12-24, 2560 x 1440, RTX 4060 Ti, Direct3D 12. Off: 0.1 ms at the most over the game before it. On: 0.25 to 0.6 ms more, 1.1 in the mountains: the glow 0.15 to 0.21, `smoothLight` 0.27 to 0.33, `raysLight` 0.31, `tone` 0.08 to 0.30, in place of `smooth` (0.20 to 0.32), `rays` and `shafts`; the colour pass 0.2 to 0.55 more, its picture of floats twice as wide.

## State

Steps L2a to L2e of the plan. What is shown comes from [the light that falls](the-light-that-falls.md) (L3a).
