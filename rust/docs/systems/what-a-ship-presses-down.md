# What a ship presses down

## Job

What grows gives way to a ship that lies or hovers low on it, by the shape of that ship's own underside: nothing of it stands in a ship's rooms, and it stays down a while where a ship lay. [Plan 16, part 10](../../../docs/rust-plan/16-flying-better/10-what-a-ship-presses-down.md).
**Not its job**: how grass is drawn ([grass](grass.md)) or what grows among it ([things drawn](things-drawn.md)); the marks on the ground itself ([a world on the card](a-world-on-the-card.md)); where one may land ([marks on the land](marks-on-the-land.md), which reads the same measure of a ship).

## Owns

- `sim/src/craft/sole.rs`: a ship seen from under, measured on its model; its whole outline and what of it bears on the ground
- `draw/src/pressed.rs`: the soles and what presses, on the card
- `draw/shaders/pressing.wgsl`, `draw/shaders/pressed.wgsl`: whether anything presses there; how high what grows may stand, and which way it lies
- `desk/src/pressing.rs`: each frame, the ships and the prints near the eye

**Door**: `sim::craft::sole::{Sole, sole}`, `Spec::{marks, outline}`; `draw::pressed::{Press, PRESSES}`, `Scene::{sole_given, pressed}`; `pressedHere_`, `laidLow_`, `nearPress_` in the shaders.

Door sum: `6f162dfd`

## In and out

In: each ship's model as a level of detail of it is made (`desk/src/shipped.rs`), never a coarser one over a finer; each frame, the ships under 5 m from the ground and where they lay (`sim::tracks`), with how much is left of each. Out: a block of sixteen at the most, and two pictures with some layers a ship.

## How it is built

**A sole** is 128 places across by 256 along, some 5 cm wide for the jumper and 14 for the Tel'tak: how high the ship's underside is there, how far off its outline, which way is out. Twice, its way in shut and open, mixed by how far that is open: the ramp lies on the grass. What is higher than 1.2 m is no side to what grows beside it.
**What presses** is told with its own three ways, so that a ship that leans on a slope presses as it leans. All lie in one round, told first: what grows past it asks no more. A place where a ship lay is a flat one, weaker as the ground's mark of it fades (`Track::left`).
**A blade** under a ship is as low as the underside over it and lies along the ground as long as it was, outwards near the outline, its own way farther in; beside a ship it does not lean in through its side. One that lies wholly under a hull is not drawn. Whether a tuft is near one is asked once, where the tufts are worked out (`tuft.wgsl`), so that no other blade asks. **The cards far off** and **what grows among the grass** are laid low by the same rule, a corner at a time, their shadows too; a plant seen by its picture is left out once it would lie under half its height.
**Stones and what lies on the ground** give way to a ship that is there and to no print: they do not grow back.

## What is modular

A new ship needs nothing here but its `marks` (where it bears, by which the ground is marked) and its `outline` in its own file: both are held to its model.

## What must hold

- Each ship stands on the ground, nothing over what is beside it, its way in open lying lower: `each_ship_has_its_sole_by_its_model`; out is away from it: `out_is_away_from_it`.
- Its marks are where it bears: `its_marks_are_where_it_bears`; its outline goes round it: `its_outline_goes_round_it`.
- What presses is told with its sole, sixteen at the most: `what_presses_is_told_with_its_sole`; the shaders read as many, and all that draws what grows reads them: `the_shaders_read_as_many`.
- A frame at a ship's controls asks for no memory: `a_frame_at_the_jumper_s_controls_asks_for_no_memory`.

## Why so

The owner, 2026-12-29: "make sure that grass and vegetation flattens when ships land on it, taking the print of the bottle of it / No grass should clip inside the ships (happens on the jumper when grass is long enough)". Till then a box written in the grass's shader, the Tel'tak's alone, by the gate alone. Measured on the model and not told by hand: a ship made anew needs no one to remember it.

## Cost

Seen from the ground, both ships by their gate, on worlds 27 and 3000, 1584 x 861, an RTX 4060 Ti, timed alone (2026-12-29), the game held to 60 frames a second: 60.0, no frame over 17.4 ms. What it takes of a frame by itself: not timed.

## State

Written on 2026-12-29. Looked at that day in an open copy: the jumper set down in tall grass on world 27, none of it inside, a flat patch of its own shape where it had stood; both ships by the gate on worlds 3000 and 27. Not looked at: the Tel'tak in tall grass; the ramp's print.
