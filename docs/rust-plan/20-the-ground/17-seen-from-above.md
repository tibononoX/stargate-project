# The ground, 17: seen from above, and denser real grass

Part of [the ground](../20-the-ground.md). **Asked for by the owner on 2026-12-24**, on the first pictures of [part 16](16-into-the-game.md) in the game, by Game - Rust conversion.

## What was asked

- Of a beach from 14 m and a desert from 60 m: "those textures looks bad from this point of view". Then: "It's the case for multiple textures like this and from far enough, needs a whole pass".
- "I think we'll need denser grass (the real one, not the ground flat texture) to go alongside that".

So the grounds of part 16 are handed over with this pass in them, not before it, and all together: what is looked at and timed is what goes in.

## What was wrong [measured, by the rule's own text]

- **The patches of colour** (`stained_`, `ground/scale.wgsl`: 0.2 to 2.7 m wide, a little greener, greyer or darker) were kept until a pixel was over a metre wide. A hint of colour on foot; from 60 m hundreds of them in
  a view, all alike: camouflage. On sand they are 5.8 % of its light's spread, all the rest of its paint 1 to 1.4 %.
- **The paint's two coarse sizes** (a second tile, laid at 7.3 and again at 31 m: what is seen from some metres up). For seventeen of the grounds it was one and the same rule, a soft cloud with stains: rock, scree, earth and
  mud alike, a blur of 3 to 7 % of their light at each size.
- **Something older too**: the game as it was has greenish patches 5 to 10 m wide on its sand. Which part paints them is being looked for, each switched off in turn.

## The rule

What is seen of a ground is of the size of the view: **nothing small is kept once more than some forty of it stand across the picture**, and what takes its place is what one sees of that ground from there, not the same blur
larger. A few quiet, large forms, straight where nature's are; its own colour between them.

| Ground | From a few steps | From 14 to 60 m and more |
|---|---|---|
| Sand | Ripples, grit | The wind's long low waves and streaks, faint, straight, broken off |
| Earth | Clods, cracks, stones | Its looks' ragged patches; paler rises, darker low places |
| Grass | Blades, soil between | Thick and thin places, straw on the rises |
| Rock | Its breaks, its beds | Joints and beds, long and straight |
| Scree, gravel | Each stone | Streaks down the slope; bars along the water |
| Crust, mud | Plates | Plates of some metres; where it is damp, by a clear border |
| Snow | Its grain | The wind's drifts |
| Litter, humus | Leaves, needles | Hardly seen for the crowns; their mean |

## Their second face [written and seen in the game, 2026-12-24]

`rust/draw/shaders/ground/broad_faces.wgsl`, in the place of the cloud (`broad_`, gone): five rules, each ground with its own numbers.

- `broadLying_`: things in three sizes, in crowds, bare ground between: the stones of scree, gravel and stony earth, clods, leaves and needles.
- `broadPlates_`: plates each a tone of its own, some of the cracks between open, or a pale raised rim for salt: packed earth, crust, dry mud.
- `broadRock_`: blocks that lean each its own way; worn rock with its long cracks, its lichen in small crowded rounds; beds, slab on slab.
- `broadWet_`: low places flat and darker, with a clear border: wet mud, humus, peat with its hummocks.
- `broadWind_`: long low waves in trains that begin and end, flat between: sand, all of them one way (`gWindy_`, `made/groundPaint.wgsl`). Never snow, whose soft drifts stay: such waves had shown on it from afar as a faint
  weave (2026-12-12).
- `broadTufts_`: grass from above, tufts of two sizes, hardly a tone of their own.

The two coarse sizes come in as the eye goes off (`comes`, `groundOf`), and the patches of colour go (`stainAt_`, `ground/drift.wgsl`), by as much at each doubling of the pixel: the rings the near ground is kept in are each
painted at a pixel of their own, twice the last one's, and a quicker change was a square's edge round whoever walks. A comparison of versions (`--tries`) paints the ground's textures and rings again for each: before,
128 m round the eye stayed the first version's, whatever the change.

## What made sand camouflage [found, mended and seen in the game, 2026-12-24]

Two views of sand from 60 and 14 m, each suspect switched off in turn (`--tries`). Two of eight made it, both older than these grounds, and neither went as the eye climbs:

- **A soft noise in every ground's light**, some 4 m wide, a tenth up or down (`grain`, `nearGround`, `made/ground.wgsl`): the lumps.
- **Patches turned warmer or cooler**, 29 m wide, and lighter or darker, 2.6 and 11 m (in the four near files): the orange beside the green.

Both now go by the rule the stains go by (`rust/world/rules/stains.wgsl`: whole while seven stand across a picture, none at fifty), the first twice as soon, and the warmth is a third of what it was on sand, snow and crust, which have little of their own to hide
it, two thirds elsewhere. A cold desert, whose patches have clear edges, was right already. With both off, sand was plain: its own long waves, there all along, were too faint to see, and are twice as strong and more.

## What a fresh reader found [mended, 2026-12-24]

- **The grass had lost its straw and its soil its dark** on the way into the game: its bands are read off its tone, and the game read that at 0.35 of its strength (`G_TONE`). Whole now, as in the pictures the owner approved: 37 % soil,
  3 % straw, as light near as far (0.95 to 1).
- The two gravels had each other's second face. Stones and long cracks were cut at a tile's edge: the dice of a stone's outline were not its own on the other side.
- The sand's long waves were slanted for nine a tile, smooth sand's being seven.
- Stones on ice lay in mud's bank.

Seen in the game then, twenty-five places standing and from 14, 60 and 200 m: scree's finest size ended along a ring's straight edge, gone within one ring. Each size goes over three doublings of the pixel now, and the small stones laid
over two. Seen again: gone from 60 m; from 14 m a softer slanting line was left, crisp before it and paler beyond, where two rings met over a hundred of their points. They meet over 230 now
(`rust/draw/shaders/rings.wgsl`), and the finest size begins to go one ring later (`G_GOES`).

A second reading (2026-12-24, before the hand-over): no layer without its painter; the ground worked out as it is seen (3.4 m round the gate, steep slopes) told its soft patches by another measure of the pixel than
the kept ground beside it (`kFine`, `made/near_kept.wgsl`: now the same), up to 6 % of light along a circle; the grass's three bands went within one ring. Seen after: no circle round the gates of Worlds 27 and 3000.

Ticket 149, steep scree standing in round domes of facets: that was the old scree's second face. The new one there is loose stones among finer ones.

Seen with every mend in it (2026-12-24): thin lines curled about on the snow by World 59's gate. Not the snow's: the outlines of its small stones, in its height though the snow hid them (each part switched off in turn in the
game). None lie under snow that hides them all now (`stonesTold_`, `rust/draw/shaders/ground/stones_laid.wgsl`), and what snow covers of one is as high as the snow (`onSeen`, `laid.wgsl`). And the old leaves on pale needles, nearly black, are never less than three quarters as light as their ground.

The game before all of parts 16 and 17 and with them, denser grass too (frames a second, 1920 by 1080, nothing to wait for, each twice): a meadow 203 to 173, a wood 126 to 111, a stony desert 226 to 207, a cliff 266 to 278, a steep slope 230 to 242.
The grass is 0.4 ms of the meadow's 0.8 more and 0.2 of the wood's 1.0; the rest is the ground's.

## A first start [half as long, 2026-12-24]

All these rules were one program, more to make than any other: a first start of World 3000 waited 52 s for it. It is nine now, 26 s for the whole start (the longest of the nine 14 s, rock's; what is waited for now is the near land's,
`colour.living.7`; about, the turns' mode having changed between the two), a family of grounds each (`rust/draw/shaders/ground/parts/`; `PARTS`, `rust/draw/src/paint.rs`), made side by
side, each layer painted once its own is there. A look more goes in its family's too.

## What it costs [timed, 2026-12-24]

By its parts, each switched off in turn (1920 by 1080, standing): in a stony desert the small stones cost 0.8 ms of a frame's 5.6, its looks 0.15, the leaves nothing; in a wood the stones 0.3, the looks 0.2, the leaves under 0.1. The desert's was not the stones
kept in the rings (their depth stepped, 0.2 ms), but the ground worked out anew round each rock, some 2.5 m wide: it is half that now (`lipMet`, `rust/draw/shaders/rings.wgsl`), and the stones' law is walked once for both of its answers
(`stonesUnder_`, `rust/world/rules/stonesUnder.wgsl`): 171 frames a second to 189, the picture the same (1 % of its points apart by over 2 of 255, all round the rocks). Still dear there: rocks' lips are not in the rings (some 1 ms of that view).

## The steps

1. Every look of every ground drawn by the rule itself from 14 and 60 m, its blotches measured (done, 2026-12-24).
2. The patches of colour gone by the height they are camouflage at (done, 2026-12-24).
3. The coarse sizes put right, look by look (done, 2026-12-24); the older greenish patches found and mended (2026-12-24, above).
4. The places of part 16 in the game, 42 views from standing height, 14, 60 and 200 m (done, 2026-12-24; once more with the plants' new rocks on them).
5. **Denser real grass** (seen in the game, 2026-12-24: a meadow and a savanna covered at one's feet; timed, above): it was 512 tufts of six blades to a patch of 4 m, 32 a square metre, as far as 20 m (`TUFTS`, `rust/draw/src/grass.rs`; the bands, `rust/desk/src/turfed.rs`;
   `share_`, `grass/tuft.wgsl`). Now 128 a square metre to 5 m, 64 at 10 m, 32 at 20 m and as it was from there on. Its cost taken back where it shows nothing (2026-12-24): a patch
   none of whose covers has grass is not told to the card (`grows`, `rust/world/src/turf.rs`), a tuft with nothing to show is dropped at its corners' first line (`grass/blade_corners.wgsl`). Its forms, its light and its cards are [How plants look](../22-how-plants-look.md)'s, by World - Plant generator, told on 2026-12-24.
