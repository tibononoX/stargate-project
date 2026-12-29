# The person, 7: the steps

Part of [the person made anew](../30-the-person.md). In building order; each is finished, checked, merged and worth playing alone. Paths from `rust/`. **Agreed by the owner on 2026-12-28, begun the same day on their word.** Hours are of work for one session; costs are goals ([part 6](06-the-parts.md)) until PE0 has measured.

| | Step, and what the player gets | For | Hours | Waits on |
|---|---|---|---|---|
| PE0 | **Measured; the woman chosen.** One picks the man or the woman. **Done**, 2026-12-28 | Play | 4 to 6 | Nothing |
| PF | **The frame.** The parts of [part 6](06-the-parts.md) set up, each with what the game has today moved into it; nothing changes to the eye | Play | 10 to 15 | PE0 |
| PE1 | **The new body.** A man and a woman with hands and faces, walking as today, in plain tones, a plain shirt and shorts: for the owner to judge by its shape and how it moves | Play | 16 to 24 | PF (its download is made) |
| PE2 | **Dressed in parts.** Today's uniform on any build, as plain as it is | Play | 14 to 22 | PE1 liked |
| PE3 | **His body through his eyes.** One sees one's hands, chest and boots; one sidesteps and steps back | Play | 12 to 18 | PE1; better with PE2 |
| PE5 | **The moves that lack.** Up and over, a turn back, crouching and jumping as people do, sitting down anywhere | Play | 18 to 27 | PF; the recordings' download |
| PE4 | **One way of using things.** A thin line round the thing looked at | Play | 8 to 12 | PF; PE1 (fingers) |
| PE7 | **The kit.** A bar of things; binoculars, a camera, the way back to the gate; the flashlight in hand | Play | 12 to 19 | PF, PE4; the scanner looked into first |
| PE6 | **A body that feels.** He looks where one looks, gives as he lands, catches himself, leans into the wind, hunches in the cold | Play | 10 to 15 | PF; PE3 for the look |
| PE10 | **Shown**, all of the play, for the owner's yes | Play | 4 to 6 | Those above |
| PL | **His looks.** Skin, eyes, a blink, light through the skin; the uniform's cloth woven, seamed and worn | Looks | 12 to 20 | PE10 |
| PC1 | **The first creator** ([part 9](09-a-creator.md)). One's own face, skin, hair, build | Looks | 10 to 16 | PE10; better with PL |
| PE8 | **What surrounds him.** Falls, cold, no air; cold gear and a suit; dying and coming back. **Moved**, 2026-12-28, to a plan of its own, later: harm and survival | | 12 to 20 | |
| PE9 | **Limp, and up again.** Knocked down, he falls as a body does and gets up. **Moved** with PE8 | | 20 to 30 | |

**Play first, looks last** (the owner, 2026-12-28: "cosmetic stuff should be part of the later end/polish steps (...) Visuals can always be improved later so we'll basically focus on basic gameplay here"). In the steps of play nothing is done for looks alone: plain tones, plain shapes, small forms for the things carried. What would shut the door to a look later is still done in them: the points of the body, the lids' bones, the maker that runs in the game.

108 to 164 hours of play, 22 to 36 of looks: 130 to 200, PE8 and PE9 left out. With the creator grown ([part 9](09-a-creator.md): PC2, the face by its parts, 12 to 20; PC3, one's way of walking and persons kept, 8 to 12): 150 to 232. **Named, not planned**: ladders (with [caves](../27-caves.md)); a lope in low pull ([part 3](03-moving.md)); the pack's weight in his walk; swimming (put off by the owner); the MALP.

## Each step

**PE0. Measured; the woman chosen.** Done on 2026-12-28: "You play", a man or a woman, on the options' Game page (`desk/src/personed.rs` `HIM`, `HER`); tried in an open copy (she walks, runs, sits in the jumper, is changed for him there and back, dials). What he costs: [part 6](06-the-parts.md), measured by `desk/tests/person/cost.rs`. His six pictures: `F:/devWeb/stargate-build/person/pe0/` (`editor/`, and `game/his-eyes-down.png`); the Model Viewer has three views more of him for them. **What PF needs to know**: a walker's steps are kept in the average man's metres (`Foot::on`), so what is told outside is times `Model::size`.
- A setting, "Your person" (`ui/src/settings.rs` `Game`; `desk/src/personed.rs` `MODEL`, `MOTION`, `holds::WOMAN`): her files read in place of his. Her eyes are lower than `walking.rs` `EYES` 1.68 m, which is the man's.
- A timing turn, alone: a frame with him and without, from behind and through his eyes; then 8 and 24 of him standing and walking (drawn by a loop for the measure only). The card's and the processor's shares go in the person's page and in [part 6](06-the-parts.md).
- Six pictures of him kept (front, side, back, hands, face, from his eyes looking down), to set the new body against.
- Checked by: `desk/tests/person.rs` with her; she walks, sits in the jumper, uses the DHD.

**PF. The frame.** Done on 2026-12-28, in fewer hours than told: the four lists below, how one adds to each in [the person's page](../../../rust/docs/systems/the-person.md), "What is modular". Two things found: `holds.rs` keeps his manner and is no part of what lies over the walk (`body/holds.rs` is, which calls it); the gathering of what there is to use is `desk/src/using.rs`. A press now does one thing: a ship's part and the DHD both at hand, the nearer looked at alone answers. **What PE1 needs to know**: nothing of the lists changes with another body, but `over/gestures.rs` reaches for places on him (his belt, vest, holster, cap, neck) told for today's. As planned: `sim/src/foot/acts/` (new: the list of acts, today's jump its first), `sim/src/person/over/` (new: today's `holds.rs`, `gestures.rs`, `springs.rs` put in one order), `sim/src/used.rs` (new: the list; the jumper's parts, the DHD and the Tel'tak's doors put their entries in it), `sim/src/kit.rs` (new: the table, the flashlight its only line). Its hours are taken from PE4 to PE7, which each begin with their part ready.
- Every part has something of today's in it as it is merged: no empty list for a need nobody has.
- Checked by: nothing changed for the player: their tests as they are, each thing used by the same key with the same hint, in an open copy; the person's page says how one adds to each.

**PE1. The new body.** **Done; the ones played since 2026-12-28.** Seen first in a plain shirt, the owner had them "behind a switch off by default for now, as they look absolutely awful lol", then "Mend the new body"; seen mended: "Yes, use them". The switch is gone, and the two figures of before with it, but for their uniform. What was made differs from what is told below: one file, `body.pack`, cut by `rust/tools/body.mjs`, and no `man.pack` nor `woman.pack`, since the maker makes either in some 0.05 s as they are asked for; shoes too, for bare feet would hang over the ground (his steps keep his ankles 9.5 cm up).
- **How they were mended.** He wears **today's uniform** (`forms/src/person/made/worn.rs`): the parts of today's man and woman (all but their heads and hands) taken from their joints to his, the cap fitted to his skull; of the new body only the head and the hands are drawn, in fingerless gloves. The light falls softly on living skin, and the eyes have a pupil, a ring and a glint (`skin_person`, `eye_person`, in `draw/shaders/made/flora.wgsl`; the uniform's light is as it was); how red, how bearded and how shut in each point is comes in the pack; brows, lips and lashes are let into the skin; the mouth's corners are up 3 mm. His hands now find the belt, vest and cap they reach for. The Model Viewer has the woman too. This brought PE2's uniform and a little of PL's skin forward; PE2 keeps the rest: garments bound to any build, sets, cold gear.
- **What he costs**, timed alone beside the figures of before (2026-12-28): 0.08 ms of the card seen from near and 0.04 from the middle distance, some 10 % more than they took; nothing through his own eyes; the processor 0.03 ms a beat running, as before but for some 0.002; read in 0.07 s, against 0.03.
- **What the next steps need to know**: his hips, knees, ankles and toes are where the uniform's figure has them, at his size (`stepping`, `made/worn.rs`): on MakeHuman's own, a shorter thigh over a longer shin, he took a fifth more steps up a slope, the walks being recorded for the other; bare legs shown one day (PE2) must be bound to these; his head and his hands are parts of their own (`head`, `eyes`, `hands` in `Model::parts`), which PE3 can leave out or draw through his eyes; his fingers follow the hand's three by `Extra::Bends`; what closes them round a thing held is still to be made (PE7). `/legal` credits MakeHuman.

As planned: `forms/src/person/made/` (new): readers of MakeHuman's body, shapes, joints and weights; `Looks` to `Model`. `tools/`: a command that writes `man.pack` and `woman.pack` in the Rust game's own folder of assets. `forms/src/person/skeleton.rs`: fingers, jaw, eyes, the upper lids. `draw/shaders/person.wgsl`: skin, lips, brows, eyes in plain tones, as today's.
- Begins by reading the files' layouts in MakeHuman's repository. They are downloaded, some 28 MB, on the owner's yes of 2026-12-28 ([part 8](08-choices-and-sources.md) says where and which).
- **A plain shirt and shorts of ours**, the first garment bound to the body, a small piece of this step: he is never drawn without them, here, in the Model Viewer, or later. Adults only, held by a test from this step on ([part 6](06-the-parts.md), "What must hold").
- The maker is the game's own code, called at run time as well as by the tool: numbers in, a mesh out, for the creator to come.
- Checked by: tests that hold the reader (the body's points counted, a shape applied, a joint in the middle of its cube); `his_bones_hold_however_far_out` and `person_moves` as they are; in an open copy and in the Model Viewer: he and she walk, run, sit, from near and far, in daylight and by the flashlight.
- **Ends with the owner looking**, at its shape and how it moves: its looks are PL's. If it is refused: Quaternius' bodies ([part 2](02-the-model.md)), read by the same door, or ours kept.
- Risks: a face nearly right; the layouts harder than said (then Blender, once, to write the same files); the card's 72 joints, of which he takes 70 ([part 2](02-the-model.md)).

**PE2. Dressed in parts.** `forms/src/person/worn/` (new): a garment bound to the body by three points, the skin it hides, sets. Our uniform, vest, pack, cap and boots made again as garments (the sculpting code brought from `web/src/tuner/people/` into the Rust tool, or its meshes read once and bound).
- Checked by: tests (no point of a garment under the skin on the slimmest and the broadest body; a set's skin left out); the uniform, its colours as today's, on five builds, walking and sitting, no skin through it; his look set beside PE0's pictures. (His knees with it: the uniform's trousers have no points round a knee, so that as he sits its front is a few long triangles with a jagged fold beside them. One sees it since PE3, looking down in the Tel'tak's pilot's seat; the jumper's dashboard hides it.)
- Cost: triangles as today.

**PE3. His body through his eyes.** Done on 2026-12-29 (the owner: "Yes, start it"). `sim/src/person/told.rs` `shown` (his head's parts left out, not all of him); `sim/src/bob.rs` (the eye at his eyes' bone, steadied); `sim/src/foot.rs` `faced`, `sped` (through his eyes he faces the view; aside at three quarters, back at half); `sim/src/person/motion.rs` (recordings tagged ahead, aside, back).
- Sidesteps by formula from the walks until 100STYLE's are in (with PE5's download).
- Checked by: looking down, running, jumping, crouching, sitting in the jumper, at the DHD: nothing of him cuts the view; `he_is_seen_from_behind` as it is; the view no less steady than today (the same six places walked before and after).
- Cost: none more from behind; through his eyes, his body where nothing was: the goal's 0.3 ms. **Measured**, alone, at 2560x1440 by world 3000's gate: looking ahead 0.03 ms of a frame of 12.4; looking down 0.31 ms to draw him, but the ground he covers is lit no more, 0.94 less: the frame 0.66 ms shorter.
- **Found on the way, and mended**: in any ship but the first of the scene's he was lit through its walls, shaded by the first one's picture from the sun (`Scene::ship_lights_him`); in the Tel'tak its lamps never fell on him, since the ships became many (`fallsTeltak_`, `u_there` 3).
- **What the next steps need to know**: which of his parts his own eyes do not see is `HEADS` (`desk/src/personed.rs`): a thing worn on the head (PE7) goes in it. The view on foot is `desk/src/walking/eyes.rs` `through_him`, from a seat `desk/src/piloting.rs` `eye_from`; how far he bends his neck, `sim::bob::bent`, one for both. Aside and back are the walks turned (`sim/src/person/recorded/turned.rs`, `motion.rs` `nearest_loop`): PE5's own recordings of them take its place there. What his hands hold (PE7) is seen by its owner: `nothing_of_him_cuts_the_view` is what holds it.

**PE4. One way of using things.** Begun on 2026-12-29 (the owner: "Using things (PE4)"). How it is built:
- **One look for the ships** (`sim/src/used.rs` `looked`): the jumper's and the Tel'tak's own, two copies of one another, become one; each gives its boxes and what is in the way. The DHD keeps its dial's own shape (`part_on`: which of 39 keys), and is put in the same list.
- **A thin line goes round the thing**, only while F would do something to it. It lit at first; the owner, 2026-12-29: "The new "use" overlay is nice, but it needs to be more discreet, just an outline, and toggleable in the interface settings". One pass over the view by its depth (`draw/src/outlined.rs`, `pass/outlined.wgsl`), told what the thing stands in: a box of the ship's own frame, the jumper's ramp by its own outline, turned with it, a door by its way through, the Tel'tak's hatch by its face, a pilot's seat by its side, a key's part of its ring, the dome. No thing's own drawing knows of it, so another thing used later has only to give its box. Options, Interface, "Outline what you can use", On at first.
- **The corner says it for the DHD too** (its hints were never ported): press the symbol, press the red button, open the address book, use the DHD, or hold for the mouse.
- **No hand goes out.** It was built (an arm put out to the thing, a finger, then, asked for, the flat of his hand on the DHD), then the owner, 2026-12-29: "And remove the hands animation to reach out to things completely". All of it is out, his head's turn to the thing from behind with it; what a press does happens at once, as before. Not to be brought back in another step unasked.
- **Asked for with it** (the owner, 2026-12-29: "Also add an option in the game settings to turn off the body in 1st person, off by default"): Options, Game, "Hide your body in first person", Off at first, so that he is seen (`ui::settings::Game::bodiless`). On, his shadow alone is drawn through his own eyes.
- **The view goes down into a seat with him** (the owner, 2026-12-29: "When getting in a seat, camera should follow the body that moves in it instead of instantly teleporting AFTER the body moved"): it stayed where he had stood for the 0.6 s he takes, then was the seat's at once. `desk/src/aboarding.rs` `sits_down`: from where one looked to the seat's own view, by his head all the way, turning as he turns. Up again he is still stood by it at once, body and view: a move of getting up is PE5's.

As planned: The list is PF's. `desk/src/boarding.rs` `looked_at`, `says`, `used`; `sim/src/dhd_use.rs`; the Tel'tak's doors: each loses its own looking. `desk/src/hinted.rs` reads the list. (His reach and the light, planned here, are not kept.)
- Checked by: every thing used today still is, by the same key, with the same hint (their tests as they are); the line round a thing only while F would act.
- With others: 4 bytes a use.

**PE5. The moves that lack.** `sim/src/foot/acts/` (PF): up and over, sitting down. The tool's list of recordings: Male 2's turns, 100STYLE's crouch, sidesteps and steps back, Carnegie Mellon's jumps and sitting. `sim/src/person/motion.rs`: a search among one tag.
- Checked by: a course in an open copy (blocks of 0.6, 1.15, 1.75 and 2.3 m, a rail, a beam, as the web game's test planet had [D]); `person_moves`; no foot sliding more than today (measured by the test that holds his feet).
- **In the same change**: 100STYLE's licence asks that its maker be named: Ian Mason, with the others on the site's /legal (`web/src/pages/LegalPage.tsx`) and in the game's own credits.
- With others: 4 bytes an act. Risks: more moments to search (the tags); a jump of 1.1 m beside a true climb: set again here, with the owner.

**PE6. A body that feels.** `sim/src/person/over/` (PF): look, cold, wind, landing, the trunk and arms on springs (`springs.rs`'s way), the step that catches him (`feet.rs`). The "weight" slider.
- Checked by: standing in a gale, in frost, landing from 0.5, 1 and 2 m, stopping short at an edge; at "weight" 0 he is as today.
- Cost: springs for those in view only.

**PE7. The kit.** Before it, what the camera is to be is looked into (the owner, 2026-12-28): a camera, one that scans plants and the like, or a scanner; how one aims, what it tells, what is kept of what was found ([Scanning what lives](../../backlog/03-the-3d-game.md); since 2026-12-29 each plant and tree is to be scanned by itself, and [the catalogue](../31-the-maps/11-the-catalogue.md) lists them). `sim/src/kit.rs` (PF); `forms/` three small things, plain; `ui/src/` the bar; `desk/src/saved` what he has. Binoculars (the view narrowed, steadied), the camera (a picture written, nothing of the interface on it), the forearm's device (choice 4), the flashlight taken in hand.
- Checked by: each taken, used, put away, by keys and by a controller; kept after the game is closed; the bar gone after 2 s.

**PE8. What surrounds him.** Not in this plan any more; kept for the one to come. `sim/src/person/state.rs` (new); the sets of clothes by the world; dying and standing again (`desk/src/walking.rs` `anew` is the door [C]). "No harm" in the settings.
- Checked by: a fall on the Earth and on a small moon; a frozen world in uniform and in cold gear; an airless one with and without the suit; with "no harm", nothing.

**PE9. Limp, and up again.** The same. `sim/src/person/limp.rs` (new): rods and joints with their limits, on the ground as it is; recorded ways up.
- Checked by: falls on flat ground, a slope, steps, into water; he never ends in the ground or folded; up again within 3 s.

**PE10. Shown.** PE0's pictures before and after; the costs beside the goals; a film: chosen, walked, a thing used, climbed, the kit.

**PL. His looks.** `draw/shaders/person.wgsl`; the numbers at the body's points, written by the maker (`forms/src/person/made/`).
- **His skin and eyes** ([part 2](02-the-model.md#his-skin-his-eyes-his-cloth)): the numbers at each point of the body, colour, relief from near, shine, eyes, a blink. **Shown side by side** with the plain ones: near, at 3 m and at 10, by day, at dusk, by the flashlight, on a pale and a dark skin.
- **Light through his skin**, a small thing shown with and without: a soft warm edge where light turns to shade, and light through his ears and fingers; in his own shader (`draw/shaders/person.wgsl`), no pass of its own. Judged by the owner with the rest.
- **The uniform's cloth**: its weave, seams, worn edges; mud, dust and snow by the ground's plan.
- Checked by: a frame with and without, timed beside PE0's figure; no marbling, no contour lines; gone by 15 m with no change seen.

**PC1 to PC3. The creator**: [part 9](09-a-creator.md).
