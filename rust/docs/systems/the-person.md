# The person

## Job

The person one plays, as Play in 3D has him (or her: `?who=woman`): the model read from the game's own packed files, its skeleton, the recorded motion of real people walking and running put under him by motion matching, his body in motion over the ground (feet that stay where they came down, hips, trunk, arms, hands, pack and hair, landings, breath, tiredness), what he does that is heard (cues), and the draw list his programs are given. Today's `lib/character/` as `CameraTrial.tsx` and `glTrial.ts` use it.

**Not its job**: the rules of walking (`sim::foot`, [play](play.md)); the cameras (`sim::rig`); his sounds; drawing him on the card (to come).

## Owns

- `forms/src/person.rs`
- `forms/src/person/glb.rs`
- `forms/src/person/inflate.rs`
- `forms/src/person/math.rs`
- `forms/src/person/model.rs`
- `forms/src/person/model/corners.rs`
- `forms/src/person/model/skeleton_of.rs`
- `forms/src/person/pack.rs`
- `forms/src/person/pose.rs`
- `forms/src/person/pose/arms.rs`
- `forms/src/person/skeleton.rs`
- `forms/src/person/skin.rs`
- `forms/tests/person_model.rs`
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
- `sim/src/person/gestures.rs`
- `sim/src/person/holds.rs`
- `sim/src/person/motion.rs`
- `sim/src/person/motion/read.rs`
- `sim/src/person/recorded.rs`
- `sim/src/person/recorded/body.rs`
- `sim/src/person/recorded/eases.rs`
- `sim/src/person/springs.rs`
- `sim/src/person/style.rs`
- `sim/src/person/told.rs`
- `sim/tests/person_moves.rs`

**Door**: `forms::person`: `FIGURES`, `pack::unpacked`, `model::{read_model, model_of, Model, BUFFER, STRIDE, MOST_JOINTS}`, `skin::{skin_of, carried}`, `pose::{posed, Posed, Hold, Arm, Grip, FootAt}`, `skeleton::{BONES, bone, parent, bone_of}`, `math`; `sim::person`: `motion::{motion_of, Motion}`, `style`, `holds::{MAN, WOMAN, manner_of}`, `recorded::JOGS`, `body::{walker_at, walked, driven, point_of, Walker, Who}`, `told::{Room, By, Use, Seen, shown, person, Step}`.

Door sum: `f085e7ed`

## In and out

In: a figure's two files (its model, its recorded motion: bytes, `web/src/assets/characters/`), the rules' mover each frame, the ground, the time gone by. Out: each joint's place for the card (12 numbers a joint), his bones' places (for the lamp on his chest, his eyes), cues, and what his programs are told.

## How it is built

A frame as today's: the mover the rules move is first `driven` by the body (a push, a carry), then the body is `walked` after it: the recording whose legs are most like his now and whose way ahead is most like what is asked goes on from there, a little faster or slower; a foot on the ground stays; from one way of moving to another what differs is eased out. The skin is made from the pose, from a far origin if he is drawn from one. His draws: his own shadow's picture, the depths that hide the kawoosh and the gate's lights, and the view (not through his own eyes).

## What is modular

Another figure: its two files and its line in `FIGURES`, a manner in `holds`.

## What must hold

- Both models, their buffers and 240 seeded poses are today's: `the_models_are_todays`, `the_buffers_are_todays`, `the_poses_are_todays`.
- The recorded motion, the style, the draw list and three minutes of his body in motion are today's: `how_he_goes_is_todays`, `the_recordings_are_todays`, `he_is_drawn_as_today`, `he_moves_as_today`.

## Why so

The model and motion are read from today's own files, not made again: they are the owner's figures.

## Cost

Some 14,000 corners and 84,000 triangles' corners a figure; 41 joints; a motion match several times a second over some 7,500 recorded moments.

## State

Written on 2026-12-20 (phase 6, step g), ported by a helper, its tests run here. To the bit: both models (993,780 bytes of corners, 164,700 indices), both recordings (1.9 million numbers), the draw list (30,680 numbers), the cues; his pose a last place off here and there (the sine), the worst 2.1e-11 of itself; of 7 million skin numbers 36 more than a step off, all near nought, the worst 1.9e-9. **Proved open loop**: each frame the body is given today's mover, not ours. Not yet: drawn on the card; played by the program; his hands kept clear of rocks (it needs `foot::Solid`'s edges); steps of built floors (aboard the jumper he will differ); the cold's and the wind's gestures; climbing (Play in 3D never asks it). Today's game sprints him at the rig's 6 m/s where `foot::MOVES` has 6.2: to settle when he is played.
