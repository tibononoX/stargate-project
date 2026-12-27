# The wind: what grows moves in it

Part 21 of [the plant maker](../PLANT_MAKER_PLAN.md). Asked by the owner, 2026-12-23: "Once you're done taking the models out, I want you to let the
vegetation react to wind (when appropriate), as grass seems to do already". It was put off till then (O11). What is known of wind in plants:
[flora/03](../flora/03-why-plants-look-so.md) ("The wind"); how others draw it: [render-tricks/06](../render-tricks/06-plants-and-stones-made.md), 14.12.

## What moves, and how much

The wind is the grass's own (`u_wind`: its way, how hard, its clock; steady and light, 0.2, till a world has its weather) and so are its gusts: the
same fronts run over a meadow and the wood behind it, quick to come, slow to let go, never springy (the owner's rule). Each has a strength of its
own. What stands does three things, each as much as its kind is supple (`forms/src/flora/supple.rs`).

**Leaves most, then boughs, trunks nearly solid** (the owner, 2026-12-27: "Make sure the wind in vegetation affects the leaves much more, then their branches,
then the trunks (which shouldn't move like right now, it's mostly solid, unless it's very thin), but keep the effect cheap enough"). Till then the lean of the
whole, trunk and all, was most of what one saw, and the leaves went half a centimetre. Built that day, the first strength, a third less, looked at beside the old: leaves went two to three times as far, trunks stood. Timed alone, 2560 x 1440, twice, three
worlds: nothing in a thicket and a jungle, 0.03 ms more on the trees of a thick wood (world 331), within what two runs of one copy differ by:

| | What | How |
|---|---|---|
| Leaves | each spray's tip 8 to 15 cm today, half a metre in a gale; needles half of it; none where it is held | blown over a little, shaking about once a second, each at its own time |
| Boughs | by how far out they reach, stiff by the trunk: some 5 cm at 5 m | up and down as they swing, neighbours along a bough together |
| Lean | the whole, from its foot: all of it for a sapling or a stem as thin as a thumb, a twentieth for a trunk 30 cm through | with each gust, a slow tree over longer; its length kept |

| Kind | In a gust today (0.2) |
|---|---|
| Feather grass, tufts, reeds, plume grass, meadow flowers | a tenth of their height, as the grass |
| Bamboo | its top 3 % of its height: its culms are thin; its leaves over that |
| Palms, tree ferns | their fronds 3 to 4 % of how far they reach; their trunks hardly |
| Broadleaved trees | their leaves 8 to 15 cm, their boughs 2 % of how far they reach; one that weeps, half as much again; their trunks under a centimetre, a sapling's 1 % of its height |
| Conifers | two thirds of the boughs', half of the leaves' |
| Dead ones | a third of the boughs': no leaves |
| Brooms, tamarisks, willows, brambles | their leaves some 5 cm, their stems half of what they did |
| Hollies, heaths, dwarf pines, thorns | their leaves 1 to 2 cm |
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

The leaves first, 2026-12-27: the tests of `sway`, `smooth`, `supple` and `sown`; in open copies beside the old, worlds 331 and 24, pictures at the game's own
speed: the leaves swing the most, the boughs less, the trunks stand; their edges are as clean as before, but for a tree halfway between two of its models,
whose moving leaves are a little softer and show the dots of the change more. Looked at 50 ms apart, as a film takes them, edges are rougher: the smoothing
has fewer frames to go by. Not run in the browser version.
