# A ship's nooks

## Job

How much of the light all round gets to each place by a ship, worked out once from its own shape (the owner, 2026-12-29: "Can you bake some ambient occlusion in the ship's textures, inside and out?"): the shade under its shells' edges, in its bays, under it as it stands on the ground, in its rooms' corners, behind its pods, under its console.
**Not its job**: the shade the star or a lamp throws ([the land's shadow](the-lands-shadow.md), the ship's own picture from the sun: [the jumper](the-jumper.md)); how its surfaces are painted and lit: [the Tel'tak](the-teltak.md). The jumper has none yet: its corners are told by its model's own numbers.

## Owns

- `forms/src/nooks.rs`
- `forms/src/teltak/nooks.rs`: the Tel'tak's own grids, and what stands in each
- `forms/tests/nooks.rs`
- `draw/shaders/nooks.wgsl`
- `draw/shaders/teltak_nooks.wgsl`

**Door**: `forms::nooks::{Field, Open, Nooks, Tri, open_by, together, room_for, read}`; `forms::teltak::nooks::nooks`, a ship's own by `Spec::nooks`; on the card `draw::ship::{nooks, NOOKS}`, `Scene::ship_nooks`; in a shader `nookIn_`, `nookHue_`, `hullNook_`, `roomNook_`.

Door sum: `a30fa8e0`

## In and out

In: triangles, each wound as it is seen from; a grid of places (`Field`). Out: one picture of three ways, four bytes a place, in two halves: how open it is towards +x, +y, +z, and how much of the ground's light is left there; then towards -x, -y, -z.

## How it is built

**Six ways a place** (`nooks.rs`). A surface reads the three it is turned to, by the squares of its way out: what is behind it is never in it, however thin it is, and one picture serves both sides of a wall. It reads a place's width out of itself, and what comes of a flat face turned between the six is put right (`read`, `nookIn_`).
**What stands in the way** is laid on the places by it as how much of it faces each of the six (`Stands`); it hides nothing seen from its back, as the card draws none, so that no surface shades itself. From every place one looks 96 ways, by sweeps through the grid a slice at a time (`swept`): each slice sees what the next one sees, and what stands there. What a place is itself close before counts whole (`Stands::before`), or a wall a finger off would hide next to nothing; what is behind a surface, that nobody sees, is told what those before it by there are (`behind`, `filled`), or it would shine round the foot of a wall. What is further counts less, by the field's `fades`: a hull's big shapes from metres off, a room's corners from half a metre, so that its middle stays as light as it was (the owner, 2026-12-28: "it's looking good when you're in the back").
**The ground**, under a ship that stands on it: as dark as what stands over it leaves it, and seen so from below; a hull's underside takes its light by that (`Field::grounded`, the fourth byte).
**The Tel'tak's** (`teltak/nooks.rs`, `FIELDS`): its hull as it flies, its bays shut; landed, its panels aft, its skids down and the ground under them, told low down alone; its rooms, with its hatch's housing out. Its two sides are each other's, and told once. Drawn, its hull is between the first two by how far its landing gear is out, and the ground's part by how near that is (`u_stood`, `Look::low`). Its wings, its hatch's leaves, its doors and its hood shade nothing, and are shaded where they are.
**On the card** it is one picture a ship, made by a job beside its glyphs' (`desk::shipped`, `shaded`); a ship is drawn whether it is there or not, and where it comes later it comes on softly, in a second (`u_nooked`, `told::Room::nooked`): held back till then, the ships were missing for the first seconds of a world (2026-12-29). A ship with none has a blank one, that is all open.
**What it does to the light**: all of what comes from all round, sky and ground; half of the star's and a third of the lamps' (`NOOK_STAR_`, `NOOK_LAMPS_`), whose own shade no lamp here throws. Light goes back and forth in a nook and takes its hue (`nookHue_`): between gold it is deep and warm, never black.

## What is modular

Another ship: its own grids, by the pattern of `teltak/nooks.rs`, its `Spec::nooks`, and its lines in a file as `teltak_nooks.wgsl`. Finer or coarser: a field's `cell`.

## What must hold

- No face by itself shades itself, whichever way it is turned: `a_plain_face_is_open_whichever_way_it_is_turned`.
- Darker towards a corner, not in the middle of a floor: `a_corner_is_dark_and_the_middle_of_the_floor_is_not`; in the ship itself: `the_ship_is_dark_in_its_corners_alone`.
- Nothing comes through a wall two centimetres thick: `nothing_comes_through_a_thin_wall`.
- The ground dark under what stands over it: `the_ground_is_dark_under_what_stands_over_it`.
- Its two sides alike, told once: `its_two_sides_are_one_told_once`.
- The grids hold the ship, none over another in the picture, that one no larger than any card takes: `the_grids_hold_the_ship`; the shaders have the same: `the_shaders_have_the_same_grids`.
- It goes with the ship to another world, as every picture its programs read (`draw/src/carried.rs`, `PICTURES`): `all_a_ship_waits_for_goes_with_it`. Left behind, it closed the game as another world was opened (2026-12-29).

## Why so

A picture laid over the hull's surfaces, as most games bake it, wants each triangle's own place on it: this model has none, its paints go by places in the ship, and its parts move. Shade worked out from the screen alone changes with where one looks, and darkens nothing whose cause is out of view. A number a corner is only as fine as the corners stand close: its walls are single flat faces.

## Cost

On the card: one picture of 262 by 120 by 372 places, 46 MB, whatever the number of ships of that kind; two reads of it a pixel of the ship, four where it stands landed or its gear moves. To work out: 96 ways through three grids of one to two and a half million places, once a kind of ship, by a job. The Tel'tak's three took 1.4, 1.2 and 1.4 s, 4 s of one thread, timed alone on 2026-12-29 (a ride through the gate begun as the game opens ends 1 to 2 s later beside it: 8.5 and 9.3 s after it is let go of, 7.3 and 7.1 without; `spans` in `forms/tests/nooks.rs` prints it, in a turn of its own, `--timing`).

## State

Made on 2026-12-29 for the Tel'tak (T4i of [its plan](../../../docs/TELTAK_PLAN.md)). The jumper's is not made.
