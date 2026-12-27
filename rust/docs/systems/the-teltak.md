# The Tel'tak

## Job

The Tel'tak's model, the Goa'uld cargo ship (the owner, 2026-12-27; its plan: [the Tel'tak](../../../docs/TELTAK_PLAN.md)): its hull, its wings that slide in, its landing skids, the panel that slides off the bay its hatch comes out of, its cockpit, pod room and hold, at four levels of detail; its paints, its inside's light.
**Not its job**: drawing it: [the jumper](the-jumper.md)'s passes do, told which ship by `desk::shipped::Craft`; showing it: [the Model Viewer](the-model-viewer.md). It is in no world yet.

## Owns

- `forms/src/teltak.rs`
- `forms/src/teltak/bay.rs`
- `forms/src/teltak/bulkhead.rs`
- `forms/src/teltak/cockpit.rs`
- `forms/src/teltak/cut.rs`
- `forms/src/teltak/fit.rs`
- `forms/src/teltak/hatch.rs`
- `forms/src/teltak/hold.rs`
- `forms/src/teltak/line.rs`
- `forms/src/teltak/low.rs`
- `forms/src/teltak/marks.rs`
- `forms/src/teltak/moves.rs`
- `forms/src/teltak/paint.rs`
- `forms/src/teltak/pod_room.rs`
- `forms/src/teltak/room.rs`
- `forms/src/teltak/shape.rs`
- `forms/src/teltak/sheet.rs`
- `forms/tests/teltak.rs`
- `draw/shaders/teltak.wgsl`

**Door**: `forms::teltak`: `make_teltak` (a level of detail in, a `forms::jumper::hull::Jumper` out: its inside is its `fore`, all that moves its `moved`), `size`; `moves::{Moves, Moved, place_of, stands_lower, WINGS, HATCH, DOOR}`; `shape::SCALE`; in the shaders `hullStone_`, `inlay_`, `leaded_`, `signs_`, `script_`, `roomLit_`, `dayIn_`, `hatchBack_`.

Door sum: `96687f9c`

## In and out

In: a level, 0 the finest; how far its wings are out, its hatch open, its hold's door. Out: its hull's, its inside's, its panes' triangles and those of each part that moves; where each is, 16 numbers a corner as the jumper's (nose +z, port +x, its wings' lowest at 0), what holds them.

## How it is built

**Sheets between measured lines** (`shape.rs`): each part of its hull is a surface stretched between four smooth lines (a Coons patch), or from one line to another; the nose is a line through eleven sections, open where the cockpit and the hold come through it (`OPEN`, `OPEN_LOW`). One half, then mirrored.
**A net a sheet** (`sheet.rs`): places so far apart by the level, joined by triangles. What is laid on a sheet is cut out of those same triangles: an inlay let in with walls round it, a line engraved, a seam, a window.
So nothing lies over anything, nothing flickers from afar, and no gap opens between a mark and its hull, however coarse the net. Marks are told in order: the first that covers a place has it.
**What moves** (`moves.rs`), told as `u_place` as the jumper's pods are. To land: each wing slides in, its fore half into its aft one while that goes up between the lip and the wall its skids slide along into the shell (`UP_IN`, `INTO`: a turn and a way each, found by a search); its skids come down from behind the lip, its keel draws up into its belly (`KEEL`); then, to starboard alone, where its door is, the brow's foot, the side before the
wing and the belly under them, cut off the hull's finished triangles along the plane the brow has its seam in (`cut.rs`), slide aft under the rear shell, one within another. Landed, its frame sits lower: it stands on its skids, `low::GROUND`. As it flies they are up in the hull, unseen.
**The bay** they leave (`bay.rs`): a rim along that very cut, a wall behind it with two hollows, the hatch's hole in it.
**Its hatch** (`hatch.rs`): a frame that comes out of that hole and down to the ground, two steps up through it to the pod room's floor, four leaves. In, the frame is squeezed to a twentieth of its depth and two thirds of its height behind the panel, the steps flat by the bay's wall; the leaves
shrink into its shoulders: a place may stretch a part, which is not seen for what it is in the second it takes. It waits for the panel, and is in before that comes back.
**Its inside**, its floor as low as its belly lets it: the shell of its rooms by their section at a few places (`room.rs`), the hatch's doorway cut in it; the wall with the hold's door (`bulkhead.rs`), `pod_room.rs`, `hold.rs`, `cockpit.rs`, all of flat pieces, plated bars, boards and borders (`fit.rs`). The windshield is a hole in its frame, seen through both ways.
**Its inside's light** (`teltakIn_`): eight lamps at places of the ship's own by `u_power`, the hold's kept to it by its wall, the day by how much one sees of the windshield and the open hatch, the sun by its deep shade over `Jumper::lightable`; its floor gives back the open hatch (`hatchBack_`).
**Marks** (`marks.rs`) are in shares of their sheet, 0 to 1 each way.
**Its paints** (`teltak.wgsl`): the stone from the gate's metal, with soft clouds; the gold of two kinds: on its back, its nose and part of its ridge, three-cornered plates parted by grooves, as leaded glass (`mat::PLATES`, `leaded_`); elsewhere rounds of bent strokes one over another, straight bars across them (`mat::GOLD`, `inlay_`); the signs of its side windows strokes on a net, the writing inside raised strokes in columns (`script_`).

## What is modular

- **Its size**: `shape::SCALE`. **A measure**: its line in `shape.rs`. **A mark**: its line in `marks.rs`. **A colour**: `paint.rs`.

## What must hold

- As long, wide and high as measured, the same either side, every corner sound, each level a third lighter at least: `it_is_as_big_as_measured_and_the_same_either_side`.
- As much gold at every level: `an_inlay_is_as_large_at_every_level`.
- Landed, on its skids, all else clear of the ground, its panels, to starboard alone, clear of the hatch: `it_stands_on_its_skids_its_wings_in_and_its_panels_out_of_the_hatchs_way`; flying, nothing of a skid is seen: `its_skids_draw_up_into_it_as_it_flies`.
- Slid in, nothing of a wing is seen from any side: `its_wings_slide_up_into_its_hull`.
- Its hatch within the hull while in, down to the ground once out, no more than two steps, a way through it: `its_hatch_comes_out_to_the_ground_and_opens`; the hold's door out of its doorway: `its_holds_door_opens`.
- Its rooms within its hull: `its_rooms_are_within_its_hull`.
- Shown whole in the Model Viewer: `every_model_is_drawn_alone_before_its_backdrop`.

## Why so

The jumper is one tube, unrolled; this hull has no such axis, and its edges are what the pictures give. Its marks are cut in rather than laid a few millimetres over, as the jumper's grooves are, for on a curved net those stood off or sank.

## Cost

None in play. Its triangles, by level: some 142,000, 70,000, 26,000, 6,300.

## State

T2 of its plan is in hand (2026-12-27): a first model made again by the owner's shots. It throws shade on the land but none on its own hull. Nothing solid of it, no seat to take: it is not walked in or flown.
