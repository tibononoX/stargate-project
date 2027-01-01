# The kawoosh drawn

## Job

The unstable vortex bursting out of the opening gate, on the card: drawn apart as today's is, into a picture of its own of four samples a pixel (how much of each pixel it covers, its colour, its own depth), in two passes over three meshes (its puffs, its body, its spray's tufts); that picture brought to one sample a pixel, smeared as it grows, and laid over the view.
**Not its job**: what it is told ([the wormhole opening and closing](the-wormhole-opening.md): `sim::vortex::told`); the event horizon's picture, which its program reads ([the event horizon drawn](the-horizon-drawn.md)).

## Owns

- `draw/src/kawoosh.rs`
- `draw/shaders/pass/puffs_corners.wgsl`
- `draw/shaders/pass/puffs.wgsl`
- `draw/shaders/puffs_told.wgsl`, `draw/shaders/puffs_lit.wgsl`: which of its two passes a program is made for
- `draw/shaders/pass/unit_corners.wgsl`
- `draw/shaders/pass/lay.wgsl`
- `desk/src/kawooshed.rs`
- `desk/tests/by_the_gate/burst.rs`

**Door**: `draw::kawoosh`: `put` (a uniform laid by today's name), `BLOCK`, `GAIN`, `PICTURE`, `DEEP`, `SAMPLES`; `Scene::kawoosh_put`, `kawoosh_has`, `kawoosh_can`, `kawoosh_begun`, `kawoosh_places`, `kawoosh_drawn`, `kawoosh_resolved`, `kawoosh_emptied`, `kawoosh_laid`; `desk::kawooshed`: `Kawooshed` (`beat`), `see_of`.

Door sum: `7c504ff8`

## In and out

In: the gate's passage and what shows of its opening, the world's clock, how the gate is seen, how the event horizon is bent. Out: its picture drawn before the frame, laid over the view at the end of the things' pass.

## How it is built

Today's kawoosh program translated (`puffs`: `worlds/places/vortex-puffs`, block `pff`, struct `Puffs`; whether it draws its puffs a whole number, a block holding no yes or no), made twice: `puffs0`, its first pass (nothing written but its depth, how much of a pixel is covered taken from its cover's alpha), and `puffs1`, its colour where that depth is. Each draw call of today's list is a pass of its own on the card, its block written before it: six a frame. The samples' colour is brought to one sample each pass; then smeared by the horizon's `smear` program into the picture laid, or copied there. `lay` is today's `LAY`, written by hand, but at a depth: the nearest of the kawoosh's four samples of the pixel (`u_plumeDeep`, `NEAR`; its format and samples `PLUME_DEEP`, `PLUME_SAMPLES` in `draw/src/horizon.rs`): the largest, as depth is reversed (`puffs0` keeps what is `GreaterEqual`, `lay.wgsl` takes the `max` of four, a number written there, not read from `SAMPLES`), so that what the view has nearer hides it; today's draws the person, the gate, the land, the things and the grass again into the kawoosh's own depth for that. `Kawooshed` runs today's list (`sim::vortex::told::vortex`) and gives it the view's matrix as today's has it (`see_of`), which its smear grows from.

## What is modular

Another look of the vortex: a `VortexParams`.

## What must hold

- It is got ready in the 1.76 s before it bursts, a step a frame (`Kawooshed::readied`): its meshes, its pictures at their size, then all its programs used once, its picture emptied (a whole kawoosh is drawn, by the frame's own view) and laid over the view, which changes no pixel: `got_ready_it_changes_nothing_seen`. In the frame it burst in else, 0.1 to 0.3 s of it (2026-12-31).
- Seen from nearer its picture is smaller, by sixteenths (`picture_size`): each other size is five pictures made anew: `its_picture_keeps_its_size_for_some_steps`.
- Every number it is told has its place in its block; its two passes are drawn, then it is laid: `all_the_kawoosh_is_told_has_its_place_in_its_block`.
- The view's matrix puts what is straight ahead in the middle of the view: `what_is_straight_ahead_is_in_the_middle_of_the_view`.

## Why so

Apart from the scene, as today's: its cover by samples gives it soft edges without sorting its puffs against the land.

## Cost

A picture of at most 1,100,000 px of four samples while it is out (some two seconds an opening); six small passes a frame. Its two programs take 2 s each to compile on the card, once (kept after).

## State

Written on 2026-12-20 (phase 6, step e). Seen on world 3000, 1.5 s after the dome: a body of water out of the gate towards the eye. **Not compared with today's yet** (at the phase's end). Seen from the side: a jet along the gate's axis, gone 2.3 s after the dome. Not yet: the sheet's place in its depth (what of it is behind the gate's plane is not cut), its bubbles under the sea, its first frames' warming, its light in the bloom.
