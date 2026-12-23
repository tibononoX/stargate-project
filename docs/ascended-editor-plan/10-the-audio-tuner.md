# 10. The audio tuner

**Asked**, the owner, 2026-12-23, of the research on the game's sound: "(that'll bring the audio tuner tool to the AE too)". It is the first step of
[the sound, held against today's games](../rust-plan/21-the-sound.md), which says what will be judged in it. **Proposed that day; not agreed; nothing is
built.** That it comes before any new sound goes in the game is the asking session's reading, from what the owner asked for the ground's textures
([09](09-the-texture-viewer.md)): theirs to confirm.

## What it is

- **Its view**: one more choice over the View, "Sound": the land round the ear from above, the ear in the middle with the way it faces, and **every sound
  drawn where it comes from** as it plays (a point for a thing, a wedge for a patch, a side for a bed), by its family's colour, its size by its level at the
  ear. Under it, what is heard, measured as it plays. The sound is the game's own, by the game's own rules, never a second copy of them.
- **Its tab**, in Tools: the place, the hour and the weather, the layers, the proposition, the measures.
- **Play and stop**, and the output: headphones or speakers, the set of ears, the range (Night, the default, Cinema), as the game has them.

| | What it offers |
|---|---|
| **The place** | A dropdown: the 32 covers, each on a small land of its own with what the cover needs to be heard (a few trees, a brook, a pond, an edge with its neighbour); or a place of the world opened, by its address |
| **The hour, the season** | The sun's hour by a slider, the day of the year; dawn, noon, dusk and midnight by a key each |
| **The weather** | Still; a breeze, a wind, a gale; the warmth; then rain, snow, a storm as the weather's plan brings them |
| **The world** | Its richness of life, none at all, its air (none, thin, ours, thick), its seed: another seed deals other voices |
| **The layers** | Each alone or silenced, by a box each: the bed, the land's amounts (wind's voices, water), the voices by family (birds, insects, frogs, beasts), rare events, one's own steps, the gate; and any single sound of the table alone |
| **The proposition** | Today's, A, B, C, for the family chosen. A proposition is a file of its own that the editor alone reads (a recipe's numbers, or a recording in a folder the game does not ship), heard again when it is saved, so none is in the game before it is chosen |
| **One against another** | A key swaps today's and a proposition at once, at the same place in time; **their loudness matched first**, or the louder one wins by being louder |
| **The walk** | The ear moved by hand on the map, or along a line at a walking pace across an edge of two covers; turned by hand |
| **Levels and curves** | Each sound's row of the table: its level at a metre, its width, its shares of air, body, low and echo; a family's volume; how the level falls with distance, drawn; how a voice's rate turns with the hour and the season, drawn |
| **Where each sound comes from** | The view itself; under the pointer a sound's name, its distance, its level at the ear, what hides it and by how much |
| **Its loudness** | As others measure it: over 0.4 s, over 3 s and since play began, in LUFS; the true peak; the spread between quiet and loud; for the whole and for the layer alone |
| **Its spectrum** | The level by pitch, held over a time one sets; the same as a picture in time (pitch upward, time across), where a loop shows as a pattern and a click as a line |
| **Its checks** | The longest gap, the worst click, the most alike two stretches are (a loop's sign), the level left against right: figures a session can read without ears |
| **Events on demand** | A key for a kawoosh, a jumper overhead, a step towards a perch: to hear the hush and the return |
| **Saved** | A thing at a time ([03](03-tabs.md)): one sound's row, one cover's line, one family's proposition chosen, each in its own file read by the game over its code's numbers |
| **To a file** | A minute of what is heard, with its figures and its picture in time, by one order (`drive.mjs`): how a session checks a sound it cannot hear, and how the owner is sent one |

The web's Sound tester (`web/src/tuner/sound/`) is a list of what was useful, not a model: its scenes by family (calm, weather, violent storms, wind,
water, ice and fire, alien life, under the sea and underground, other airs and home) become places and weathers above; its tabs (Mix, Planet, Weather,
Thunder, Gate, Character, Library) become the layers, the world, and any single sound alone. Thunder and the weather's scenes come with the weather's plan;
the gate's own tuning stays with the gate.

## Its phases

| Phase | What | Done when | Hours |
|---|---|---|---|
| AS1 | **Hear and see.** The view and the tab; the 32 covers as places with today's sound; the hour, the season, the wind, the world; each layer alone; the map of where each sound comes from; play, stop, the output | The owner has heard today's sound of every cover at four hours, and each layer alone; what is drawn on the map is what is heard, and from where (a test: a sound to the left is drawn to the left) | 8 to 12 |
| AS2 | **Compare, measure, keep.** Propositions from files, swapped at matched loudness; the walk; levels and curves; loudness in LUFS, the spectrum and its picture in time, the checks; Saved; a minute to a file by an order | A proposition's file saved is heard within a second or two; the meter reads a known test tone right (a test); a session reads a cover's figures and picture with no window | 6 to 9 |

Guesses. AS1 is what the sound's steps wait for; AS2 is needed before the first family of propositions (S3).

## What it needs of the game

- **The sound's own pieces are there**: scenes are already rendered to a file by the tests, with their level, a band's level, the longest gap and the worst
  click (`rust/sound/src/render.rs`); the mixer, the table and the land's ring are a crate of their own (`rust/sound`).
- **An output in the editor: there already.** Its world's view is heard as the game is, by the game's own door (`desk::heard::Heard`, opened in `ascended/src/view.rs`). The tuner's part is a place and an hour of its own in it.
  No library is added.
- **A door for propositions**: a sound's maker or a cover's line read from a file when the editor asks, as the Texture Viewer does for a layer's paint.
- **A land the sound can ask**: the small lands of the 32 covers want the answers of the sound's step S2 (the cover, the water and the trees at a place).
  Until S2, the tuner plays each cover through today's one biome, which is itself worth hearing once.
- **Loudness in LUFS** is a filter and a sum (the rule is public: ITU-R BS.1770); no library is needed.

## Why it is not the game with a panel

One hears a place in the game only by going there at that hour in that weather, and never one layer alone nor two ways side by side. The tuner is what the
Texture Viewer is to the ground: the thing alone, under conditions one sets, today's beside what is proposed.
