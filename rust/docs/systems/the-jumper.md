# The jumper

## Job

The puddle jumper as Play in 3D draws it (today's `tuner/ships/*`): its model at four levels of detail (hull, cockpit and aft cabin, ramp, drive pods, weapon bays, glass, glows, the windshield's signs), the draw list its one program is given (its own sun picture, its shadow in the scene's maps, the solid, the glass, the glows), and what one walks on in it.
**Not its job**: its flight and its body (`sim::ship`, [play](play.md)); the rules of walking aboard and of seats (`sim::aboard`, `sim::seated`: [play](play.md)); its HUD ([the jumper's HUD](the-jumpers-hud.md)) and nav panes.

## Owns

- `forms/src/jumper.rs`
- `forms/src/jumper/bodies.rs`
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
- `forms/src/jumper/hull.rs`
- `forms/src/jumper/hull/belly.rs`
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
- `forms/src/jumper/mesh/rounded.rs`
- `forms/src/jumper/pods.rs`
- `forms/src/jumper/pods/arm.rs`
- `forms/src/jumper/pods/bay.rs`
- `forms/src/jumper/pods/closing.rs`
- `forms/src/jumper/pods/inside.rs`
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
- `forms/src/jumper/weapons/drone.rs`
- `forms/src/jumper/weapons/rack.rs`
- `forms/src/jumper/windshield.rs`
- `forms/src/jumper/windshield/glyphs.rs`
- `draw/shaders/glass_edge.wgsl`
- `draw/shaders/jumper_lit.wgsl`
- `forms/tests/jumper_ways.rs`, `forms/tests/glass.rs`
- `draw/src/ship.rs`
- `draw/shaders/ship.wgsl`
- `draw/shaders/pass/ship_corners.wgsl`
- `draw/shaders/pass/ship_early.wgsl`
- `draw/shaders/pass/ship.wgsl`
- `draw/shaders/ship_panes.wgsl`, `draw/shaders/ship_glows.wgsl`: its panes and its glows, each in the place of its solid parts in its own program
- `draw/shaders/pass/shipSun_corners.wgsl`
- `draw/shaders/pass/shipShade_corners.wgsl`
- `desk/src/shipped.rs`
- `desk/src/jumpered.rs`, `desk/src/walled.rs`
- `desk/src/boarding.rs`
- `desk/src/aboarding.rs`
- `desk/tests/by_the_gate/windshield.rs`

**Door**: `forms::jumper`: `hull::{make_jumper, Jumper (`holds`: the box all of it is in; `moved`, `lightable`: [the Tel'tak](the-teltak.md)'s alone, told as one), STEPS, level_for, seen, Seen, ALL, NONE, leaf_at, pod_at}`, `mesh::{indexed, Mesh::rounded (flat faces lit as one round thing)}`, `told::{Room (`nooked`: how far [the shade in its corners](the-nooks.md) has come on it), Step, Pass, Part, State, Table, Parked, turn_of, Look (`slid`, `hood`: the Tel'tak's alone; `groups`: how far up each group of its lights is, [its own screen](the-ships-own-screen.md); `low`: how near the ground it is, for the shade under it), Eye, WorldLight (`ground_to`: the way its world's own light comes from, how wide), parked_matrix, into_ship, out_of_ship, steady_way, sun_view, glows, head_glow, glyphs, GLYPH_BOX, glyph_px, SUN_PX, UNITS}`, `solid::{solid_of, solid_now, ShipSolid (`rests`: its ramp down at another turn), Now, Solid, Floor, clear_for, seat_boxes, plate_of, plate_at, swept_by}`, `ramp` (`ramp_end`: where its end rests; `on_rear`, `taken_up`: its own outline, for [the line round it](things-to-use.md)), `pods`, `weapons`, `bulkhead`, `trig`, `shape::SHAPE`, `lit` (it cut down and its edges found, for [the HUD's displays](the-jumpers-hud-displays.md)); `draw::ship`: `Onto` (`Cast`: one of the suns' maps), `BLOCK`, `SUN`, `GLYPHS`, `SUN_PX`, `GLYPHS_PX`, `Given` (a level put on the card, by whichever thread: `made`), `with_smaller`, `Scene::ship_put` (it handed to the scene), `ship_glyphs` (its signs' picture; none until a ship gave it, though a scene begins with a blank one of that name), `ship_has`, `ship_lights_him` (the one he is in shades him, by its own picture from the sun; `ship_shades_him`: whether it is so), `ship_begun`, `ship_drawn`, `ship_sent`, `ship_left` (a program's draws into the view let go, this frame: a test's); `desk::shipped`: `Shipped` (`beat`, `level`), `Craft` (which ship is drawn: play has the jumper alone, the Model Viewer [the Tel'tak](the-teltak.md) too), `Seen`; `desk::chased`: `Chased` (`eye`, `reset`); `desk::boarding`: `Boarding` (`beat`, `ramp`, `lowers`, `rests_on`, `look`, `soon`, `ground`, `floors`, `to_use` (which of its parts he looks at), `uses` (that part used), `sounds`: what of it [is heard](the-jumper-heard.md)), `Flown::pilots`, `Piloting::eye_from`, `Sitting` (`heads`: his head as he stood and as he will sit, that the view goes down with: `sits_down`), `ShipGround` (`floor`), `ShipMet` (what of it he meets, it standing as he is reckoned: `floor`, `room`), `parked_of`.

Door sum: `772c4c04`

## In and out

In: its level of detail, where it is parked or flown (a place and a turn), how its ramp, pods, door, weapons and lamps are, the sun's way, the eye. Out: its meshes (16 numbers a corner, triangles of 32 bits), each draw with its state and every number its program is told, its own sun picture's place, the boxes and floors one walks on.

## How it is built

Its one program translated (block `shp`; its sun picture `u_lit` is `u_sunDeep` here, a gate's number having that name; a local `painted` is `coated`), drawn as five: `ship` (solid), `shipGlass` and `shipGlow` (over what is there, last: after the sky, in the `through` pass; the glass seen from outside alone), `shipSun` into its own picture of the sun's depth (kept as today's keeps it, 0 to 1), `shipShade` into the sun's near map. Each of today's draw calls is a block of its own and a group of its own, its view `see × parked` by today's view matrix from the chart. The desk gives it its body each frame (`jumpered.rs`: parked at its foot, raised by `STANDS`, its pods as its body has them; its ramp, door and lamps from `Boarding::look`: the ramp starts up and only the use key or the ramp key moves it). In space nothing but itself stands between it and its sun, and only its own sun picture is asked (`Shipped.alone`): the near map's grain speckled its rim there (2026-12-25).

**Its windshield** is a pane 6 cm thick (the owner, 2026-12-29: "the jumper's windshield lacks thickness"): its outer face, that is drawn and that what the weather leaves lies on, two centimetres under its frame's (`windshield::OUTER`); its inner one, the HUD's plane, at `PANE`. From inside, its edge is seen in the glass all round (`windshield::edge`, `mat::PANE_EDGE`, `glass_edge.wgsl`): dark green, the day in it by the outer face, its two arrises thin lines of the sky, then a dark seal; from far off the plate's own.

**Its paint in the light** (`jumper_lit.wgsl`): the hull's `paint_ship`, the rooms' `within_ship`, both by how open the place is, [its nooks](the-nooks.md); none of that shade is in the model's own colours any more, but in the cuts too shallow for it (`side::cut_in`). **What is mirrored in it** (`sky_ship`, [mirrored.wgsl](the-sea-seen.md)): the sky the way its glass and its paint give it back, the trees of the wood it stands in round it, the lit ground under the skyline; out of the air, nothing but the ground. Before 2026-12-25, one colour for all the sky. **From today's draw list to the card**: `desk/src/shipped.rs` (`Shipped::beat`'s sink) turns each `Step::Draw(pass, part, table)` into a program and a target: `Pass::Sun` → `shipSun` into its own sun picture (sent by `ship_sent(Onto::Sun)` at the end of the beat), `Pass::Cast` → `shipShade` into the sun's near map (sent by `Scene::casts` in `draw/src/gate.rs`, after the trees' map), `Pass::Solid` → `ship`, `Pass::Glass` → `shipGlass`, `Pass::Glow` → `shipGlow` into the view; `Scene::ship_drawn` gives each draw a block of its own; the view's are laid by `Ship::draw`, called from `draw/src/frame.rs` in the things pass and the through pass, in the order of their rows of `draw/src/list.rs`. The card's state (blend, depth written) is set by program name in `draw/src/programs.rs`, not from `Pass::state`, which is today's record only; no face is culled but the glass's back, as today's (the card's front: its triangles turn the other way round here, the chart a mirror of today's world). `Pass` is in `forms/src/jumper/told/said.rs`. **A new kind of draw** (a `Pass`, not a frame pass of [a pass](../recipes/a-pass.md)): the enum and its `state` in `said.rs`, where `told.rs` tells it (and its order key in `prepare` if it goes into the sun picture), its arm in `shipped.rs`, a row in `draw/shaders/programs.txt`, its name in the things' row of `list.rs` if it draws into the view (the through row if it is seen through), its arm in `frame.rs`, its corners in `laid.rs`, and its blend, depth or shadow settings in `programs.rs`. Today's makers ported one by one, each mesh compared raw, as corners once and as the triangles the card is given. Its sines and cosines are V8's own (`trig`): the workspace's (musl's) differ by a last place in one of a hundred angles, which changed the corners a mesh keeps. Kept from its planet's middle (out of the air) it is given the light of space and the sun's way there in place of the land's (`desk/src/jumpered.rs` `in_space`; ticket 97). **Made off the frame** (2026-12-28): a level's model, meshes and glyphs are worked out by a job, then put on the card by the thread that lays what is painted (`desk/src/laying.rs` `beside`; `Coming` in `shipped.rs`); a frame only takes the handles. The nearest level there is drawn meanwhile. A whole Tel'tak given to the card in one frame had been a quarter of a second; ships of one craft share what is there (`Shipped::shares`). **A second ship** ([the Tel'tak](the-teltak.md) by the gate): the scene keeps two (`ship`, `stands`), all that is asked of `ship_*` being of the one in turn (`Scene::ship_in_turn`); each has its meshes, its blocks and its own picture from the sun.

**What it bears of the places it stood in**, sand, moss, rime and snow: [the gate's paint](the-gate-drawn.md), each ship its own.

## What is modular

Another shape: a `Shape` in the place of `SHAPE`.

## What must hold

- Drawn parked by the gate, and seen from outside it 22 m off once sat in and the view key pressed: `the_jumper_is_drawn_by_the_gate` (it fails since the gates were turned, the eye held nearer: ticket 198).
- On hillsides of 5 and 15 degrees walked up into, along to its cockpit and out again, his feet on its floor; at 100 m/s, turning and rolling, got up in, walked in to its back and sat in again; banked and pitched 45 degrees, he sits in it as when it is level: `he_walks_in_it_on_a_slope_and_as_it_flies`. Walked to, its ramp lowered by the use key, walked up and along, its pilot's seat sat down in by the use key, flown, stood up from: `he_walks_aboard_and_sits_down`. Walked to, up its ramp and aboard, sat on a bench (its power asked for in vain), stood up from and walked out, twice, the second time asking for no memory of ours a beat: `a_beat_at_the_jumper_asks_for_no_memory` (`desk/tests/memory.rs`).
- On their way out no part of a pod or of a weapon bay goes through the hull or another part, but what is held together (`forms/tests/jumper_ways.rs`): `a_pod_goes_out_through_nothing`, `a_weapon_bay_s_panel_goes_out_through_nothing`; a pod's arm goes level, its pinions roll without slipping, its engine's halves end level, its bay is open aft, and closed there but for a seam with the pod in: `its_arm_goes_level_one_length_out_of_another`, `its_pinions_roll_on_their_racks`, `its_engine_s_two_halves_make_one_nozzle`, `its_pods_bays_are_open_at_the_hull_s_rear`, `its_pods_shut_close_their_bays_at_the_rear`; at most 100,000, 70,000, 40,000 and 14,000 triangles by level: `what_it_costs_to_draw`.
- From its pilot's seat, flying in clear weather, the land and the sky through its windshield as without its glass, within 2 of 255; what its glass bears of the places it stood in is seen from there, a thin veil over all of it and more at its rim, the middle within 26; from outside, hovering, its glass seen: `through_the_windshield_the_land_is_as_outside` (`desk/tests/by_the_gate/windshield.rs`).

## Why so

To the bit, as the owner asked of the jumper (2026-12-20), but its sides, ours since 2026-12-22, as the owner asked ("rework the Jumper's pods with the new references", "focus mostly on the pods arms and the weapon bay"): the pods' arms, engines, bays and panels' inner sides, the way they go out, the weapon bays. What they are and why is in [the pods](../../../docs/jumper-plan/06-pods.md) and [the weapon bays](../../../docs/jumper-plan/07-weapons.md). How far a pod goes out is one number, `REACH` in `forms/src/jumper/pods/places.rs`. The tests against today's leave out the meshes `outside`, `aft`'s rear wall, what is by the arms' wells in `aft` and `fore`, the pods, the weapons and the nozzles' glows; what is worked out from the whole ship's size is held within a few millimetres, and what one walks on within its rooms.

## Cost

99,000 triangles close up (84,000 before its sides were ours), 67,800, 37,600 and 13,100 further off: some 10 million numbers over its four levels, made once a level, by a thread of the jobs as its size on the screen first asks for it (made in the frame, a level took 80 to 280 ms of it, the owner's flight up, 2026-12-21), drawn meanwhile at the nearest level made, not yet where none is; at once only where all is waited for (shots, the settled world); a sun picture of 2048 by 2048 made again only when it moves or opens.

## State

Written on 2026-12-20 (phase 6, step g), ported by a helper and two of its own, their tests run here: all to the bit, the worst 0 (31.8 million numbers of its model and solid, 738,782 told in 5,262 draws over 64 frames). Today's four nozzle glows and the headlight's glow draw nothing (their triangles are left out as having all corners at one place): ported so. The nozzles' are drawn since 2026-12-30 (`desk/src/shipped.rs` `meshes`), orange right beside each strip, then blue, gone some 15 cm off it (the owner's words, on a still of the show, SGA 1x01 at 1:21:50); the headlight's still is not. Drawn since: seen parked by the gate of world 3000 from 11 m behind it, its rear door open onto its cabin. As today's, one walks to it, lowers its ramp and opens or shuts its door by the use key on them, walks up into it on its floors (`boarding.rs`, `aboarding.rs`: its ramp and door on their way, its lamps as who is near asks), and sits down in its pilot's seat by the use key on it, set down over 0.6 s, then flies it; left, one stands up where one sat. Sitting starts in `Flown::board` (`aboarding.rs`) when the use key is on any of its ten places, as today's; it is flown only from the cockpit's front two, the pilot's and the co-pilot's (`sim::seated::flies_from`, today's `PILOTS`; `Flown::pilots`): from the others its power, mode, lights and ramp keys do nothing, one's head turns in free view always, its look key not needed (since 2026-12-22, the owner: "should let you free look at all time and by default (not having to hold Lalt for it)"; `desk::controls`, `a_seat_it_is_not_flown_from_looks_round_freely`: eased ahead from how one sat till the mouse first moves, then left where it is turned), one's eyes are the seat's own (`Piloting::eye_from`) and the view key goes outside it as from the pilot's (today's other views there are not played); it is done once `t`, `dt / SIT` a beat, reaches 1, the person's pose blended by `Personed::sat`; once it is, the view from the seat is from his posed eyes, kept in its frame (`Sitting::eye`, today's `sitting.eye`), the seat's own figure (`piloting.rs` `EYES`, today's posed eyes) only until then: it was the hips' height in its frame raised by `STANDS` and 0.62 m, put over its foot, some 0.5 m under his eyes (0.83 m over its floor in place of 1.33; the owner's play-through, 2026-12-21: "Sitting on pilot seat puts your view way too low"; held by `he_walks_aboard_and_sits_down` and `the_jumper_is_sat_in_flown_and_left`); the leave key stands one up. The use key's ray starts at his eyes, not at the camera, along the view's turn; what it meets nearest within 2 m of his eyes is used, what moves of it (ramp, door) hiding what is behind (`sim::aboard::used`). Sat in, the view key goes from one's eyes to outside it and back, as today's ([the view from outside](the-outside-view.md): round a point 2.4 m over it, chasing it as it turns, back behind it by itself as it goes ahead, one's head in free view turning the view round it). The windshield's signs' picture is filled here as a browser's canvas fills it (even-odd, its edges by four rows of samples a pixel): not compared with today's canvas. Since 2026-12-22 its lamps are drawn dimmed by the light outside, as today's glTrial.ts `dimmed` (`sim::aboard::lamps::lamps_dimmed`, the light outside by `outside_lux` from the frame before: full by day, 3 hundredths at night; its cockpit's darker yet once it is off the ground, hovering or in flight, for the land by night to be seen from the seat: the owner, 2026-12-28, "Dim them"; every ship's, `Boarding::beats`), and the eye is metered by its cabin as much as it sees of it, its lamps as they are about to be (`Flown::cabin_seen`, given to the moment's `Light::room`, today's `sky.room`): neither was ported, and at night its cabin was drawn white (the owner, 2026-12-22, "jumper light is overly bright"; `its_cabin_at_night_is_seen_not_white`, `its_lamps_are_dimmed_by_the_dark_outside`). It has no dimmers yet, and it is flown or not as its flight mode says, not eased in as today's `flownOn`. Not yet: compared with today's picture; its faces culled (all are drawn). What one walks on in it, made from its finest model (some 0.6 s), is made by a thread of the jobs as its world is (`boarding::Readied`, waited for where all of a world is) and kept through a respawn: until it is made, one does not board it (it was made in the frame the first time one came near, and again after each respawn, the owner, 2026-12-21). What one walks on near it is filled each beat into the room it already has (`Boarding::ground`), its solids made anew only as its ramp or door moves; its hinge, which its floor's height comes from, worked out without making a surface (`ramp::hinge`: one was made some 9,000 times a beat aboard); once set down in a seat, one is posed again only as the seat moves. The person's body asks for no memory either, walking, standing, sitting down or stood up again: each beat refills what the last one had ([the person](the-person.md)). Its drawing asks for none each frame either (`a_beat_of_a_whole_world_asks_for_no_memory`): its uniforms' lists are refilled in `Room` (`told.rs`), its door's corners on the ramp worked out once, its picture from the sun's view kept while that picture is (`sun_view` makes a surface), its block's name told to the scene only when its first slot is new (`draw/src/ship.rs`). Left: the jumper's draws' groups are made the first time each is drawn. Its desk tests are in `desk/tests/person.rs` (`the_jumper_is_drawn_by_the_gate`, `he_walks_aboard_and_sits_down`). The windshield from within (2026-12-22, the owner: "The view of outside should be identical to external view, the hud is just drawn on top of the glass"): its glass was drawn on both sides, seen from within as a mirror whole (`max(dot(n, v), 0)` none), the sky and the ground in it over the land, the trees, far trees and sky drawn after it over it; now its back culled as today's, it and its glows drawn after the sky: through it, flying at 709 m, the land 134.9, 156.5, 166.4 against 134.8, 156.4, 166.4 without it (before: 104.7, 137.5, 112.4).
