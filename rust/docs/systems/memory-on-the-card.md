# Memory on the card

## Job

A view's numbers and pictures put on the card, bound by the names the shaders give them; and all of it made again from what the processor keeps.
**Not its job**: the frame's own pictures ([the frame list](frame-list.md)); who writes a view out ([benches and pictures](benches-and-pictures.md)).

## Owns

- `draw/src/given.rs`
- `draw/src/data.rs`
- `draw/src/groups.rs`
- `draw/src/scene.rs`

**Door**: `Given`, `Files`; `Scene` (`new`, `again`, `give`, `look`, `resize`, `tables`, `bytes`).

Door sum: `cc60cc2b`

## In and out

`Given::read` takes files by name (from a disk, or fetched by a page). `Scene::new` puts them on a card; `look` moves the eye: the pieces, what hangs on its place, the sky's ways. On the frame's thread, but `Given::read`.

## How it is built

- Four groups: the world's and the frame's numbers with the samplers; the land's lists and maps; the air's pictures; what is a program's own. The first three are bound once a pass, for all programs alike.
- What is bound is found by its name in the shader: `bound::made` says the name, the place, the kind.
- `Scene` keeps the `Given`: a card lost, `again` makes the rest on another.

## What is modular

Another picture or list for a shader: its line in `draw/shaders/bound.wgsl`, its data under the same name. One that changes each frame: [its recipe](../recipes/a-list-each-frame.md). A whole group more: no, the web has four.

## What must hold

- A card lost is met with the same picture: `a_lost_card_is_met`.
- A block of another length than its shader's is refused: `a_block_of_another_length_is_refused`.

## Why so

Names in place of numbers: today a texture's place is a number kept by hand in each shader's caller.

## Cost

2026-12-17: 279 MB for a view at 1 km up, 160 over a moon. `look` writes the pieces whole, some 130 KB. Again after a loss: 0.3 to 0.4 s by Vulkan, and by Direct3D 12 with its code kept.

## State

Works. A view is what today's game wrote out: no land is made here yet (phase 3), so the eye can go some hundred metres before it shows.
