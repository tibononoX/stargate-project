# Trees drawn

## Job

A world's trees on the card and in the picture: each tree of its pool (a kind at an age) at two levels, those standing in view drawn by their corners on the land's colour, lit and painted by today's own shaders.
**Not its job**: growing and meshing a tree ([a tree grown](a-tree-grown.md), [meshed](a-tree-meshed.md)); where trees stand ([where things stand](where-things-stand.md)); their pictures from afar, their dots, their shadows (to come: plan, part 06, the trees' steps f and g).

## Owns

- `draw/src/trees.rs`
- `draw/shaders/trees.wgsl`
- `draw/shaders/pass/trees.wgsl`
- `draw/shaders/pass/trees_corners.wgsl`

**Door**: `Scene.trees` (`Trees`): `put` (one of the pool: its two levels, its own numbers), `tell` (its numbers anew), `stand` (those standing this frame, by runs), `has`, `count`; `Stood`, `Run`, `LIST`, `MOST`, `CORNER`.

Door sum: `23026a2c`

## In and out

In: a tree as the game keeps it (`forms::mesh::packed`: 20 bytes a corner, which makes each triangle), its own numbers (`made::Tree`: its box, its leaf's and its bark's twelve each, its colours, its year's tones and shares for the north and the south), the trees standing (`Stood`: foot and size; turn, light, share of the dither; lying, half of the planet, slope; which of the pool), sorted by tree and level. Out: the pass `trees` of the frame, between the land's colour and the sky: colour and depth gone on with.

## How it is built

The shaders are today's (`made/flora`, `made/pass_trees*`: [today's shaders](todays-shaders.md)); `trees.wgsl` binds the pool's numbers as a list (`treesOf`) and each corner's and each standing tree's parts; a standing tree says which of the pool it is, and both stages read `tr` from the list by it. One draw a tree and level, its instances a stretch of one buffer.

## What is modular

A level more: a slot of `Trees.made` and a `Run`'s word. Another thing drawn by corners with numbers of its own: as this, a list and a wrapper.

## What must hold

- With no tree put, the frame is the land's as before: `whole_worlds_are_drawn_as_today` (in `desk`).

## Why so

The pool's numbers in a list read by an index a tree carries, not a block bound at each draw: no binding changes between draws, and the same shader reads it in both stages.

## Cost

Not measured yet: nothing stands.

## State

Begun on 2026-12-20: the pass is in the frame and its program is made; nothing puts trees in it yet (plan, part 06, step e: the pool grown, the near lists, the year).
