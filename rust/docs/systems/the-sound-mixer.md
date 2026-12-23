# The sound mixer

## Job

Every sound mixed into the device's channels on the sound thread: points placed round the head, wide sounds round the ear, the place's echoes, the deep way, what comes through one's own body; each sound as loud as it is in the world, as the ear is used to it.
**Not its job**: what plays and from where ([what is heard](what-is-heard.md)), the ways to the ear ([the ways to the ear](the-ways-to-the-ear.md)), the sounds themselves ([sounds made](sounds-made.md)).

## Owns

- `sound/src/lib.rs`
- `sound/src/mixer.rs`
- `sound/src/ears.rs`
- `sound/src/echoes.rs`
- `sound/src/loudness.rs`
- `sound/src/dsp.rs`
- `sound/src/render.rs`
- `sound/tests/mixer.rs`

**Door**: `Mixer` (`new`, `order`, `block`, `channels`, `ears`, `free`), `Order`, `Placing`, `Sides`, `HERE`, `POINTS`, `BEDS`, `STREAMS`, `LATEST`; `Ears` (`channels`, `for_channels`), `Layout` (`speakers`), `HeadSet`, `HEADS`, `Binaural`, `pan`, `azimuth`, `Round`, `encode`, `decode_gain`, `virtual_ring`, `speaker_dir`; `Room`, `Tap`, `TAPS`, `OPEN`, `Echoes`; `Ear`, `Range`, `sum`, the loudness constants; `render`, `channel`, `level`, `band`, `write_wav`, `Between` (a hearing and its mixer with no device between them); `Order::Out`, `HUSHED`; `BLOCK`, `RATE`; the filters of `dsp`.

Door sum: `3707e75f`

## In and out

The game's side sends `Order`s through a ring (rtrb, no lock): a point started with its source and its `Placing` (direction in the world's frame, gain, highs kept, how late, how spread, sends to the echoes and the deep way, through the body), moved, driven, stopped; a wide sound (a bed) with four sources and its `Sides`; the head's turn; the room; how much of it all comes out (`Order::Out`, in 30 ms: at none nothing is worked out, and all waits where it was). The device's thread asks for blocks of 128 samples, channels interleaved in WAVE order. Which ears for a device: `Ears::for_channels` (2 or fewer: headphones, 3: 2.1, 4 and 5: four speakers, 6 and 7: 5.1, more: 7.1), asked by desk's `aloud.rs` when it opens the device; another is set by `Hearing::set_ears` (the player's setting, headphones or speakers; the Audio Tuner's, which of the three heads).

## How it is built

24 points, 16 beds of 4 streams. A point is late by a delay line (skipped when not late), dulled by a one-pole, then for speakers panned between the two nearest (VBAP by pairs, 2.0 to 7.1), for headphones through a model of the head: late and shadowed at the far ear (Woodworth, Brown and Duda), the ear's shape behind and above (a shelf and a notch); three sets of ears (`HEADS`). Beds and the echoes go round the ear in the first order (W, X, Y, Z), turned with the head, decoded in phase to the speakers or to nine virtual ones heard through the head's model. The echoes: 12 first taps from a line, the tail by eight lines mixed by a Hadamard (lengths prime, 31 to 89 ms). The deep way: a fourth-order low-pass at 100 Hz to the subwoofer, or to the mains. Above 0.9 a soft guard (a tanh to 1.0) on each sample alone, never a squeeze over all.

Loudness (`Ear`): what the ear is used to (what lasts round it, up in 1.2 s, down in 12) comes out at −42 dBFS; a dB louder in the world comes out 0.4 dB louder (Night 0.3, Cinema 0.55), softly to a ceiling at −15 above a knee at −22: the clips' peaks, some 13 dB over their mean, stay under the guard. Every source is kept at −12 dBFS over its loudest tenth of a second for a gain of one.

## What is modular

Another layout: its speakers' angles in `ears.rs`. Another set of ears: a `HeadSet`. A third order round the ear, or measured ears (HRTF), go in `ears.rs` alone.

## What must hold

- Through headphones a sound on the right comes first and louder there: `headphones_hear_a_sound_on_the_right_first_and_louder_there`.
- On speakers a point is between the two nearest, its lows go to the deep one: `speakers_place_a_point_between_the_two_nearest_and_lows_go_to_the_deep_one`.
- A huge sound is loud, then the ear is used to it, and hears the quiet again in a minute: `a_huge_sound_is_loud_and_then_the_ear_is_used_to_it`.
- Silenced, it goes quiet with no click and comes back from where it was: `silenced_it_goes_quiet_with_no_click_and_comes_back_from_where_it_was`.
- Every point, every bed, the echoes: a minute of it in under 5 % of a core, with no gap and no click: `a_full_scene_plays_with_no_gap_under_a_twentieth_of_a_core`.

## Why so

The browser's nodes (today's) cost a node an idea and run on the browser's clock; here all is ours, in one loop with no memory asked. First order round the ear is cheap and turns with the head; points get the head's model in full, where it is heard best. rtrb (MIT or Apache): a ring between two threads without a lock.

## Cost

A full scene (24 points, 8 of the 16 beds, the echoes): some 3.6 to 3.9 s of a core for a minute of sound (6 %) measured with the machine at 79 % from other work: to be measured again on a quiet machine, its test failing till then. No memory asked in `block`.

## State

Works, by its tests. Not heard by the owner yet; the set of ears and the ranges are theirs to choose. The deep way and 7.1 tried by their numbers only.
