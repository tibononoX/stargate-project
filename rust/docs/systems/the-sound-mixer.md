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
- `sound/src/top.rs`: nothing over −1 dB
- `sound/src/rates.rs`: to the device's own rate
- `sound/src/dsp.rs`
- `sound/src/render.rs`
- `sound/src/meter.rs`
- `sound/src/spectrum.rs`
- `sound/tests/mixer.rs`
- `sound/tests/meter.rs`
- `sound/examples/cost/*`: what each part of the mixer costs, timed alone
- `desk/examples/half_hour.rs`: how loud half an hour of play is, with no window

**Door**: `Mixer` (`new`, `order`, `block`, `channels`, `ears`, `free`), `Order`, `Placing`, `Sides`, `HERE`, `POINTS`, `BEDS`, `STREAMS`, `LATEST`; `Ears` (`channels`), `Layout` (`speakers`, `of`, `on`), `HeadSet`, `HEADS`, `Binaural`, `Ways` (`new`, `way`, `swap`, `feed`, `run`), `pan`, `azimuth`, `Round`, `encode`, `decode_gain`, `virtual_ring`, `speaker_dir`; `Room`, `Tap`, `TAPS`, `OPEN`, `Echoes`; `Ear` (`minding`), `Range`, `sum`, the loudness constants; `Top` (`new`, `hold`, `gain`, `held`), `TOP`; `Rates` (`to`, `next`); `bed` (a wide sound begun, all its orders); `render`, `channel`, `level`, `band`, `write_wav`, `Between` (a hearing and its mixer with no device between them); `Order::Out`, `HUSHED`; `Meter` (`new`, `hear`, `steps`, `now`, `all`, `over`), `Loud`, `SILENT`; `BLOCK`, `RATE`; the filters of `dsp`; the crate's own list, `covers` and `living` in it ([what is heard](what-is-heard.md)).

Door sum: `5afdf002`

## In and out

The game's side sends `Order`s through a ring (rtrb, no lock): a point started with its source and its `Placing` (direction in the world's frame, gain, highs kept, how late, how wide it stands to each side, sends to the echoes, to the air round it (`bloom`) and to the deep way, through the body, or one of one's own), moved, driven, stopped; a wide sound (a bed) with four sources and its `Sides`; the head's turn; the room; how much of it all comes out (`Order::Out`, in 30 ms: at none nothing is worked out, and all waits where it was). The device's thread asks for blocks of 128 samples, channels interleaved in WAVE order. Which ears for a device: what it says it is, the player's choice over it (`aloud/found.rs`, [what is heard](what-is-heard.md)), asked by desk's `aloud.rs` when it opens the device; another is set by `Hearing::set_ears` (the player's setting, headphones or speakers; the Audio Tuner's, which of the three heads).

## How it is built

24 points, 16 beds of 4 streams. All is made and mixed at 48 kHz, and brought to the device's own rate as it goes out (`rates.rs`): till 2026-12-24 a device at 44.1 heard all that is made here 8 % low. A voice taken from what still sounds dies away in one of six spare points, not cut (a kawoosh takes five at once). A point is late by a delay line (skipped when not late; 2.6 s at the most, `LATEST`); a ship going by is played as much faster or slower as it is heard higher or lower (`Placing::pitch`, `Bent`), eased from one telling to the next, dulled by a one-pole, then for speakers panned between the two nearest (VBAP by pairs, 2.0 to 7.1), for headphones through a model of the head: late and shadowed at the far ear (Woodworth, Brown and Duda), the ear's shape behind and above (a shelf and a notch); three sets of ears (`HEADS`). Beds and the echoes go round the ear in the first order (W, X, Y, Z), turned with the head, decoded in phase to the speakers or to nine virtual ones heard through the head's model. The echoes: 12 first taps from a line, the tail by eight lines mixed by a Hadamard (lengths prime, 31 to 89 ms). **Wide points**: a sound that stands wide before one (a gate near by) is heard from its middle, all of it, and from its flanks what makes the one side unlike the other: the same turned about by its pitches (`Turned`), put on at the one and taken off at the other. The two together are what it was, and nothing is late in it; far off, it is one place again. (Till 2026-12-25 its flanks went through rows of short delays, which rang like a can.) **A recording** (`as_is`) is heard as it was made: no ear's colour is put on it, but the head's shadow as it is to a side. **Bloom** (`Bloom`): what a wood gives back of a point's sound, from all sides, dull, dense from some 30 ms on, over in a second, its lines straying all the time so that no note rings on; sent by what lives, the land, water and steps alone, by how thick the woods round one are ([the air and the woods between](what-is-heard.md)). Till 2026-12-29 it was the air close round a sound, within 60 ms, that no row used since the 25th: it was half of what made the jumper and the gate sound in a can. **No row has any of its own**; its figure is still in the tuner. The ride through the wormhole ([the ride heard](the-ride-heard.md)) is mixed beside all of it and says how much of the world is let through. The deep way: a fourth-order low-pass at 100 Hz to the subwoofer, or to the mains. **The top** (`top.rs`): what would come out over −1 dB, between two samples too, is seen 3 ms before it is heard, and all is brought down with it by as much, smoothly, then let up in some 0.1 s; nothing is ever cut flat, and what is under comes out as it was.

Loudness (`Ear`): what the ear is used to (what lasts round it, up in 1.2 s, down in 12) comes out at −30 dBFS; a dB louder in the world comes out 0.4 dB louder (Night 0.3, Cinema 0.55), six tenths of that over −21, never over −9. **What one minds** (the gate's machines and its DHD, `minding`) is heard as if one were used to 58 dB at the most: a wind no longer lets a kawoosh down, nor hides a key. Every source is kept at −12 dBFS over its loudest tenth of a second for a gain of one.

The meter (`meter.rs`, 2026-12-23): how loud what comes out is, as others measure it (ITU-R BS.1770-4, EBU R 128): the whole in LUFS, its quiet left out by the two gates; how far its quiet stands from its loud (LU); its loudest 0.4 s and 3 s; its true peak, looked for between the samples too (dBTP). A stretch of it alone (`over`), or its last moment (`now`). Measured by whoever renders; the game itself never runs it.

For a tool, never the game: the spectrum (`spectrum.rs`), a level a sixth of an octave from 34 Hz up, held or as columns in time, and how alike two stretches are at the most (`most_alike`: a loop is like itself).

## What is modular

Another layout: its speakers' angles in `ears.rs`, and which of a device's channels they are (`Layout::on`). Another set of ears: a `HeadSet`. A third order round the ear, or measured ears (HRTF), go in `ears.rs` alone.

## What must hold

- A wide sound begun again while the one before is still heard dies away under it, no hole between: `a_wide_sound_begun_again_leaves_no_hole`; but out of the wormhole nothing is left of the world before: `nothing_of_the_world_one_left_is_heard_on_the_other_side`.
- Through headphones a sound on the right comes first and louder there: `headphones_hear_a_sound_on_the_right_first_and_louder_there`.
- On speakers a point is between the two nearest, its lows go to the deep one: `speakers_place_a_point_between_the_two_nearest_and_lows_go_to_the_deep_one`.
- A huge sound is loud, then the ear is used to it, and hears the quiet again in a minute: `a_huge_sound_is_loud_and_then_the_ear_is_used_to_it`.
- What is over leaves its point free, from however far it came: `a_sound_that_is_over_leaves_its_point_free`.
- A gate is wide near by and one place far off: `a_gate_is_wide_near_by_and_one_place_far_off`.
- Silenced, it goes quiet with no click and comes back from where it was: `silenced_it_goes_quiet_with_no_click_and_comes_back_from_where_it_was`.
- Nothing comes out over −1 dB, it is let up again, and what is under is untouched: `nothing_stands_over_a_decibel_under_the_most_and_it_is_let_up_again`, `what_is_under_the_top_comes_out_as_it_went_in`, `a_sharp_blow_is_held_wherever_it_falls`.
- A device of another rate hears every pitch as it was made: `a_device_of_another_rate_hears_every_pitch_as_it_was_made`.
- A voice taken from a sound lets it die away: `a_voice_taken_from_a_sound_lets_it_die_away`.
- Every point, every bed, the echoes: a minute of it in under 5 % of a core, with no gap and no click: `a_full_scene_plays_with_no_gap_under_a_twentieth_of_a_core`.

- The meter reads a known tone right, and quiet beside it does not count: `a_known_tone_is_read_right_and_quiet_beside_it_does_not_count`; how far quiet stands from loud: `how_far_quiet_stands_from_loud_is_read_right`; a peak between two samples: `a_peak_between_two_samples_is_seen`; a loop is like itself, what is made anew is not: `a_loop_is_like_itself_and_what_is_made_anew_is_not`; a stretch alone, and the last moment: `a_stretch_is_told_apart_from_the_rest_and_the_last_moment_by_itself`.

## Why so

The browser's nodes (today's) cost a node an idea and run on the browser's clock; here all is ours, in one loop with no memory asked. First order round the ear is cheap and turns with the head; points get the head's model in full, where it is heard best. rtrb (MIT or Apache): a ring between two threads without a lock.

## Cost

Timed alone, no other game open, 2026-12-23, and again on the 24th with the top held: no figure moved but the wood's, 1.7 where it was 2.7; the whole scenes and quiet again on the 27th, eight sounds at once through the ears (`Ways`) (`cargo run --profile live -p sound --example cost`, in a turn with `--timing`): per cent of one core, the least of five times 4 s of sound.

| | Headphones | Two speakers | 7.1 |
|---|---|---|---|
| Nothing playing | 0.46 | 0.28 | 0.33 |
| A point: a recording; leaves; the wind | 0.09 to 0.12 | 0.05 to 0.08 | 0.08 to 0.10 |
| A point: a song; a caw; a brook; a coo; the jumper | 0.14 to 0.30 | 0.09 to 0.25 | 0.12 to 0.28 |
| A point: three crickets, or three frogs | 0.35 to 0.37 | 0.29 to 0.32 | 0.32 to 0.35 |
| A wide sound: leaves, the sea, surf, the wind | 0.16 to 0.22 | the same | the same |
| A wide sound: a river; cicadas | 0.51; 0.64 | the same | the same |
| A wide sound: frogs; crickets; bees | 1.13; 1.24; 1.31 | the same | the same |
| **The full scene of its test** (24 points, 8 wide sounds, the echoes) | **4.2** | 3.7 | 4.0 |
| A wood at dawn by a brook, as the game has it, its trees near on the 27th | 1.5; 1.8 on the 29th, a wood giving back what sounds in it | 1.3; 1.6 | 1.4; 1.7 |

- **The test's aim, 5 % of a core, holds, with some 0.8 % to spare since the 27th**: its test takes 2.49 s a minute through headphones, still the dearest way out (2.91 before), and 2.39 in 7.1; 3.0 at the most. It passes alone and fails on a busy machine (3.6 to 3.9 s a minute at 79 % of other work): run it in a turn with `--timing`. What is proposed to the owner: leave the aim at 5 %.
- **A point costs 0.1 to 0.4 %, 0.2 as a rule.** Sixteen more than the 24 there are would take some 3 %: over the aim. What a step wants more of is found in the wide insects, frogs and bees: each costs as much as five to eight points, for being twelve callers and more on four sides (what the sound's plan makes of them as near callers, S6, takes their place).
- **Quiet costs no more than nothing playing**: no slowing of the processor by numbers near nought was found.
- The game's side, what is heard worked out and sent: 8 µs a beat. The meter, on two channels: 0.16 %.

No memory asked in `block`.

### How loud the game is

`desk --example half_hour`: thirty minutes as the game tells its sound of them, through headphones, the player's volumes at their most: a wood at dawn, a plain, a flight in the jumper, a desert at noon, a shore, a jungle at night, and between them four gates dialled and walked through. On flat land of one biome each. Set to what the owner chose on 2026-12-24 (−23 LUFS, no peak over −1 dB); measured again on 2026-12-29, after [the pass over every sound but the gate's and the ships'](../../../docs/rust-plan/21-the-sound/11-held-to-the-real-thing.md):

| | Whole, LUFS | Quiet to loud, LU | Loudest 0.4 s | Loudest 3 s | True peak, dBTP |
|---|---|---|---|---|---|
| Night | −23.9 | 11.6 | −16.7 | −18.4 | −4.9 |
| **Normal** | **−23.7** | 13.2 | −13.3 | −15.0 | −4.5 |
| Cinema | −22.8 | 16.0 | −10.3 | −12.0 | −1.3 |

In Normal, part by part (whole, then loudest 0.4 s): the wood −24.1, −18.9; the plain −23.8, −18.9; the flight −20.4, −18.0; the desert −30.6, −25.2; the shore −27.8, −19.9; the jungle at night −32.7, −27.9. Its gate, dialled and gone through: −21 to −24, −13 to −17.

- **Some 10 dB louder than it was**: −34.5 that morning, −31.5 on the 23rd, when the land's voices were not in.
- **A gate is as loud on a windy plain as in a still wood**, within 1.5 dB; it was 12 softer there.
- In an open copy the same evening (world 28, then Chulak): a desert's morning −37 dB by its mean power, a run on its gravel 9 over it, the kawoosh −12, the ride −21, the jumper's seat −29.
- The top holds something down 0.6 % of the time in Normal, 2 % in Cinema: the kawoosh, and what is nearest at dawn.

## State

Works, by its tests; its cost and its loudness measured (the sound's plan, S1; S11 on 2026-12-24, not heard by the owner yet: is it all too loud at once, is the gate). The owner, of the gate and the DHD as they were: "less closed and more wide" (2026-12-24), answered by wide points and bloom; heard on 2026-12-25: the jumper "a bit too "reverby", sound tincanny", the gate's "MUCH closer to the original recordings", answered the same day by width with no delay in it, no bloom on either (the place's own echoes are kept whole), not heard since; the set of ears and the ranges are theirs to choose. The deep way and 7.1 tried by their numbers only.
