# 15, part 05. What each step came to

A part of [15, the new light](../15-the-new-light.md). A section a step, from L2a on: what was built where it differs from what [part 03](03-the-steps.md) or [part 04](04-what-l2a-needs.md) said, its
figures before and after, what stays open. The views and how two sets are held against each other: [part 03](03-the-steps.md#the-16-views-of-l1). "Before" is the game at `a0d3b188` (2026-12-24) unless said.

## L2a. The scene in floats, the switch, the pass that tones

Built on 2026-12-24. The switch: `--new-light`, or F1 in a development build. How it works now: [the light shown](../../../rust/docs/systems/the-light-shown.md).

- **Off, against before**: every view within 1 of 255, a few pixels in 100,000 at 2 (the mean 0.003 to 0.09).
- **In a world, both ways from one start** (a test; no edge smoothed): at dusk 0.11 of 255 apart on the mean, at night by the flashlight 0.02, 7 at most; nothing without end, nothing under nought.
- **Under water the switch does change the picture**: 4.4 of 255 on the mean in view 12, all over. Today the smoothing brings it to the screen by a curve of its own (a power of 1 / 2.2, no straight foot),
  which lifts what is nearly black: the sea's dark reds by some 8. With the switch on it goes by the game's own, as all else. To be shown at L5.
- **Two things not as part 04 said**: the blue-grey of the night stays in each program (its part 1's last lines), and edges are smoothed and kept by a root of the light, not by weights (its part 6).

## L2b. What is mixed, mixed in light

Built on 2026-12-24.

- **The sun in the eye is its own light, added**: today's was a screen over the picture's numbers. The rays (`raysLight`) count as bright what the screen shows bright, as today's.
  View 03 came out 1.2 of 255 brighter on the mean all the same, most in the dark (seen on 2026-12-24): the encoding shows all light under 0.0008 as black, so what is painted black came back as that much
  light, added over the whole view. A light that is added is now none where it is painted black (`paintedOn`).
- **On, against before**, before that mend: the mountains at a low sun 0.46 of 255 on the mean, from 400 km 0.03, the limb 0.006, the worlds beside 0.12, space 0.004, the sun's veil 0.06, the far trees 0.12.
- **A world beside is seen by this eye**: its scene drew it for its own opening, so what it drew is turned by the ratio of the two before this world's air is laid over it.
- **The aurora from above** has a program of its own (`overLight`) for its blend is added; today's is a screen.
- **The far trees' dots** carry their light at their corners by its 1 / x (their packed number holds 0 to 4).

## L2c. What glows, in true amounts

Built on 2026-12-24. **Its amounts are changed since, on the owner's word**: "The open gate by day", at the end of this page. What follows is what it was.

- **One table of numbers**: the event horizon (206.9 cd/m² calm), the kawoosh (600), a lamp's glass (38.5) are drawn by what they cast on the land (`draw/shaders/glows.wgsl`; a test in `sim/tests/gate_light.rs`
  holds the two together). The painting still tells the colours and which part is brighter.
- **Lit by the day too**: the horizon as the water it is, its colours by the light that falls on it and some of the sky mirrored, more of it aslant; the foam of the kawoosh; the glass of a lit chevron, a key, the
  dome. So at noon the glow is nothing beside the day and the pool is lit; by night it glows.
- **By night each is seen as it is painted, by day as it is**: part 02 had the eye settle to a lamp by seven tenths of its log, the share by which it takes one into account for the rest of the view. So the horizon
  came out white by night, its waves gone; at nine tenths the kawoosh came out grey (both seen on 2026-12-24). What today's painting shows by night is what the owner approved, and it is painted
  to one measure: the horizon's 207 cd/m² for 0.41 of the eye's units, the kawoosh's 600 for 1.23, their whites whole: within 5 % of one another. So the painting is taken as what the eye that looks at the lamp sees, the lamp never more than it; where the eye is
  shut by the day it falls to what it truly is. No number is set by eye.

## L2d. The smoothing in light

Built on 2026-12-24.

- **The sum kept is the root** of x / (1 + x), not the one that gives today's edges to the step (1 − e^−x, then the root), whatever the second costs: a half float holds 1 − e^−x up to some 7.6 of the eye's units, and all that
  is brighter would come out as bright as that; the glow of L2e is made of just that. Over all pairs of lights from 0.001 to 60, at a quarter, a half and three quarters across an edge: 5 of 255 from today's on
  the mean for greys, 9 to 10 for two colours, 36 at most (a lamp's edge a little fatter); averaged as plain light it would be 42 to 55, and 190 at most.
- **The picture kept is told how much more open the eye is** (`Smooth::open`, `exposed`): coming out of a cave, or into another world, what was kept of the last frame is brought to this one's units. A test holds it.

## L2e. The bloom

Built on 2026-12-24 (`draw/src/glow.rs`; `--glow=<0 to 10>`, F2 in a development build).

- **Only what the screen cannot give is spread**: of a light x the screen gives 1 − e^−x, and the player's own eye scatters that; the rest, some x² / (2 + x), is scattered here. So a mid-grey gives none, a white
  wall a little, a lamp nearly all it is.
- **By the law the sun's glare has here already** (10 / θ³ + 0.6 / θ² of what comes in, θ in degrees): six pictures, the first a quarter as wide as the window, each half the one before, each laid as much as the law
  scatters at its width. Nothing in it is set by eye; the one number is how much of it all (1: the eye's). Two tests hold the law to `shafts.wgsl`'s and the shares to the law's own sum.
- **The suns are left out of it**: their glare is worked out from what they are, and holds all their light already.
- Under water it is spread out of what the sea lets through.

## All of L2 together

At `14512fe5` (2026-12-24), against the game at `a0d3b188`. Of 255, on the mean; "brighter": how much, its sign kept.

| View, the switch on | Apart | Worst | Brighter | Still, before and on | What moved |
|---|---|---|---|---|---|
| 01-gate | 0.37 | 59 | +0.32 | 0.260, 0.263 | the chevrons dimmer by day, a halo round what glints |
| 03-dusk | 0.44 | 47 | +0.38 | 0.264, 0.264 | the glow of the sky by the sun |
| 05-kawoosh | 0.72 | 136 | +0.51 | 0.092, 0.089 | its rim, which was cut at the screen's white |
| 06-horizon | 4.39 | 166 | −3.61 | 0.257, 0.246 | a lit pool by day in place of a lamp, as the owner had settled (changed since) |
| 07-wood | 0.55 | 21 | +0.53 | 0.292, 0.292 | the sky's glow between the crowns |
| 08-mountains | 0.58 | 28 | +0.28 | 0.028, 0.031 | the limb's air over the sky |
| 13-lava | 1.36 | 45 | +1.33 | 0.435, 0.424 | the glow round it |
| 15-dhd | 0.68 | 71 | +0.58 | 0.070, 0.061 | the lit keys' halo |

- **Off**, all 21 views, L3a in it: 0.000 to 0.004 of 255 on the mean, 0.035 in the snow, 0.011 over the far trees. What is over one of 255 is what another piece of work changed in between (the mounds'
  earth, by their own ground): against the build before L3a of the same merge, nothing (L3a, below).
- **The test in a world** (`the_light_is_given_to_the_screen_at_the_end`), both ways from one start: at dusk 0.06 to 0.11 of 255, by the flashlight at night 0.04; the glow alone adds 0.38 at dusk, 0.004 at night.
- **The other views, on**, of 255 on the mean: 02-snow 0.83, 04-night 0.02, 07-jungle 0.35, 09-high 0.11, 09-limb 0.21, 09-beside 0.13 (the big moon 7 brighter), 10-space 0.02, 10-veil 0.16, 11-cabin-day
  0.46, 11-cabin-night 1.06 (its lit panels' halo), 14-far-trees 0.36, 16-trip nothing. **12-sea 4.33, all of it less red**: under water the reds were held to a least by today's sum of what the water takes; in
  light they go with depth as they should. To be shown at L5 by its name.
- **Cost**, ms, 2560 x 1440, the game before it (twice), then the switch off and on:

  | View | Before | Off | On |
  |---|---|---|---|
  | 01-gate | 9.98, 9.99 | 10.01 | 10.23 |
  | 06-horizon | 12.89, 12.89 | 12.93 | 13.21 |
  | 08-mountains | 10.71, 10.76 | 10.79 | 11.85 |
  | 10-space | 4.29, 4.30 | 4.37 | 4.59 |
  | 13-lava | 19.28, 19.13 | 19.23 | 19.71 |

  First built with the picture in floats at both ends, it took 0.3 to 0.6 ms with the switch off, where the plan allowed 0.3: all of it the wider picture (the mountains' colour 0.45 ms), none of it the switch
  itself (0.08, timed with its branch taken out). So the scene's picture is of eight bits a colour again while the switch is off, as part 03 had it for this case ("a second pipeline"): the programs that draw into
  it are made for one end, the other's as F1 is pressed. With the switch on: the glow 0.15 to 0.21, `smoothLight` 0.27 to 0.33, `raysLight` 0.31, `tone` 0.08 to 0.30, in the place of `smooth` (0.20 to 0.32),
  `rays` and `shafts`; the colour 0.2 to 0.55 more, its picture twice as wide.
- **The switch turned while one plays** (F1, F2): there and back in an open copy at dusk, and through the gate with it on. The world gone to was in the same light, and F1 there turned it back. A fresh reading of it found that the world waiting past the open gate was left at the
  other end (mended: every world made ahead turns with the one one is on), and that a shader saved wrong closed the game at F1 (now said, and the light left as it is).
- **What a fresh reading found**, mended before it was handed over: what glows was given the night's blue-grey (it is laid past it now), the glow's pictures were read half a pixel aside in a window whose size is no
  multiple of four, the sun's light was counted twice where its glare is not laid, a small window made no picture for the glow.
- **Found by going to another world with it on** (Chulak, a red sun in an open sky, which no view of L1's has): a pink ring round the sun. What is scattered in the eye was summed with the rest before the curve,
  which keeps a bright light's hue: more red, and the green went down before all went white. It is laid after the curve now, by the curve's own law, each colour lifting its own (`tone.wgsl`); a test in that world
  holds it: the sun in the eye and the glow darken nothing.
- **Left as it is**: a light so small and so bright that it is less than a pixel is held to 60,000 of the eye's units, and in the kept picture to less: its glow is weaker than its true one by night. No view shows it.

## L3a. One text for the light that falls

Built on 2026-12-24. How it works now: [the light that falls](../../../rust/docs/systems/the-light-that-falls.md). 1,600 lines of copies out, 330 in.

- **Not one call but the pieces of one**: `falls(at, n)` of part 02 as a single function would work out, for each thing, what it does not use, and hide how each asks. A place's light is a value (`Falls_`), what
  stands in its way another, the lamps' a third; each thing puts them together.
- **It is in the rules**, not in `draw/shaders` as part 02 had it: the land seen from afar is a rule and lights itself.
- **What was not alike is told by who asks**: how far up from its corner a thing looks for the hills' shade (30 m, or three quarters of a point), whether molten rock is among the lamps, whether the light is the
  eye's or the place's. Each is one word in a call, for L3b to end.
- **A leaf's own slope and shade** have their place in `litTree` (`its`, nought for all), for [how plants look](../22-how-plants-look/07-on-the-light-and-the-ground.md).
- **Out besides**: stone's and people's branches in the texts of the land, the grass, the specks (the translator had given each program all of the web game's materials; no program reached them).
- **The DHD and the gate's lines** still have their light from the processor. The DHD's is L3b's.
- **Off, to the number**: against the build before it, of the same merge, seven views (01, 02, 03, 06, both of 07, 14): 0.066 to 0.086 of 255 on the mean, worst 1, 2 in two of them: the
  rounding of a picture in floats against one of eight bits. **On**: against L2's own pictures, eight views: 0.000 to 0.002 on the mean, but for the mounds' earth as above.
- **What a fresh reading found**: no pixel of the game's that is other than before; the editor's viewer would have had no woods' shade on its ground, had it ever asked for it (mended); the test let through a text that read
  the shadows' pictures by themselves, and a name changed (it no longer does).

## L3b. The gaps closed

Built on 2026-12-24, all of it with the switch on alone. Before and after: eight views of its own, 2560 x 1440, the mean of 255 between them.

| What | How | Moved |
|---|---|---|
| Trees, rocks and the gate shade the jumper | The sun's near picture holds the jumper too, so what stands in its light is asked from where that light leaves the box round it; as it moves, of the wide picture alone | By the gate at dusk its hull was lit whole; the trunks' shade lies across it now, to 138 of 255 |
| Its lamps light who sits in it, and the day comes in to him by its openings | The cabin's own sum, asked for him; the lamps near by as they fall on the seats, on the mean, held by a test | Not seen from his own eyes |
| The DHD is lit as the gate | The gate's own sum, its bronze as it is painted | By day to 94 of 255, where the sun does not reach; at night 0.03 on the mean |
| The land's shadow is asked one way | A thing's corner asks as the ground's pixel does, softened; it was yes or no, 30 m up | With the next line, 0.37 on the mean and 9 at the most over a wood from a low flight |
| The ground and the still water under a closed wood are no longer blue | Crowns that close leave a quarter of the sky's light and let down a little through their leaves, by their colour: as bright as before, no more blue | Before world 3000's gate 1.3 to 2.4 on the mean by day, 4.3 at dusk: in the trees' shade 19, 28, 35 is 19, 29, 29 |

- **Round the gate the ground was told no wood stood**: its colours have none within 24 m of the gate and all of it from 62, while its trees stand to some 10 m of it. That is where the blue was told of (its first view). How
  closed the gate's wood is goes with the frame now (`fr.u_shut`, read once of the cover there), and `shutOver_` puts the two together, by the place and not by how far the eye is.
- **What a fresh reading found**, mended before it was handed over: the jumper's programs kept asking an empty sun's picture after the edges or the size changed; the near shade on a jumper that flies came and went
  (it is eased in once it stands: a moving one has the wide picture's shade alone); who sits in a shut cabin was lit at his edges by the sun outside; leaves let the sun through in a hill's shade; ice and wet ground
  still mirrored an open sky under crowns.
- **The pink ring's test held nothing** (found by putting the old sum back: it passed, as world 3000's sun is not red; then twice more, at a red
  sun still too high). It looks at that sun an hour later now: with the old sum 4 % of the picture's numbers are darker for the sun in the eye, by 31 at the most; with ours none.
- **Left as it is**: a parked jumper loses its near shade for some frames when the chart is laid anew under the eye (every 1,500 m).
- **Not touched**: how many tones grass, people and the gate are lit in. That is their look, not a gap: it changes on the owner's word only.


## L3c. The small lamps' own list

Built on 2026-12-24 (`sim/src/lamps.rs`, `world/rules/falls/lamps.wgsl` `lampsNear_`; [the light that falls](../../../rust/docs/systems/the-light-that-falls.md)), with the switch on alone.

- **One list for what is small and burns**: the gate's chevrons, and whatever else is by it, 128 at most, each lighting as far as its light shows (a five-thousandth of white; eased out over its last twentieth) and
  no further. The gate's disc and its kawoosh stay a sum of their own, asked for as far as theirs shows.
- **By boxes of the ground, not of the screen** as part 02 had it: things, trees and grass are lit at their corners, which know no pixel; and a box of the ground is the same for every eye, so nothing is sorted a
  frame. 24 boxes a side over what the lamps reach, each with the lamps that reach it, worked out when the lamps change.
- **Held by tests**: a place asks every lamp that reaches it, and none that does not is asked for more than its box; where a light ends none is seen to; one that shows nothing asks for nothing.
- **Thirty fires round the gate** all light (`fires=30` in a list of views): 24,750 of 40,000 places lit, 17 lamps asked of each and not 30. Nothing in the game burns yet but the gate: the fires are for whoever makes some.
- **Where today's lists sufficed, the same picture**: the kawoosh, the open gate and the cabin by night differ from L3b's by the ground under the crowns alone, which is L3b's.
- **What it costs** (2560 x 1440, the card's time): by the gate shut, at its kawoosh and open, 10.3, 11.9 and 13.3 ms with L3b, 10.3, 12.2 and 13.0 with it: nothing one can tell from the noise. Thirty fires: 0.7 ms
  in an open land, 1.9 in a wood.
- **What a fresh reading found**, mended: two axes changed over where the sorting pass asked the boxes; the fires of a world went on into the next; the gate's reach could be told as "off"; with the switch off the
  reach was told a hair otherwise.
- **Molten rock's lamps** are not of it: the Rust game never fills them (the web game's `lavaLight.ts` was not carried over): ticket 154.


## L4a. Shade in the air between peaks

Built on 2026-12-25 ([the land's shadow](../../../rust/docs/systems/the-lands-shadow.md), "The far air's own"), with the switch on, in flight alone.

- **A second picture of the land's shade**, 2,048 points a side, wider and coarser than the ground's (100 to 1,000 km), of the pieces that are there, by the star; drawn again as one goes, as the sun turns, as pieces come.
- **Each step of the far air's sum** loses the star's own light by as much as the land shades of it, asked at four places along the step (at one for a far tree). What the air scatters a second time stays: a valley's
  air is never black.
- **What it does** (2.5 km over the mountains of view 8, the sun lower and lower): nothing by day; 0.2 of 255 on the mean and 11 at the most two hours before the night; 1.3 and 17 as its last
  light is on the peaks; nothing once it has set for all the air in sight. The valleys go dark and blue under the ridges' haze, softly, by the valleys' own shapes.
- **How high over the ground it is asked** was chosen of three by picture: the far air's table has a row each 800 m, and a pixel of the land lies between two. Asked as high as the upper one, the shade of a valley was
  all but lost; at its own height, the lower one is under the ground and shades it by day; half a row up keeps two thirds of it.
- **None with the sun high** (it goes from 20 degrees up to 45): hills shade little air by then, and the table's ways, some 4 degrees apart, run into the hill beside what they are for, whose inside is all shade.
- **What it costs**: COST4
- **What a fresh reading found**, mended: the pieces made last stayed as they were half come, for as long as one hovered; back in a world left, its air could be all shade for a moment; drawn four times a second in fast
  flight for pieces it does not hold; drawn for nothing where there is no air; a test that no longer compiled.
- **Held by a test**: once nothing is owed, all its pieces are in their own shape, it is not drawn again while nothing moves, and a scene that had none is given it at once.


## The open gate by day

The owner, 2026-12-25, of L2c's gate, with a clip of the show (SG-1 9.03; kept in their references, `clips/gate-opening-by-day_gate.mkv` and three of its frames, for the light and not the colour): "Gate's chevrons and event horizon itself looks too dim during the day (it should clearly emit light and be stronger than this)"; then "Don't touch the
color of the event horizon itself tho".

- **What was wrong**: by day each lamp was drawn by the little it casts (their dimming of 2026-12-20), so the pool was lit water, a dull blue with grey glints; and that went against [LOOK_RULES](../../LOOK_RULES.md):
  it gives off its own light, never lit from outside.
- **Now** (`draw/shaders/glows.wgsl`): as bright as it is painted, by night as before; twice that by day (`BY_DAY_`); nothing from outside on it. The same for the kawoosh, the chevrons, the DHD's keys and dome. What
  they cast on the land is not touched.
- **Twice, by their clip**: its sand in the sun is as bright as Chulak's (0.098 of the screen's light and 0.097), so the pools can be held side by side, from the middle to the rim:

  | | Middle | | | Rim |
  |---|---|---|---|---|
  | The show | 0.50 | 0.38 | 0.23 | 0.09 |
  | L2c's | 0.16 | 0.09 | 0.03 | 0.02 |
  | Today's | 0.56 | 0.30 | 0.11 | 0.05 |
  | Twice, as built | 0.64 | 0.40 | 0.19 | 0.09 |

- **Its colour**: the eye's curve pales what is bright (twice the light alone moved the blue by 4 of a hundred), so what is made stronger is the light the screen gives, its red, green and blue in the painting's own
  proportions: within 1.2 of a hundred of today's, ring by ring (L2c's were off by up to 6). Held by a test, with its strength (`desk/tests/light.rs`).
- **No shadow on it** (the owner, 2026-12-25: "it is emitting light, can't be shadowed"): L2c's took the sun's light, so the ring's shadow fell on it. Its shader asks for no sun, no sky and no shade now, and a test
  holds that it never does again, nor the kawoosh's (`draw/src/glow.rs`).
