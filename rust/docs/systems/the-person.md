# The person

## Job

The person one plays, as Play in 3D has him (or her: `?who=woman`): the model read from the game's own packed files, its skeleton, the recorded motion of real people walking and running put under him by motion matching, his body in motion over the ground (feet that stay where they came down, hips, trunk, arms, hands, pack and hair, landings, breath, tiredness), what he does that is heard (cues), and the draw list his programs are given. Today's `lib/character/` as `CameraTrial.tsx` and `glTrial.ts` use it.

**Not its job**: the rules of walking (`sim::foot`, [play](play.md)); the cameras (`sim::rig`); his sounds.

## Owns

- `forms/src/person.rs`
- `forms/src/person/glb.rs`, `forms/src/person/inflate.rs`
- `forms/src/person/made/mod.rs`, `forms/src/person/made/body.rs`, `tools/body.mjs` (which cuts the pack they read out of MakeHuman's files)
- `forms/src/person/worn/mod.rs`, `forms/src/person/worn/cloth.rs`, `forms/src/person/worn/follow.rs`, `forms/src/person/worn/stood.rs`, `forms/src/person/worn/picture.rs`: what he wears, made once by [the tailor](the-tailor.md)
- `forms/src/person/math.rs`
- `forms/src/person/model.rs`, `forms/src/person/model/corners.rs`, `forms/src/person/model/skeleton_of.rs`
- `forms/src/person/pack.rs`
- `forms/src/person/pose.rs`, `forms/src/person/pose/arms.rs`
- `forms/src/person/skeleton.rs`, `forms/src/person/skin.rs`
- `sim/src/person.rs`
- `sim/src/person/body.rs`
- `sim/src/person/body/finish.rs`
- `sim/src/person/body/holds.rs`
- `sim/src/person/body/played.rs`
- `sim/src/person/body/steps.rs`
- `sim/src/person/body/steps/air.rs`
- `sim/src/person/body/steps/ground.rs`
- `sim/src/person/feet.rs`
- `sim/src/person/feet/swing.rs`
- `sim/src/person/footing.rs`
- `sim/src/person/holds.rs`
- `sim/src/person/over/mod.rs`
- `sim/src/person/over/leans.rs`
- `sim/src/person/over/gazes.rs`
- `sim/src/person/over/sinks.rs`
- `sim/src/person/over/gestures.rs`
- `sim/src/person/over/springs.rs`
- `sim/src/foot/acts/mod.rs`, `sim/src/foot/acts/jump.rs`: what he does over walking, running and crouching
- `sim/src/kit.rs`: what he carries
- `sim/src/person/motion.rs`
- `sim/src/person/motion/read.rs`
- `sim/src/person/recorded.rs`
- `sim/src/person/recorded/body.rs`
- `sim/src/person/recorded/eases.rs`, `sim/src/person/recorded/turned.rs`: his legs along his way, his chest to where he looks
- `sim/src/person/style.rs`
- `sim/src/person/told.rs`
- `sim/tests/person_moves.rs`, `sim/tests/looks.rs`
- `draw/src/person.rs`
- `draw/shaders/person.wgsl`, `draw/shaders/clothes.wgsl`
- `draw/shaders/pass/person_corners.wgsl`
- `draw/shaders/pass/person.wgsl`
- `draw/shaders/pass/personShade_corners.wgsl`
- `draw/shaders/pass/personShade.wgsl`
- `desk/src/personed.rs`, `desk/src/walking/eyes.rs`: the view in his head, and what it shows of him
- `desk/tests/person.rs`
- `desk/tests/person/aboard.rs`
- `desk/tests/person/cost.rs`

**Door**: `forms::person`: `FIGURES`, `pack::unpacked`, `model::{read_model, model_of, Model, BUFFER, STRIDE, MOST_JOINTS}`, `skin::{skin_of, skin_into, Skinning, carried, corners_at}`, `pose::{posed, Posed, Hold, Arm, Grip, FootAt}`, `skeleton::{BONES, bone, parent, bone_of}`, `math`, `made::{made, Looks, HIM, HER, Kind, KINDS}` (a person made of numbers), `worn::{dressed, Garment, GARMENTS, Place, Set, SETS, UNIFORM, FATIGUES, PLAIN, which, picture, Picture, cut_of}` (dressed); `sim::person`: `motion::{motion_of, Motion, Among}`, `style`, `holds::{MAN, WOMAN, manner_of}`, `recorded::{JOGS, Turned, hips_of}`, `body::{walker_at, walker_again, walked, shifted, driven, point_of, Walker, Who}`, `told::{Room, By, Use, Seen, shown, person, Step}`, `over::gestures` (what his hands do as he stands); `sim::kit` (`Kit` (`on`, `put`, `asked`), `Thing` (`worn`), `Carried`, `THINGS`): what he carries; `draw::person`: `put`, `BLOCK`, `JOINTS`, `Shows` (not, whole, all but his head), `WORN` (what they wear, by its name), `Scene::person_wears` (its picture, given before the model), `Scene::person_put`, `person_has`, `person_told`, `person_cast` (onto one of the suns' maps); `desk::personed`: `Reading` (another, read beside the frames: `new`, `there`), `Personed` (`new` (of a `Figure`), `who`, `eyes` (how high over the feet, standing), `takes_over` (put where another stood), `drive`, `walk`, `head` (on the chart), `own_head` (where he is reckoned, aboard the jumper: [play](play.md)), `footing`, `dark` (how much of the light does not reach him in a cave: [caves made](caves-made.md)), `outline` (his limbs in the plane of a gate's water: [through the gate's water](through-the-water.md)), `left` (where a foot that has just left the ground had stood, its boot at its flattest as drawn: its print, [play](play.md)' `tracks`), `stood`, `sat`, `beat` (told which ship he is in: he is lit by it), `triangles`).

Door sum: `8f831599`

## In and out

In: a figure's recorded motion (bytes; the program has the man's and the woman's built in, `desk/src/personed.rs` `HIM`, `HER`, by `include_bytes!` from `web/src/assets/characters/`; the tests read them there through `FIGURES`), the rules' mover each frame, the ground, the time gone by. Out: each joint's place for the card (12 numbers a joint), his bones' places (for the lamp on his chest, his eyes), cues, and what his programs are told.

## How it is built

A frame as today's: the mover the rules move is first `driven` by the body (a push, a carry), then the body is `walked` after it: the recording whose legs are most like his now and whose way ahead is most like what is asked goes on from there, a little faster or slower; a foot on the ground stays; from one way of moving to another what differs is eased out. The skin is made from the pose, from a far origin if he is drawn from one. His draws today: his own shadow's picture, the depths that hide the kawoosh and the gate's lights, and the view. Here his program (translated, block `prs`) is drawn among the things, so what is nearer hides him and he hides the kawoosh behind him as the rest does; his shadow goes into the sun's near map as the gate's; his own shadow picture and the gate lights' depth are not used. The program walks him with the rules (`desk::walking`): the rules' mover first driven by his legs, then moved, then his body walked after it. His light within a ship is that ship's: `Aboard` (none, the jumper, [the Tel'tak](the-teltak.md)), told as `u_there` 1, 2, 3.

**Through his own eyes** (PE3, 2026-12-29; `desk/src/walking/eyes.rs`) all of him is drawn but his head's parts (`personed.rs` `HEADS`; `draw::person::Shows::OwnEyes`), his shadow whole; none of him if the player hides his body (Options, Game; `Walking::bodiless`). Standing, no hand of his goes up to his cap or his neck then (`Who::own_eyes`, `Gesture::at_face`): it was across the view. From behind him, a view pushed up to his head by a wall shows nothing of him (`shows_him`). The view is at his eyes' bone, steadied (`sim::bob` `placed`: his head strays 6 cm before the view goes after it; looking down he bends his neck (`bent`), 80 degrees at the most, in a ship's seat too: `Piloting::eye_from`), and goes from behind him into his head in 0.3 s. There he faces where he looks (`foot::Input::faces`): aside at three quarters of the pace, back at half, a sprint only ahead; his legs play the recording along his way, or backwards along the way he comes from, the rest of him turned to the look (`recorded/turned.rs`). Nobody told where to face (from behind, the tests of the recordings): to the bit as before.
## What is modular

**Four lists hold what he does, uses, carries and shows** (the frame of [the person made anew](../../../docs/rust-plan/30-the-person/06-the-parts.md), 2026-12-28); to add to each:
- **A move** (`sim::foot::acts`): a file with its rule, `fn(&Now, Acting) -> Acting` (when it begins, what it makes of him, when it is over), and its line in `ACTS`. Tried in that order each step, after he is moved over the ground, before the ground takes him. The jump is the only one today.
- **A thing to use**: [things to use](things-to-use.md), what the use key acts on.
- **A thing carried** (`sim::kit`): its `Thing` and its line in `THINGS` (what asks for it, where it is worn); what it does reads `Flown.kit`. The flashlight is the only one today.
- **Something his body shows** (`sim::person::over`): a function `fn(&mut Frame, Hold) -> Hold` in a file, and its line in `OVER`, in the order they are laid: leaning, looking, sinking as he lands, then his hands' gestures, which reach for places on him. The springs come last of all, on his bones. Walking and running as recorded, he has the springs alone.

Another person: their `Looks`, a line in `Made`, a manner in `holds`. **Whom one plays** (Esc, Options, Game, "You play"; `ui::settings::Person`, the man at first): `desk/src/personed.rs` has a line for each, `HIM` and `HER` (`Made`: the looks, the recorded motion's file, the manner, the eyes' height, his 1.712 m, hers 1.598); picked while one plays, the other is read beside the frames (`Reading`, 0.07 s) and stands where the first stood, or sits in the same seat (`Walking::plays`, `Flown::person_comes`). Whatever needs the eyes' height asks `Walking::eyes()`. **The cameras on foot** are `sim::rig` ([play](play.md)): the first view is `View::Eyes` in `Walking::default` (`desk/src/walking.rs`; `View::Far` there starts it far back); V goes through `View::ALL` (near, middle, far, eyes: `desk/src/controls.rs`, `beats.rs`); set on foot anew (`Flown::walk`), the view is the first again.

**His body** (`forms::person::made`; the owner, 2026-12-28: "Yes, use them"): MakeHuman's body and 60 of its shapes (CC0, `LICENCE.txt` beside them), in a plain shirt, shorts and shoes. `made(&Looks)` gives the `Model` any figure is, in some 0.05 s: the shapes its numbers ask for are added, each joint put in the middle of its cube, the garments eased and laid out from him, his corners packed as today's. 59 joints (70 in the uniform, of 72), 12,244 corners, 23,878 triangles (22,000 and 38,000 in it); the fingers' joints follow the hand's by `Extra::Bends`. To change what is cut (where a garment ends, the hair's edge, which shapes): `tools/body.mjs <MakeHuman's src/mpfb/data>`, which says where they come from; the light on living skin and on an eye is told by their shine (`SKIN`, `EYE`; `person_person` in the shader); colours and builds: `HIM`, `HER` in `made/mod.rs`.

**What he wears** (`forms::person::worn`, PE2, 2026-12-31): `dressed(&Looks, &Set)` is what is played, in `UNIFORM`. `GARMENTS` lists each garment: its place, its layer, which of the body's parts it hides; `SETS` what is worn together; **what no garment hides wears the plain shirt, shorts and shoes**. A garment's corners lie as they do on the body it was cut on, the man's or the woman's (`CUTS`), each held by three corners of that body's skin (`cloth.rs`); on another build each goes as far as those went, evened, and as much farther off the skin as he is larger, a stiff piece (a pouch) whole (`follow.rs`). On `HIM` and `HER` themselves nothing moves. The making is done once, by the program `tailor`, which is no part of the game: `node tools/garments.mjs`, again whenever `HIM`, `HER` or `body.pack` changes. It cuts flat pieces to his measures, sews them, lets the cloth fall on him, lays on it what it bears, and writes a light mesh of each garment and **one picture they all wear** (`Picture`, `man.dots`): at each dot which way the fine cloth looks beside the light mesh, how open to the sky it is, how worn. A corner of a garment has its place on it (`a_on`), its own colour and its worn one, and what it is made of (`Stuff`, in `a_paint.w`); `draw/shaders/clothes.wgsl` weaves it from near and lights it. The jacket is there twice, as it hangs and as a vest presses it. **Another garment**: its pieces or its boxes in `tailor/src/`, its name in `main.rs`'s list, its line in `GARMENTS`, its name in a set. **Seen on any build**: the order `person weight 1 muscle 0.2 fatigues` (`desk/src/driven/person.rs`), in the game or before the editor's Model Viewer.

## What must hold

- Nobody made is without a garment, on any build, and none is younger than a young adult (`nobody_is_without_a_garment`, `a_shape_is_applied`); in the uniform of the body only head and hands (`the_uniform_fits_him_and_her`), and what a set does not hide is there (`what_no_garment_hides_wears_the_plain_layer`).
- The uniform goes on any build (`the_uniform_goes_on_every_build`), no deeper under the skin than as it was cut (`no_garment_is_under_the_skin`).
- However far out in space he is, his bones are told from the eye (`Held::skin`), never from the world's middle, `his_bones_hold_however_far_out`.
- Each one's eyes are told as high as their head's are (`her_eyes_are_where_her_head_is`), and she walks aboard and sits as he does, the view from her own eyes (`she_walks_aboard_and_sits_down`); set down into a seat, the view goes down with his head, never a leap (`the_view_goes_down_with_him`); another person comes where the first stood (`another_person_comes_where_the_first_stood`).
- Through his own eyes nothing of him comes within the view's near edge, whatever he does, and he sees himself looking down (`nothing_of_him_cuts_the_view`); however long he stands, no hand of his crosses it (`no_hand_of_his_goes_before_his_eyes`); the view is as steady as it was over his feet (`the_view_is_steady_in_his_head`); every way he goes his chest faces the look and his boots hold (`he_goes_every_way_facing_where_he_looks`), with no jump between ways (`from_one_way_to_another_nothing_of_him_jumps`).
- Seen from behind once the view key is pressed twice, the camera at the middle distance: `he_is_seen_from_behind`.
- Standing by a wall (or a rock), his hand is pushed out of it towards him, as far as his own thigh lets it (today's `clearOfWalls`; on open ground, walking or running as recorded, nothing is asked of it, as today's): `his_hands_are_kept_clear_of_what_he_stands_by`.

## Why so

The uniform is ours, made from cloth that fell on him and not sculpted: the owner, 2026-12-31, with photographs of the show's: "we need much more realistic and good looking ones now" (the plan's part 10). The motion is read from the files of the game's two figures. A garment moved by how far the skin went, not laid out anew from it, keeps every fold it fell in.

## Cost

Some 19,000 corners and 25,500 triangles of clothes a figure, and his head and hands; the picture they wear 4 MB in the program, 16 on the card; 70 joints; a motion match several times a second over some 7,500 recorded moments.

Measured on 2026-12-28, alone, at 2560x1440 on world 3000 at 14 h, a frame there some 11.5 ms of the card (`desk/tests/person/cost.rs`; to measure again: its head says how). What is under 0.1 ms is lost in what the same frame varies by.

| | One | 8 | 24 |
|---|---|---|---|
| The card, seen from near | 0.08 ms | 0.6 | 2.0 |
| The card, from the middle distance | 0.04 ms | 0.33 | 1.0 |
| The card, through his own eyes (2026-12-29), looking down at himself: 0.31 ms to draw him, 0.94 of the ground's light saved | 0.66 less | 0.7 | 3.8 |
| The processor, his rules and body, standing | 0.013 ms a beat | 0.1 | 0.31 |
| walking | 0.026 | 0.21 | 0.65 |
| running | 0.03 | 0.23 | 0.7 |

His shadow in the sun's near map: 0.007 ms of the card each (one to 97 of them), and only on the beats that map is drawn again. Him and her alike. Made from its files, a figure takes 0.07 s.

## State

Since 2026-12-28 the bodies played are those made of numbers, in the uniform of the two below (`forms::person::FIGURES`, read by tests and by the cutter alone since PE2). Written on 2026-12-20 (phase 6, step g), ported by a helper, its tests run here. To the bit: both models (993,780 bytes of corners, 164,700 indices), both recordings (1.9 million numbers), the draw list (30,680 numbers), the cues; his pose a last place off here and there (the sine), the worst 2.1e-11 of itself; of 7 million skin numbers 36 more than a step off, all near nought, the worst 1.9e-9. **Proved open loop**: each frame the body is given today's mover, not ours. Drawn and played since (the man, today's default): seen from behind him walking on world 3000; through his eyes the view moves with his head (today's `bob.ts`, at today's default, 0.75). Not yet: compared with today's picture of him; steps of built floors (aboard the jumper he will differ, though his feet are on its floors); the cold's and the wind's gestures; climbing (Play in 3D never asks it). Today's game sprints him at the rig's 6 m/s where `foot::MOVES` has 6.2: to settle when he is played. Since 2026-12-21 his hands are kept clear of the rocks and walls he stands by (today's `clearOfWalls`, `sim::person::body::finish::clear_of_walls`, given to `posed` as today's `finish` gives it); held by a test of its own, not against today's numbers (today's answers walk him with nothing to bump into). Since 2026-12-21 too a beat of him asks for no memory, walking, standing, sitting down or made anew where he stands up: `walked` and `seated` take the last body and refill its lists (his skin, his springs, his cues), the room they work in kept with him (`springs::Room`: each joint's turn and place), and `Personed` makes him anew in the body he had (`walker_again`); `Personed::chest`: a point of his upper chest, his flashlight's; `a_beat_at_the_jumper_asks_for_no_memory` (`desk/tests/memory.rs`) holds it. His model and motion are read once a run (some 0.6 s): standing anew (a respawn, on foot or flying again, put by a gate, another world) keeps them, only how and where he stood forgotten (`Walking::anew`, `Personed::anew`); each of those was a frame of 0.6 s (the owner, 2026-12-21). His body reads the ground's height alone; the jumper's floors, square to the chart, are among the rules' solids, not in that height, so since 2026-12-21 `desk::walking` gives his body what is underfoot with them, up to a step over his feet as today's feet reach for it: before, his feet were put on the land some 0.65 m under its cabin's floor, out of their reach (the owner's play-through, 2026-12-21: "floor in slippery, player clipping through"); `he_walks_aboard_and_sits_down` holds it (`Personed::footing`).
