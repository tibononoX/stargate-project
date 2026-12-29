# Sounds made

## Job

The sounds themselves: today's clips read, and those made by code (wind, leaves, the sea, surf, rivers, drones, choruses, animals' phrases, keys, beeps); and the table that says each one's level in the world, how wide it is, its ways (the air, the body), its share in the deep way and in the echoes.
**Not its job**: where they are heard from ([what is heard](what-is-heard.md)), mixing ([the sound mixer](the-sound-mixer.md)), the jumper ([the jumper heard](the-jumper-heard.md)), the wormhole from inside ([the ride heard](the-ride-heard.md)), one's own steps, clothes and breath ([the body heard](the-body-heard.md)), how a recording is tidied ([the recordings](the-recordings.md)), what is proposed beside them ([sounds proposed](the-lands-voices.md)).

## Owns

- `sound/src/made.rs`
- `sound/src/foley.rs`
- `sound/src/calls.rs`
- `sound/src/clips.rs`
- `sound/src/table.rs`
- `sound/examples/textures.rs`: every lasting sound bare, and a boot on each ground, a file each, to be held against the real thing
- `sound/tests/made.rs`
- `sound/tests/gates.rs`: what is heard of the gate held to its recordings

**Door**: `Gen` (`fill`, `drive`), `Drive`, `ClipPlay`, the makers (`Wind`, `Leaves`, `Sea`, `Surf`, `River`, `Drone`, `DroneKind`); `Ground`, `GROUNDS`, `HitKind` (`Shift`: the jumper's drive going over to another mode), `Hit`; `ChorusKind`, `SongKind`, `Call`, `call_of`, `Chorus`, `Phrase`; `Clips` (`read`, `add`, `take`, `made`, `find`, `seconds`), `decode`, `loudest`; `TABLE`, `Row` (`as_is`), `Family`, `Src`, `Ways`, `row`, `takes`.

Door sum: `f616c479`

## In and out

A `Gen` fills a block (not adds to it) and says whether it goes on; a `Drive` sets what drives it (a wind's speed, how hard an engine strains, the air presses on it and how far up it is wound, a chorus's pace). `Clips::read` takes a folder of mp3 (today's 40, `web/src/assets/sounds`), each [tidied](the-recordings.md) and kept mono at −12 dBFS over its loudest tenth of a second, and says which it could not read. A row of `TABLE` is found by its name.

## How it is built

No heap in a `Gen`: it goes whole to the sound thread. Noise (white, pink, brown) through filters: the wind ([its own](the-lands-voices.md)), leaves a hiss by gusts, the sea's swell and surf's breaking by their period, rivers by their bubbles. Animals from today's `life.ts`: 25 kinds of phrase made of notes, 8 kinds of chorus of pulses, each varied by its seed. Levels at a metre as heard in the world (a chevron's lock 106 dB, a kawoosh 122, a step 60); the gate's from the show.

**The gate and the DHD** are their recordings, each as it is, and nothing else (the owner, 2026-12-25: "needs to be MUCH closer to the original recordings, like much closer"). What was made under them on 2026-12-24 (a chevron's clack and weight, the kawoosh's blow and spray, the pool's glints, the keys' stone) is gone. The place they stand in sends them back, dulls and hides them as it does any other sound (the owner, 2026-12-25: "reverb and echo properly depending on the environment, like other sounds"). The open water's one recording is heard from three places of the ring at once, each at another moment of its 42 s (`WATER` in `events.rs`): as wide as the ring, with nothing done to it.

The wind through what grows (`Leaves`, one hiss), the river, the surf and the sea here are the plain ones: where the land has a voice of its own for them, as the game's has everywhere, they are [the land's voices](the-lands-voices.md).

## What is modular

A new sound: a maker in `made.rs` or a recipe in `foley.rs`, and its row. A new animal call: a `SongKind` (or `ChorusKind`) and its notes (or pulses) in `calls.rs`, its figures in `life.rs` (`song`), and the biomes it sings in (`life_of`, its table `earthly` or its alien biome's lines). A recording: its file among today's, its row. The weather's family is kept, empty.

## What must hold

- What is heard of the gate and the DHD is their recordings, by how much of it is the file and by its pitches, and nothing made with them: `what_is_heard_of_the_gate_is_its_recordings`; the open water too, as wide as the ring: `the_open_water_is_its_recording_and_as_wide_as_the_ring`; wide near by, one place far off: `a_gate_is_wide_near_by_and_one_place_far_off`.
- Each made sound is kept near the nominal level, finite, its peaks bounded: `each_made_sound_is_kept_near_the_nominal_level`.
- Each clip of the table is among today's: `each_gate_cue_plays_todays_clip_and_each_clip_of_the_table_is_there` ([what is heard](what-is-heard.md)).

## Why so

Made by code, the wind and the water never loop; recordings only where code sounds poor (the gate's machine, kept as today). nanomp3 (MIT or Apache): mp3 read in Rust alone.

## Cost

Reading today's 40 clips, tidying them and making the jumper's: 0.33 s, once. Each `Gen` a block: not timed alone; within the mixer's.

## State

Works. Each made sound beside today's: for the owner's ears (not asked). Some animals may sound thin once placed (part 10, "Next").
