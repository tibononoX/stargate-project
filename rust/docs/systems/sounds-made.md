# Sounds made

## Job

The sounds themselves: today's clips read, and those made by code (wind, leaves, the sea, surf, rivers, drones, choruses, animals' phrases, steps on twelve grounds, cloth, breath, keys, beeps); what is made under the gate's and the DHD's recordings; and the table that says each one's level in the world, how wide it is, its ways (the air, the body), its share in the deep way and in the echoes.
**Not its job**: where they are heard from ([what is heard](what-is-heard.md)), mixing ([the sound mixer](the-sound-mixer.md)), the jumper ([the jumper heard](the-jumper-heard.md)), the wormhole from inside ([the ride heard](the-ride-heard.md)), how a recording is made good ([the recordings](the-recordings.md)), what is proposed beside them ([sounds proposed](the-lands-voices.md)).

## Owns

- `sound/src/made.rs`
- `sound/src/foley.rs`
- `sound/src/gates.rs`: what the gate's and the DHD's recordings lack, made under them
- `sound/src/calls.rs`
- `sound/src/clips.rs`
- `sound/src/table.rs`
- `sound/tests/made.rs`
- `sound/tests/gates.rs`

**Door**: `Gen` (`fill`, `drive`), `Drive`, `ClipPlay`, the makers (`Wind`, `Leaves`, `Sea`, `Surf`, `River`, `Drone`, `DroneKind`); `Ground`, `GROUNDS`, `HitKind` (`Shift`: the jumper's drive going over to another mode), `Hit`; `gates`: `Under` (`ALL`, `strokes`), `Stroke`, `Great`, `Pool`; `ChorusKind`, `SongKind`, `Call`, `call_of`, `Chorus`, `Phrase`; `Clips` (`read`, `add`, `take`, `made`, `find`, `seconds`), `decode`, `loudest`; `TABLE`, `Row`, `Family`, `Src`, `Ways`, `row`, `takes`.

Door sum: `494267dd`

## In and out

A `Gen` fills a block (not adds to it) and says whether it goes on; a `Drive` sets what drives it (a wind's speed, how hard an engine strains, the air presses on it and how far up it is wound, a chorus's pace). `Clips::read` takes a folder of mp3 (today's 40, `web/src/assets/sounds`), each [made good](the-recordings.md) and kept mono at −12 dBFS over its loudest tenth of a second, and says which it could not read. A row of `TABLE` is found by its name.

## How it is built

No heap in a `Gen`: it goes whole to the sound thread. Noise (white, pink, brown) through filters: the wind's body by its speed with a whistle at edges, leaves a hiss by gusts, the sea's swell and surf's breaking by their period, rivers by their bubbles. Animals from today's `life.ts`: 25 kinds of phrase made of notes, 8 kinds of chorus of pulses, each varied by its seed. Steps by a recipe per ground (heel, sole, what lies on it), each a little other each time. Levels at a metre as heard in the world (a chevron's lock 106 dB, a kawoosh 122, a step 66); the gate's from the show.

**Under the gate and the DHD** (`gates.rs`, 2026-12-24): their recordings are one channel from the show, with no lows and no highs to speak of, which is a good part of why they sounded shut in. Under each goes what is missing, made: strokes (a note or a breath of air, how it comes and dies, how its pitch goes) for a chevron's lock and clack, the kawoosh (its blow, what is thrown, what is drawn back), the wormhole's end, a blow on the iris, a key, the dome, a dialling refused; each falls with its recording and stays under it. The open wormhole has its pool (`Pool`): water-like glints, over the recording's hum.

The wind through what grows (`Leaves`, one hiss), the river and the surf here are the plain ones: where the land has a voice of its own for them, as the game's has everywhere, they are [the land's voices](the-lands-voices.md).

## What is modular

A new sound: a maker in `made.rs` or a recipe in `foley.rs`, and its row. A new animal call: a `SongKind` (or `ChorusKind`) and its notes (or pulses) in `calls.rs`, its figures in `life.rs` (`song`), and the biomes it sings in (`life_of`, its table `earthly` or its alien biome's lines). A recording: its file among today's, its row. The weather's family is kept, empty.

## What must hold

- What is made under a recording lands with it and stays under it: `what_is_made_lands_with_its_recording_and_stays_under_it`, `each_of_what_is_made_is_as_loud_as_the_others_and_ends_with_no_click`; the open wormhole shimmers: `the_open_wormhole_shimmers_over_its_hum`.
- Each made sound is kept near the nominal level, finite, its peaks bounded: `each_made_sound_is_kept_near_the_nominal_level`.
- Each clip of the table is among today's: `each_gate_cue_plays_todays_clip_and_each_clip_of_the_table_is_there` ([what is heard](what-is-heard.md)).

## Why so

Made by code, the wind and the water never loop; recordings only where code sounds poor (the gate's machine, kept as today). nanomp3 (MIT or Apache): mp3 read in Rust alone.

## Cost

Reading today's 40 clips, making them good and making the jumper's: 0.33 s, once. Each `Gen` a block: not timed alone; within the mixer's.

## State

Works. Each made sound beside today's: for the owner's ears (not asked). Some animals may sound thin once placed (part 10, "Next").
