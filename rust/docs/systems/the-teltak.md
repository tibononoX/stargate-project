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
- `forms/src/teltak/hood.rs`
- `forms/src/teltak/cut.rs`
- `forms/src/teltak/fit.rs`
- `forms/src/teltak/hatch.rs`
- `forms/src/teltak/hold.rs`
- `forms/src/teltak/line.rs`
- `forms/src/teltak/low.rs`
- `forms/src/teltak/marks.rs`
- `forms/src/teltak/moves.rs`
- `forms/src/teltak/paint.rs`
- `forms/src/teltak/panel.rs`
- `forms/src/teltak/pod.rs`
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
- `sim/src/craft/teltak.rs`: what is its own as a ship ([another ship](../recipes/a-ship.md))
- `sim/tests/teltak.rs`, `sim/tests/heavy.rs`

**Door**: `forms::teltak`: `make_teltak` (a level of detail in, a `forms::jumper::hull::Jumper` out: its inside is its `fore`, all that moves its `moved`), `size`; `moves::{Moves, Moved, place_of, goes, parted, stands_lower, WINGS, SLIDE, HATCH, DOOR, HOOD}`; `shape::SCALE`; where one walks in it, `room::{FLOOR, UP, STEP, floors, section}`, `bulkhead::{DOOR, DOOR_HIGH, LEAVES}`, `hood::{heart, used}`, `panel::spots`, `hatch::doorway`; `writing::picture`; in the shaders `teltak_` alone, by a material's number (`mesh::mat`, 21 to 41). What every ship has (`sim::craft`, `sim::rooms`): [play](play.md)'s; the ships kept (`desk::berths`, `desk::fleet`): [a world flown over](a-world-flown-over.md)'s.

Door sum: `cb94430c`

## In and out

In: a level, 0 the finest; how far its wings are out, its sliding part aft, its hatch open, its hold's door, its console's hood. Out: its hull's, its inside's, its panes' triangles and those of each part that moves; where each is, 16 numbers a corner as the jumper's (nose +z, port +x, its wings' lowest at 0), what holds them.

## How it is built

**Sheets between measured lines** (`shape.rs`): each part of its hull is a surface stretched between four smooth lines (a Coons patch), or from one line to another; the nose is a line through thirteen sections, each its half width at a rim low on it, its top, its foot and how square it is over that rim and under it (`NOSE`), open where the cockpit and the hold come through it (`OPEN`, `OPEN_LOW`). One half, then mirrored.
**Its stance** (the owner, 2026-12-28: "it seems the tel'tak rests on the ground with some pitch down", "keeping the back bottom level horizontally so we keep the landing skids"): its frame is level with the ground, `shape::GROUND`; the lines are told as they were measured, level, and tipped as they are read: its nose, its canopy and their marks whole, 4 degrees (`tipped`), the brow, the shell over it and the side before the wing by a share that goes to none outward or down (`tips`), so that the rear shell's lower edge, its wings, skids and keel keep their places; what would be in the ground is laid flat on it (`lain`): its belly, from its hatch to where its nose lifts off.
**A net a sheet** (`sheet.rs`): places so far apart by the level, joined by triangles. What is laid on a sheet is cut out of those same triangles: an inlay let in with walls round it, a line engraved, a seam, a window.
So nothing lies over anything, nothing flickers from afar, and no gap opens between a mark and its hull, however coarse the net. Marks are told in order: the first that covers a place has it.
**What moves** (`moves.rs`), told as `u_place` as the jumper's pods are. To land: each wing slides in, its fore half into its aft one, that sets off a little later and goes up between the lip and the wall its skids slide along into the shell (`UP_IN`, `INTO`: a turn, a way and how both bow, found by a search that keeps all of them within the skin at every moment); its skids come down from behind the lip, its keel draws up into its belly (`KEEL`); then, to starboard alone, where its door is, the brow's foot, the side before the
wing and the belly under them, cut off the hull's finished triangles along the brow's seam (`cut.rs`: a plane, but over the hatch, where it goes up in an arch, `shape::cut_at`), slide aft under the rear shell, one within another: its sliding part, that goes by itself, its wings in or out (the owner, 2026-12-28: "wings, sliding part and hatch separate"). Landed, its frame sits lower: it stands on its skids, at `shape::GROUND`. As it flies they are up in the hull, unseen.
**The bay** they leave (`bay.rs`): a rim along that very cut, a wall behind it with two hollows, the hatch's hole in it, that leans in over the hatch's shoulders as that does (`back_at`).
**Its hatch** (`hatch.rs`): a housing raked from a narrow face to a wide back, its way in never of another size, in two: a fore half (`frame`) that comes straight out of a sleeve (`sleeve`), drawing that after it by its last share (`SLIDES`, `DRAWS`); both go back into a dark pocket behind that hole (`pocket`) and lean as the room's wall does, so that shut they are between that wall and the panels, nothing of them in the room (the owner, 2026-12-28); one floor through both, the rooms'. Its leaves, in the parts they move in (`PARTS`, `leaf_at`): the top one's halves turn onto the side ones; the bottom one's go into the housing's walls in strips, one behind another;
the side ones are drawn onto the edge of the way in, each height by as much as its own slat needs, so that level slats seem to slide into the wall. The housing is out only as the hatch is open: it comes out in the first third of the hatch's way (`COME`), its leaves go in the rest; it comes out once the sliding part is all the way aft, and is in before that slides back (`moves::goes`, to be asked by whoever moves them).
**Its inside**, its two sides each other's mirror (`room::section`, `wall`), as wide as its hull and its wings on their way in leave it; its floor one, 22 cm over what it stands on, the cockpit's as much over that (`room::UP`), one step from either wall to the console's side (`room::STEP`; the owner, 2026-12-28: "one step inside for the flight deck", "the steps only meet the console to its side"), the lower floor going on between, to the console's foot: the shell of its rooms by their section at a few places (`room.rs`), the hatch's doorway cut in it; the wall with the hold's door in its middle, set back in it, three pale lines over it on the pod room's side alone (`bulkhead.rs`: `LEAVES`, `LINES`), `pod_room.rs` (four arches along that wall, five bays alike, the door's in the middle: `arch`, `BAY`; a low ceiling over them, `room::SOFFIT`, `LOW`), in the other four a pod standing open (`pod.rs`), `hold.rs`, `cockpit.rs` with its `console.rs`, all of flat pieces, plated bars, boards and borders (`fit.rs`). The windshield is a sheet of its own, set back under the roof's edge (`shape::PANE`), in a frame of flat pieces (`framing`), the room's front made on to it from within; as large as the show's is from inside, the canopy made round it (the owner, 2026-12-27: "prefer measurements from inside shots"). Its front console stands right under that glass, told from the pane's own corners (`cockpit::works`).
**Its console** (`console.rs`; the owner, 2026-12-28, by S05E17's shots of it): a V of two arms that run aft from a block between the seats, boards of signs on their sides, from the lower floor up. On the block a pointed hood (`hood.rs`), turned fore on two pins (`hood_at`), and under it a green ball in a dark ring that slopes from it, a red window with lit signs either side, three crystals on its open side (`ball`): what the ship is powered up by.
**The panel by a Goa'uld ship's door** (`panel.rs`; the owner, 2026-12-28, with the prop's photo): one shape, told in hundredths of its height from its middle (`Hung`), on any wall: aft of the hatch, on the reveal of the hold's door (`hung`), on the console's foot, where it opens nothing (`under_the_prow`).
**Its surfaces** (the owner, 2026-12-27: "more detailed, use of pbr/parallax to give the hieroglyphs some depth etc, right now it looks too "cartoony""): each place is worked out to a `Skin_`: its colour, its way out, how rough, how much of a metal, how open to the light all round and to a lamp's; one sum lights them all, outside (`hullLit_`) and in (`roomed_`): what falls on it, what it gives back of the lamps and the star (`lobe_`), of the sky or the room (`mirrors_`). Its hull (`hullStone_`): soft patches, streaks, pits; any worked metal (`worked_`): duller in patches, its plate's edges rubbed bare (`rim_`), which the mesh tells by how far in from them a place is (`Fit::plate`); its engraved lines round over (`skinRidge_`, `mat::RIDGE`: how far off a line's middle, `sheet.rs`); dark glass, stone, a polished floor of slabs; its gold boards and leaves painted even (`mat::GILT`, `SATIN`, `LEAFED`), its seats finely grained (`GRAINED`), its cockpit's walls smoke on the dark (`smoky_`), their pale lines in that paint (`lined_`, `LINED_`). Every detail goes out, to its mean, as a pixel gets as wide as it: nothing shimmers from afar (looked at, no test).
**Seen into, never cut** (the owner, the same day: "Don't actually cut the hieroglyphs in 3D polygons, use parallax"): the walls are flat; `relief_` follows the look down through how high the signs (`script_`), a border's leaves (`borderLeaves_`) or the front console's works (`machine_`, `mat::WORKS`; upright on a face that narrows, `Fit::upright`: `the_console_s_works_stand_upright`) stand, 7.5 mm, then asks how it slopes there, whether what stands by it hides the strongest lamp, how open it is. The side windows' bars over their pane (`barsDeep_`) and the inlays' grooves by one such step.
**What is round, of flat faces** (the console's hood, the balls' cups, the hold's barrels): lit as one round thing with no polygon more, by `Mesh::rounded` (`forms/src/jumper/mesh/rounded.rs`; the owner, 2026-12-27: "smooth out those kind of surfaces visually"): each corner's way out is the mean of its faces', the large ones counting for more, but across an edge sharper than it is told, as the hood's ridge: `what_is_round_is_lit_round`.

**Its inside's light**: thirteen lamps at places of the ship's own by `u_power` (`LAMPS_`, `roomLit_`), the last a strip under the front console's edge, lit from as near along it as one is (`lampFrom_`), and the red balls before its seats, one a seat (`mat::EMBER`, `embers_`; what they throw on what is round them, `emberFalls_`, from the places `cockpit::BALL` has: told in both), and the lamp in each open pod, the nearest one's (`podFalls_`), the hold's six kept to it by its wall, the one over the cockpit looking down alone, so that its ceiling stays dark (the owner, 2026-12-28), the day by how much one sees of the windshield and the open hatch, two fifths of its colour left (`dayOf_`), the sun by its deep shade over `Jumper::lightable`; a polished face gives back the room as a box of gold walls, pods and dark (`roomSeen_`), the floor the open hatch as well (`hatchBack_`); darker by the foot of a wall (`roomOpen_`). By the show's (the owner, 2026-12-28): a golden lamp over the console, its spot on that and little else (`golden_`, from `cockpit::LAMP`), a rose light up the cockpit's walls from behind the ledges and counters at their foot (`rose_`, `room::glows`), the green ball's own once its hood is open (`orbFalls_`, by `u_panels`). None of it without its power. Dim, warm, in pools, by day too, as the owner has it ("it's really more dimmer, ambient and warm", 2026-12-28). Shut, no daylight comes in but by its windshield: `shut_it_lets_light_in_by_its_windshield_alone`.
**Straight is straight** (the owner's words): the canopy's side is two flat plates with their windows sunk in them (`shape::sides`, `Fit::glazed`), apart from any net; its roof two more (`shape::roof`), nearly one slope with its windshield, closed under the brow's tip (`shape::neck`); the measured places of the hull's long edges lie on one clean curve each.
**Marks** (`marks.rs`) are in shares of their sheet, 0 to 1 each way: straight in shares is not straight in space where a sheet bends, so what must be is told by several places.
**Its patterns** (`teltak.wgsl`): the gold of two kinds: on its back, its nose and part of its ridge, three-cornered plates parted by grooves, as leaded glass (`mat::PLATES`, `leaded_`); elsewhere rounds of bent strokes one over another, straight bars across them (`mat::GOLD`, `inlay_`); the signs of its side windows strokes on a net; the writing inside twenty-six hieroglyphs of our own drawing in upright columns (`writing.rs`, a picture of how far in from its edge each place is, that `desk::shipped` lays in the jumper's glyphs' second byte; `script_` begins each column at a sign of its own).

**Where it stands** (`craft/teltak.rs`: its `spot`; `sim::rooms::Stands`): 18 m to the gate's left, its nose along -z as the jumper's, so that its hatch opens on the gate's side; its skids 12 cm in the highest ground under them, so that its sill is a step from the ground. Stood there once the ground is at hand, one at each gate, each its own (`ShipId`, `desk::berths`), unless it was left elsewhere (`desk::fleet`). No tree nor stone there (`world::woods::TELTAK`), its grass pressed under its belly (`Under::landed`, `underShip_`).
**What is solid of it** (`forms::teltak::solid`, made once by the jobs): its own triangles, landed, in columns of 4 cm as the jumper's, told as boxes one bumps into and tops one stands on, kept by the metre they are in: a beat asks for those round one alone (`near_in`). In its rooms the floors are their own (`floors`, `floor_in`, by `room::floors`), and what hangs lower than a man over them is a wall down to them. Its hatch, housing and leaves, and its hold's door at twenty-five steps of their way, its sliding part at nine, the floor of the way in as far out as the housing is (`sill`): it comes out against whoever stands there and puts him gently aside. For what flies, its hull as posts (`desk::stops`, `desk::kept_clear`).
**Its doors** (`Doors`): the use key on what one looks at within reach, as the jumper's ramp; the key hints say which; on the panel by one it does as on that one (`Rooms::panels`). Landed with its side whole, its hatch asked open sends its sliding part aft first, and asked shut it goes in before that slides back. Its hatch does not shut on one in its way in (`in_hatch`): it waits till he is out.
**Its power** (`boarding/roomed.rs`; the owner, 2026-12-28: "power up will be possible by opening it and clicking it, bringing lights up and start sound (also from the cockpit seat like we do right now)"): the rule every ship's goes by (`aboard::power`), its lamps up and out with it (`COMES`, `GOES`). The use key opens the console's hood, then on the green ball starts its engine, or stops it, as the key from its seat does (`craft::Start`, `ShipPart::{Hood, Starter}`, `boarding::Asks`).
**How it flies** (`craft/teltak.rs`, `flight`): by the jumper's rules, four fifths as fast near the ground (400 m/s in flight mode low down, 10 hovering) and in space, its drive half as long again coming to a speed (`Flight::nears`, `grows`). From rest it speeds up as gently as it hovers, harder the faster it goes, to 21 m/s² (`builds`; some 25 s to 400 m/s), and slows no harder, but as it brings itself in. In flight mode it has no least speed: its throttle at nothing, it stands still; going into it, its throttle is set to the speed it hovers at (`Piloting::goes_on`); it keeps off the ground only if asked to.
**Drawn** by the jumper's passes as a second ship of the scene (`Scene::ship_in_turn`; two of one craft have one set of meshes on the card, `Shipped::shares`), with its own picture from the sun, handed to another world's scene and got ready there as the jumper is (`Scene::hands`, `ship_ahead`). Its lamps are dimmed by the light outside, as the jumper's; the eye in its rooms is metered by them (`room_seen`), and who stands there is lit by them (`fallsTeltak_`).

## What is modular

- **Another ship**: [its recipe](../recipes/a-ship.md): its model, its file in `sim/src/craft/`, its name in `Craft`.
- **Its size**: `shape::SCALE`: its hull's sheets, their nets and their marks are all told in the pictures' unit, and grow with it; its rooms are in that unit too, but their fittings' blocks and plates in metres (`fit.rs`), and the lamps' places in `LAMPS_`, the rooms' in `roomSeen_` and `roomOpen_`, the pods' lamps' in `podFalls_` in metres of the ship: to be put right with it; the shaders' own unit, the openings and the balls are held to the model (`its_lamps_are_told_where_it_has_them`). **A measure**: its line in `shape.rs`. **A mark**: its line in `marks.rs`. **A colour**: `paint.rs`. **A surface**: its number in `mesh::mat`, its line in `teltakIn_` or `teltak_`: how rough, how much of a metal.

## What must hold

- As long, wide and high as measured, the same either side, every corner sound, each level a third lighter at least: `it_is_as_big_as_measured_and_the_same_either_side`.
- Its canopy's plates and windows flat, their edges straight; its long edges never bent to and fro: `its_straight_edges_are_straight_and_its_long_ones_clean`.
- As much gold at every level: `an_inlay_is_as_large_at_every_level`.
- Landed, on its skids, all else clear of the ground, its panels, to starboard alone, clear of the hatch: `it_stands_on_its_skids_its_wings_in_and_its_panels_out_of_the_hatchs_way`; flying, nothing of a skid is seen: `its_skids_draw_up_into_it_as_it_flies`.
- Slid in, nothing of a wing is seen from any side: `its_wings_slide_up_into_its_hull`; on their way, nothing of them comes out through the skin: `its_wings_go_in_through_nothing`, nor of its skids and panels into its rooms: `its_wings_go_by_its_rooms`.
- Its hatch under its panels while in, nothing of it in the room at any moment, as big once out, a grown one's height, its floor the rooms' own, its leaves gone into its walls, a way through it: `its_hatch_slides_out_whole_and_opens`; out only as it opens, once its panels are out of its way, and its wings, its panels and it each by itself: that one and `its_wings_its_sliding_part_and_its_hatch_go_apart`; the hold's door out of its doorway: `its_holds_door_opens`.
- Its rooms within its hull: `its_rooms_are_within_its_hull`, that hull out of them: `its_hull_stays_out_of_its_rooms`, and from its seats seen through its glass alone: `from_its_seats_its_hull_is_seen_through_its_windshield_alone`; large, mirrored, their door in the middle, one step between its floors and one from the ground, the windshield's foot at one's waist, as wide as the show's: `its_rooms_are_large_and_mirrored_and_its_cockpit_looks_out`.
- Its console down to the lower floor, its step at that's two sides alone: `its_step_meets_the_console_s_sides_alone`; its hood opens on the green ball, that starts it: `its_hood_opens_on_what_starts_it`; lit by its power alone: `rooms_are_lit_by_their_ship_s_power_alone`.
- Four arches as far one from the next, the door between the middle ones; in the other bays a pod parted for one's shoulders, a man's height under its trunk: `its_pods_stand_open_in_bays_alike_for_a_person_each`; its lamps and openings where the shaders have them: `its_lamps_are_told_where_it_has_them`.
- Each sign of its writing whole, no two the same: `each_sign_is_whole_and_its_own`.
- One walks in by its hatch, never stooping, to its cockpit and through its hold's door, and out: `one_walks_in_by_its_hatch`; by nothing else: `nobody_walks_through_its_hull`; up to right behind either seat: `one_walks_by_the_console_to_either_seat`; on ground that leans too: `it_stands_on_ground_that_leans`; a camera behind one keeps in its rooms: `a_camera_keeps_within_it`.
- Shown whole in the Model Viewer: `every_model_is_drawn_alone_before_its_backdrop`.

- Slower and heavier than the jumper: `it_is_heavier_than_the_jumper`, `its_drive_is_slower`; still in flight mode at no throttle: `it_stands_still_in_flight_mode`; no jump of speed between hover and flight: `it_goes_smoothly_from_hover_to_flight_and_back`; brought to a gate and over another planet by itself: `it_comes_to_a_gate_from_orbit`, `it_stops_over_a_body`.

## Why so

The jumper is one tube, unrolled; this hull has no such axis, and its edges are what the pictures give. Its marks are cut in rather than laid a few millimetres over, as the jumper's grooves are, for on a curved net those stood off or sank.

## Cost

None in play. Its triangles, by level: some 160,000, 82,000, 29,000, 7,000: its walls' signs and leaves are none of them.

## State

The model is done (T1 to T4f of its plan, 2026-12-28), made again by the owner's shots and words; it stands by the gate, solid, its two doors worked by the use key (T5). It throws shade on the land but none on its own hull. It is flown from its two seats (T6), slower and heavier than the jumper; the jumper's sounds stand in for its own.
