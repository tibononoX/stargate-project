# Down to a star's surface: what a flight found (2026-12-26)

Part of [the suns](../19-the-suns.md). The owner, 2026-12-26: "take a jumper and fly to a few stars, going real close and down to their surface, as close as you can, and figure out issues, bugs, and ways to improve their close up visuals". Then, the same day: "Yes go ahead with all steps". Done one by one, each handed over by itself; all six are done.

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

## The steps

1. **Done, 2026-12-26: the broken things**: the cuts, the Wolf-Rayet's edge, the square patches, the star that stops growing.
2. **Done, 2026-12-26: a ground at every height**: finer and finer detail down to the hull's own size, always some of it in view and moving; cells with depth, bright within and dark in their lanes; no wavy lines.
3. **Done, 2026-12-26: what stands on it**: a skin of small flames at the horizon and a glowing haze one sinks into; the arches made of the rains' threads (`sunLoops_`), flown under and through; spots sunken, dark and red within, their surroundings drawn toward them.
4. **Done, 2026-12-26: its light in the jumper** (its height over the star told since by `hud`): a star lights by as much of the view as it fills, round the hull and into the cabin; the HUD readable before it, its height over the star told (with `hud`).
5. **Done, 2026-12-26: a face for each**: hot stars, white dwarfs, the Wolf-Rayet's streaming gas, brown dwarfs' storms and bands, the dead stars' hot crust.
6. **Done, 2026-12-26: felt**: the air of the star wavering on the glass and its sound, stronger the lower; the hull shook too, taken out on 2026-12-29 (the owner: "get rid of the effect that shakes the ship when getting too close"). Whether one can die there stays in [the backlog](../../backlog/01-before-the-cutover.md) ("Dangerous stars").

**What it costs**, timed alone, twice each, before and after (2026-12-26, 2560 x 1440, the sky's pass, ms): a yellow sun from 3 radii 2.5, now 2.7; from 1.75, 4.9, now 5.7; from 1.01 straight at it, the dearest there is, 8.3, now 10.9; its horizon from there 4.9, now 6.1; a Wolf-Rayet from 1.05 radii 1.7, now 4.4; a brown dwarf 2.0, now 7.0.

**Made cheaper, 2026-12-27, the same picture** (within 1 of 255 at every pixel): the search for a ground's cells was half of a brown dwarf's time, and is told out with no loop (`sunBoil_`, close.wgsl). Timed alone, twice, four builds in turn, the sky's pass, ms: a brown dwarf from 1.05 radii 7.0, now 4.9 (155 frames a second); a yellow sun from 1.01 straight at it 10.9, now 6.7 (119). Left of a brown dwarf's: its mottling 1.0, its heat's waver 0.9, its cells 1.4, the rest 1.5. Tried and left out: leaving a search's cells by groups inside a loop (5.85), a table of them (5.6), each asked for before it is worked out (5.2), three noises of the waver on the same corners (0.1 less); the waver's finest size gone and one size of cells over more of the view (0.45 less), as that takes some of its finest shimmer.

## How each is to be built

- **1** (`suns.wgsl` `onSun_`, `sunDisc_`; `close.wgsl` `sunArches_`, `sunLoops_`, `sunRain_`, `sunThrown_`, `sunMottled_`; `kinds.wgsl` `sunStirs_`; `hour.rs` `NEAREST`): more than a quarter turn from its middle, a look comes no nearer than the eye is; the rim is so much of its thin air as the look goes through. Held by `nothing_over_a_star_is_cut` (`desk/tests/suns.rs`).
- **2, where it is met**: the way out of the ball (`onSun_`'s `n`) is good to some 40 m on a Sun, and `far * cos - mu` loses all near the ground. Told instead: the eye's height `h` in radii (worked out in f64, `SunTold`, a row more); then `k = h (2 + h)`, `c` the look's cosine down, `s = k / (r c + sqrt(r² c² - k))` how far off it meets the ground, and `up h + t s` where, from the point under the eye, exact however low.
- **2, its noise**: in the star's own ways (`prime`, `cross(north, prime)`, `north`), not the sky's, in which the ground slides under its spots as the eye goes round. Each size's grid is told where the point under the eye lies in it (whole cells and the rest, from f64), and only the way from there is summed on the card.
- **2, its sizes**: two sizes of cells at once, chosen by a pixel's width where it is met, coming and going into one another, so that the cost is the same at every height; under the finest true cell (a seven-hundredth) made-up finer ones, down to some tens of metres.
- **2, its turning**: a star turns by the worlds' clock, sixty times life's: 120 km/s under a jumper that hangs over the Sun. Low over one that shines, a jumper is carried round with it: wholly under a tenth of its radius, not at all over half of it (`star_share`, `sim/src/drive.rs`; `Flying::spun_with`; the grounds from `told`, `desk/src/piloting.rs`).
- **3**: the flames are the rim's thin air by a noise at the point the look passes nearest, three sizes, none level with the eye; the arches are bundles of the rains' threads (`sunThreads_`); round a spot the ground is drawn in (`sunDrawn_`), its dark middle seen lower than its ground.
- **4**: `shp.u_wide` (`falls/ship.wgsl`: `wideShip_` on the hull, `wideIn_` in the cabin, `wideSeen_` in what mirrors), told by `desk/src/jumpered.rs`; what is left of the beam goes as the ball fills the view. The HUD's panes: `behind_` (`pass/hud_corners.wgsl`), told where the star is by `star_seen` (`desk/src/hud.rs`). Its height over the star, and planets' names that showed through it: mended by `hud`, 2026-12-27 (`height_over`, `desk/src/hud.rs`; `hidden`, `desk/src/hud_places.rs`).
- **5**: `sunOther_` (`close.wgsl`), by the look's kind; a Wolf-Rayet's and a white dwarf's told by `Look::fine` (`world/src/sky/looks.rs`).
- **6**: `felt::star_presses`: it presses as a world's air does, so the wind is heard on the hull by what was there already; the seat trembled by it till 2026-12-29; `sunHaze_` swims more the lower.
