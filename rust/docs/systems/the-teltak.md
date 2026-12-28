# The Tel'tak

## Job

The Tel'tak's model, the Goa'uld cargo ship (the owner, 2026-12-27; its plan: [the Tel'tak](../../../docs/TELTAK_PLAN.md)): its hull, its wings that slide in, its landing skids, the panel that slides off the bay its hatch comes out of, its cockpit, pod room and hold, at four levels of detail; its paints, its inside's light.
**Not its job**: drawing it: [the jumper](the-jumper.md)'s passes do, told which ship by `desk::shipped::Craft`; showing it: [the Model Viewer](the-model-viewer.md). It stands by every gate, on its left, walked in and flown.

## Owns

- `forms/src/teltak.rs`
- `forms/src/teltak/bay.rs`
- `forms/src/teltak/bulkhead.rs`
- `forms/src/teltak/cockpit.rs`
- `forms/src/teltak/console.rs`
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
- `forms/src/teltak/solid.rs`
- `forms/src/teltak/writing.rs`
- `forms/tests/teltak.rs`
- `draw/shaders/teltak.wgsl`
- `draw/shaders/falls/teltak.wgsl`
- `draw/shaders/teltak_room.wgsl`
- `draw/shaders/teltak_lit.wgsl`
- `sim/src/craft.rs`, `sim/src/craft/jumper.rs`, `sim/src/craft/teltak.rs`: what is a ship's own, each ship's in one file ([another ship](../recipes/a-ship.md))
- `sim/src/rooms.rs`: rooms walked in, their hatch and their door, any ship's that has them
- `sim/tests/teltak.rs`, `sim/tests/heavy.rs`
- `sim/src/craft/known.rs`: a ship's ID; `desk/src/berths.rs`: the ships on the world one is on, the one at hand; `desk/src/fleet.rs`: where every other was left, kept in `rust/ships.txt`; `desk/tests/ships.rs`
- `desk/src/boarding/cabin.rs`, `desk/src/boarding/roomed.rs`

**Door**: `forms::teltak`: `make_teltak` (a level of detail in, a `forms::jumper::hull::Jumper` out: its inside is its `fore`, all that moves its `moved`), `size`; `moves::{Moves, Moved, place_of, goes, parted, stands_lower, WINGS, HATCH, DOOR}`; `shape::SCALE`; where one walks in it, `room::{FLOOR, UP, floors, section}`, `bulkhead::{DOOR, DOOR_HIGH}`, `hatch::doorway`; `writing::picture`; in the shaders `teltak_` alone, by a material's number (`mesh::mat`, 21 to 37).

Door sum: `9200daf5`

## In and out

In: a level, 0 the finest; how far its wings are out, its hatch open, its hold's door. Out: its hull's, its inside's, its panes' triangles and those of each part that moves; where each is, 16 numbers a corner as the jumper's (nose +z, port +x, its wings' lowest at 0), what holds them.

## How it is built

**Sheets between measured lines** (`shape.rs`): each part of its hull is a surface stretched between four smooth lines (a Coons patch), or from one line to another; the nose is a line through thirteen sections, each its half width at a rim low on it, its top, its foot and how square it is over that rim and under it (`NOSE`), open where the cockpit and the hold come through it (`OPEN`, `OPEN_LOW`). One half, then mirrored.
**A net a sheet** (`sheet.rs`): places so far apart by the level, joined by triangles. What is laid on a sheet is cut out of those same triangles: an inlay let in with walls round it, a line engraved, a seam, a window.
So nothing lies over anything, nothing flickers from afar, and no gap opens between a mark and its hull, however coarse the net. Marks are told in order: the first that covers a place has it.
**What moves** (`moves.rs`), told as `u_place` as the jumper's pods are. To land: each wing slides in, its fore half into its aft one, that sets off a little later and goes up between the lip and the wall its skids slide along into the shell (`UP_IN`, `INTO`: a turn, a way and how both bow, found by a search that keeps all of them within the skin at every moment); its skids come down from behind the lip, its keel draws up into its belly (`KEEL`); then, to starboard alone, where its door is, the brow's foot, the side before the
wing and the belly under them, cut off the hull's finished triangles along the plane the brow has its seam in (`cut.rs`), slide aft under the rear shell, one within another. Landed, its frame sits lower: it stands on its skids, `low::GROUND`. As it flies they are up in the hull, unseen.
**The bay** they leave (`bay.rs`): a rim along that very cut, a wall behind it with two hollows, the hatch's hole in it.
**Its hatch** (`hatch.rs`): a housing raked from a narrow face to a wide back, never of another size, that slides straight out of a dark pocket behind that hole (`pocket`, `SLIDES`), its face even with the bay's wall while in, over a passage that stays; one floor through both, the rooms'. Its leaves, in the parts they move in (`PARTS`, `leaf_at`): the top one's halves turn onto the side ones; the bottom one's go into the housing's walls in strips, one behind another;
the side ones are drawn onto the edge of the way in, each height by as much as its own slat needs, so that level slats seem to slide into the wall. The housing is out only as the hatch is open: it comes out in the first third of the hatch's way (`COME`), its leaves go in the rest; hatch and wings wait for each other (`moves::goes`, to be asked by whoever moves them).
**Its inside**, its two sides each other's mirror, as wide as its hull and its wings on their way in leave it; its floor one and as low as its belly lets it, the cockpit's a deck 1.6 m over it (`room::UP`), a stair up to that: the shell of its rooms by their section at a few places (`room.rs`), the hatch's doorway cut in it, an alcove of that shape across from it (`hatch::alcove`); the wall with the hold's door in its middle (`bulkhead.rs`), `pod_room.rs`, `hold.rs`, `cockpit.rs` with its `console.rs`, all of flat pieces, plated bars, boards and borders (`fit.rs`). The windshield is a sheet of its own, set back under the roof's edge (`shape::PANE`), in a frame of flat pieces (`framing`), the room's front made on to it from within; as large as the show's is from inside, the canopy made round it (the owner, 2026-12-27: "prefer measurements from inside shots"). Its front console stands right under that glass, told from the pane's own corners (`cockpit::panel`).
**Its surfaces** (the owner, 2026-12-27: "more detailed, use of pbr/parallax to give the hieroglyphs some depth etc, right now it looks too "cartoony""): each place is worked out to a `Skin_`: its colour, its way out, how rough, how much of a metal, how open to the light all round and to a lamp's; one sum lights them all, outside (`hullLit_`) and in (`roomed_`): what falls on it, what it gives back of the lamps and the star (`lobe_`), of the sky or the room (`mirrors_`). Its hull (`hullStone_`): soft patches, streaks, pits; any worked metal (`worked_`): duller in patches, its plate's edges rubbed bare (`rim_`), which the mesh tells by how far in from them a place is (`Fit::plate`); its engraved lines round over (`skinRidge_`, `mat::RIDGE`: how far off a line's middle, `sheet.rs`); dark glass, stone, a polished floor of slabs. Every detail goes out, to its mean, as a pixel gets as wide as it: nothing shimmers from afar (looked at, no test).
**Seen into, never cut** (the owner, the same day: "Don't actually cut the hieroglyphs in 3D polygons, use parallax"): the walls are flat; `relief_` follows the look down through how high the signs (`script_`), a border's leaves (`borderLeaves_`) or the front console's works (`machine_`, `mat::WORKS`; upright on a face that narrows, `Fit::upright`: `the_console_s_works_stand_upright`) stand, 7.5 mm, then asks how it slopes there, whether what stands by it hides the strongest lamp, how open it is. The side windows' bars over their pane (`barsDeep_`) and the inlays' grooves by one such step.
**What is round, of flat faces** (the console's hood, the balls' cups, the hold's barrels): lit as one round thing with no polygon more, by `Mesh::rounded` (`forms/src/jumper/mesh/rounded.rs`; the owner, 2026-12-27: "smooth out those kind of surfaces visually"): each corner's way out is the mean of its faces', the large ones counting for more, but across an edge sharper than it is told, as the hood's ridge: `what_is_round_is_lit_round`.

**Its inside's light**: fourteen lamps at places of the ship's own by `u_power` (`LAMPS_`, `roomLit_`), the last a strip under the front console's edge, lit from as near along it as one is (`lampFrom_`), and the red balls before its seats, one a seat (`mat::EMBER`, `embers_`; what they throw on what is round them, `emberFalls_`, from the places `cockpit::BALL` has: told in both), the hold's six kept to it by its wall, the day by how much one sees of the windshield and the open hatch, the sun by its deep shade over `Jumper::lightable`; a polished face gives back the room as a box of gold walls, pods and dark (`roomSeen_`), the floor the open hatch as well (`hatchBack_`); darker by the foot of a wall (`roomOpen_`). Dim by day, as the owner likes it ("the darker lighting was good", 2026-12-27).
**Straight is straight** (the owner's words): the canopy's side is two flat plates with their windows sunk in them (`shape::sides`, `Fit::glazed`), apart from any net; its roof two more (`shape::roof`), nearly one slope with its windshield, closed under the brow's tip (`shape::neck`); the measured places of the hull's long edges lie on one clean curve each.
**Marks** (`marks.rs`) are in shares of their sheet, 0 to 1 each way: straight in shares is not straight in space where a sheet bends, so what must be is told by several places.
**Its patterns** (`teltak.wgsl`): the gold of two kinds: on its back, its nose and part of its ridge, three-cornered plates parted by grooves, as leaded glass (`mat::PLATES`, `leaded_`); elsewhere rounds of bent strokes one over another, straight bars across them (`mat::GOLD`, `inlay_`); the signs of its side windows strokes on a net; the writing inside twenty-six hieroglyphs of our own drawing in upright columns (`writing.rs`, a picture of how far in from its edge each place is, that `desk::shipped` lays in the jumper's glyphs' second byte; `script_` begins each column at a sign of its own).

**Where it stands** (`craft/teltak.rs`: its `spot`; `sim::rooms::Stands`): 18 m to the gate's left, its nose along -z as the jumper's, so that its hatch opens on the gate's side; its skids 13 cm in the highest ground under them, so that its sill is a step from the ground. Stood there once the ground is at hand, one at each gate, each its own (`ShipId`, `desk::berths`), unless it was left elsewhere (`desk::fleet`). No tree nor stone there (`world::woods::TELTAK`), its grass pressed under its belly (`Under::landed`, `underShip_`).
**What is solid of it** (`forms::teltak::solid`, made once by the jobs): its own triangles, landed, in columns of 4 cm as the jumper's, told as boxes one bumps into and tops one stands on, kept by the metre they are in: a beat asks for those round one alone (`near_in`). In its rooms the floors are their own (`floors`, `floor_in`, by `room::floors`), and what hangs lower than a man over them is a wall down to them; on its stair its steps' own stone is told 20 cm under them (`on_stair`), or the one after the next would stop him. Its hatch, housing and leaves, and its hold's door at twenty-five steps of their way, the floor of the way in as far out as the housing is (`sill`): it comes out against whoever stands there and puts him gently aside. For what flies, its hull as posts (`desk::stops`, `desk::kept_clear`).
**Its doors** (`Doors`): the use key on what one looks at within reach, as the jumper's ramp; the key hints say which. Its hatch does not shut on one in its way in (`in_hatch`): it waits till he is out.
**How it flies** (`craft/teltak.rs`, `flight`): by the jumper's rules, four fifths as fast near the ground (400 m/s in flight mode low down, 10 hovering) and in space, its drive nearly twice as long coming to a speed (`Flight::nears`, `grows`). From rest it speeds up as gently as it hovers, harder the faster it goes, to 18 m/s² (`builds`; some 30 s to 400 m/s), and slows no harder, but as it brings itself in. In flight mode it has no least speed: its throttle at nothing, it stands still; going into it, its throttle is set to the speed it hovers at (`Piloting::goes_on`); it keeps off the ground only if asked to.
**Drawn** by the jumper's passes as a second ship of the scene (`Scene::ship_turn`; two of one craft have one set of meshes on the card, `Scene::ship_shares`), with its own picture from the sun, handed to another world's scene and got ready there as the jumper is (`Scene::hands`, `ship_ahead`). Its lamps are dimmed by the light outside, as the jumper's; the eye in its rooms is metered by them (`room_seen`), and who stands there is lit by them (`fallsTeltak_`).

## What is modular

- **Another ship**: [its recipe](../recipes/a-ship.md): its model, its file in `sim/src/craft/`, its name in `Craft`.
- **Its size**: `shape::SCALE`: its hull's sheets, their nets and their marks are all told in the pictures' unit, and grow with it; its rooms are in that unit too, but their fittings' blocks and plates in metres (`fit.rs`), and the lamps' places in `LAMPS_`, the rooms' in `roomSeen_` and `roomOpen_`, the openings' in `roomed_` in metres of the ship: to be put right with it. **A measure**: its line in `shape.rs`. **A mark**: its line in `marks.rs`. **A colour**: `paint.rs`. **A surface**: its number in `mesh::mat`, its line in `teltakIn_` or `teltak_`: how rough, how much of a metal.

## What must hold

- As long, wide and high as measured, the same either side, every corner sound, each level a third lighter at least: `it_is_as_big_as_measured_and_the_same_either_side`.
- Its canopy's plates and windows flat, their edges straight; its long edges never bent to and fro: `its_straight_edges_are_straight_and_its_long_ones_clean`.
- As much gold at every level: `an_inlay_is_as_large_at_every_level`.
- Landed, on its skids, all else clear of the ground, its panels, to starboard alone, clear of the hatch: `it_stands_on_its_skids_its_wings_in_and_its_panels_out_of_the_hatchs_way`; flying, nothing of a skid is seen: `its_skids_draw_up_into_it_as_it_flies`.
- Slid in, nothing of a wing is seen from any side: `its_wings_slide_up_into_its_hull`; on their way, nothing of them comes out through the skin: `its_wings_go_in_through_nothing`.
- Its hatch within the hull while in, as big once out, a grown one's height, its floor the rooms' own, its leaves gone into its walls, a way through it: `its_hatch_slides_out_whole_and_opens`; out only as it opens, and never with its wings: that one and `its_hatch_and_its_wings_wait_for_each_other`; the hold's door out of its doorway: `its_holds_door_opens`.
- Its rooms within its hull: `its_rooms_are_within_its_hull`, that hull out of them: `its_hull_stays_out_of_its_rooms`, and from its seats seen through its glass alone: `from_its_seats_its_hull_is_seen_through_its_windshield_alone`; large, mirrored, their door in the middle, the windshield's foot at one's waist, as wide as the show's: `its_rooms_are_large_and_mirrored_and_its_cockpit_looks_out`.
- Each sign of its writing whole, no two the same: `each_sign_is_whole_and_its_own`.
- One walks in by its hatch, never stooping, to its cockpit and through its hold's door, and out: `one_walks_in_by_its_hatch`; by nothing else: `nobody_walks_through_its_hull`; on ground that leans too: `it_stands_on_ground_that_leans`; a camera behind one keeps in its rooms: `a_camera_keeps_within_it`.
- Shown whole in the Model Viewer: `every_model_is_drawn_alone_before_its_backdrop`.

- Slower and heavier than the jumper: `it_is_heavier_than_the_jumper`, `its_drive_is_slower`; still in flight mode at no throttle: `it_stands_still_in_flight_mode`; no jump of speed between hover and flight: `it_goes_smoothly_from_hover_to_flight_and_back`; brought to a gate and over another planet by itself: `it_comes_to_a_gate_from_orbit`, `it_stops_over_a_body`.

## Why so

The jumper is one tube, unrolled; this hull has no such axis, and its edges are what the pictures give. Its marks are cut in rather than laid a few millimetres over, as the jumper's grooves are, for on a curved net those stood off or sank.

## Cost

None in play. Its triangles, by level: some 152,000, 77,000, 28,000, 6,900: its walls' signs and leaves are none of them.

## State

The model is done (T1 to T4c of its plan, 2026-12-27), made again by the owner's shots and words; it stands by the gate, solid, its two doors worked by the use key (T5). It throws shade on the land but none on its own hull. It is flown from its two seats (T6), slower and heavier than the jumper; the jumper's sounds stand in for its own.
