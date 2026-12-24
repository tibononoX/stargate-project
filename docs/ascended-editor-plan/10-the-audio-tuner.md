# 10. The audio tuner

**Asked**, the owner, 2026-12-23, of the research on the game's sound: "(that'll bring the audio tuner tool to the AE too)". It is the first step of
[the sound, held against today's games](../rust-plan/21-the-sound.md), which says what will be judged in it. **Agreed that day; AS1 begun
2026-12-23.** It comes before any new sound goes in the game (the owner's choice, as for [the ground's textures](09-the-texture-viewer.md)), and right after the Texture Viewer.

## What it is

- **Its view**: one more choice over the View, "Sound": the land round the ear from above, the ear in the middle with the way it faces, and **every sound
  drawn where it comes from** as it plays (a point for a thing, a wedge for a patch, a side for a bed), by its family's colour, its size by its level at the
  ear. Under it, what is heard, measured as it plays. The sound is the game's own, by the game's own rules, never a second copy of them.
- **Its tab**, in Tools: the place, the hour and the weather, the layers, the proposition, the measures.
- **Play and stop**, and the output: headphones or speakers, the set of ears, the range (Night, the default, Cinema), as the game has them.

| | What it offers |
|---|---|
| **The place** | A dropdown: the 32 covers, each on a small flat land of its own; a shore, a brook, a pond and a lake by it, a box each; or the world opened, where its view's eye is. Heard by its own cover; or as a biome, the one the game took for its whole world marked "as before". An edge with a neighbour comes with the walk (AS2) |
| **The hour, the season** | The hour by a slider; dawn, noon, dusk and midnight by a key each; the season by its name, or none, as the game tells its sound today |
| **The weather** | Still; a breeze (the game's, 6 m/s everywhere), a wind, a gale; the warmth; then rain, snow, a storm as the weather's plan brings them |
| **The world** | Its richness of life, none at all, its air (none, thin, ours, thick), its seed: another seed deals other voices |
| **The layers** | One alone, by a dropdown; each silenced, by a box: the wind, leaves, water, birds, insects, frogs, beasts, strange life, one's own steps, the gate (rare events once there are any). A layer alone is as loud as it is among the others: the ear stays used to the whole. Any recording of the table played alone |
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
| AS1, **built** 2026-12-23; the owner has not listened with it yet | **Hear and see.** The view and the tab; the 32 covers as places with today's sound; the hour, the season, the wind, the world; each layer alone; the map of where each sound comes from; play, stop, the output | The owner has heard today's sound of every cover at four hours, and each layer alone; what is drawn on the map is what is heard, and from where (a test: a sound to the left is drawn to the left) | 8 to 12 |
| AS2, **built** 2026-12-24, all there; not heard yet by the owner: the game's new voices beside A, as before | **Compare, measure, keep.** Propositions from files, swapped at matched loudness; the walk; levels and curves; loudness in LUFS, the spectrum and its picture in time, the checks; Saved; a minute to a file by an order | A proposition's file saved is heard within a second or two; the meter reads a known test tone right (a test); a session reads a cover's figures and picture with no window | 6 to 9 |

Guesses. AS1 is what the sound's steps wait for; AS2 is needed before the first family of propositions (S3).

### AS1 as it is built (2026-12-23)

Its page in the systems: [the Audio Tuner](../../rust/docs/systems/the-audio-tuner.md). Opened from Windows › Tools › Audio Tuner; the map is "Sound" over the View.

- **There**: the place (32 covers, or the world opened), heard by its own cover or as a biome, a shore, a brook, a pond, a lake; the hour by a bar and four keys, the season, the wind, the warmth, the
  richness of life, the air, other voices dealt; one layer alone or any silenced, by the tab or a click on its level; one's steps, a gate open, a jumper running; any recording
  of the game's played alone; the ears, the range, the volume; the map, the land under it, what is pointed at said with its distance and what hides it.
- **By order**, silent, for a session: `sound "Woods" "Dawn" "only Birds"` puts the ear there and says what is heard, each sound with its level, its distance and its side.
- **Levels are at the ear, in dB**, as the game reckons them before they are played: the loudness of what comes out, in LUFS, is AS2's.
- **Left for later**: rain, snow and storms (with the weather's plan), the kawoosh and a jumper overhead on demand (AS2, "events on demand").
- **The world's own hour** is the day bar's, in its own view: the tuner's bar and keys are its own places' alone.

### AS2 as it is built (2026-12-24)

- **Two ways at once, in step.** Today's, and another beside it: the same wind, the same calls at the same moment. X swaps them, crossed over in 30 ms.
- **A proposition is a file**, `rust/ascended/sounds/<layer>/a.json` ([how to write one](../../rust/docs/recipes/a-sound-proposed.md)): a sound's figures, the wind's voices, a recording in the
  place of a sound of all round. Heard again as it is saved; a wrong one stays as it last was, what is wrong with it said in the tab.
- **At one loudness**: each way's layer is heard by itself with no device and measured in LUFS, and the softer brought up to the louder; the tab says by how much, a box gives each its own again.
- **The first proposition was** the wind's eleven voices, made by the sound's session (in the game since 2026-12-24: [as before](#as-before-beside-the-game-2026-12-24)). Each cover has its own: a wood broad leaves, or bare
  twigs in winter; meadows soft grass; taiga needles; the desert blown sand.
- **The walk**: another cover past an edge 30 m to the west; "Walk across" goes over it and back at 1.4 m/s; W A S D and the right mouse button move the ear by hand.
- **Levels and curves**: any sound of the table, its figures by bars that change the other way alone, a player's five volumes; its level against distance; a voice's calls by half hour and season.
- **Measured**, under the map: LUFS over 0.4 s, 3 s and since it began, its spread, its true peak; its spectrum held, the two ways' one over the other; the last 20 s as a picture. In the tab, the checks.
- **Saved**: a sound's row, or a proposition chosen, "for the game": `rust/saved/sounds/`, `rust/saved/wind-voices/`. A game that is open hears it once it is built again.
- **To a file**: `sounds woods.png "Woods" "Dawn" A "30 s"` in an open copy, or `ascended --hear=woods.png ...` with no window: each way's sound, one picture, the figures.
- **What the keys do** is behind the "?" of the view's corner, as in every view of the editor (the owner, 2026-12-24); it was drawn over the picture of the last 20 s.
- **Not there, and why**: *one cover's line saved* (the table is there since the sound's S2; next, if the owner wants it); *a step towards a perch* waits for the birds' hush (the sound's plan), a kawoosh and a jumper overhead are there; *a recording chosen* is shipped with the game's own by hand.

### With Game - Sound (2026-12-24)

The owner, that day: "Make sure you're working with Game - Sound to coordinate your efforts on sound". Settled between the two sessions:

- **One way to hold and to write a proposition**: `sound/src/own.rs` and the JSON files above. Game - Sound's own (`proposed.rs`, a few lines of text) goes.
- **Who edits what**: the tuner, its tab and `desk/src/aloud.rs` here; `sound/` there, but for `own.rs`, `two.rs` and `spectrum.rs`.
- **The order**: AS2 is merged (`366e921d`). Game - Sound has fitted `sound/` to it (`3e559216`), with what it proposes there: water, what hides a sound, the night's callers; the blown
  sand heard over a beach's sea is mended. They are shown in the tuner, by this session, with S2's covers and its 4 m brook: **done**, the same day (below). The sound's S2 (each cover and
  river heard where it lies) is in the game since `a19794da`, on the owner's "Put it in" (2026-12-24). S2 alone: the propositions wait for the owner's ear.
- **"Brought to one" is off for what hides**: it is judged by how much it takes, and matched it would undo itself.
- **To judge what hides, by the ear**: a brook 10 m beyond the thing, the ear 5 m on this side, walked past 10 m each way. The things: the gate, open then at rest; the jumper, its long side
  across; a boulder of 1.8 m radius and one of 0.8; the DHD at 2 m, where hardly anything should change. For the woods, a singer 90 m off among trees.
- **"Save for the game" is the owner's hand only**: no session leaves anything in `rust/saved/`.
- **Why A is the louder by itself under trees**, some 10 dB in woods: today's hiss follows the wind at the ear, the voices the wind up in the crowns (Game - Sound's reading). Which is right is for
  the owner to hear, with "Brought to one" on, then off.

### Water, what hides and the night in the tuner (2026-12-24)

- **Whose**: beside the layers, "What hides a sound" and "The night's callers"; the dropdown says which have a proposition. A of each was Game - Sound's voices as it made them, till they went in the game.
- **Where to hear it**: 29 places by name, for each family those that let it out: a voice of the wind each; a brook, a lake's edge, a beach of sand, of shingle, of rock; past each thing;
  a meadow's crickets, warm then cool, a pond's frogs, a jungle's bush crickets, an owl, a nightjar. By order too: `sound "Past a jumper" A`.
- **What stands before one**: a gate open or at rest, a jumper, two boulders, the DHD, a brook's sound 10 m behind it; "Walk past it" goes 10 m to each side and back. A bird 90 m off among trees.
  Drawn on the map by their outlines.
- **The lake** is 400 m across and heard in a light breeze: the pond's 24 m raised no waves, and in a fresher wind the wind itself covers the lapping (26 dB against 24 now).
- **Seen in an open copy**, 2026-12-24: each family in places of its own, both ways by X, the map, the dropdowns. What they sound like nobody has judged: the owner's ear.
- **By its own cover**: the ground under one's steps, the brook as wide as it is, ice in the cold; "as before" is the biome the game took until then.

### As before, beside the game (2026-12-24)

The owner had the four families put in the game unheard ("just improve the sounds and put them in"), so that A and today's became the same sound. Asked what A should be then, the owner: "Yes, as before".

- **A of the leaves, the water, what hides and the night's callers is the game without that family's voices**: as it sounded before they went in, the rest as it is now. X swaps the two, in the same 29 places.
- **A proposition may leave a family out**: `"without": ["wind-voices"]` in its file. Such a one is there to compare with and cannot be chosen "for the game".
- **"Brought to one" listens for a minute**, not 16 s: since the wind comes in gusts, the wind's two ways were left 5 to 6 dB apart.
- **One's steps are whole again**: the game makes a step of a heel and a ball since that day, and the tuner played the heel alone.
- **The season**: the game tells its life one now; "Its own" is the opened world's, and none on a cover's own place, which has no year.
- **Seen in an open copy**, the same day: the four families as before and as they are; over a minute the two within 0.2 dB of each other in five places; what cannot be pressed is dimmed
  (these buttons, and the Planet Viewer's, could be). What they sound like is for the owner's ear.

## What it needs of the game

- **The sound's own pieces are there**: scenes are already rendered to a file by the tests, with their level, a band's level, the longest gap and the worst
  click (`rust/sound/src/render.rs`); the mixer, the table and the land's ring are a crate of their own (`rust/sound`).
- **An output in the editor: there already.** Its world's view is heard as the game is, by the game's own door (`desk::heard::Heard`, over `desk::aloud::Aloud`, which the tuner opens for itself). The tuner's part is a place and an hour of its own in it.
  No library is added.
- **A door for propositions**: a sound's maker or a cover's line read from a file when the editor asks, as the Texture Viewer does for a layer's paint.
- **A land the sound can ask: there** (2026-12-24, with the sound's step S2). The small lands answer what the sound asks, by the rule the game's own land answers
  it: each cover's trees, grass, water, life and ground underfoot. A biome picked answers as before.
- **Loudness in LUFS** is a filter and a sum (the rule is public: ITU-R BS.1770); no library is needed.

## What the code says of today's sound

Read in the code as AS1 was begun (2026-12-23), for whoever judges what is heard there. **It is the way before the sound's step S2, which mends most of it**
([what it does](../rust-plan/21-the-sound/09-what-was-built.md#what-s2-does); in the game since 2026-12-24): with it, a cover is heard by its own line. How it was before is still
to be had: under "Heard as", the biome marked "as before"; by order, `sound "Woods" "as before"` beside `sound "Woods"`.

- **Thirteen of the 25 lists of life are ever played.** The game takes a world's biome from the cover at its gate (`world/src/map/covers.rs`
  `game_biome`): never a swamp, never the strange ones (fungal, lantern, floaters, spires). The eight covers on no map (marsh, swamp forest, bog, mangrove, salt
  marsh, green ribbon, fresh and old lava) sound as the land they lie beside. With S2 each of the 32 has its own.
- **No frogs but by the sea.** Frogs are heard from water alone, and the only water the sound is told of is the sea. With S2: at every fresh water, and on
  a marsh's or a bog's own wet ground.
- **No season, no brook, one wind**: 6 m/s at 10 m everywhere, less by the ground and the trees. The tuner starts so; the rest is a box or a dropdown away. With S2 the brooks are
  there, and ice and snow with the cold; the wind is still one.
- **A brook narrower than the sound's looks is missed**: the land is asked at 112 places, 6 to 900 m off, and a stream of 4 m lies between them. The tuner's brook
  answers for the patch each place stands for, and so does S2.
- **All that sings calls at once as a world is entered**, then each at its own times: every bird's first call is dealt for the first instant (`score.rs`). Heard in the tuner at each
  place taken. With S2 none does: each waits its own time (`living.rs`).
- **Its figures as before, as the tuner gives them, for the calm of a place** (by its cover they are others: `ascended/examples/two_ways.rs` tells both): a wood at dawn 20 dB of wind and leaves, its birds 50 to 58; a savanna at noon 72 dB of grasshoppers and bees,
  without end; a jungle at midnight 77 of crickets. What lasts is that loud all the time: for the ear to judge.
- **The editor's world went on sounding when it was left** (another view shown, another window worked in): its mixer kept playing the last it was told.
  Mended with AS1, by an order that silences the way out, which is also what stops the tuner.

## Why it is not the game with a panel

One hears a place in the game only by going there at that hour in that weather, and never one layer alone nor two ways side by side. The tuner is what the
Texture Viewer is to the ground: the thing alone, under conditions one sets, today's beside what is proposed.
