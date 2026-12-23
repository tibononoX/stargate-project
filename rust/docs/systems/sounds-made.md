# Sounds made

## Job

The sounds themselves: today's clips read, and those made by code (wind, leaves, the sea, surf, rivers, drones, choruses, animals' phrases, steps on twelve grounds, cloth, breath, keys, beeps, the jumper's engine and ramp); and the table that says each one's level in the world, how wide it is, its ways (the air, the body), its share in the deep way and in the echoes.
**Not its job**: where they are heard from ([what is heard](what-is-heard.md)), mixing ([the sound mixer](the-sound-mixer.md)).

## Owns

- `sound/src/made.rs`
- `sound/src/blown.rs`: the wind's voices proposed, not in the game
- `sound/src/foley.rs`
- `sound/src/calls.rs`
- `sound/src/clips.rs`
- `sound/src/table.rs`
- `sound/tests/made.rs`
- `sound/tests/blown.rs`
- `sound/examples/wind_voices.rs`: each of them beside today's, a file each

**Door**: `Gen` (`fill`, `drive`), `Drive`, `ClipPlay`, the makers (`Wind`, `Leaves`, `Sea`, `Surf`, `River`, `Drone`, `DroneKind`); `blown`: `Blown` (`fill`), `Through` (`in_season`), `ALL`, `OF_COVERS`, `at`, `most`, `pitch`; `Ground`, `GROUNDS`, `HitKind`, `Hit`, `Engine`; `ChorusKind`, `SongKind`, `Call`, `call_of`, `Chorus`, `Phrase`; `Clips` (`read`, `add`, `find`, `seconds`), `decode`, `loudest`; `TABLE`, `Row`, `Family`, `Src`, `Ways`, `row`, `takes`.

Door sum: `b236868e`

## In and out

A `Gen` fills a block (not adds to it) and says whether it goes on; a `Drive` sets what drives it (a wind's speed, an engine's throttle and speed, a chorus's pace). `Clips::read` takes a folder of mp3 (today's 40, `web/src/assets/sounds`), each kept mono at −12 dBFS over its loudest tenth of a second, and says which it could not read. A row of `TABLE` is found by its name.

## How it is built

No heap in a `Gen`: it goes whole to the sound thread. Noise (white, pink, brown) through filters: the wind's body by its speed with a whistle at edges, leaves a hiss by gusts, the sea's swell and surf's breaking by their period, rivers by their bubbles. Animals from today's `life.ts`: 25 kinds of phrase made of notes, 8 kinds of chorus of pulses, each varied by its seed. Steps by a recipe per ground (heel, sole, what lies on it), each a little other each time. Levels at a metre as heard in the world (a chevron's lock 106 dB, a kawoosh 122, a step 66); the gate's from the show.

**The wind's voices, proposed** (`blown.rs`, the plan's S3, 2026-12-23): eleven things the wind blows through (needles, broad and hard leaves, bare twigs, reeds, stiff and soft grass, heather, sand, a rock's edges, a gully), each by two makers: leaves touching, small knocks and scrapes in bunches as a branch trembles; and whirls shed off a stem, whose pitch is 0.2 times the wind's speed over its thickness, so that it climbs with each gust. The plants' numbers are the web game's (`lib/ambience/plants.ts`, from Fégeant 1999 and Bolin 2009); sand's, edges' and gullies' are reasoned. The game plays today's one hiss (`Leaves`): a tool hears these by `Hearing::proposed`, one voice for all the land near, that of most of it.

## What is modular

- **A thing the wind blows through**: its `Through`, its line in `nature`, the covers that have it in `OF_COVERS`; its level by what `tests/blown.rs` prints.

A new sound: a maker in `made.rs` or a recipe in `foley.rs`, and its row. A new animal call: a `SongKind` (or `ChorusKind`) and its notes (or pulses) in `calls.rs`, its figures in `life.rs` (`song`), and the biomes it sings in (`life_of`, its table `earthly` or its alien biome's lines). A recording: its file among today's, its row. The weather's family is kept, empty.

## What must hold

- Each made sound is kept near the nominal level, finite, its peaks bounded: `each_made_sound_is_kept_near_the_nominal_level`.
- Each voice proposed for the wind is as loud as today's leaves, with no click nor stop: `each_is_as_loud_as_todays_leaves_and_has_no_click_nor_stop`; its pitch rises with the wind: `needles_sigh_higher_as_the_wind_rises_and_twigs_lower_than_they_do`; none in a calm: `a_calm_has_none_of_it`; each cover has its own: `each_cover_s_wind_is_its_own_and_a_winter_wood_has_no_leaves`.
- Each clip of the table is among today's: `each_gate_cue_plays_todays_clip_and_each_clip_of_the_table_is_there` ([what is heard](what-is-heard.md)).

## Why so

Made by code, the wind and the water never loop; recordings only where code sounds poor (the gate's machine, kept as today). nanomp3 (MIT or Apache): mp3 read in Rust alone.

## Cost

Reading today's 40 clips: some 0.3 s, once. Each `Gen` a block: not timed alone; within the mixer's.

## State

Works. **The wind's voices proposed wait for the owner's ear, and are not in the game.** Each made sound beside today's: for the owner's ears (not asked). Some animals may sound thin once placed (part 10, "Next").
