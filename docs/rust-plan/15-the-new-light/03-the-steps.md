# 15, part 03. The steps, how each is judged, the risks and the way back

A part of [15, the new light](../15-the-new-light.md). The design they build: [part 02](02-the-design.md). Its steps are L1 to L5 (p7-01 to p7-03, p5-05 and p7-04 in
older pages); the letters cut them into pieces that each leave the game whole. **One at a time, each begun with the owner's OK**
(CLAUDE.md). L1 is begun; this page says how each step stands.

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
| **L1. A tested point to go back to**. **Begun**, 2026-12-24 | The commit named here and tagged by the session that merges; the 16 views below, their pictures and figures; each pass's time in each; the stillness of each; `compare.mjs` telling all of the above in one run | The table of views is filled in this plan, and a second run of the same commit gives the same figures (worst 0 or 1) | 6 to 10 |
| **L2a. The scene in floats, the switch, the pass that tones** | What it needs, by file and function: **[part 04](04-what-l2a-needs.md)**. `Colour` in 16-bit floats; `--new-light` and its number; the list's second end (`smooth` in light by weight, `tone`); `asSeen` cut in curve and encoding; every program that only lights (the land, things, stones, the person, grass, trees, the ship with its glass and glows, the sky from the ground) ending in light with the switch on; the others by a true `lightOf` | Off: within 1 of 255 in all views. On, by day, on foot, `--edges=off`, no gate in view (views `02-snow`, `07-wood`, `07-jungle`): within 2; with the edges, only edges moved. (The wood at noon as it is, and the land from high up, cannot be: a wood is edges, and the limb goes through a screen.) Measured: the float picture, the curve gone from the programs, `tone` alone (16.4's items 1 to 3) | 10 to 16 |
| **L2b. What is mixed, mixed in light** | The planet's air over the sky and the limb from 500 m up (`globeOver`, `throughAir`: the largest of them, seen in views 9 and 10); the sun's glare and rays, and the aurora seen from above it, added; the worlds beside, each at this eye's exposure and not its own; the far trees' dots; the gate's lines. (The land's fade between two airs and the jumper's glass come with L2a.) | Each before and after in this plan with its figures; the glare weaker by what 15.3 says and nothing else; no "screen" left in a shader's text | 8 to 12 |
| **L2c. What glows gets a true amount** | Chevrons and keys; the horizon, its foam, the kawoosh. (The jumper's lamps are true amounts already: what they cast held to the same numbers) | The gate by day, at dusk and at night shown; what is drawn and what is cast from one number (a test); nothing added after the curve; the horizon by day glows and reflects, as the owner settled | 12 to 20 |
| **L2d. The smoothing in light** | Its two sums measured, one kept; the kept picture corrected by the exposure. (The sea's depth in `tone` and the ceiling come with L2a, which cannot do without) | Stillness no worse than L1's in any view; twigs before a bright sky within the figure the kept sum promises; walking out of a cave leaves no trail; measured (item 4) | 5 to 8 |
| **L2e. The bloom** | The glow's passes; its share and width set once, the eye's; the sun's own glare kept as its sum | Lamps, chevrons, lava, the horizon and glints each with a halo and no flicker (stillness); measured from half and from a quarter of the size (item 5); shown with and without at L5 | 8 to 14 |
| **L3a. The same light on land, trees, ships and people** | `falls`, told how each asked before ([part 02](02-the-design.md)); each material's answer moved to read it; the copies gone | Both ends of the switch within 1 of 255 of what they were; the test that only `falls` reads the lights; the jumper out of the air lit through `falls` by where it is (ticket 97's mend moved in, view 10 unchanged by it) | 14 to 22 |
| **L3b. The gaps closed** | Shadows on the ship; its lamps on its pilot; the DHD lit as the gate; the land's shadow asked one way by all; any other of [part 01](01-what-there-is.md)'s count. Switch on only. (The frozen sea's was the land's shadow: ticket 91, mended) | Each shown before and after, one at a time | 6 to 10 |
| **L3c. Lamps by squares** | The lamps' one list, given out to boxes each frame; the fixed limits ended; the eye told of the lamps near | The same picture where lamps are under today's limits; a camp of thirty fires all lighting (a campfire is no lamp yet: it becomes one here); measured against today's lists in three views (item 6) | 12 to 18 |
| **L4a. Shade in the air: the far air asks the land's shadow** | The sun's share of the far air's light cut where the land shades it, by a coarser and wider picture of the land's shadow made for it ([part 02](02-the-design.md)); the far trees' dots, which sum their air by themselves over 500 m up, the same. Switch on only, and in flight alone: on foot the far air is not drawn | Mountains at a low sun: the valleys' air darker than the ridges', by a figure; the plain at noon unchanged; measured (item 7) | 8 to 14 |
| **L4b. Rays between peaks** | The rays at a pixel, at half size, only at a low sun | A ray seen from a peak out of view; stillness; measured by its steps; **only if L4a's cost and the owner say so** | 10 to 16 |
| **L5. Before and after, for the owner's yes** | The 16 views side by side, the switch turned in one open copy, the costs before and after, what moved and why in a page | The owner's yes or a list of what to change. On the yes: the switch on by default, then the old lines, `lightOf` and the list's old end taken out, the tests of part 02 holding (4 to 6 h of the hours) | 9 to 14 |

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

## Risks, and what answers each

| Risk | What answers it |
|---|---|
| The float picture costs the default game time before the owner has said yes | Measured first, in L2a. If over some 0.3 ms: the old end keeps its 8-bit picture and the programs that draw into the scene get a second pipeline, at the price of their compiling |
| A number past the ceiling or below 0 spreads through the bloom and the kept picture as black or white squares | The one function every program ends with; a test; the bloom's first halving weighted |
| Edges and twigs change weight | The smoothing through today's own numbers, if its time allows; view 7 |
| What glows is too dim by day or too bright at night | Its amounts are the owner's own of 2026-12-20, in one place; the horizon lit as water; views 5, 6 and 15 |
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
