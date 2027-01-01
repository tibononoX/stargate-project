# A ship's nooks

## Job

How much of the light all round gets to each place by a ship, worked out once from its own shape (the owner, 2026-12-29: "Can you bake some ambient occlusion in the ship's textures, inside and out?"): the shade under its shells' edges, in its bays, under it as it stands on the ground, in its rooms' corners, behind its pods, under its console.
**Not its job**: the shade the star or a lamp throws ([the land's shadow](the-lands-shadow.md), the ship's own picture from the sun: [the jumper](the-jumper.md)); how its surfaces are painted and lit: [the Tel'tak](the-teltak.md), [the jumper](the-jumper.md).

## Owns

- `forms/src/nooks.rs`
- `forms/src/teltak/nooks.rs`, `forms/src/jumper/nooks.rs`: each ship's own grids, and what stands in each
- `forms/tests/nooks.rs`
- `draw/shaders/nooks.wgsl`
- `draw/shaders/teltak_nooks.wgsl`, `draw/shaders/jumper_nooks.wgsl`

**Door**: `forms::nooks::{Field, Open, Nooks, Tri, open_by, together, room_for, read, toward}`; `forms::teltak::nooks::nooks`, `forms::jumper::nooks::nooks`, a ship's own by `Spec::nooks`; on the card `draw::ship::{nooks, NOOKS}`, `Scene::ship_nooks`; in a shader `nookIn_`, `nookBy_`, `nookTo_`, `nookHue_`, `hullNook_`, `roomNook_`, `jumperNooks_`.

Door sum: `d46db561`

## In and out

In: triangles, each wound as it is seen from; a grid of places (`Field`). Out: one picture of three ways, four bytes a place, in two halves: how open it is towards +x, +y, +z, and how much of the ground's light is left there; then towards -x, -y, -z.

## How it is built

**Six ways a place** (`nooks.rs`). A surface reads the three it is turned to, by the squares of its way out: what is behind it is never in it, however thin it is, and one picture serves both sides of a wall. It reads a place's width out of itself, and what comes of a flat face turned between the six is put right (`read`, `nookIn_`).
**What stands in the way** is laid on the places by it as how much of it faces each of the six (`Stands`); it hides nothing seen from its back, as the card draws none, so that no surface shades itself. From every place one looks 96 ways, by sweeps through the grid a slice at a time (`swept`): each slice sees what the next one sees, and what stands there. What a place is itself close before counts whole (`Stands::before`), or a wall a finger off would hide next to nothing; what is behind a surface, that nobody sees, is told what those before it by there are (`behind`, `filled`), or it would shine round the foot of a wall. What is further counts less, by the field's `fades`: a hull's big shapes from metres off, a room's corners from half a metre, so that its middle stays as light as it was (the owner, 2026-12-28: "it's looking good when you're in the back").
**The ground**, under a ship that stands on it: as dark as what stands over it leaves it, and seen so from below; a hull's underside takes its light by that (`Field::grounded`, the fourth byte).
**The Tel'tak's** (`teltak/nooks.rs`, `FIELDS`): its hull as it flies, its bays shut; landed, its panels aft, its skids down and the ground under them, told low down alone; its rooms, with its hatch's housing out. Its two sides are each other's, and told once. Drawn, its hull is between the first two by how far its landing gear is out, and the ground's part by how near that is (`u_stood`, `Look::low`). Its wings, its hatch's leaves, its doors and its hood shade nothing, and are shaded where they are.
**The jumper's** (`jumper/nooks.rs`, `FIELDS`): its hull all shut, and the ground under it; its sides again, from 85 cm out, its pods and its weapon bays out; its two rooms. Drawn, a side is between the first two by how far what is by it there is out (`PARTS_AT`: aft of it a pod, before it a weapon bay). Its ramp and the door between its rooms shade nothing, and are shaded where they are. It took the place, on 2026-12-29, of what its nose, its rear and its bays had of it worked out or guessed in their paint: nowhere is darkened twice. By hand still, as finer than a place of the grid: a pod's well, the slot in its side, its engine's mouth.
**On the card** it is one picture a ship, made by a job beside its glyphs' (`desk::shipped`, `shaded`), worked out once and kept from one start of the game to the next ([a world's load](a-worlds-load.md): made anew at each, it came last in every load); a ship is drawn whether it is there or not, and where it comes later it comes on softly, in a second (`u_nooked`, `told::Room::nooked`): held back till then, the ships were missing for the first seconds of a world (2026-12-29). A ship with none has a blank one, that is all open.
**What it does to the light**: all of what comes from all round, sky and ground; half of the star's and a third of the lamps' (`NOOK_STAR_`, `NOOK_LAMPS_`), whose own shade no lamp here throws. On the jumper's hull it goes with every light whole, as in its paint before: it is what makes its brow and its recesses stand out; and by which way it is hidden (`nookTo_`, `UPWARD_`): the ground's light by what is open below a place, all other by what is open above it, so that what is dark is what stands under something, as under its brow; asked from over its slots (`OVER_SLOTS_`), too shallow for the grid, which left smudges by them: what is dark in a cut no deeper than some 10 cm is in its paint (`side::cut_in`); in its rooms with half of the lamps' (`NOOK_CABIN_`), a quarter of theirs being told as from all round. Light goes back and forth in a nook and takes its hue (`nookHue_`): between gold it is deep and warm, never black.

## What is modular

Another ship: its own grids, by the pattern of `teltak/nooks.rs`, its `Spec::nooks`, and its lines in a file as `teltak_nooks.wgsl`. Finer or coarser: a field's `cell`.

## What must hold

- No face by itself shades itself, whichever way it is turned: `a_plain_face_is_open_whichever_way_it_is_turned`.
- Darker towards a corner, not in the middle of a floor: `a_corner_is_dark_and_the_middle_of_the_floor_is_not`; in the ships themselves: `the_ship_is_dark_in_its_corners_alone`, `the_jumper_is_dark_in_its_bays_and_under_it_alone`.
- Nothing comes through a wall two centimetres thick: `nothing_comes_through_a_thin_wall`.
- The ground dark under what stands over it: `the_ground_is_dark_under_what_stands_over_it`.
- Its two sides alike, told once: `its_two_sides_are_one_told_once`.
- The grids hold each ship, none over another in the picture, that one no larger than any card takes: `the_grids_hold_the_ship`; the shaders have the same: `the_shaders_have_the_same_grids`.
- It goes with the ship to another world, as every picture its programs read (`draw/src/carried.rs`, `PICTURES`): `all_a_ship_waits_for_goes_with_it`. Left behind, it closed the game as another world was opened (2026-12-29).

## Why so

A picture laid over the hull's surfaces, as most games bake it, wants each triangle's own place on it: this model has none, its paints go by places in the ship, and its parts move. Shade worked out from the screen alone changes with where one looks, and darkens nothing whose cause is out of view. A number a corner is only as fine as the corners stand close: its walls are single flat faces.

## Cost

On the card: one picture of 262 by 120 by 372 places, 46 MB, the jumper's 214 by 140 by 212, 25 MB, whatever the number of ships of that kind; two reads of it a pixel of the ship, four where it stands landed or its gear moves. To work out: 96 ways through three grids of one to two and a half million places, once a kind of ship, by a job. The Tel'tak's three took 1.4, 1.2 and 1.4 s, 4 s of one thread, timed alone on 2026-12-29 (a ride through the gate begun as the game opens ends 1 to 2 s later beside it: 8.5 and 9.3 s after it is let go of, 7.3 and 7.1 without; `spans` in `forms/tests/nooks.rs` prints it, in a turn of its own, `--timing`).

## State

Made on 2026-12-29 for the Tel'tak (T4i of [its plan](../../../docs/TELTAK_PLAN.md)), the same day for the jumper (T4k there).
