# The Audio Tuner

## Job

A tool of the Ascended Editor (the owner, 2026-12-23: "that'll bring the audio tuner tool to the AE too"; its plan [10](../../../docs/ascended-editor-plan/10-the-audio-tuner.md)): the game's own sound heard in a place of its own, any of the 32 covers at any hour, in any wind and air, one layer of it alone, and drawn from above, each sound where it comes from; one sound's figures tried by bars, heard as they are moved, and saved for the game; what comes out measured, and written to a file.
**Not its job**: what is heard, how loud and from where (the game's: [what is heard](what-is-heard.md), [the ways to the ear](the-ways-to-the-ear.md), [the sound mixer](the-sound-mixer.md), [sounds made](sounds-made.md)); the meter, the spectrum (the mixer's); how what is saved is laid over the code's (`sound::own`, `desk::saved`: [what is heard](what-is-heard.md)).

## Owns

- `ascended/src/sounds/mod.rs`
- `ascended/src/sounds/look.rs`
- `ascended/src/sounds/places.rs`
- `ascended/src/sounds/map.rs`
- `ascended/src/sounds/aside.rs`
- `ascended/src/sounds/asked.rs`
- `ascended/src/sounds/there.rs`
- `ascended/src/sounds/stands.rs`
- `ascended/src/sounds/scenes.rs`
- `ascended/src/sounds/tried.rs`
- `ascended/src/sounds/measured.rs`
- `ascended/src/sounds/strip.rs`
- `ascended/src/sounds/curves.rs`
- `ascended/src/sounds/pictured.rs`
- `ascended/src/sounds/file.rs`
- `ascended/src/sounds/recorded.rs`
- `ascended/src/tools/sounds.rs`
- `ascended/src/tools/sounds/one.rs`
- `ascended/src/tools/sound_map.rs`
- `ascended/tests/sounds.rs`
- `ascended/tests/sounds_placed.rs`

**Door**: in the editor, Windows › Tools › Audio Tuner: its tab, and "Sound" over the View; Windows › Tools › Sound Map, or the two icons by that view's "?": its map beside the View, or in a window; by orders, `sound` and `sounds` ([a copy driven](a-copy-driven.md)); with no window, `ascended --hear=<file>`. In the crates: `Views::want_sounds`, `Views::sounds_aside`, `Views::sounds_shut`, `Views::place`; `View::lends`, `View::sounds_as` (`Its`), `View::runs`; `ascended::sounds::Sounds` (`frame`, `frames`, `beat`, `ui`, `ask`, `said`, `settled`, `kept`, `walk`, `moved`, `unplayed`), `sounds::look` (`Look`, `Mark`, `Figures`, `LAYERS`), `sounds::places` (`Small`, `Set`, `set`, `of`, `biome_of`, `sun`, `hour_of`, its lists), `sounds::map` (`Seen`, `in_head`, `lean`, `side`), `sounds::there` (`Told`, `Doing`, `Kept`, `By`), `sounds::tried` (`Tried`), `sounds::measured` (`Measured`, `Checks`), `sounds::file` (`Asked`, `alone`), `sounds::recorded` (`Recorded`, `of` and `reads`: the clips, read once for whoever plays them).

Door sum: `048d8ed4`

## In and out

In: what is asked (`Look`: by its tab, by orders, by the mouse and the keys over the View); the recordings the world's view has read; the world opened, for its voices' seed, and for its place where that is what is heard. Beside the world, the world's own sound, lent by its view. Out: the default device, by a mixer of its own, or the world's; its map; what it keeps in the editor's state; in words, what is heard (`said`).

## How it is built

**A place** (`places.rs`) is told to the game's `Hearing` as desk tells it a world, by desk's own rules: flat land, the ear 1.7 m over it, a sea, a brook, a pond, a lake where they are asked (the lake 400 m across: a breeze raises no waves to lap on the pond's 24). It is heard as the game asks its land (`desk::lay::told`, `round::spot_in`, `round::boots`, `cold::Frost`): all it holds, its waters too, is that cover's, its trees and grass, its life, its ground underfoot; under -1 °C its snow lies, under 0.5 its fresh water is ice and silent, under -1.7 its sea. Its world is of the biome a gate there would give it (`biome_of`, from `game_biome`; a cover on no map: that of the first cover it lies beside). The sun by the hour at 45° north, with the season's tilt. The world opened is told as desk tells it (`round::There`), its ear where its view's eye was left.

**What is put there** (`stands.rs`): one of six plain things 5 m before the ear (a gate open or at rest, a jumper, two boulders, a DHD at 2 m), a brook's sound 10 m behind it; one who sings from a place of its own. Told to the hearing as the game's own land tells what stands near (`Around::things`, the shapes' sizes desk's), the gate and the jumper of "Also" with them. **Where to hear it** (`scenes.rs`): 29 places by name, each what an order would ask in its own words, those of the wind, of water, of what hides a sound, of the night, with no animals where the wind or the water is what is listened to; a night's by the first seed whose cover has that caller alone.

**Heard** (`mod.rs`): desk's `Aloud`, a second one beside the world's: a hearing, its mixer, the device. The world's own is silenced while its view is not shown, and the tuner's while it is not (`Hearing::silence`): each waits where it was. As a place is taken the ear is used to it at once, in the game it takes 1.2 s up and 12 down. A copy given orders opens no device: all is worked out, nothing played.

**Beside the world** (`aside.rs`, `tools/sound_map.rs`): the map in a tab of its own, docked at the right of the View, half of its width each (`Dock::show`), or in a window, drawn again with every frame of the editor's. Its N is the compass's (`there::north`): a world's chart leans from the north. It opens on the world opened, as loud and by the ears the player has set the game's (`Look::as_set`), and that is no copy of it there: the view's own `Heard` is lent (`View::lends`), so what is drawn is what the world plays, the gate's cues, the jumper and one's steps with it, turned as one's eye, by the world's own hour, wind and air (`Sounds::flown`); the layers, the volume and the figures tried are asked of it, and it is given back as saved (`Heard::given_back`) once the tab is shut or behind another. Another place chosen is heard by the tuner's own hearing, the world silent meanwhile (`Its::Hushed`). In a copy given orders the view has no sound: one is lent that no device plays. Narrow, the levels lie under the map, and the measures only where there is height for them.

**By what it is heard** (`tried.rs`): what the game has (`Own::game`, `rust/saved/` laid over it as desk does), and over that the figures tried by the bars of "One sound", from the next beat on. Saved, a row's figures are written to `rust/saved/sounds/`, read again, and no longer tried; "Back to the game's" lets go of them. `there.rs` is what the hearing is told, the same heard live and for a place kept (`Kept`: a cover by what is asked of it, the world opened by its ring) and heard with no device.

**Measured** (`measured.rs`): what comes out is handed back by the sound thread (`Aloud::handing_back`), and put through the meter, a spectrum 20 times a second, and each two seconds the checks, off the frame. `strip.rs` draws them under the map; `pictured.rs` the same as a file; `file.rs` writes a minute of the place kept: its sound, its picture, its figures.

**A layer alone** (`sound::layers`): a gain by layer on what the hearing sends, 1 or 0. What is silenced is worked out as ever, so the ear stays used to the whole and the one alone is as loud as it was.

**The map** (`map.rs`) is what the hearing tells of itself (`Hearing::told`), nothing worked out again: a dot a sound at a place, by its level; a wide one an arc a side, by the side's share, round the ear what comes from above. The land under it is what the sound is told of it.

## What is modular

- **A wind, an hour, an air, how rich a life**: its line in `places.rs`; the tab and the orders have it by its words.
- **A place to hear a family in**: its line in `SCENES`, in an order's words; a thing that stands before the ear, its name in `BETWEEN` and its shape in `stands::thing`; who sings, its line in `SINGERS`.
- **A check**: its figure in `Checks`, its line in its words and in the tab.
- **A layer**: `Layer` in `sound/src/layers.rs` and which rows are of it, its line in `LAYERS`, its colour in `map.rs`.

## What must hold

- Every cover at each named hour is heard: `every_cover_is_heard_at_each_hour_as_the_game_would`; told as the game's own land is: `a_place_is_told_as_the_land_is`, `its_ground_and_its_brook_are_the_lands`; a marsh has its frogs: `a_marsh_has_its_frogs`; a wood wakes at dawn, nothing calls on the ice: `a_wood_wakes_at_dawn_and_nothing_calls_on_the_ice`.
- What is heard at the left is drawn at the left, by the mixer's own ears: `what_is_heard_at_the_left_is_drawn_at_the_left`.
- One layer alone is the only one played, as loud as among the others: `one_layer_alone_is_the_only_one_played` and [what is heard](what-is-heard.md)'s own.
- A water is heard where it lies, however narrow: `a_water_is_heard_where_it_lies`.
- What is tried is heard at once and is the game's again once let go of: `what_is_tried_is_heard_at_once_and_let_go_of`.
- A known tone is told as it is, a gap and a click are found: `a_known_tone_is_told_as_it_is`, `a_gap_and_a_click_are_found`; a tone is a line at its pitch in the picture: `a_tone_is_a_line_at_its_pitch`.
- Water behind a thing is softer than with nothing hiding it, as loud once one is past it: `what_stands_between_takes_some_of_the_water_behind_it`; what stood near in a world is kept with it: `what_stood_near_is_kept`.
- Every place lets out what it is for: `every_place_lets_out_what_it_is_for`, `every_scene_is_words_the_tuner_has_and_is_known_again`, `each_voice_of_the_winds_has_its_place`, `a_night_s_place_has_the_caller_it_is_for`; the brook is on its bank, where the map draws it: `the_brook_is_heard_from_its_bank`; the night's callers stand somewhere: `the_nights_callers_have_places_of_their_own`.
- An edge is crossed by walking: `an_edge_is_crossed_by_walking`; a cover is written with no window: `a_cover_is_written_with_no_window`.
- Beside the View or in its window, the world itself is what is heard, as one looks; another place in its stead silences it; shut, the world's sound is its own: `the_sound_map_hears_the_world_one_flies`. It takes half of the View's width and gives it back: `the_sound_map_lies_beside_the_view`.
- Every choice of its tab can be asked for by its words: `every_choice_has_its_words`; it is heard again as it was kept: `it_is_heard_again_as_it_was_kept`.

## Why so

A second copy of the sound's rules would drift from the game's, and what was judged in it would not be what the game plays. In the game a place is heard only by going there at that hour, and never one layer of it alone. The game's sound alone is there, with nothing beside it: propositions, swapped at one loudness with what the game had, were there on 2026-12-24 and went the next day (the owner: "just have the current sounds, no need for comparison in there").

## Cost

Nothing in the game or in a player's build. In the editor: nothing until it is opened; then a hearing and a mixer as the game's own, and what comes out measured beside the frame. With no window, a wood heard, measured and drawn, 20 s of it, in 1.8 s (2026-12-25).

## State

AS1 (2026-12-23) and AS2 (2026-12-24) are all there, less the comparison, taken out on 2026-12-25 as the owner asked; the map beside the world, or in a window, the same day (AS3). A cover is heard by its own line ([the sound that follows the land](../../../docs/rust-plan/21-the-sound/09-what-was-built.md#what-s2-does)). What is left is the owner's ear. One cover's own line cannot be saved yet. Still one wind; the opened world's own season, none on a cover's own place but the one asked.
