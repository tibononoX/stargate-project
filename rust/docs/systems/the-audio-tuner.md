# The Audio Tuner

## Job

A tool of the Ascended Editor (the owner, 2026-12-23: "that'll bring the audio tuner tool to the AE too"; its plan [10](../../../docs/ascended-editor-plan/10-the-audio-tuner.md)): the game's own sound heard in a place of its own, any of the 32 covers at any hour, in any wind and air, one layer of it alone, and drawn from above, each sound where it comes from; beside it, in step, another way of hearing the same place, swapped by a key at one loudness; what comes out measured, and written to a file.
**Not its job**: what is heard, how loud and from where (the game's: [what is heard](what-is-heard.md), [the ways to the ear](the-ways-to-the-ear.md), [the sound mixer](the-sound-mixer.md), [sounds made](sounds-made.md)); the meter, the spectrum, two mixers in step (the mixer's); a proposition made the game's by hand ([a sound proposed](../recipes/a-sound-proposed.md)).

## Owns

- `ascended/src/sounds/mod.rs`
- `ascended/src/sounds/look.rs`
- `ascended/src/sounds/places.rs`
- `ascended/src/sounds/map.rs`
- `ascended/src/sounds/asked.rs`
- `ascended/src/sounds/there.rs`
- `ascended/src/sounds/stands.rs`
- `ascended/src/sounds/scenes.rs`
- `ascended/src/sounds/ways.rs`
- `ascended/src/sounds/proposed.rs`
- `ascended/src/sounds/measured.rs`
- `ascended/src/sounds/strip.rs`
- `ascended/src/sounds/curves.rs`
- `ascended/src/sounds/pictured.rs`
- `ascended/src/sounds/file.rs`
- `ascended/src/tools/sounds.rs`
- `ascended/src/tools/sounds/ways.rs`
- `ascended/src/tools/sounds/one.rs`
- `ascended/tests/sounds.rs`
- `ascended/examples/two_ways.rs`: how loud each cover is, by its cover and as it was heard before, layer by layer
- `ascended/tests/sounds_compared.rs`

And the propositions, `ascended/sounds/<layer>/<letter>.json`, with `hides` and `night` beside the layers: A of the leaves, the water, what hides and the night's callers, each the game as it was before that family's voices went in.

**Door**: in the editor, Windows › Tools › Audio Tuner: its tab, and "Sound" over the View; by orders, `sound` and `sounds` ([a copy driven](a-copy-driven.md)); with no window, `ascended --hear=<file>`. In the crates: `Views::want_sounds`, `Views::place`; `ascended::sounds::Sounds` (`frame`, `frames`, `beat`, `ui`, `ask`, `said`, `settled`, `kept`, `walk`, `moved`, `unplayed`), `sounds::look` (`Look`, `Mark`, `Figures`, `LAYERS`), `sounds::places` (`By`, `Small`, `Set`, `set`, `of`, `biome_of`, `sun`, `hour_of`, its lists), `sounds::map` (`Seen`, `in_head`, `lean`, `side`), `sounds::there` (`Told`, `Doing`, `Kept`, `By`), `sounds::ways` (`Ways`, `matched`, `Matched`), `sounds::proposed` (`read`, `of`), `sounds::measured` (`Measured`, `Checks`), `sounds::file` (`Asked`, `alone`).

Door sum: `0f58bf99`

## In and out

In: what is asked (`Look`: by its tab, by orders, by the mouse and the keys over the View); the recordings the world's view has read; the world opened, for its voices' seed, and for its place where that is what is heard. Out: the default device, by a mixer of its own; its map; what it keeps in the editor's state; in words, what is heard (`said`).

## How it is built

**A place** (`places.rs`) is told to the game's `Hearing` as desk tells it a world, by desk's own rules: flat land, the ear 1.7 m over it, a sea, a brook, a pond, a lake where they are asked (the lake 400 m across: a breeze raises no waves to lap on the pond's 24). It is heard one of two ways (`By`). **By its cover**, as the game asks its land (`desk::lay::told`, `round::spot_in`, `round::boots`, `cold::Frost`): all it holds, its waters too, is that cover's, its trees and grass, its life, its ground underfoot; under -1 °C its snow lies, under 0.5 its fresh water is ice and silent, under -1.7 its sea. **By a biome** picked (`round`: `cover`, `spot_over`, `ground_of`), all of it, as the game heard a world before its land was asked: by the one of its gate (`biome_of`, from `game_biome`; a cover on no map: that of the first cover it lies beside); no ice there. The sun by the hour at 45° north, with the season's tilt. The world opened is told as desk tells it (`round::There`), its ear where its view's eye was left.

**What is put there** (`stands.rs`): one of six plain things 5 m before the ear (a gate open or at rest, a jumper, two boulders, a DHD at 2 m), a brook's sound 10 m behind it, the same by both ways; one who sings from a place of its own. Told to the hearing as the game's own land tells what stands near (`Around::things`, the shapes' sizes desk's), the gate and the jumper of "Also" with them. **Where to hear it** (`scenes.rs`): 29 places by name, each what an order would ask in its own words, for each family what lets it out, with no animals where the wind or the water is what is judged; a night's by the first seed whose cover has that caller alone.

**Heard** (`mod.rs`): desk's `Aloud`, a second one beside the world's: a hearing, its mixer, the device. The world's own is silenced while its view is not shown, and the tuner's while it is not (`Hearing::silence`): each waits where it was. As a place is taken the ear is used to it at once, in the game it takes 1.2 s up and 12 down. A copy given orders opens no device: all is worked out, nothing played.

**Two ways in step** (`ways.rs`): `Aloud::both` has two hearings told the same place each beat, each with its mixer, both mixed always; which is let out is one flag the sound thread reads, crossed over in 30 ms. The first is heard by what the game has (`sound::own`, `rust/saved/` laid over), the second by that, a proposition, and the figures tried. Their calls and steps are dealt by the same streams, so one is swapped for the other at the same moment of the same wind (a recipe's own flutter apart: today's hiss has one). `there.rs` is what each is told, the same for both and for a place heard with no device.

**A proposition** (`proposed.rs`): `ascended/sounds/<layer>/<letter>.json`, looked at each frame and read again, off the frame, once it is saved; a wrong one stays as it last was. Numbers laid over the game's, a recording, or a family's voices left out (`without`: `Own::without`), heard then as before the game had them. Whose it is (`Whose`): a layer's; what hides a sound, which takes from every layer; the night's callers, three layers at once.

**One loudness** (`matched`): the place kept whole (`Kept`: a cover by what is asked of it, the world opened by its ring), heard by both ways with no device, their layers alone, a minute of it (the wind comes in gusts of a quarter of a minute: over 16 s, till 2026-12-24, one could fall in a lull and the two stand 6 dB apart after), each measured in LUFS; the softer is brought up to the louder on its layer alone (`Own::brought`), by one ear, used to what the louder is (`one_ear`), as it is while they are heard: all else comes out the same by both. Again when what is asked changes, once it has been still 0.3 s; beside the frame, some 50 times faster than it plays. **Never of what hides** (`Ways::brings`): how much it takes is what is judged, and matched it would undo itself.

**Measured** (`measured.rs`): what comes out is handed back by the sound thread, and put through the meter, a spectrum 20 times a second, and each two seconds the checks, off the frame. `strip.rs` draws them under the map; `pictured.rs` the same as a file; `file.rs` writes a minute of the place kept: each way's sound, one picture, the figures.

**A layer alone** (`sound::layers`): a gain by layer on what the hearing sends, 1 or 0. What is silenced is worked out as ever, so the ear stays used to the whole and the one alone is as loud as it was.

**The map** (`map.rs`) is what the hearing tells of itself (`Hearing::told`), nothing worked out again: a dot a sound at a place, by its level; a wide one an arc a side, by the side's share, round the ear what comes from above. The land under it is what the sound is told of it.

## What is modular

- **A wind, an hour, an air, how rich a life**: its line in `places.rs`; the tab and the orders have it by its words.
- **A proposition**: its file ([a sound proposed](../recipes/a-sound-proposed.md)); a figure one may propose, its line in `sound::own` `FIGURES`, or its name in `Nature::with`.
- **A place to hear a family in**: its line in `SCENES`, in an order's words; a thing that stands before the ear, its name in `BETWEEN` and its shape in `stands::thing`; who sings, its line in `SINGERS`.
- **A check**: its figure in `Checks`, its line in its words and in the tab.
- **A layer**: `Layer` in `sound/src/layers.rs` and which rows are of it, its line in `LAYERS`, its colour in `map.rs`.

## What must hold

- Every cover at each named hour is heard, by its cover and as the biome its gate gave it: `every_cover_is_heard_at_each_hour_as_the_game_would`; the two are two places: `a_cover_and_the_biome_it_was_heard_as_are_told_apart`; by its cover it is told as the game's own land is: `a_place_heard_by_its_cover_is_told_as_the_land_is`, `its_ground_and_its_brook_are_the_lands`; a wood wakes at dawn, nothing calls on the ice: `a_wood_wakes_at_dawn_and_nothing_calls_on_the_ice`.
- What is heard at the left is drawn at the left, by the mixer's own ears: `what_is_heard_at_the_left_is_drawn_at_the_left`.
- One layer alone is the only one played, as loud as among the others: `one_layer_alone_is_the_only_one_played` and [what is heard](what-is-heard.md)'s own.
- A water is heard where it lies, however narrow: `a_water_is_heard_where_it_lies`.
- The two ways come out at one loudness: `the_two_ways_come_out_at_one_loudness`; what is tried is the other way's alone, today's as the game has it: `what_is_tried_is_the_other_ways_alone`.
- A file saved is heard within two seconds, a wrong one stays as it was: `a_file_saved_is_heard_within_two_seconds_and_a_wrong_one_stays_as_it_was`; those in the repository can be heard: `the_propositions_there_are_can_be_heard`.
- A known tone is told as it is, a gap and a click are found: `a_known_tone_is_told_as_it_is`, `a_gap_and_a_click_are_found`; a tone is a line at its pitch in the picture: `a_tone_is_a_line_at_its_pitch`.
- A of each family is the game without its voices and nothing else, and is never written for the game: `the_propositions_there_are_can_be_heard`, `a_family_left_out_is_heard_as_before_it_was_there`.
- Water behind a thing is softer than with nothing hiding it, as loud once one is past it: `what_stands_between_takes_some_of_the_water_behind_it`; that is never matched away: `what_hides_is_heard_at_its_own_loudness`; what stood near in a world is kept with it: `what_stood_near_is_kept`.
- Every place lets out what it is for: `every_place_lets_out_what_it_is_for`, `every_scene_is_words_the_tuner_has_and_is_known_again`, `each_voice_of_the_winds_has_its_place`, `a_night_s_place_has_the_caller_it_is_for`; the brook is on its bank, where the map draws it: `the_brook_is_heard_from_its_bank`; the night's callers stand somewhere: `the_nights_callers_have_places_of_their_own`.
- An edge is crossed by walking: `an_edge_is_crossed_by_walking`; a cover is written with no window: `a_cover_is_written_with_no_window`.
- Every choice of its tab can be asked for by its words: `every_choice_has_its_words`; it is heard again as it was kept: `it_is_heard_again_as_it_was_kept`.

## Why so

A second copy of the sound's rules would drift from the game's, and what was judged in it would not be what the game plays. In the game a place is heard only by going there at that hour, and never one layer of it alone, nor two ways one after the other at the same moment.

## Cost

Nothing in the game or in a player's build. In the editor: nothing until it is opened; then two hearings and two mixers as the game's own, and what comes out measured beside the frame. With no window, both ways of a wood heard, measured and drawn, 20 s of them, in 3.2 s.

## State

AS1 (2026-12-23) and AS2 (2026-12-24) are all there, and since that day a cover is heard by its own line ([the sound that follows the land](../../../docs/rust-plan/21-the-sound/09-what-was-built.md#what-s2-does)), and the wind's voices, water, what hides and the night's callers, first shown here as propositions, are in the game: A of each is the game without them, as it was before (the owner, that day: "Yes, as before"). What is left is the owner's ear on the four of them. One cover's own line cannot be saved yet. Still one wind; the opened world's own season, none on a cover's own place but the one asked.
