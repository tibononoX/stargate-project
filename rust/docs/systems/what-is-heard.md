# What is heard

## Job

The game's side of the sound: what plays, from where, and how loud at the ear, sent to the mixer. Each sound's way worked out, the loudest keeping the voices; the wide sounds (wind, leaves, surf, the sea, rivers, choruses, drones) from the land round the ear; each cover's animals, by the hour, where that cover is; the gate's cues, loops and ring, where the jumper's are heard from, one's steps, the screens; and desk's hookup: the world read into it each frame, the mixer on the default device.
**Not its job**: the ways themselves ([the ways to the ear](the-ways-to-the-ear.md)), mixing ([the sound mixer](the-sound-mixer.md)), the sounds ([sounds made](sounds-made.md), [the jumper heard](the-jumper-heard.md), [the ride heard](the-ride-heard.md)).

## Owns

- `sound/src/score.rs`
- `sound/src/score/begun.rs`: how it begins: silent while its world loads, then little by little
- `sound/src/score/sent.rs`: what is said to the mixer, once or again
- `sound/src/score/airs.rs`: the air and the woods between, one's own wind
- `sound/tests/airs.rs`
- `sound/src/score/shut.rs`: what keeps the world from the ear: a cabin's walls, a gate's water
- `sound/src/beds.rs`
- `sound/src/life.rs`
- `sound/src/covers.rs`
- `sound/src/living.rs`
- `sound/src/events.rs`
- `sound/src/layers.rs`
- `sound/src/own.rs`
- `sound/tests/score.rs`
- `sound/tests/events.rs`
- `sound/tests/covers.rs`
- `desk/src/round.rs`
- `desk/src/lay.rs`
- `desk/src/cold.rs`: how warm a place is now, its snow, its ice
- `desk/examples/land_walk/*`: a walk on a real world with no window, heard by its biome and by its land
- `desk/src/heard/cued.rs`: the gate's cues, each heard once
- `desk/src/aloud.rs`
- `desk/src/aloud/found.rs`: what the device is, and what the player chose over it
- `desk/src/taped.rs`: what a copy given orders hears, kept and written

**Door**: `Hearing` (`new`, `world`, `play`, `screen`, `moved`, `goes`, `drive`, `louder`, `stop`, `playing`, `beat`, `anew`, `ride`, `with_one`, `turned`, `about`, `shut_in`, `beyond`, `ear_at`, `own`, `heard_by`, `set_ears`, `silence`, `waits`, `told`, `clips`, `frame`, `here`, `free`, `is_played`; its fields `levels`, `layers`, `ear`, `ears`, `wind`, `bed_db`, `lasting`, `unplayed`); `layers`: `Layer`, `Layers`, `Told`, `Place`, `Voice`, `Listener`, `World`, `Ticket`, `Levels` (`of`: the player's volume for a family, all of it times its kind); `Land` (`at`), `Patch`, `Water`, `Of`, `BARE`, `within`, `REACH`, `UNDERFOOT`, `Ring` (`nearest`, `all`, `flow`, `stands`), `ring`, `asked`, `DIRS`, `DISTS`, `dir_of`, `Heard`, `NONE`, `Spread`, `heard`, `over_area`, `along_line`, the covers (`trees`, `green`, `shore`, `lake`, `breaks`, `river`, `wet`, `anywhere`); `Life`, `life_of`, `Singer`, `ChorusOf`, `DroneOf`, `Moment`, `activity`, `day_part`, `pace`, `song`; `covers`: `COVERS`, `Cover`, `CROWDS`, `Lot`, `lot_of`; `living`: `Living`, `HUMS`; `events`: `of_cue`, `cue`, `through`, `clip`, `drop_falls`, `From`, `Stands` (`upright`), `GateLoops`, `GateNow`, `Alarm`, `Jumper` (`set`, `more`, `does`, `mode`: its drive going over, `gone`), `JumperNow` (`up`: how far its engine is wound up; how hard it strains, how hard the air presses), `More`, `Body`, `body`, `brushed`, `stride`, `key`, `beep`, `chat`, `on_screen`; desk's `round`: `Round` (`new`, `high`, `spot`), `There` (`of`, `moment`), `season_of`, `ground_of`, `boots`, `cover`, `spot_over`, `spot_on`, `spot_in`, `air_of`, `met`; `lay`: `Lay` (`beat`, `at`, `ring`, `underfoot`, `warmth`, `swing`, `whole`), `patch`, `told`, `underfoot`, `number`, `carried`; `cold`: `Year` (`of`), `warmth`, `snowed`, `iced`, `Frost` (`at`); `taped`: `Taped` (`new`, `goes`, `written`), `said`; `aloud`: `Aloud` (`of`, `given`, `keep`, `set`, `through`, `played`, `given_back`), `found::By::ears`, `recordings`, `HEAD`.

Door sum: `38b71cae`

## In and out

The game tells the `Hearing` a world (its biome, kind, life), sounds of the table played from a place on the planet (none: at the ear), and each frame where the ear is and looks, the air, what is round it (`Around`), the land (`Land`, asked east and north of the ear), the moment (the sun's height, warmth, wind) and the spot. It sends `Order`s to the mixer through the ring. `events` turns the game's words into rows and clips: today's cue to clip mapping (`sounds.ts`), the gate's lasting sounds, the jumper, the body's cues on their ground, screens. In desk, `Heard::open` reads today's clips and opens the default device (`Aloud`, by cpal); `beat` reads the world flown over (`round::There`): the chart's place of the eye, its look, the air from the world's pressure and warmth (under its sea, water), the land as its lay was asked, its heights (the map's, lifted as the ground stands under the ear) and its sea, the gate's machine's cues (the field `Dialling.cues`, its last 64), its wormhole, iris and ring, the jumper's power and speed, what the walker's body did, each thing where it did it, on the ground, the boulder or the floor under that foot (`body_heard`).

## How it is built

Places are kept in the ear's frame (east, up, north), taken anew past 2 km. Up to 64 sounds counted, 24 voiced: a new one takes the quietest voice if louder at the ear, else it is counted (`unplayed`). Each beat a sixth of the sounds are looked at again (rays), the rest moved along by how far they are; the room again each second; the land's ring (16 ways, 6 to 900 m) each half second. Wide sounds: an area's share falls off with the ground's hush, a line's (a shore, a river) by its nearest distance; its four sides stay where they are (north, east, south, west of the ear's frame), each its own share, followed over a third of a second. All but the wind fade as one goes up. Animals: each singer's phrases a Poisson draw by its rate, the hour and season's activity and the richness, from one of its places round the ear (far beasts 0.7 to 3 km; a bird's in a tree that stands there: [the animals' voices](the-animals-voices.md)). The ear gets used to what lasts (loops and wide sounds), never to a bang nor to the interface. The interface's sounds (the chat's note) go straight to the ears at a set level.

**The land asked** (`lay.rs`, 2026-12-23): 113 places, underfoot and sixteen ways by seven distances, each told by the rule the land itself is drawn by (`Ground::here`): its cover, its water, its river and how much that carries, what the boots meet; and, for [the land's voices](the-lands-voices.md), how far its nearest river's middle is and how high the ground stands over the water. Two places a frame, those first that the ear has moved the most from for how far they are; none while it stands still. A river counts at a place if it runs within 0.4 of how far the place is, so that no stream slips between two; how loud and how deep it is goes by what it carries, 0.1 to 500 m³/s. By the year's season as it is drawn: water that is ice is silent and walked on as ice, lying snow is walked on as snow and has no grass to rustle; the life and the air have the warmth there now, not its year's mean. A place not at hand yet (from high up, at speed) is `Unknown`: its sea by the coarse map, nobody living there.

**Who lives where** (`covers.rs`, `living.rs`): the 32 covers, a line each of [the plan's table](../../../docs/rust-plan/21-the-sound/04-the-covers.md): its trees and low growth, its ground, its birds, its night's, its beasts, insects, frogs, bees, with today's voices only. A world has three kinds or so of each voice, drawn from its seed, and deals them to its covers: the same bird may live in the wood and on the moor. A singer's places are on its own cover alone; a chorus is as thick as its cover is there; frogs are at fresh water and on wet ground. The worlds whose life is made (undersea, caves, fungal, fronds, lanterns, floaters, spires) keep theirs whatever their covers. A land that names no cover (`Of::Biome`) is heard by its world's biome as before (`life_of`, today's `life.ts`).

For a tool, never the game ([the Audio Tuner](the-audio-tuner.md)): each sound has its layer (`layers.rs`), one silenced by a gain of none on what is sent, all else worked out as ever; `told` gives all that plays now, its level and its place as the mixer is told them. `silence` stops the way out where it is, for a world that waits (the editor's, not shown).

**By what it is heard** (`own.rs`): a hearing has the table's figures and the code's voices, over which `Own` lays others (`heard_by`): a row's level, width and shares, a voice of the wind for what it blows through, of water, of what hides a sound, of the night's callers ([the land's voices](the-lands-voices.md)). The game's has every voice the code has (`Own::game`) and, over them, what was saved in the editor, a thing at a time (`rust/saved/<family>/`), read by desk when it is built (`desk::saved::heard_built`); a game that is open does not read them again. A cover's voice is heard where the land says its cover (`Patch::of`, `Of::Cover`), as desk's does here (`lay.rs`).

**Its season** (`round.rs` `season_of`): by the half of the world one is in, from the land's own latitude (`Lay::south`; not from the gate, whose frame `At::up` is in), and only where the year swings 3 °C or more each way. A winter silences insects and frogs only under 12 °C. As it turns, each chorus follows in a second or two (`lively`), never all at once.

**What is over is let go**: a sound heard once ends by its own length, by the clock `beat` is given, which must only ever go on. Till 2026-12-24 desk gave it one set back twice a second: no step was ever over, and after some twenty of them no bird had a voice left. `Heard` keeps its own.

**Said once, never lost**: where the mixer takes nothing for a while (its device stands still), what is said again each beat is dropped and a quarter of the ring kept for what is said once, which then waits its turn (`owed`); what would be heard once is not kept for later. Who plays it by a device says so at once (`is_played`): else, a device late to wake was taken for none, and all it had missed began together. A hearing nobody ever takes from (a tool's, a test's) goes on telling what would be heard.

**The air and the woods between** (`score/airs.rs`, 2026-12-29), for what lives, the land's, water's and one's steps, **never the gate's, the DHD's or a ship's**: what comes from afar wavers, a sound by itself, its highs more, by how far it is and how hard it blows; in a wood, the trunks and leaves round one give back a dull soft tail of it (`echoes::Bloom`, over in a second), the more of it the farther it calls, none in the open; and one's own way through the air is wind at one's ears (a run, a fall; up to 9 m/s of it, none past 15: nobody goes so fast on foot).

**As a world opens** (`waits`, `score/begun.rs`): nothing is heard while the loading screen is up, the screens' own sounds neither; once all of it is in, it comes little by little over 1.5 s, the ear used to the place from the first. (It began used to a quiet room, and heard the wind some 10 dB too loud for a second or two; and it was heard behind the loading screen: the owner, 2026-12-25, "sound should be heard only once everything loaded".) The trip through the gate has no loading screen: its ride is heard.

**In a cave** (`round.rs` `InCave`): its rock answers the rays, and the outside is shut out by how little day comes in (`shut_by`: ten times less of it is 10 dB, 50 dB at the most, where a cabin is 20), all but the drops that fall in there (`events::drop_falls`, the row `drop`) ([caves made](caves-made.md)).
**Sat in the jumper** (`shut_in`): the world outside comes through its walls, softer and dull, by how far its ramp is up; not one's own steps in it. Behind a gate's water (`beyond`) the same, by far more ([the ride heard](the-ride-heard.md)). The ear gets less used to a ship's own sounds than to the rest (`A_SHIP`): it is to be heard all the time.

**In a copy given orders** no device plays anything: `Aloud::given` hands what is sent to a mixer that `Taped` runs by the frame's clock and keeps, for the orders `sound` and `sounds a.wav` ([a copy driven](a-copy-driven.md)).

**What it is heard through** (`aloud/found.rs`, 2026-12-25): the device says what it is, headphones, a headset or speakers, and how many channels it is set to in the system: two are a pair, three 2.1, four, 5.1, 7.1. Headphones the system takes for speakers are known by their name. Found again whenever another device becomes the default, or its set-up changes. The player may choose instead, among those the device can play (`offered`): no other is listed (the owner, 2026-12-25). Chosen on one device and gone with it, speakers are never played to: it is heard through what there is, the options say so, and they are back when it is. What cannot be found: a 2.1 set on a stereo plug says it is a pair (it shares out the lows itself); a browser says nothing but the channels, so two are a pair of speakers there. (Till then two channels were always taken for headphones: the owner had "very weird results on headphone's mode while on speaker".)

## What is modular

A wide sound's level: `Hearing::wide` in `score.rs`, its row's level and what the place gives (the air, how high one is, the surf as far off as that; the surf by how heavy it breaks). Another gate cue: its `CueName` in `rules/src/gate.rs`, its line in `of_cue` (`events.rs`: which row, which clip, from where), its row in `TABLE` and its clip among today's, and the cue in the `ALL` of `tests/events.rs`; desk plays it with no change. Another event: a function in `events.rs`. Another family of wide sounds: its bed, its `Spread`. The weather: its rows, its beds, driven by what it will say.

Another line of a cover's voices: its row in `covers.rs`, and what would be false there in `each_cover_has_its_own_and_none_what_would_be_false_there`.

## What must hold

- A wood gives back what lives in it, and nothing of the gate or a ship: `a_wood_gives_back_what_lives_in_it_and_nothing_of_the_gate_or_a_ship`; what is far wavers, they do not: `what_is_far_wavers_and_the_gate_and_the_ships_do_not`; one who runs makes one's own wind: `one_who_runs_makes_ones_own_wind_and_a_jump_from_place_to_place_makes_none`.
- Each thing the gate does is heard once, though it was told by the frame before's clock (its shutting behind one was not, till 2026-12-25): `a_gate_is_heard_shutting_behind_whoever_came_and_again_when_it_led_nowhere`; what it did before one came is over: `what_was_done_before_one_came_is_over`. (Taped in an open copy, 2026-12-25: Chulak's gate, P3W-451's on arrival and again after it opened to nowhere, each time its own recording, once.)
- A world opened is heard once it is in, and never louder than it stays: `a_world_is_heard_once_it_is_in_and_never_louder_than_it_stays`.
- The device is taken for what it is, the player's choice wins where the device can, each speaker is given its own channel: `the_device_is_taken_for_what_it_is`, `the_players_choice_wins_where_the_device_can`, `only_what_the_device_can_play_is_offered`, `each_speaker_is_given_its_own_channel`.
- A river on the left is heard on the left, a land without water has no water's sound: `a_river_on_the_left_is_heard_on_the_left_and_a_dry_land_has_no_water`; no stream slips between the places asked: `a_stream_however_narrow_is_met_from_wherever_it_runs`; a marsh's pools do not break as a shore does: `a_marsh_s_pools_do_not_break_as_a_shore_does`; a great river is not a brook: `a_great_river_is_louder_and_lower_than_a_brook`.
- From a wood onto a meadow each is heard where it is: `from_a_wood_onto_a_meadow_each_is_heard_where_it_is`; insects from their grass, frogs from their marsh: `the_meadow_s_insects_come_from_the_meadow_and_the_frogs_from_the_marsh`.
- Each cover has its own life and none what would be false there: `each_cover_has_its_own_and_none_what_would_be_false_there`; a world's covers share its kinds: `a_world_s_covers_share_their_kinds_and_two_worlds_do_not`; a made life stays its world's: `a_made_life_stays_its_world_s_whatever_covers_its_land_has`.
- The sound's covers are the land's, in its order, trees heard where trees stand: `the_sound_has_the_land_s_covers_in_the_land_s_order`; each place is told as it is, its ground underfoot too: `what_a_place_is_told_as`; a frozen river makes no sound, in its half of the planet's cold: `in_the_cold_its_waters_are_ice_and_silent_and_snow_is_walked_on`.
- The sea is heard on its side, and stays there as the head turns: `the_sea_is_heard_on_its_side_and_stays_there_as_the_head_turns`.
- Every biome with complex life is heard, none without; birds sing by day: `every_biome_with_complex_life_is_heard_none_without_and_its_birds_sing_by_day`.
- A forest's birds call from round the ear by day, and hush at night: `a_forests_birds_call_from_round_the_ear_by_day_and_hush_at_night`.
- What is saved of a sound is laid over its row alone, what is not the sound's is refused: `a_sound_saved_is_heard_by_its_own_figures_and_the_others_by_the_tables`, `what_is_not_the_sounds_is_refused_and_nothing_of_it_laid`; no world is made of it: `a_sound_saved_is_the_hearings_and_no_worlds`.
- One layer alone is as loud as among the others, and they are silent: `one_layer_alone_is_as_loud_as_among_the_others_and_they_are_silent`; what is told is what is heard: `a_call_is_told_as_near_and_as_loud_as_it_is`.
- Each gate cue plays today's clip, each clip of the table is there: `each_gate_cue_plays_todays_clip_and_each_clip_of_the_table_is_there`.
- The gate is heard from its place, its kawoosh over a chevron, its hum hushed by the iris, nothing without air: `the_gate_is_heard_from_its_place_its_kawoosh_over_a_chevron_its_hum_hushed_by_the_iris_and_nothing_without_air`.
- One's own steps and the interface are heard without air, the jumper from outside and aboard: `ones_own_steps_and_the_interface_are_heard_without_air_and_the_jumper_from_outside_and_aboard`.
- What is said once reaches a mixer that was behind, in its order: `what_is_said_once_reaches_a_mixer_that_was_behind`; one's left and right bank with the ship (`At::overhead`: `what_is_overhead_is_the_views_own_top`).
- Its engine winds up from nothing in 1.5 s and down in 2.2, goes on as it went through a hatch, and stopped, the air over it is still heard: `the_jumper_s_engine_winds_up_and_down`.

## Why so

The game's side asks the world and sends orders; the sound thread only mixes. A device lost: silence, the next looked for every 2 s, all begun anew. cpal (Apache): the devices of each system.

## Cost

Asking the land, on the game's side: 12 to 15 µs a frame on foot, 40 to 45 flown low at 250 m/s, 0.7 ms the longest (2026-12-24, `land_walk`, timed alone); by a river, how it runs asked too, 15.9 on foot, 111 the longest (2026-12-27); none standing still. The rest is not timed in a world yet: its span is "what is heard" in desk's profile (F8). No memory asked a beat but for a new sound's slot.

## State

Works, by its tests and in open copies, its sound told and written there. **The land is read** (the sound's plan, S2). One's body is heard by its own cues ([the body heard](the-body-heard.md)). The wind is the planet's one wind round the eye (`windOver`, as what grows is moved by it: `Under::wind`), its speed and the way it comes from (`Round::spot`); only a world heard by its biome alone, with no land asked (`spot_over`: the walks of `desk/examples`), has one way of the breeze by its seed. Not there yet: the SGC's alarms are never asked (no SGC).
