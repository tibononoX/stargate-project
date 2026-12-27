# The Tel'tak

## Job

The Tel'tak's model, the Goa'uld cargo ship (the owner, 2026-12-27; its plan: [the Tel'tak](../../../docs/TELTAK_PLAN.md)): its hull, its wings that fold, its hatch, its cockpit and hold, at four levels of detail; its paints, its inside's light.
**Not its job**: drawing it: [the jumper](the-jumper.md)'s passes do, told which ship by `desk::shipped::Craft`; showing it: [the Model Viewer](the-model-viewer.md). It is in no world yet.

## Owns

- `forms/src/teltak.rs`
- `forms/src/teltak/cockpit.rs`
- `forms/src/teltak/hatch.rs`
- `forms/src/teltak/line.rs`
- `forms/src/teltak/low.rs`
- `forms/src/teltak/marks.rs`
- `forms/src/teltak/moves.rs`
- `forms/src/teltak/paint.rs`
- `forms/src/teltak/room.rs`
- `forms/src/teltak/shape.rs`
- `forms/src/teltak/sheet.rs`
- `forms/tests/teltak.rs`
- `draw/shaders/teltak.wgsl`

**Door**: `forms::teltak`: `make_teltak` (a level of detail in, a `forms::jumper::hull::Jumper` out: its inside is its `fore`, its wings and its hatch its `moved`), `size`; `moves::{Moves, Moved, place_of, stands_lower, hatch_box, WINGS, HATCH}`; `shape::SCALE`; in the shaders `hullStone_`, `inlay_`, `signs_`, `script_`, `roomLit_`, `dayIn_`, `hatchBack_`.

Door sum: `15b8af7c`

## In and out

In: a level, 0 the finest. Out: its hull's, its inside's, its panes', its wings' and its hatch's triangles, 16 numbers a corner as the jumper's (nose +z, port +x, its wings' lowest at 0), what holds them.

## How it is built

**Sheets between measured lines** (`shape.rs`): each part of its hull is a surface stretched between four smooth lines (a Coons patch), or from one line to another; the nose is a line through eleven sections, open where the cockpit and the hold come through it (`OPEN`, `OPEN_LOW`). One half, then mirrored.
**A net a sheet** (`sheet.rs`): places so far apart by the level, joined by triangles. What is laid on a sheet is cut out of those same triangles: an inlay let in with walls round it, a line engraved, a seam, a window.
So nothing lies over anything, nothing flickers from afar, and no gap opens between a mark and its hull, however coarse the net. Marks are told in order: the first that covers a place has it.
**What moves** (`moves.rs`): each wing folds in under the hull about a line along its root, 142°; the hatch comes straight out, then goes aft. Told as `u_place`, as the jumper's pods are. Landed, its frame sits lower: it stands on its keel.
**Its hatch** (`hatch.rs`) is cut out of the finished triangles, the hull's and the room's wall alike, by an eight-sided prism across the ship; a ribbed frame joins the two holes. The hatch is those two pieces with sides between them, the wall's moved out so that it is no thicker than it must be.
**Its inside** (`room.rs`, `cockpit.rs`) is one long room of flat pieces, blocks and plated bars; the windshield is a hole in its frame, seen through both ways.
**Its inside's light** (`teltakIn_`): six lamps at places of the ship's own by `u_power`, the day by how much one sees of the windshield and the open hatch, the sun by its deep shade over `Jumper::lightable`; its floor gives back the open hatch (`hatchBack_`).
**Marks** (`marks.rs`) are in shares of their sheet, 0 to 1 each way.
**Its paints** (`teltak.wgsl`): the stone from the gate's metal, with soft clouds; the gold a pattern of straight strokes: three-cornered plates parted by grooves, most cut again by finer strokes along one of their sides, or one plate within another, leaning in the light; the signs of its side windows strokes on a net.

## What is modular

- **Its size**: `shape::SCALE`. **A measure**: its line in `shape.rs`. **A mark**: its line in `marks.rs`. **A colour**: `paint.rs`.

## What must hold

- As long, wide and high as measured, the same either side, every corner sound, each level a third lighter at least: `it_is_as_big_as_measured_and_the_same_either_side`.
- As much gold at every level: `an_inlay_is_as_large_at_every_level`.
- Folded, its wings clear of the ground and within the hull's width; its hatch out of its way once open, a hole through hull and wall: `it_stands_on_its_keel_its_wings_folded_and_its_hatch_opens`.
- Shown whole in the Model Viewer: `every_model_is_drawn_alone_before_its_backdrop`.

## Why so

The jumper is one tube, unrolled; this hull has no such axis, and its edges are what the pictures give. Its marks are cut in rather than laid a few millimetres over, as the jumper's grooves are, for on a curved net those stood off or sank.

## Cost

None in play. Its triangles, by level: 124,000, 59,000, 22,000, 5,100.

## State

A first model of T1, T3 and T4 of its plan (2026-12-27), paused by the owner: it needs more work, by the pictures they will give. It throws shade on the land but none on its own hull. Nothing solid of it, no seat to take: it is not walked in or flown.
