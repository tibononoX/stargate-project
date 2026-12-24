# What is heard

## Job

The game's side of the sound: what plays, from where, and how loud at the ear, sent to the mixer. Each sound's way worked out, the loudest keeping the voices; the wide sounds (wind, leaves, surf, the sea, rivers, choruses, drones) from the land round the ear; each biome's animals by the hour; the gate's cues, loops and ring, the jumper, one's steps, the screens; and desk's hookup: the world read into it each frame, the mixer on the default device.
**Not its job**: the ways themselves ([the ways to the ear](the-ways-to-the-ear.md)), mixing ([the sound mixer](the-sound-mixer.md)), the sounds ([sounds made](sounds-made.md)).

## Owns

- `sound/src/score.rs`
- `sound/src/beds.rs`
- `sound/src/life.rs`
- `sound/src/events.rs`
- `sound/src/layers.rs`
- `sound/src/own.rs`
- `sound/tests/score.rs`
- `sound/tests/events.rs`
- `desk/src/round.rs`
- `desk/src/aloud.rs`

**Door**: `Hearing` (`new`, `world`, `play`, `screen`, `moved`, `drive`, `louder`, `stop`, `playing`, `beat`, `anew`, `set_ears`, `silence`, `told`, `clips`, `frame`, `here`; its fields `levels`, `layers`, `ear`, `ears`, `wind`, `bed_db`, `lasting`, `unplayed`); `layers`: `Layer`, `Layers`, `Told`, `Place`, `Voice`, `Listener`, `World`, `Ticket`, `Levels` (`of`: the player's volume for a family, all of it times its kind); `Land` (`at`), `Patch`, `Water`, `BARE`, `Ring`, `ring`, `DIRS`, `DISTS`, `dir_of`, `Heard`, `NONE`, `Spread`, `heard`, the covers (`trees`, `green`, `shore`, `lake`, `river`, `wet`, `anywhere`); `Life`, `life_of`, `Singer`, `ChorusOf`, `DroneOf`, `Moment`, `activity`, `day_part`, `pace`, `song`; `events`: `of_cue`, `cue`, `clip`, `From`, `GateLoops`, `GateNow`, `Alarm`, `Jumper` (`mode`: its drive going over), `JumperNow` (`up`: how far its engine is wound up; how hard it strains, how hard the air presses), `Body`, `body`, `key`, `beep`, `chat`; desk's `round`: `Round` (`high`), `There` (`of`, `moment`), `ground_of`, `cover`, `spot_over`, `air_of`, `met`; `aloud`: `Aloud` (`of`, `keep`, `set`, `through`, `played`), `ears_for`, `recordings`, `HEAD`.

Door sum: `27b2acfb`

## In and out

The game tells the `Hearing` a world (its biome, kind, life), sounds of the table played from a place on the planet (none: at the ear), and each frame where the ear is and looks, the air, what is round it (`Around`), the land (`Land`, asked east and north of the ear), the moment (the sun's height, warmth, wind) and the spot. It sends `Order`s to the mixer through the ring. `events` turns the game's words into rows and clips: today's cue to clip mapping (`sounds.ts`), the gate's lasting sounds, the jumper, the body's cues on their ground, screens. In desk, `Heard::open` reads today's clips and opens the default device (`Aloud`, by cpal); `beat` reads the world flown over (`round::There`): the chart's place of the eye, its look, the air from the world's pressure and warmth (under its sea, water), the land's coarse heights and its sea, the gate's machine's cues (the field `Dialling.cues`, its last 64), its wormhole, iris and ring, the jumper's power and speed, one's steps a stride apart.

## How it is built

Places are kept in the ear's frame (east, up, north), taken anew past 2 km. Up to 64 sounds counted, 24 voiced: a new one takes the quietest voice if louder at the ear, else it is counted (`unplayed`). Each beat a sixth of the sounds are looked at again (rays), the rest moved along by how far they are; the room again each second; the land's ring (16 ways, 6 to 900 m) each half second. Wide sounds: an area's share falls off with the ground's hush, a line's (a shore, a river) by its nearest distance; the four sides centred on the strongest. All but the wind fade as one goes up. Animals: who sings in each biome as today's `life.ts`, each singer's phrases a Poisson draw by its rate, the hour and season's activity and the richness, from one of its places round the ear (far beasts 0.7 to 3 km). The ear gets used to what lasts (loops and wide sounds), never to a bang nor to the interface. The interface's sounds (the chat's note) go straight to the ears at a set level.

For a tool, never the game ([the Audio Tuner](the-audio-tuner.md)): each sound has its layer (`layers.rs`), one silenced by a gain of none on what is sent, all else worked out as ever; `told` gives all that plays now, its level and its place as the mixer is told them. `silence` stops the way out where it is, for a world that waits (the editor's, not shown).

**By what it is heard** (`own.rs`): a hearing has the table's figures and the code's voices, over which `Own` lays others (`heard_by`): a row's level, width and shares, a voice of the wind for what it blows through, a recording in the place of a wide sound, a layer let out louder. The game's is what was saved in the editor, a thing at a time (`rust/saved/sounds/`, `rust/saved/wind-voices/`), read by desk when it is built (`desk::saved::heard_built`); a game that is open does not read them again. A cover's voice is heard where the land says its cover (`Patch::of`, `Of::Cover`): desk's says its biome today, so only the tuner has them.

## What is modular

A wide sound's level: `Hearing::wide` in `score.rs`, its row's level and what the place gives (the air, how high one is; the surf by how heavy it breaks). Another gate cue: its `CueName` in `rules/src/gate.rs`, its line in `of_cue` (`events.rs`: which row, which clip, from where), its row in `TABLE` and its clip among today's, and the cue in the `ALL` of `tests/events.rs`; desk plays it with no change. Another event: a function in `events.rs`. Another family of wide sounds: its bed, its `Spread`. The weather: its rows, its beds, driven by what it will say.

## What must hold

- The sea is heard on its side, and stays there as the head turns: `the_sea_is_heard_on_its_side_and_stays_there_as_the_head_turns`.
- Every biome with complex life is heard, none without; birds sing by day: `every_biome_with_complex_life_is_heard_none_without_and_its_birds_sing_by_day`.
- A forest's birds call from round the ear by day, and hush at night: `a_forests_birds_call_from_round_the_ear_by_day_and_hush_at_night`.
- What is saved of a sound is laid over its row alone, what is not the sound's is refused: `a_sound_saved_is_heard_by_its_own_figures_and_the_others_by_the_tables`, `what_is_not_the_sounds_is_refused_and_nothing_of_it_laid`; no world is made of it: `a_sound_saved_is_the_hearings_and_no_worlds`.
- One layer alone is as loud as among the others, and they are silent: `one_layer_alone_is_as_loud_as_among_the_others_and_they_are_silent`; what is told is what is heard: `a_call_is_told_as_near_and_as_loud_as_it_is`.
- Each gate cue plays today's clip, each clip of the table is there: `each_gate_cue_plays_todays_clip_and_each_clip_of_the_table_is_there`.
- The gate is heard from its place, its kawoosh over a chevron, its hum hushed by the iris, nothing without air: `the_gate_is_heard_from_its_place_its_kawoosh_over_a_chevron_its_hum_hushed_by_the_iris_and_nothing_without_air`.
- One's own steps and the interface are heard without air, the jumper from outside and aboard: `ones_own_steps_and_the_interface_are_heard_without_air_and_the_jumper_from_outside_and_aboard`.
- Its engine winds up from nothing in 1.5 s and down in 2.2, goes on as it went through a hatch, and stopped, the air over it is still heard: `the_jumper_s_engine_winds_up_and_down`.

## Why so

The game's side asks the world and sends orders; the sound thread only mixes. A device lost: silence, the next looked for every 2 s, all begun anew. cpal (Apache): the devices of each system.

## Cost

Not timed in a world yet: its span is "what is heard" in desk's profile (F8). No memory asked a beat but for a new sound's slot.

## State

Works, by its tests; in desk built and fed, not yet heard in the program. In desk the land's cover is by the biome, not read; steps by the distance walked, not the body's own cues (`sim`'s `Did` is not handed out yet); the SGC's alarms are never asked (no SGC); the breeze's way one number a world, not the planet's winds.
