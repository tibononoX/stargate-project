# Down to a star's surface: what a flight found (2026-12-26)

Part of [the suns](../19-the-suns.md). The owner, 2026-12-26: "take a jumper and fly to a few stars, going real close and down to their surface, as close as you can, and figure out issues, bugs, and ways to improve their close up visuals". Nothing here is mended yet; each step waits for the owner's word.

**Flown and looked at**: world 3000's yellow sun, from the pilot's seat, from three radii to its ground, then level over it; ten more by the free eye, at 3, 1.15 and 1.01 radii, straight down and at the horizon: 5046 (red dwarf), 493 (red supergiant), 254 (giant), 6 (hot blue), 253 (oval), 1 (white dwarf), 410 (brown dwarf), 73 (Wolf-Rayet), 43 (pulsar), 175 (magnetar). No timing was made.

## What is broken

| What one sees | Where it comes from |
|---|---|
| Low over a star, its arches and its glowing rim end in one dead straight line, black under it (red dwarf 5046, yellow 3000; under some 1.15 radii) | `close.wgsl`, `sunArches_` and `sunThrown_`: `dot(t, way) <= 0` drops all that is more than 90° from the star's middle; low down the horizon is there. `onSun_`'s `q` falls again past 90°, so it must be met as a line and a ball, not by that angle |
| A Wolf-Rayet star's soft edge is a hard cut at 1.15 radii, and at 1.01 its horizon bends the wrong way | `suns.wgsl`, `sunDisc_`: `off > rs * (1 + soft) + px`, an angle taken for a width; and the same `q` |
| Square dark patches with straight sides on the ground, from 1.3 radii | `sunMottled_` (`close.wgsl`): `sunSoft_` (`kinds.wgsl`) is a noise on a grid with flat steps, and all six sizes lie along the same axes |
| Under some 3,000 km over a sun, the ground is one blank colour: nothing tells that one moves or comes nearer | The finest cells are a seven-hundredth of its radius, the finest mottling a four-hundred-and-fiftieth: nothing smaller is made |
| Under a five-thousandth of its radius (some 150 km on the Sun) it would come no nearer at all (read in the code; the blank ground hides it) | `rs` held to 1.55 (`suns.wgsl`, `close.wgsl`), 0.9999 in `hour.rs:279` |
| At the horizon of the lowest flight the blank ground is drawn out in long curved bands | The same want of detail, seen flat on |
| From the pilot's seat the cabin is black with a star filling the windshield; from outside the jumper is a flat black shape before it | `jumpered.rs`, `in_space`: the star is one beam from its middle, though it fills half of all one sees |
| The HUD's figures are orange on orange; labels of planets behind the star show through it; no height over the star is told | The jumper's HUD (session `hud`) |
| Space is brown round an orange star, navy round a blue one, then black from lower down | Its glare, held (`sunVeil_`), but spread over all the view |

## What is poor

- **Hot stars, white dwarfs, the Wolf-Rayet and the dead stars' balls are the same pale flat blue ball**: a faint grain, no more. The brown dwarf is flat orange, its bands hardly seen, and the stars round it electric blue.
- **Sunspots are flat stickers**: pale brown, one tone within, a clean edge, nothing around them stirred by them.
- **The arches are five smooth bands on a flat sheet**, like rubber: from near, nothing of the rains' fine threads.
- **The cells are flat tiles with a thin line round them**: no depth, no glow from below.
- **Nothing stands on the ground** at the horizon: the rim is a smooth band, no flames, no haze one comes down into.
- **Nothing is felt**: no shaking, no heat on the glass; the jumper just stops.

## Steps proposed

1. **The broken things**: the cuts, the Wolf-Rayet's edge, the square patches, the star that stops growing.
2. **A ground at every height**: finer and finer detail down to the hull's own size, always some of it in view and moving; cells with depth, bright within and dark in their lanes; no wavy lines.
3. **What stands on it**: a skin of small flames at the horizon and a glowing haze one sinks into; the arches made of the rains' threads (`sunLoops_`), flown under and through; spots sunken, dark and red within, their surroundings drawn toward them.
4. **Its light in the jumper**: a star lights by as much of the view as it fills, round the hull and into the cabin; the HUD readable before it, its height over the star told (with `hud`).
5. **A face for each**: hot stars, white dwarfs, the Wolf-Rayet's streaming gas, brown dwarfs' storms and bands, the dead stars' hot crust.
6. **Felt**: the air of the star wavering on the glass, the hull shaking and its sound, stronger the lower. Whether one can die there stays in [the backlog](../../backlog/01-before-the-cutover.md) ("Dangerous stars").

Each is timed before and after: what is drawn close costs by the pixel, and a star then fills them all ([06](06-from-close.md): 4.9 to 5.4 ms from 1.75 radii).
