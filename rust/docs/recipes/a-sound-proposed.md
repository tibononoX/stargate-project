# A sound proposed

How a layer of the game's sound is heard (the leaves, the water, the birds) is numbers: each sound's row (`sound/src/table.rs`) and, for the wind, the voice it has through each thing it blows through (`sound/src/blown.rs`). A proposition is other numbers for some of them, or a recording in the place of a sound of all round, in a file the Ascended Editor alone reads ([the Audio Tuner](../systems/the-audio-tuner.md)); the game has none of it.

1. **Its file**: `ascended/sounds/<layer>/<letter>.json` (`wind`, `leaves`, `water`, `birds`, `insects`, `frogs`, `beasts`, `strange`, `steps`, `gate`, `jumper`, `screens`; `a`, `b`, `c`).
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
   - `wind-voices`: `needles`, `broad leaves`, `bare twigs`, `hard leaves`, `reeds`, `stiff grass`, `soft grass`, `heather`, `blown sand`, `rock edges`, `a gully`. One named, even with nothing in it, takes the place of today's hiss wherever its cover grows. All its numbers, to begin from: `cargo run --profile live -p sound --example voices_file` writes the eleven as the code has them.
   - `recorded`: a file beside it (mp3), for one of the sounds of all round. It is brought to the level its row says.
2. **Heard**: the editor open on the Audio Tuner, "Whose" that layer, "Proposition" its letter: heard again within a second or two each time it is saved. X swaps it with today's, at the same moment of the same wind and the same calls; the two are brought to one loudness first, the tab saying how far apart they were. A wrong line is said in the tab, and it stays as it last was.
3. **Told and written**, by orders ([driving](driving-an-open-copy.md)): `sound "Woods" "A wind" "only leaves" A` says how loud it is, its pitches, its checks; `sounds woods.png "Woods" "A wind" A "30 s"` writes both ways' sound, one picture of them by pitch and in time, and their figures. With no window at all: `ascended --hear=woods.png "Woods" "A wind" A "30 s"`.
4. **Chosen by the owner**: "for the game" in the tab writes its numbers to `rust/saved/sounds/` and `rust/saved/wind-voices/`, which the game is built with; its file is then taken away. A recording has to be shipped with the game's own first (`web/src/assets/sounds`, its row in the table), by hand.
   **Until the game tells its sound which cover lies where** (the sound's plan, S2), it has no use for a voice saved: it hears its land by biome, and the hiss stays.
