# The jumper

## Job

The puddle jumper as Play in 3D draws it (today's `tuner/ships/*`): its model at four levels of detail (hull, cockpit and aft cabin, ramp, drive pods, weapon bays, glass, glows, the windshield's signs), the draw list its one program is given (its own sun picture, its shadow in the scene's maps, the solid, the glass, the glows), and what one walks on in it.
**Not its job**: its flight and its body (`sim::ship`, [play](play.md)); drawing it on the card and sitting in it (to come); its HUD and nav panes.

## Owns

- `forms/src/jumper.rs`
- `forms/src/jumper/bulkhead.rs`
- `forms/src/jumper/cabin.rs`
- `forms/src/jumper/cabin/bench.rs`
- `forms/src/jumper/cabin/shell.rs`
- `forms/src/jumper/cells.rs`
- `forms/src/jumper/cockpit.rs`
- `forms/src/jumper/cockpit/fitted.rs`
- `forms/src/jumper/controls.rs`
- `forms/src/jumper/dash.rs`
- `forms/src/jumper/dash/aft.rs`
- `forms/src/jumper/engine.rs`
- `forms/src/jumper/engine/piston.rs`
- `forms/src/jumper/hull.rs`
- `forms/src/jumper/hull/belly.rs`
- `forms/src/jumper/hull/daylight.rs`
- `forms/src/jumper/hull/drawn.rs`
- `forms/src/jumper/hull/face.rs`
- `forms/src/jumper/hull/measures.rs`
- `forms/src/jumper/hull/plates.rs`
- `forms/src/jumper/hull/rear.rs`
- `forms/src/jumper/hull/sides.rs`
- `forms/src/jumper/hull/tube.rs`
- `forms/src/jumper/laid.rs`
- `forms/src/jumper/mesh.rs`
- `forms/src/jumper/mesh/holes.rs`
- `forms/src/jumper/mesh/indexed.rs`
- `forms/src/jumper/mesh/mat.rs`
- `forms/src/jumper/pods.rs`
- `forms/src/jumper/pods/bay.rs`
- `forms/src/jumper/pods/places.rs`
- `forms/src/jumper/ramp.rs`
- `forms/src/jumper/relief.rs`
- `forms/src/jumper/room.rs`
- `forms/src/jumper/room/bays.rs`
- `forms/src/jumper/seat.rs`
- `forms/src/jumper/shape.rs`
- `forms/src/jumper/sheet.rs`
- `forms/src/jumper/side.rs`
- `forms/src/jumper/solid.rs`
- `forms/src/jumper/solid/cells.rs`
- `forms/src/jumper/solid/plate.rs`
- `forms/src/jumper/told.rs`
- `forms/src/jumper/told/placed.rs`
- `forms/src/jumper/told/said.rs`
- `forms/src/jumper/trig.rs`
- `forms/src/jumper/weapons.rs`
- `forms/src/jumper/weapons/bay.rs`
- `forms/src/jumper/windshield.rs`
- `forms/src/jumper/windshield/glyphs.rs`
- `forms/tests/jumper_told.rs`
- `forms/tests/jumper_told/drawn.rs`
- `forms/tests/jumper_told/tally.rs`
- `forms/tests/jumper_told/walked.rs`
- `forms/tests/jumper_pods.rs`
- `forms/tests/jumper_cabin.rs`

**Door**: `forms::jumper`: `hull::{make_jumper, Jumper, STEPS, level_for, seen, Seen, ALL, NONE, leaf_at, pod_at}`, `mesh::indexed`, `told::{Room, Step, Pass, Part, State, Table, Parked, turn_of, Look, Eye, WorldLight, parked_matrix, into_ship, out_of_ship, steady_way, sun_view, glows, head_glow, glyphs, GLYPH_BOX, glyph_px, SUN_PX, UNITS}`, `solid::{solid_of, solid_now, ShipSolid, Now, Solid, Floor, clear_for, seat_boxes, plate_of, plate_at, swept_by}`, `ramp`, `pods`, `weapons`, `bulkhead`, `trig`, `shape::SHAPE`.

Door sum: `829cd6ea`

## In and out

In: its level of detail, where it is parked or flown (a place and a turn), how its ramp, pods, door, weapons and lamps are, the sun's way, the eye. Out: its meshes (16 numbers a corner, triangles of 32 bits), each draw with its state and every number its program is told, its own sun picture's place, the boxes and floors one walks on.

## How it is built

Today's makers ported one by one, each mesh compared raw, as corners once and as the triangles the card is given. Its sines and cosines are V8's own (`trig`): the workspace's (musl's) differ by a last place in one of a hundred angles, which changed the corners a mesh keeps.

## What is modular

Another shape: a `Shape` in the place of `SHAPE`.

## What must hold

- Its shape, model, drawing and what one walks on are today's: `its_shape_is_today_s`, `its_model_is_today_s`, `its_drawing_is_today_s`, `what_one_walks_on_is_today_s`.
- Its pods, weapons and cabin pieces are today's: `its_meshes_are_today_s`, `its_rules_are_today_s`.

## Why so

To the bit, as the owner asked of the jumper (2026-12-20).

## Cost

Some 31 million numbers over its four levels, made once a level; a sun picture of 2048 by 2048 made again only when it moves or opens.

## State

Written on 2026-12-20 (phase 6, step g), ported by a helper and two of its own, their tests run here: all to the bit, the worst 0 (31.8 million numbers of its model and solid, 738,782 told in 5,262 draws over 64 frames). Today's four nozzle glows and the headlight's glow draw nothing (their triangles are left out as having all corners at one place): ported so, a fault of today's for the owner. Not yet: drawn on the card (its program translated), the glyphs' picture filled (today's fills it by a browser's canvas: outlines, box and pixels are ported), its lamps' dimming, sitting in it.
