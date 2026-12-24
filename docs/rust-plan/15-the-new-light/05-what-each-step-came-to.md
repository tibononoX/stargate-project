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

Built on 2026-12-24.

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
| 06-horizon | 4.39 | 166 | −3.61 | 0.257, 0.246 | a lit pool by day in place of a lamp, as the owner settled |
| 07-wood | 0.55 | 21 | +0.53 | 0.292, 0.292 | the sky's glow between the crowns |
| 08-mountains | 0.58 | 28 | +0.28 | 0.028, 0.031 | the limb's air over the sky |
| 13-lava | 1.36 | 45 | +1.33 | 0.435, 0.424 | the glow round it |
| 15-dhd | 0.68 | 71 | +0.58 | 0.070, 0.061 | the lit keys' halo |

- **Off**: being taken again, all 21 views.
- **The test in a world** (`the_light_is_given_to_the_screen_at_the_end`), both ways from one start: at dusk 0.06 to 0.11 of 255, by the flashlight at night 0.04; the glow alone adds 0.38 at dusk, 0.004 at night.
- **Cost**: to be timed.
- **What a fresh reading found**, mended before it was handed over: what glows was given the night's blue-grey (it is laid past it now), the glow's pictures were read half a pixel aside in a window whose size is no
  multiple of four, the sun's light was counted twice where its glare is not laid, a small window made no picture for the glow.
- **Left as it is**: a light so small and so bright that it is less than a pixel is held to 60,000 of the eye's units, and in the kept picture to less: its glow is weaker than its true one by night. No view shows it.
