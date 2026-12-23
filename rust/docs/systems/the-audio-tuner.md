# The Audio Tuner

## Job

A tool of the Ascended Editor (the owner, 2026-12-23: "that'll bring the audio tuner tool to the AE too"; its plan [10](../../../docs/ascended-editor-plan/10-the-audio-tuner.md)): the game's own sound heard in a place of its own, any of the 32 covers at any hour, in any wind and air, one layer of it alone, and drawn from above, each sound where it comes from.
**Not its job**: what is heard, how loud and from where (the game's: [what is heard](what-is-heard.md), [the ways to the ear](the-ways-to-the-ear.md), [the sound mixer](the-sound-mixer.md), [sounds made](sounds-made.md)); saving or changing anything of the game; propositions, the walk, loudness in LUFS, a minute to a file (AS2, not begun).

## Owns

- `ascended/src/sounds/mod.rs`
- `ascended/src/sounds/look.rs`
- `ascended/src/sounds/places.rs`
- `ascended/src/sounds/map.rs`
- `ascended/src/sounds/asked.rs`
- `ascended/src/tools/sounds.rs`
- `ascended/tests/sounds.rs`
- `ascended/examples/two_ways.rs`: how loud each cover is, by its cover and as it was heard before, layer by layer

**Door**: in the editor, Windows › Tools › Audio Tuner: its tab, and "Sound" over the View; by orders, `sound` ([a copy driven](a-copy-driven.md)). In the crates: `Views::want_sounds`, `Views::place`; `ascended::sounds::Sounds` (`frame`, `beat`, `ui`, `ask`, `said`, `settled`, `unplayed`), `sounds::look` (`Look`, `Mark`, `Figures`, `LAYERS`), `sounds::places` (`By`, `Small`, `Set`, `set`, `of`, `biome_of`, `sun`, `hour_of`, its lists), `sounds::map` (`Seen`, `in_head`, `lean`, `side`).

Door sum: `8a30cd45`

## In and out

In: what is asked (`Look`: by its tab, by orders, by the mouse and the keys over the View); the recordings the world's view has read; the world opened, for its voices' seed, and for its place where that is what is heard. Out: the default device, by a mixer of its own; its map; what it keeps in the editor's state; in words, what is heard (`said`).

## How it is built

**A place** (`places.rs`) is told to the game's `Hearing` as desk tells it a world, by desk's own rules: flat land, the ear 1.7 m over it, a sea, a brook, a pond where they are asked. It is heard one of two ways (`By`). **By its cover**, as the game asks its land (`desk::lay::told`, `round::spot_in`, `round::boots`, `cold::Frost`): all it holds, its waters too, is that cover's, its trees and grass, its life, its ground underfoot; under -1 °C its snow lies, under 0.5 its fresh water is ice and silent, under -1.7 its sea. **By a biome** picked (`round`: `cover`, `spot_over`, `ground_of`), all of it, as the game heard a world before its land was asked: by the one of its gate (`biome_of`, from `game_biome`; a cover on no map: that of the first cover it lies beside), marked "as before" in its list, and asked so by order; no ice there. The sun by the hour at 45° north, with the season's tilt. The world opened is told as desk tells it (`round::There`), its ear where its view's eye was left.

**Heard** (`mod.rs`): desk's `Aloud`, a second one beside the world's: a hearing, its mixer, the device. The world's own is silenced while its view is not shown, and the tuner's while it is not (`Hearing::silence`): each waits where it was. As a place is taken the ear is used to it at once, in the game it takes 1.2 s up and 12 down. A copy given orders opens no device: all is worked out, nothing played.

**A layer alone** (`sound::layers`): a gain by layer on what the hearing sends, 1 or 0. What is silenced is worked out as ever, so the ear stays used to the whole and the one alone is as loud as it was.

**The map** (`map.rs`) is what the hearing tells of itself (`Hearing::told`), nothing worked out again: a dot a sound at a place, by its level; a wide one an arc a side, by the side's share, round the ear what comes from above. The land under it is what the sound is told of it.

## What is modular

- **A wind, an hour, an air, how rich a life**: its line in `places.rs`; the tab and the orders have it by its words.
- **A layer**: `Layer` in `sound/src/layers.rs` and which rows are of it, its line in `LAYERS`, its colour in `map.rs`.

## What must hold

- Every cover at each named hour is heard, by its cover and as the biome its gate gave it: `every_cover_is_heard_at_each_hour_as_the_game_would`; the two are two places: `a_cover_and_the_biome_it_was_heard_as_are_told_apart`; by its cover it is told as the game's own land is: `a_place_heard_by_its_cover_is_told_as_the_land_is`, `its_ground_and_its_brook_are_the_lands`; a wood wakes at dawn, nothing calls on the ice: `a_wood_wakes_at_dawn_and_nothing_calls_on_the_ice`.
- What is heard at the left is drawn at the left, by the mixer's own ears: `what_is_heard_at_the_left_is_drawn_at_the_left`.
- One layer alone is the only one played, as loud as among the others: `one_layer_alone_is_the_only_one_played` and [what is heard](what-is-heard.md)'s own.
- A water is heard where it lies, however narrow: `a_water_is_heard_where_it_lies`.
- Every choice of its tab can be asked for by its words: `every_choice_has_its_words`; it is heard again as it was kept: `it_is_heard_again_as_it_was_kept`.

## Why so

A second copy of the sound's rules would drift from the game's, and what was judged in it would not be what the game plays. In the game a place is heard only by going there at that hour, and never one layer of it alone.

## Cost

Nothing in the game or in a player's build. In the editor: nothing until it is opened; then a hearing and a mixer as the game's own.

## State

AS1 is all there (2026-12-23): what is left of it is the owner's ear on today's sound. 2026-12-24, with the sound that reads the land ([the plan's S2](../../../docs/rust-plan/21-the-sound/06-the-steps.md#what-s2-does), held for the owner's ear): a cover is heard by its own line, the way before it by the biome marked "as before". The two are not brought to one loudness (AS2): a difference of level is part of what is heard. Still one wind, and no season but the one asked.
