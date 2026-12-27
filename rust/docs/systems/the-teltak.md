# The Tel'tak

## Job

The Tel'tak's model, the Goa'uld cargo ship (the owner, 2026-12-27; its plan: [the Tel'tak](../../../docs/TELTAK_PLAN.md)): its outside at four levels of detail, its paints.
**Not its job**: drawing it: [the jumper](the-jumper.md)'s passes do, told which ship by `desk::shipped::Craft`; showing it: [the Model Viewer](the-model-viewer.md). It is in no world yet.

## Owns

- `forms/src/teltak.rs`
- `forms/src/teltak/line.rs`
- `forms/src/teltak/marks.rs`
- `forms/src/teltak/paint.rs`
- `forms/src/teltak/shape.rs`
- `forms/src/teltak/sheet.rs`
- `forms/tests/teltak.rs`
- `draw/shaders/teltak.wgsl`

**Door**: `forms::teltak`: `make_teltak` (a level of detail in, a `forms::jumper::hull::Jumper` out, with no rooms and no moving part), `size`; `shape::SCALE`; in the shaders `hullStone_`, `inlay_`, `signs_`.

Door sum: `00000000`

## In and out

In: a level, 0 the finest. Out: its hull's and its panes' triangles, 16 numbers a corner as the jumper's (nose +z, port +x, its wings' lowest at 0), what holds them.

## How it is built

**Sheets between measured lines** (`shape.rs`): each part of its hull is a surface stretched between four smooth lines (a Coons patch), or from one line to another; the nose is a line through eleven sections. One half, then mirrored.
**A net a sheet** (`sheet.rs`): places so far apart by the level, joined by triangles. What is laid on a sheet is cut out of those same triangles: an inlay let in with walls round it, a line engraved, a seam, a window.
So nothing lies over anything, nothing flickers from afar, and no gap opens between a mark and its hull, however coarse the net. Marks are told in order: the first that covers a place has it.
**Marks** (`marks.rs`) are in shares of their sheet, 0 to 1 each way.
**Its paints** (`teltak.wgsl`): the stone from the gate's metal, with soft clouds; the gold a pattern of straight strokes, plates parted by grooves, most cut again by finer strokes that run one way in each, leaning in the light; the signs of its side windows strokes on a net.

## What is modular

- **Its size**: `shape::SCALE`. **A measure**: its line in `shape.rs`. **A mark**: its line in `marks.rs`. **A colour**: `paint.rs`.

## What must hold

- As long, wide and high as measured, the same either side, every corner sound, each level a third lighter at least: `it_is_as_big_as_measured_and_the_same_either_side`.
- As much gold at every level: `an_inlay_is_as_large_at_every_level`.
- Shown whole in the Model Viewer: `every_model_is_drawn_alone_before_its_backdrop`.

## Why so

The jumper is one tube, unrolled; this hull has no such axis, and its edges are what the pictures give. Its marks are cut in rather than laid a few millimetres over, as the jumper's grooves are, for on a curved net those stood off or sank.

## Cost

None in play. In the Model Viewer: COST

## State

T1 of its plan. It throws shade on the land but none on itself. No room behind its panes, no moving part.
