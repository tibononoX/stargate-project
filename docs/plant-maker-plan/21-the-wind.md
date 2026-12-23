# The wind: what grows moves in it

Part 21 of [the plant maker](../PLANT_MAKER_PLAN.md). Asked by the owner, 2026-12-23: "Once you're done taking the models out, I want you to let the
vegetation react to wind (when appropriate), as grass seems to do already". It was put off till then (O11). What is known of wind in plants:
[flora/03](../flora/03-why-plants-look-so.md) ("The wind"); how others draw it: [render-tricks/06](../render-tricks/06-plants-and-stones-made.md), 14.12.

## What moves, and how much

The wind is the grass's own (`u_wind`: its way, how hard, its clock; steady and light, 0.2, till a world has its weather) and so are its gusts: the
same fronts run over a meadow and the wood behind it, quick to come, slow to let go, never springy (the owner's rule). Each has a strength of its
own. What stands does three things, each as much as its kind is supple (`forms/src/flora/supple.rs`):

| | What | How |
|---|---|---|
| Lean | the whole, from its foot, more toward its top | with each gust, a slow tree over longer; its length kept |
| Boughs | by how far out they reach, none by its foot | up and down as they swing, neighbours along a bough together |
| Twigs | a centimetre at the most | fast, small |

| Kind | In a gust today (0.2) |
|---|---|
| Feather grass, tufts, reeds, plume grass, meadow flowers | a tenth of their height, as the grass |
| Bamboo | its top 3 % of its height: the deepest of the trees |
| Palms, tree ferns | their fronds 2.5 % of how far they reach; a palm's trunk bows, a tree fern's hardly |
| Broadleaved trees | their top 1 % of their height, less if stout (a baobab's hardly); one that weeps, its boughs half as much again |
| Conifers | two thirds of that |
| Dead ones | a third: bare boughs catch little |
| Brooms, tamarisks, willows, brambles | their top 1.5 to 2 % |
| Hollies, heaths, dwarf pines, thorns | half a centimetre |
| **Never**: cacti, cushions, moss, lichens, mats, water lilies, breathing roots, mushrooms, stumps, driftwood, mounds, stones, what lies | |

A tree 12 m high sways there and back in 1.5 s, one of 25 m in 2.7, one of 50 m in 4.5 [F145]; its boughs a little faster than it.

## How it is drawn

- In the corners of what is drawn by its model (`rust/draw/shaders/sway.wgsl`), a point from where it stands at rest; far pictures are moved as a
  whole, as their crown is, and past 170 m stand still: less than a pixel there. No model, list or picture more; 8 KB a world for the kinds' numbers.
- **Only where it is seen moves**: it is painted, lit and shaded where it stands at rest, and the sun's maps have it so. The shadows on the ground stay
  still: moving them is drawing the sun's maps each frame, some milliseconds (part 08). For the owner to say, if it is missed.
- **What sways says how fast it goes** (`swift.wgsl`), in the picture's fourth channel, which nothing used; the smoothing over frames
  (`pass/smooth.wgsl`) reads each pixel's past where it then was. Without it each leaf drags a smear of some pixels. The grass does not say it yet.

## Not done here

- A true weather, its gales and its calms: each kind's numbers hold up to a gale (0.9), the wind itself stays light.
- Less wind within a thick wood; the wind's way turned by the land; none on a world whose air is thin.
- The shadows, above. Leaves torn off, dust, seeds.

## State

Done, 2026-12-23: the tests of `sway`, `smooth` and `supple`; in an open copy of the game, world 3000, a jungle, a wood and two savannas, pictures a second
apart: crowns, fronds and bushes a few pixels off, trunks' feet, stones and stumps where they were, nothing torn apart or smeared; in the Ascended Editor by
day, a reed, a plume grass, a bamboo and four trees swaying from their feet up, a cactus still. A film of it was not made. It costs 0.1 ms a frame
([part 22](22-what-it-costs.md)).
