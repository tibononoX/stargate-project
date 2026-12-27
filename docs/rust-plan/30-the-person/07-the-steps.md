# The person, 7: the steps

Part of [the person made anew](../30-the-person.md). In building order; each is finished, checked, merged and worth playing alone. Paths from `rust/`. **Agreed by the owner on 2026-12-28, and only registered: nothing starts before they say so.** Hours are of work for one session; costs are goals ([part 6](06-the-parts.md)) until PE0 has measured.

| | Step, and what the player gets | Hours | Waits on |
|---|---|---|---|
| PE0 | **Measured; the woman chosen.** One picks the man or the woman | 4 to 6 | Nothing |
| PE1 | **The new body.** A man and a woman with hands and faces, walking as today, in a plain shirt and shorts of ours, not yet in the uniform; their skin and eyes made by our code, shown beside the plain ones: for the owner to judge | 24 to 38 | Its download, when the owner says to begin |
| PE2 | **Dressed in parts.** Our uniform on any build, a man's and a woman's first, its cloth woven, seamed and worn | 18 to 28 | PE1 liked |
| PC1 | **The first creator** ([part 9](09-a-creator.md)). One's own face, skin, hair, build | 10 to 16 | PE2 |
| PE3 | **His body through his eyes.** One sees one's hands, chest and boots; one sidesteps and steps back | 12 to 18 | PE1; better with PE2 |
| PE4 | **One way of using things.** The thing looked at lights; his hand goes to it | 12 to 18 | PE1 (fingers) |
| PE5 | **The moves that lack.** Up and over, a turn back, crouching and jumping as people do, sitting down anywhere | 20 to 30 | Nothing; the recordings' download |
| PE6 | **A body that feels.** He looks where one looks, leans into the wind, hunches in the cold, gives as he lands, catches himself | 12 to 18 | PE3 for the look |
| PE7 | **The kit.** A bar of things; binoculars, a camera, the way back to the gate; the flashlight in hand | 14 to 22 | PE4; the scanner looked into first |
| PE8 | **What surrounds him.** Falls, cold, no air; cold gear and a suit; dying and coming back. **Moved**, 2026-12-28, to a plan of its own, later: harm and survival | 12 to 20 | |
| PE9 | **Limp, and up again.** Knocked down, he falls as a body does and gets up. **Moved** with PE8 | 20 to 30 | |
| PE10 | **Shown**, for the owner's yes | 4 to 6 | The others |

130 to 200 hours, PE8 and PE9 left out. With the creator grown ([part 9](09-a-creator.md): PC2, the face by its parts, 12 to 20; PC3, one's way of walking and persons kept, 8 to 12): 150 to 232. **Named, not planned**: ladders (with [caves](../27-caves.md)); a lope in low pull ([part 3](03-moving.md)); the pack's weight in his walk; swimming (put off by the owner); the MALP.

## Each step

**PE0. Measured; the woman chosen.**
- A setting, "Your person" (`ui/src/settings.rs` `Game`; `desk/src/personed.rs` `MODEL`, `MOTION`, `holds::WOMAN`): her files read in place of his. Her eyes are lower than `walking.rs` `EYES` 1.68 m, which is the man's.
- A timing turn, alone: a frame with him and without, from behind and through his eyes; then 8 and 24 of him standing and walking (drawn by a loop for the measure only). The card's and the processor's shares go in the person's page and in [part 6](06-the-parts.md).
- Six pictures of him kept (front, side, back, hands, face, from his eyes looking down), to set the new body against.
- Checked by: `desk/tests/person.rs` with her; she walks, sits in the jumper, uses the DHD.

**PE1. The new body.** `forms/src/person/made/` (new): readers of MakeHuman's body, shapes, joints and weights; `Looks` to `Model`. `tools/`: a command that writes `man.pack` and `woman.pack` in the Rust game's own folder of assets. `forms/src/person/skeleton.rs`: fingers, jaw, eyes. `draw/shaders/person.wgsl`: skin, lips, brows, eyes.
- Begins by reading the files' layouts in MakeHuman's repository. Its download is some 45 MB ([part 8](08-choices-and-sources.md)), on the owner's yes.
- **A plain shirt and shorts of ours**, the first garment bound to the body, a small piece of this step: he is never drawn without them, here, in the Model Viewer, or later. Adults only, held by a test from this step on ([part 6](06-the-parts.md), "What must hold").
- **Light through his skin**, a small thing shown with and without: a soft warm edge where light turns to shade, and light through his ears and fingers; in his own shader (`draw/shaders/person.wgsl`), no pass of its own. Judged by the owner with the rest.
- **His skin and eyes** ([part 2](02-the-model.md#his-skin-his-eyes-his-cloth)): the numbers at each point of the body, colour, relief from near, shine, eyes, a blink. Begun once the plain body walks, so that both are there to be **shown side by side**: near, at 3 m and at 10, by day, at dusk, by the flashlight, on a pale and a dark skin.
- The maker is the game's own code, called at run time as well as by the tool: numbers in, a mesh out, for the creator to come.
- Checked by: tests that hold the reader (the body's points counted, a shape applied, a joint in the middle of its cube); `his_bones_hold_however_far_out` and `person_moves` as they are; in an open copy and in the Model Viewer: he and she walk, run, sit, from near and far, in daylight and by the flashlight.
- **Ends with the owner looking.** If the look is refused: Quaternius' bodies ([part 2](02-the-model.md)), read by the same door, or ours kept.
- Risks: a face nearly right; the layouts harder than said (then Blender, once, to write the same files); the card's 72 joints, of which he takes 70 ([part 2](02-the-model.md)).

**PE2. Dressed in parts.** `forms/src/person/worn/` (new): a garment bound to the body by three points, the skin it hides, sets. Our uniform, vest, pack, cap and boots made again as garments (the sculpting code brought from `web/src/tuner/people/` into the Rust tool, or its meshes read once and bound).
- Checked by: tests (no point of a garment under the skin on the slimmest and the broadest body; a set's skin left out); the uniform on five builds, walking and sitting, no skin through it; his look set beside PE0's pictures.
- Cost: triangles as today.

**PC1 to PC3. The creator**: [part 9](09-a-creator.md).

**PE3. His body through his eyes.** `sim/src/person/told.rs` `shown` (his head's parts left out, not all of him); `sim/src/bob.rs` (the eye at his eyes' bone, steadied); `sim/src/foot.rs` `faced`, `sped` (through his eyes he faces the view; aside at three quarters, back at half); `sim/src/person/motion.rs` (recordings tagged ahead, aside, back).
- Sidesteps by formula from the walks until 100STYLE's are in (with PE5's download).
- Checked by: looking down, running, jumping, crouching, sitting in the jumper, at the DHD: nothing of him cuts the view; `he_is_seen_from_behind` as it is; the view no less steady than today (the same six places walked before and after).
- Cost: none more from behind; through his eyes, his body where nothing was: the goal's 0.3 ms.

**PE4. One way of using things.** `sim/src/used.rs` (new). `desk/src/boarding.rs` `looked_at`, `says`, `used`; `sim/src/dhd_use.rs`; the Tel'tak's doors: each puts its entries in the list and loses its own looking. `desk/src/hinted.rs` reads the list. `sim/src/person/over/` reach and fingers; the edge's light in the things' shader.
- Checked by: every thing used today still is, by the same key, with the same hint (their tests as they are); his finger on the DHD's key pressed, his hand on the seat's back; the light on a thing only while F would act.
- With others: 4 bytes a use.

**PE5. The moves that lack.** `sim/src/foot/acts/` (new): up and over. The tool's list of recordings: Male 2's turns, 100STYLE's crouch, sidesteps and steps back, Carnegie Mellon's jumps and sitting. `sim/src/person/motion.rs`: a search among one tag.
- Checked by: a course in an open copy (blocks of 0.6, 1.15, 1.75 and 2.3 m, a rail, a beam, as the web game's test planet had [D]); `person_moves`; no foot sliding more than today (measured by the test that holds his feet).
- **In the same change**: 100STYLE's licence asks that its maker be named: Ian Mason, with the others on the site's /legal (`web/src/pages/LegalPage.tsx`) and in the game's own credits.
- With others: 4 bytes an act. Risks: more moments to search (the tags); a jump of 1.1 m beside a true climb: set again here, with the owner.

**PE6. A body that feels.** `sim/src/person/over/` (new): look, cold, wind, landing, the trunk and arms on springs (`springs.rs`'s way), the step that catches him (`feet.rs`). The "weight" slider.
- Checked by: standing in a gale, in frost, landing from 0.5, 1 and 2 m, stopping short at an edge; at "weight" 0 he is as today.
- Cost: springs for those in view only.

**PE7. The kit.** Before it, what the camera is to be is looked into (the owner, 2026-12-28): a camera, one that scans plants and the like, or a scanner; how one aims, what it tells, what is kept of what was found ([Scanning what lives](../../backlog/03-the-3d-game.md)). `sim/src/kit.rs` (new); `forms/` three small things; `ui/src/` the bar; `desk/src/saved` what he has. Binoculars (the view narrowed, steadied), the camera (a picture written, nothing of the interface on it), the forearm's device (choice 4), the flashlight taken in hand.
- Checked by: each taken, used, put away, by keys and by a controller; kept after the game is closed; the bar gone after 2 s.

**PE8. What surrounds him.** Not in this plan any more; kept for the one to come. `sim/src/person/state.rs` (new); the sets of clothes by the world; dying and standing again (`desk/src/walking.rs` `anew` is the door [C]). "No harm" in the settings.
- Checked by: a fall on the Earth and on a small moon; a frozen world in uniform and in cold gear; an airless one with and without the suit; with "no harm", nothing.

**PE9. Limp, and up again.** The same. `sim/src/person/limp.rs` (new): rods and joints with their limits, on the ground as it is; recorded ways up.
- Checked by: falls on flat ground, a slope, steps, into water; he never ends in the ground or folded; up again within 3 s.

**PE10. Shown.** PE0's pictures before and after; the costs beside the goals; a film: chosen, walked, a thing used, climbed, the kit.
