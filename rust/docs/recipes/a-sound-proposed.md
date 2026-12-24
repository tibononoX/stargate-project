# A sound proposed

How a layer of the game's sound is heard (the leaves, the water, the birds) is numbers: each sound's row (`sound/src/table.rs`) and, for the wind, water, what hides a sound and the night's callers, the voice of each (`sound/src/blown.rs`, `voiced.rs`). A proposition is other numbers for some of them, a recording in the place of a sound of all round, or a family's voices left out, in a file the Ascended Editor alone reads ([the Audio Tuner](../systems/the-audio-tuner.md)); the game has none of it till it is saved.

1. **Its file**: `ascended/sounds/<layer>/<letter>.json` (`wind`, `leaves`, `water`, `birds`, `insects`, `frogs`, `beasts`, `strange`, `steps`, `gate`, `jumper`, `screens`; and `hides`, what hides a sound, `night`, the night's callers; `a`, `b`, `c`).
   ```json
   {
     "about": "What it is after, in a line",
     "sounds": { "leaves": { "level": 24 } },
     "wind-voices": { "needles": { "whirls": 5, "level": -2 }, "reeds": {} },
     "recorded": { "river": "a brook over stones.mp3" }
   }
   ```
   Only what it changes; the rest stays the game's.
   - `sounds`: a row of the table by its name: `level` (dB at a metre), `width` (m), `air`, `body`, `low`, `echo` (0 to 1). A sound of all round (`wind`, `leaves`, `surf`, `sea`, `river`) has its `level` alone.
   - `wind-voices`: `needles`, `broad leaves`, `bare twigs`, `hard leaves`, `reeds`, `stiff grass`, `soft grass`, `heather`, `blown sand`, `rock edges`, `a gully`. Each is in the game, heard wherever its cover grows: one named here has these numbers in place of the code's.
   - `water-voices`: `running water`, `lapping`, `a sand beach`, `a shingle beach`, `a rocky shore`; `what-hides`: `woods`, `things`; `night-callers`: `cricket`, `bush cricket`, `frog`, `owl`, `nightjar`, `cicada`, `grasshopper` ([the land's voices](../systems/the-lands-voices.md)): the same.
   - All the numbers of a family, to begin from: `cargo run --profile live -p sound --example voices_file water-voices` writes them as the code has them (with no name, the wind's).
   - `without`: a list of those four families (`["wind-voices"]`): their voices are left out, and it sounds as before the game had them; one named beside it is heard alone. The A there is for each: today's, beside what it was. It cannot be chosen "for the game".
   - `recorded`: a file beside it (mp3), for one of the sounds of all round. It is brought to the level its row says.
2. **Heard**: the editor open on the Audio Tuner, "Whose" that layer, "Where to hear it" one of the places that let it out, "Proposition" its letter: heard again within a second or two each time it is saved. X swaps it with today's, at the same moment of the same wind and the same calls; the two are brought to one loudness first, the tab saying how far apart they were (what hides a sound is not: how much it takes is what is judged). A wrong line is said in the tab, and it stays as it last was.
3. **Told and written**, by orders ([driving](driving-an-open-copy.md)): `sound "Woods" "A wind" "only leaves" A` says how loud it is, its pitches, its checks; `sound "Past a jumper" A` puts it in one of its places, by name; `sounds woods.png "Woods" "A wind" A "30 s"` writes both ways' sound, one picture of them by pitch and in time, and their figures. With no window at all: `ascended --hear=woods.png "Woods" "A wind" A "30 s"`.
4. **Chosen by the owner**: "for the game" in the tab writes its numbers to `rust/saved/<family>/`, which the game is built with; its file is then taken away. A recording has to be shipped with the game's own first (`web/src/assets/sounds`, its row in the table), by hand.
   The game tells its sound which cover lies where (the sound's plan, S2): a voice of the wind saved is heard wherever its cover grows.
