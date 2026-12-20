# Things drawn

## Job

What lies and grows among the trees, on the card and in the picture: rocks, bushes, stumps, ferns, stones, flowers, by their models' corners near, by a small picture of each farther off.
**Not its job**: their models ([rocks made](rocks-made.md), [plants made](plants-made.md)); where they lie ([where things stand](where-things-stand.md)); the trees ([trees drawn](trees-drawn.md)).

## Owns

- `draw/src/strewn.rs`
- `draw/shaders/things.wgsl`
- `draw/shaders/pass/things.wgsl`
- `draw/shaders/pass/things_corners.wgsl`

**Door**: `Scene::grain` (the rocks' grain given: its two blocks with their smaller ones), `strewn::GRAIN`; the pass `things`.

Door sum: `c1b4aa28`

## In and out

In: the rocks' grain (`forms::rocks::grain`). To come: each kind's corners, the things lying near (`world::strewn::Lying`).

## How it is built

A thing's model is drawn by today's own program for it (`things-model`, through `tools/today/modules.mjs`: `made/pass_things*`, `made/strewn`): a corner is its place, its way out and its colour (the world's by number, or a rock's own three numbers); a thing lying is told with it (its foot and size; its turn, its light, its ground's slope; its kind, its cover and how snow lies there, its year's warmth). The program lays the model on its ground, sinks a rock into it, paints a rock by its grain and its bedrock's beds, tints a plant by its cover's tones, lays the season's snow on it, and lights it as the land. Sixteen values at the most go from a corner to its pixels: some share one (`Lain`). The rocks' grain is two blocks read round every way (`grained`), a point each till it is given.

## What is modular

A kind of thing: its model and its number; nothing here.

## What must hold

- With nothing lying, the frame is as before: `whole_worlds_are_drawn_as_today` (in `desk`).

## Why so

Today's own program, as the trees': what it paints is what today's game paints.

## Cost

Not measured: nothing is drawn with it yet.

## State

Begun on 2026-12-20: the program is made and compiled, its pass is in the frame, the grain can be given. Not yet (plan, part 06, step h, 3): the kinds' corners on the card, the things lying near told each beat, what the frame tells of the rocks' paint (`u_beds`, `u_grain`, `u_life`) and of the view (`u_focal`, `u_shady`), the plants' own program, their pictures and specks, their shadows.
