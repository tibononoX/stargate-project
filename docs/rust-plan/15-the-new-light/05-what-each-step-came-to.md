# 15, part 05. What each step came to

A part of [15, the new light](../15-the-new-light.md). A section a step, from L2a on: what was built where it differs from what [part 03](03-the-steps.md) or [part 04](04-what-l2a-needs.md) said, its
figures before and after, what stays open. The views and how two sets are held against each other: [part 03](03-the-steps.md#the-16-views-of-l1). "Before" is the game at `a0d3b188` (2026-12-24) unless said.

## L2a. The scene in floats, the switch, the pass that tones

Built on 2026-12-24. The switch: `--new-light`, or F1 in a development build. How it works now: [the light shown](../../../rust/docs/systems/the-light-shown.md).

- **Off, against before**: every view within 1 of 255, a few pixels in 100,000 at 2 (the mean 0.003 to 0.09).
- **In a world, both ways from one start** (a test; no edge smoothed): at dusk 0.11 of 255 apart on the mean, at night by the flashlight 0.02, 7 at most; nothing without end, nothing under nought.
- **Two things not as part 04 said**: the blue-grey of the night stays in each program (its part 1's last lines), and edges are smoothed and kept by a root of the light, not by weights (its part 6).

## L2b. What is mixed, mixed in light

Built on 2026-12-24.

- **The sun in the eye is its own light, added**: today's was a screen over the picture's numbers. In a world at dusk (world 3000's gate, 17.6 h, 640 × 360) that is 1.7 of 255 on the mean, 30 at most, all of it
  darker; with the sun in the eye hidden in both, 0.11 as before the step (a test holds the two).
- **A world beside is seen by this eye**: its scene drew it for its own opening, so what it drew is turned by the ratio of the two before this world's air is laid over it.
- **The aurora from above** has a program of its own (`overLight`) for its blend is added; today's is a screen.
- **The far trees' dots** carry their light at their corners by its 1 / x (their packed number holds 0 to 4).
