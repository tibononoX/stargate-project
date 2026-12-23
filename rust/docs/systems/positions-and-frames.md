# Positions and frames

## Job

Where anything is, from a pebble to another planet, in one way: a place is metres in a frame, and a frame is carried by another. What stands on the ground has a second way, whole numbers on the planet's cube.
**Not its job**: how a body goes round its star (a rule's, which tells the frame), what is drawn and from which eye ([land](land.md)).

## Owns

- `base/src/place.rs`

**Door**: `Frames` (the tree at one moment), `Pos`, `Motion`, `Carried`, `Way`, `Kind`, `FrameId`; `Ground`, `face_point`, `face_of`; `turn`.

Door sum: `2918f109`

## In and out

In: the time, s (`set_time`), and each frame's way (`Way::Told` by who works it out, `Way::Turns` for what turns evenly). Out: a motion told in another frame (`to`), a place there (`place`). Any thread may read; one writes, at the start of the beat.

## How it is built

- The tree is a list; each frame knows its parent and how deep it is. From one to another: up from both to the first they share, then down.
- Going up adds the frame's own speed and its turning (the arm by the turn), so that a thing let go of keeps its speed whatever frame it is told in.
- `Ground`: a face of the cube, a cell (whole numbers), a place within it from 0 to 1, a height. `face_point` and `face_of` are the faces as today's map has them, warped alike.

## What is modular

A new kind of frame: a line in `Kind`. A new way to go: a variant of `Way`, if it can be worked out from the time alone; else its rule tells `Way::Told` each beat.

## What must hold

- There and back is where one was, to under a tenth of a micron across a system: `there_and_back_is_where_one_was`.
- What stands on a turning ground goes with it, at the speed the ground has: `what_stands_on_the_ground_goes_with_it`.
- A place on the ground is kept finer than a hundredth of a micron: `the_ground_is_held_to_under_a_hundredth_of_a_micron`.

## Why so

Today's game has some ten origins, moved as one walks; each system follows each move by hand. Here nothing moves: 64 bits in a body's own frame are under a nanometre at its surface, and the card is given what is left once the eye is taken away.

## Cost

Not timed: nothing calls it in a frame yet. Budget: under 0.05 ms a beat.

## State

Works, tested alone. The renderer does not read it yet: its views come with their own eye (phase 3).
