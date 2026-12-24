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
- `sound/src/meter.rs`
- `sound/src/spectrum.rs`
- `sound/src/two.rs`
- `sound/tests/mixer.rs`
- `sound/tests/meter.rs`
- `sound/tests/two.rs`
- `sound/examples/cost.rs`: what each part of the mixer costs, timed alone
- `desk/examples/half_hour.rs`: how loud half an hour of play is, with no window

**Door**: `Mixer` (`new`, `order`, `block`, `channels`, `ears`, `free`), `Order`, `Placing`, `Sides`, `HERE`, `POINTS`, `BEDS`, `STREAMS`, `LATEST`; `Ears` (`channels`, `for_channels`), `Layout` (`speakers`), `HeadSet`, `HEADS`, `Binaural`, `pan`, `azimuth`, `Round`, `encode`, `decode_gain`, `virtual_ring`, `speaker_dir`; `Room`, `Tap`, `TAPS`, `OPEN`, `Echoes`; `Ear`, `Range`, `sum`, the loudness constants; `render`, `channel`, `level`, `band`, `write_wav`, `Between` (a hearing and its mixer with no device between them); `Order::Out`, `HUSHED`; `Meter` (`new`, `hear`, `steps`, `now`, `all`, `over`), `Loud`, `SILENT`; `BLOCK`, `RATE`; the filters of `dsp`; the crate's own list, `covers` and `living` in it ([what is heard](what-is-heard.md)).

Door sum: `1a9664de`

## In and out

The game's side sends `Order`s through a ring (rtrb, no lock): a point started with its source and its `Placing` (direction in the world's frame, gain, highs kept, how late, how wide it stands to each side, sends to the echoes, to the air round it (`bloom`) and to the deep way, through the body, or one of one's own), moved, driven, stopped; a wide sound (a bed) with four sources and its `Sides`; the head's turn; the room; how much of it all comes out (`Order::Out`, in 30 ms: at none nothing is worked out, and all waits where it was). The device's thread asks for blocks of 128 samples, channels interleaved in WAVE order. Which ears for a device: `Ears::for_channels` (2 or fewer: headphones, 3: 2.1, 4 and 5: four speakers, 6 and 7: 5.1, more: 7.1), asked by desk's `aloud.rs` when it opens the device; another is set by `Hearing::set_ears` (the player's setting, headphones or speakers; the Audio Tuner's, which of the three heads).

## How it is built

24 points, 16 beds of 4 streams. A point is late by a delay line (skipped when not late), dulled by a one-pole, then for speakers panned between the two nearest (VBAP by pairs, 2.0 to 7.1), for headphones through a model of the head: late and shadowed at the far ear (Woodworth, Brown and Duda), the ear's shape behind and above (a shelf and a notch); three sets of ears (`HEADS`). Beds and the echoes go round the ear in the first order (W, X, Y, Z), turned with the head, decoded in phase to the speakers or to nine virtual ones heard through the head's model. The echoes: 12 first taps from a line, the tail by eight lines mixed by a Hadamard (lengths prime, 31 to 89 ms). **Wide points** (2026-12-24): a sound that stands wide before one (a gate near by) is heard from its middle and both its flanks, the flanks each made unlike the middle and each other (`Unlike`: three all-passes a side), so that the two ears no longer hear the same; far off, it is one place again. **Bloom** (`Bloom`): some of a point's sound given back by the air close round it, from all sides within some 60 ms, dying away with no echo: the owner wants none late in open air. The ride through the wormhole ([the ride heard](the-ride-heard.md)) is mixed beside all of it and says how much of the world is let through. The deep way: a fourth-order low-pass at 100 Hz to the subwoofer, or to the mains. Above 0.9 a soft guard (a tanh to 1.0) on each sample alone, never a squeeze over all.

Loudness (`Ear`): what the ear is used to (what lasts round it, up in 1.2 s, down in 12) comes out at −42 dBFS; a dB louder in the world comes out 0.4 dB louder (Night 0.3, Cinema 0.55), softly to a ceiling at −15 above a knee at −22: the clips' peaks, some 13 dB over their mean, stay under the guard. Every source is kept at −12 dBFS over its loudest tenth of a second for a gain of one.

The meter (`meter.rs`, 2026-12-23): how loud what comes out is, as others measure it (ITU-R BS.1770-4, EBU R 128): the whole in LUFS, its quiet left out by the two gates; how far its quiet stands from its loud (LU); its loudest 0.4 s and 3 s; its true peak, looked for between the samples too (dBTP). A stretch of it alone (`over`), or its last moment (`now`). Measured by whoever renders; the game itself never runs it.

For a tool, never the game: the spectrum (`spectrum.rs`), a level a sixth of an octave from 34 Hz up, held or as columns in time, and how alike two stretches are at the most (`most_alike`: a loop is like itself); two mixers in step (`two.rs`), both mixed, one let out, crossed over in 30 ms when the other is asked for, what comes out handed back to be measured.

## What is modular

Another layout: its speakers' angles in `ears.rs`. Another set of ears: a `HeadSet`. A third order round the ear, or measured ears (HRTF), go in `ears.rs` alone.

## What must hold

- Through headphones a sound on the right comes first and louder there: `headphones_hear_a_sound_on_the_right_first_and_louder_there`.
- On speakers a point is between the two nearest, its lows go to the deep one: `speakers_place_a_point_between_the_two_nearest_and_lows_go_to_the_deep_one`.
- A huge sound is loud, then the ear is used to it, and hears the quiet again in a minute: `a_huge_sound_is_loud_and_then_the_ear_is_used_to_it`.
- What is over leaves its point free, from however far it came: `a_sound_that_is_over_leaves_its_point_free`.
- A gate is wide near by and one place far off: `a_gate_is_wide_near_by_and_one_place_far_off`.
- Silenced, it goes quiet with no click and comes back from where it was: `silenced_it_goes_quiet_with_no_click_and_comes_back_from_where_it_was`.
- Every point, every bed, the echoes: a minute of it in under 5 % of a core, with no gap and no click: `a_full_scene_plays_with_no_gap_under_a_twentieth_of_a_core`.

- The meter reads a known tone right, and quiet beside it does not count: `a_known_tone_is_read_right_and_quiet_beside_it_does_not_count`; how far quiet stands from loud: `how_far_quiet_stands_from_loud_is_read_right`; a peak between two samples: `a_peak_between_two_samples_is_seen`; two mixers stay in step and part only where they are told to: `two_ways_stay_in_step_and_part_only_where_they_were_told_to`; a loop is like itself, what is made anew is not: `a_loop_is_like_itself_and_what_is_made_anew_is_not`; a stretch alone, and the last moment: `a_stretch_is_told_apart_from_the_rest_and_the_last_moment_by_itself`.

## Why so

The browser's nodes (today's) cost a node an idea and run on the browser's clock; here all is ours, in one loop with no memory asked. First order round the ear is cheap and turns with the head; points get the head's model in full, where it is heard best. rtrb (MIT or Apache): a ring between two threads without a lock.

## Cost

Timed alone, no other game open, 2026-12-23 (`cargo run --profile live -p sound --example cost`, in a turn with `--timing`): per cent of one core, the least of five times 4 s of sound.

| | Headphones | Two speakers | 7.1 |
|---|---|---|---|
| Nothing playing | 0.72 | 0.27 | 0.29 |
| A point: a recording; leaves; the wind | 0.09 to 0.12 | 0.05 to 0.08 | 0.08 to 0.10 |
| A point: a song; a caw; a brook; a coo; the jumper | 0.14 to 0.30 | 0.09 to 0.25 | 0.12 to 0.28 |
| A point: three crickets, or three frogs | 0.35 to 0.37 | 0.29 to 0.32 | 0.32 to 0.35 |
| A wide sound: leaves, the sea, surf, the wind | 0.16 to 0.22 | the same | the same |
| A wide sound: a river; cicadas | 0.51; 0.64 | the same | the same |
| A wide sound: frogs; crickets; bees | 1.13; 1.24; 1.31 | the same | the same |
| **The full scene of its test** (24 points, 8 wide sounds, the echoes) | **4.8** | 3.4 | 3.9 |
| A wood at dawn by a brook, as the game has it | 2.7 | 1.7 | 2.1 |

- **The test's aim, 5 % of a core, holds, with little to spare**: 4.8 % through headphones, the dearest way out. It passes alone and fails on a busy machine (3.6 to 3.9 s a minute at 79 % of other work): run it in a turn with `--timing`. What is proposed to the owner: leave the aim at 5 %.
- **A point costs 0.1 to 0.4 %, 0.2 as a rule.** Sixteen more than the 24 there are would take some 3 %: over the aim. What a step wants more of is found in the wide insects, frogs and bees: each costs as much as five to eight points, for being twelve callers and more on four sides (what the sound's plan makes of them as near callers, S6, takes their place).
- **Quiet costs no more than nothing playing**: no slowing of the processor by numbers near nought was found.
- The game's side, what is heard worked out and sent: 8 µs a beat. The meter, on two channels: 0.16 %.

No memory asked in `block`.

### How loud the game is

2026-12-23, `desk --example half_hour`: thirty minutes as the game tells its sound of them, through headphones, the player's volumes at their most: a wood at dawn, a plain, a flight in the jumper, a desert at noon, a shore, a jungle at night, and between them four gates dialled and walked through. On flat land of one biome each, as the game heard its worlds that day.

| | Whole, LUFS | Quiet to loud, LU | Loudest 0.4 s | Loudest 3 s | True peak, dBTP |
|---|---|---|---|---|---|
| Night | −35.4 | 17.7 | −20.7 | −22.6 | −10.7 |
| **Normal** | **−31.5** | 21.1 | −17.4 | −19.2 | −7.9 |
| Cinema | −25.3 | 25.2 | −14.5 | −17.6 | −3.7 |

In Normal, part by part (whole, then loudest 0.4 s): the wood −26.4, −19.0; the plain −43.8, −28.1; the flight −45.0, −37.5; the desert −34.0, −29.3; the shore −39.8, −30.2; the jungle at night −43.9, −39.6. Its gate, dialled and gone through: in the wood −23.2, −17.4; on the plain −38.9, −29.4; in the desert −26.4, −19.5; on the shore −36.8, −26.8.

- **The soft guard never held a sample**, in any range.
- **The owner's −23 LUFS over a half hour is 8.5 dB over what Normal has today.** Turned up so, its highest peak would stand at +0.6 dBTP, over the −1 agreed: it asks for the true limiter of the plan's S11. Nothing was changed.
- **One gate is 12 dB louder in a still wood than on a windy plain**: the ear is used to the wind there, and the kawoosh is brought down with it. It is the rule (`Ear`), as built; whether a gate should be let down so far is for S11, by the owner's ear.

## State

Works, by its tests; its cost and its loudness measured on 2026-12-23 (the sound's plan, S1). The owner, of the gate and the DHD as they were: "less closed and more wide" (2026-12-24), answered by wide points and bloom, not heard since; the set of ears and the ranges are theirs to choose. The deep way and 7.1 tried by their numbers only.
