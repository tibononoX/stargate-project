# 15, part 03. The steps, how each is judged, the risks and the way back

A part of [15, the new light](../15-the-new-light.md). The design they build: [part 02](02-the-design.md). Its steps are L1 to L5 (p7-01 to p7-03, p5-05 and p7-04 in
older pages); the letters cut them into pieces that each leave the game whole. **One at a time**; the owner's OK for all
that are left was given on 2026-12-24 ([the index](../15-the-new-light.md)). All are built but L4b, left out; this page says how each step stands, [part 05](05-what-each-step-came-to.md) and [part 07](07-the-last-steps.md) what each came to.

**Hours** are Claude's own, guessed now, the time between sessions not in them. The Rust plan's first phases took 28 % of their guessed hours
([part 06](../06-the-phases.md)): at that pace these **108 to 174 h** would take some 30 to 50. **Each step is judged by numbers and by a few aimed
pictures of Claude's own**; the owner's eyes are asked once, at L5, and whenever they choose to look before.

## How a step is judged

- **The views** (L1 made them; [below](#the-16-views-of-l1)): the same seed, place, clock and window (2560 × 1440), the smoothing settled; kept out of git, their
  figures in this plan. Taken with no window, by one tool, and not in a copy driven by orders: a copy's clock, its sea and its trees go on between two orders, so
  that two pictures of the same build differ by more than a step may move. ([WORKFLOW](../../WORKFLOW.md), 5, leaves a picture against another build's out of its rule.) What a step
  looks like as one walks through it is still tried [in an open copy](../../../rust/docs/recipes/driving-an-open-copy.md).
- **Against today's**: `tools/today/compare.mjs`, picture against picture: the mean and the worst difference of 255, the share of pixels more than 2
  apart, and a picture of the difference. Switch off: within 1 at worst, at every step. Switch on: the step says what may move and by how much, from
  the sums of [section 15.3](../../render-tricks/07-light-in-true-amounts.md); anything else that moved is a fault.
- **Stillness**: two frames one after the other with the eye still, their mean difference. A bloom or a smoothing that flickers shows there as a number.
- **Cost**: each pass's time on the card in each view, alone (`--timing`, one game open), before and after. The eye and the clock stand still meanwhile: what is
  drawn again only as one moves or as it goes on (the land's pages, the horizon's water, the kawoosh, a world beside) is not in it.

## The steps

| Step | What it brings | Done when | Hours |
|---|---|---|---|
| **L1. A tested point to go back to**. **Done**, 2026-12-24, at `b0fd4c57` ([its figures](#l1s-figures)) | The commit named here and tagged by the session that merges; the 16 views below, their pictures and figures; each pass's time in each; the stillness of each; `compare.mjs` telling all of the above in one run | The table of views is filled in this plan, and a second run of the same commit gives the same figures (worst 0 or 1) | 6 to 10 |
| **L2a. The scene in floats, the switch, the pass that tones**. **Built**, 2026-12-24 ([its figures](05-what-each-step-came-to.md)) | What it needs, by file and function: **[part 04](04-what-l2a-needs.md)**. `Colour` in 16-bit floats; `--new-light` and its number; the list's second end (`smooth` in light, by a root of it: [part 04](04-what-l2a-needs.md), 6; `tone`); `asSeen` cut in curve and encoding; every program that only lights (the land, things, stones, the person, grass, trees, the ship with its glass and glows, the sky from the ground) ending in light with the switch on; the others by a true `lightOf` | Off: within 1 of 255 in all views. On, by day, on foot, `--edges=off`, no gate in view (views `02-snow`, `07-wood`, `07-jungle`): within 2; with the edges, only edges moved. (The wood at noon as it is, and the land from high up, cannot be: a wood is edges, and the limb goes through a screen.) Measured: the float picture, the curve gone from the programs, `tone` alone (16.4's items 1 to 3) | 10 to 16 |
| **L2b. What is mixed, mixed in light**. **Built**, 2026-12-24 | The planet's air over the sky and the limb from 500 m up (`globeOver`, `throughAir`: the largest of them, seen in views 9 and 10); the sun's glare and rays, and the aurora seen from above it, added; the worlds beside, each at this eye's exposure and not its own; the far trees' dots; the gate's lines. (The land's fade between two airs and the jumper's glass come with L2a.) | Each before and after in this plan with its figures; the glare weaker by what 15.3 says and nothing else; no "screen" left in a shader's text | 8 to 12 |
| **L2c. What glows gets a true amount**. **Built**, 2026-12-24 | Chevrons and keys; the horizon, its foam, the kawoosh. (The jumper's lamps are true amounts already: what they cast held to the same numbers) | The gate by day, at dusk and at night shown; what is drawn and what is cast from one number (a test); nothing added after the curve; the horizon by day glows and reflects, as the owner settled | 12 to 20 |
| **L2d. The smoothing in light**. **Built**, 2026-12-24 | Its two sums measured, one kept; the kept picture corrected by the exposure. (The sea's depth in `tone` and the ceiling come with L2a, which cannot do without) | Stillness no worse than L1's in any view; twigs before a bright sky within the figure the kept sum promises; walking out of a cave leaves no trail; measured (item 4) | 5 to 8 |
| **L2e. The bloom**. **Built**, 2026-12-24 | The glow's passes; its share and width set once, the eye's; the sun's own glare kept as its sum | Lamps, chevrons, lava, the horizon and glints each with a halo and no flicker (stillness); measured from half and from a quarter of the size (item 5); shown with and without at L5 | 8 to 14 |
| **L3a. The same light on land, trees, ships and people**. **Built**, 2026-12-24 ([what it came to](05-what-each-step-came-to.md)) | `falls`, told how each asked before ([part 02](02-the-design.md)); each material's answer moved to read it; the copies gone | Both ends of the switch within 1 of 255 of what they were; the test that only `falls` reads the lights; the jumper out of the air lit through `falls` by where it is (ticket 97's mend moved in, view 10 unchanged by it) | 14 to 22 |
| **L3b. The gaps closed**. **Built**, 2026-12-24 ([what it came to](05-what-each-step-came-to.md)) | Shadows on the ship; its lamps on its pilot; the DHD lit as the gate; the land's shadow asked one way by all; any other of [part 01](01-what-there-is.md)'s count. Switch on only. (The frozen sea's was the land's shadow: ticket 91, mended) | Each shown before and after, one at a time | 6 to 10 |
| **L3c. Lamps by squares**. **Built**, 2026-12-24 ([what it came to](05-what-each-step-came-to.md)) | The lamps' one list, given out to boxes each frame; the fixed limits ended; the eye told of the lamps near | The same picture where lamps are under today's limits; a camp of thirty fires all lighting (a campfire is no lamp yet: it becomes one here); measured against today's lists in three views (item 6) | 12 to 18 |
| **L4a. Shade in the air: the far air asks the land's shadow**. **Built**, 2026-12-25 ([what it came to](07-the-last-steps.md#l4a-shade-in-the-air-between-peaks)) | The sun's share of the far air's light cut where the land shades it, by a coarser and wider picture of the land's shadow made for it ([part 02](02-the-design.md)); the far trees' dots, which sum their air by themselves over 500 m up, the same. Switch on only, and in flight alone: on foot the far air is not drawn | Mountains at a low sun: the valleys' air darker than the ridges', by a figure; the plain at noon unchanged; measured (item 7) | 8 to 14 |
| **L4b. Rays between peaks**. **Moved**, 2026-12-25, to [the weather](../../rust-weather-plan/12-phases.md) (its storms' shafts, 10) | The rays at a pixel, at half size, only at a low sun | A ray seen from a peak out of view; stillness; measured by its steps; **only if L4a's cost and the owner say so** | 10 to 16 |
| **L5. Before and after, for the owner's yes**. **Done**, 2026-12-25, the yes given ([the index](../15-the-new-light.md)); its times in [part 07](07-the-last-steps.md#what-the-whole-of-it-costs); the game's own since, the old way taken out ([part 06](06-on-the-yes.md)) | The 16 views side by side, the switch turned in one open copy, the costs before and after, what moved and why in a page | The owner's yes or a list of what to change. On the yes: the switch on by default, then the old lines, `lightOf` and the list's old end taken out, the tests of part 02 holding (4 to 6 h of the hours) | 9 to 14 |

The land's own shadow picture is too short for L4a (40 km, where the far air goes to 410 and more: part 02); a map of the horizon for shade beyond the wider one is a step more, 8 to 12 h, only if L4a shows it is wanted.

## The 16 views of L1

World 3000 unless said; its hours as the gate's page uses them.

| | View | What it holds to |
|---|---|---|
| 1 | The gate from 14 m, 10 h | The reference of the gate's own page; the land's bands, stone |
| 2 | The brightest ground there is (snow or pale sand) at noon | The top of the curve, colours kept |
| 3 | The gate at dusk, the sun low in view | The glare, rays through the leaves, the fade to night |
| 4 | Night, the gate shut | Stars, the aurora, the night's blue-grey, no light from nowhere |
| 5 | Night, the gate dialled, the kawoosh at 1.5 s | Chevrons, the kawoosh, the horizon, their light on the ground |
| 6 | Day, the gate open | The horizon by day |
| 7 | In the woods at noon | Crowns as one mass, a leaf's glow, twigs before the sky |
| 8 | Mountains at a low sun, valleys in view | The shade in the air |
| 9 | From 400 km | The look from high up, the limb, the worlds beside |
| 10 | In space over the planet's night side, the jumper in view | Stars high up, the sun's veil in space; a ship lit by where it is, not by the ground below (ticket 97) |
| 11 | The jumper's cabin by day, and at night with its lamps | Glass, glows, the HUD, a lit room's eye |
| 12 | Under the sea | The colours lost with depth |
| 13 | A lava field and fires at night | Many lamps |
| 14 | Far trees at dusk | The dots |
| 15 | The DHD close, its keys lit | The glow on stone |
| 16 | One frame of the trip | That it has not moved |
| 17 | A red sun in an open sky (Chulak), since 2026-12-24 | No ring round it: what the eye scatters lifts every colour |

## L1's figures

Taken at `b0fd4c57`, on the owner's card, 2560 × 1440. A second run of the same commit, its views in the other order, gave the same pictures: worst 1 of 255, and the same stillness. The pictures are out of git (`F:/devWeb/stargate-build/new-light/l1`); the views' lines are in
[`rust/tools/today/light.views`](../../../rust/tools/today/light.views), the words after a view's hour told in [the tools' page](../../../rust/docs/systems/benches-and-pictures.md).

| View | Its place, hour, height, turn, and what else | The card, ms | Its slowest passes | Still: mean, worst |
|---|---|---|---|---|
| 01-gate | `gate:0,14 10 1.7,0,-6 on=foot` | 9.73 | colour 2.04, trees 1.94, afar 1.63, early 1.13 | 0.263, 84 |
| 02-snow | `25.596,-23.860 20.8 1.7,180,4 on=foot` | 5.78 | colour 3.25, pack 1.30, sort 0.32, smooth 0.25 | 0.039, 30 |
| 03-dusk | `gate:0,14 17.6 1.7,45,-6 on=foot` | 10.43 | colour 2.39, trees 1.94, afar 1.77, early 1.23 | 0.278, 111 |
| 04-night | `66,-41.254 9.0 1.7,0,-25 on=foot` | 2.85 | colour 0.97, sky 0.63, pack 0.61, smooth 0.24 | 0.004, 3 |
| 05-kawoosh | `gate:4,13 23.5 1.7,15,-5 on=foot dialled=12800` | 11.23 | trees 2.40, colour 2.33, afar 1.90, early 1.26 | 0.441, 119 |
| 06-horizon | `gate:0,10 12 1.7,0,-8 on=foot dialled=20000` | 11.86 | colour 2.74, trees 2.48, afar 1.90, early 1.40 | 0.261, 112 |
| 07-wood | `43.782,-52.106 22.7 1.7,0,-12 on=foot` | 7.32 | trees 1.63, colour 1.44, pack 1.23, early 0.88 | 0.301, 100 |
| 07-jungle | `-3.157,-34.897 21.5 1.7,0,-24 on=foot` | 9.22 | afar 2.79, trees 2.35, early 1.86, pack 0.68 | 0.265, 88 |
| 08-mountains | `25.596,-23.860 2.1 700,0,6` | 8.67 | colour 4.57, sky 1.84, pack 1.28, sort 0.31 | 0.045, 32 |
| 09-high | `gate 10 400000,0,12` | 5.51 | pack 2.23, colour 1.59, sky 1.13, sort 0.25 | 0.007, 2 |
| 09-limb | `gate 19.4 400000,35,13` | 5.18 | pack 1.94, colour 1.47, sky 1.21, sort 0.26 | 0.002, 1 |
| 09-beside | `-1.4565,156.5825 12 243416899,41.692,77.727 worlds=beside` | 1.65 | sky 1.07, smooth 0.20, colour 0.12, sort 0.08 | 0.001, 12 |
| 10-space | `gate 19.2 800000,90,12 jumper=31` | 4.33 | pack 1.63, sky 1.18, colour 0.99, smooth 0.20 | 0.007, 115 |
| 10-veil | `gate 19 400000,37,13` | 5.22 | pack 1.92, colour 1.45, sky 1.22, sort 0.26 | 0.006, 5 |
| 11-cabin-day | `gate 10 120,0,5 jumper=inside` | 7.49 | things 2.71, dots 1.26, pack 1.12, afar 0.67 | 0.077, 42 |
| 11-cabin-night | `gate 23 120,0,5 jumper=inside` | 7.36 | things 2.70, dots 1.26, pack 1.13, afar 0.67 | 0.020, 19 |
| 12-sea | `6.437,15.991 18.1 -3,0,10` | 11.46 | colour 9.23, pack 1.06, sky 0.28, smooth 0.27 | 0.015, 3 |
| 13-lava | `11.0990,5.5720 5.8 300,180,20` | 11.56 | colour 8.32, pack 1.61, dots 0.40, sort 0.38 | 0.437, 55 |
| 14-far-trees | `43.782,-52.106 4.2 250,0,8` | 8.16 | colour 4.38, pack 1.40, dots 1.01, sky 0.32 | 0.074, 46 |
| 15-dhd | `gate:-4.6,6.0 22 1.7,-15,28 on=foot dialled=5000` | 14.02 | colour 8.24, things 1.60, pack 1.31, afar 0.86 | 0.116, 71 |
| 16-trip | `gate 12 1.7,0,0 dialled=20000 trip=2.5` |  |  | 0.000, 0 |

- **One view again** (a merge moved it; from `rust/`, in a turn, the game built): `node tools/today/light.mjs take <folder> 07-wood`; its passes: `time` for `take`, in a turn of `--timing`; all of them: no name.
  Two sets held against each other: `node tools/today/compare.mjs --sets <before> <after>`. A step's switch goes at the end of the line: `--new-light`.
- **What its times leave out**: what is drawn again only as one moves or as the clock goes on, the worlds beside and the jumper in its own picture ("Cost", above).
- **What its pictures leave out**: a moon or a planet too far off for its own land is a plain ball in them (a window alone gives it its ground). Where a land is short of room (the snow, the wood, the jungle, the
  mountains, the far trees), its mesh is a little coarser than play's, so that it has room for all it wants: what play keeps there goes by what was looked at before. The times are play's own.
- **The names kept for [the suns](../19-the-suns.md)**: `falls` (L3a), `--new-light` and `fr.u_light.x`, its `.y` free for theirs (L2a). None is there yet.

## Risks, and what answers each

| Risk | What answers it |
|---|---|
| The float picture costs the default game time before the owner has said yes | Measured first, in L2a. If over some 0.3 ms: the old end keeps its 8-bit picture and the programs that draw into the scene get a second pipeline, at the price of their compiling |
| A number past the ceiling or below 0 spreads through the bloom and the kept picture as black or white squares | The one function every program ends with; a test; the bloom's first halving weighted |
| Edges and twigs change weight | The smoothing through today's own numbers, if its time allows; view 7 |
| What glows is too dim by day or too bright at night | It was, by day (the owner, 2026-12-25): it is drawn as it is painted, twice that by day, one number (`glows.wgsl` `BY_DAY_`); views 5, 6 and 15 |
| The made shaders are written again by the translator over a change | It cannot run any more, and must not be tried: it deletes them first ([part 01](01-what-there-is.md)). Every change to a made text goes in by `lean.mjs`, or the module leaves `made/` |
| Sessions that change the ground's and the plants' programs at the same time | L2a changes what two functions give, not those files ([part 04](04-what-l2a-needs.md), 10); L3a, which moves their answers, begins with both told |
| Another session adds a program meanwhile that tones by itself | The rule in the shaders' page from L2a on: a new program ends in the one function; the text test |
| The budget: 1 ms was left at the gate, none is since 2026-12-23 ([timed](../../plant-maker-plan/22-what-it-costs.md)), and the weather wants some | "Speed" done first, L1's figures taken after it; The curve taken out of every program gives some back; the bloom from a quarter; the rays only at a low sun and only if agreed. If the sum is still over, the session of [the phase "Speed"](../14-finishing-the-game.md) is told before L5, not after |
| The bloom softens the whole picture | No threshold but a small share; shown with and without; one number |

**What comes on top of it**: [how plants look](../22-how-plants-look/07-on-the-light-and-the-ground.md) (agreed on 2026-12-24). L3a gives the leaves' answer its one place, with room for a leaf's own slope and its own shade, both nought at first; the plants
change that answer after it, on the switch's new side, and nothing else of their look before L5's yes. A ground that changes a view of L1 meanwhile: that view is taken again at its merge.

**The way back**: the tag of L1; the switch, off by default until the yes and kept as `--old-light` after it; each lettered step its own commits,
so that one can be undone without the others.

## Needed from the game, by whoever builds

Figures this plan could not have: the eight measures of [section 16.4](../../render-tricks/08-one-light-lamps-and-shade-in-the-air.md), each at its step. Two questions of its first
writing are answered, from the code: the far air's 64 distances go from 300 m to some 410 km for an eye on the ground, 520 from 1 km up, 780 from 10 km, each
some 1.12 times the one before; from 400 km up, from 388 to 2,770 km, each 1.03 times; and the frame's list can change its end while the game runs ([part 04](04-what-l2a-needs.md), 1).
