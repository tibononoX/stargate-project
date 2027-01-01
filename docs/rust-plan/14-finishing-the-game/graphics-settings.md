# A setting for each costly part

Part of [finishing the game](../14-finishing-the-game.md), its "The finishing touches" (F3). By Game - UI.

Asked by the owner on 2027-01-01, typed to Debug - Sky and space speed: **"We'll need individual settings for most of the costly options, with presets changing those options (tell Game - UI for it)"**.
The same day, of the first names proposed: **"Find better, more suitable names for those options, and maybe add more options related to terrain generation etc (still keep it user friendly ofc)"**; and: **"have
the game start at the screen's native resolution, in fullscreen borderless by default"**, built that day (`rust/desk/src/screened.rs` `window_opens`). Then, of the page below: **"Build it"**. What is built is said in [the steps](#the-steps); a row not built yet is not shown. Until then quality levels were to come late, as the clouds near, the cliffs and the water still change what a frame costs: the settings come now,
and their levels' numbers are set again when one of those parts changes (GS7).

## What there was

Options, Graphics (`rust/ui/src/pages.rs` `graphics`): a Quality (Low, Medium, High, Ultra; Custom once a part is set by hand) which sets Land, Ground up close, Trees, and Grass and small things.
The parts are `rust/ui/src/settings.rs` `Graphics`, all set at once by `Graphics::at`; they become numbers in one place, `rust/desk/src/screened.rs` `Gets::of`.

- "Grass and small things" changes how far the grass goes, and nothing else: no setting reaches the stones, the bushes and the small plants.
- The clouds, the water, the shadows, the sun's shafts and the glow are the same at every quality. On a slow card nothing is left to turn down (ticket 295: a player at Low, at 8 to 11 frames a second).

## What costs

Milliseconds on the card, told by Debug - Sky and space speed: the shared game of 2027-01-01, 05:24, 2560 x 1440, Ultra, RTX 4060 Ti, timed alone.

| Part | Cost | Its setting today |
|---|---|---|
| The land's and the sea's colour | 2 to 3 on foot, 8 to 9 from 200 m over the sea and from 5 km | Ground up close, a part of it |
| Trees, with their depth first | 2.3 to 4.7 | Trees |
| Small plants and stones | 1.1 to 2.2 | none |
| The land's shape | 1 to 2.9 | Land |
| Clouds | 0.6 to 2.3; some 5 from 2,500 km, where the globe fills the picture ([its page](../../../rust/docs/systems/clouds-from-high-up.md)) | none |
| Water at one's feet | 2.0 | none |
| The sky | 0.4 to 0.8 | none |
| Shadows, the sun's shafts, the glow | not timed apart | none |

The dearest, the colour, grew by 0.2 to 1.7 ms the night before: why is being looked for by Debug - Sky and space speed.

## The rules

1. **Ultra and High are the game as it is now**, to the pixel, for each new setting: the look is the reference, and only Medium and Low give anything up.
2. **A setting changes how fine or how far a thing is drawn, never which world one is in**: the same land, clouds, sea and trees for all.
3. **A row only for what is worth one**: a part that saves less than some 0.3 ms at Low in every view has no row of its own; it goes with the lighter effects, or stays as it is.
4. **The page is as it is**: a row a setting, what it does behind its "?", its figures taken from the code. Four levels side by side, as the rows there are. Set by hand, Quality says Custom.
5. **A settings file of before** needs nothing: `Settings::read` sets every part at the quality it kept; at Custom, a part it does not name is at High, as the game drew it.
6. **Changed at once**, with no new start and no stop of the game: what has to be made again on the card (a shadow map's size) is made beside, or at the next world.

## The page proposed

A name says what one sees change: "distance" where it is how far, "detail" or "quality" where it is how fine. The rows lie in groups, each under its heading, so that no more than five are read together.

| Group | Name | Was | What it does, in the words of its "?" |
|---|---|---|---|
| | **Graphics preset** | Quality | Sets every row below but Loading's and Display's own: Low, Medium, High, Ultra; Custom once one is changed by hand |
| Terrain | **Terrain detail** | Land | How finely hills, mountains and coasts are shaped, and how far off they stay so |
| | **Terrain from the air** | new, a part of Land | How much finer the land gets as you climb, from 500 m up to space |
| | **Ground textures** | Ground up close | How far around you the ground shows its earth, sand and stones up close |
| | **Ground depth** | new, a part of Ground up close | How far around you stones, cracks and ripples stand out of the ground: off at Low, 6, 10 and 15 m |
| Nature | **Tree distance** | Trees | How far trees are drawn one by one, and how far they are full models |
| | **Grass distance** | Grass and small things | How far the grass is drawn |
| | **Rocks and plants** | new | How far stones, bushes and small plants are drawn |
| Water and sky | **Water quality** | new | How far off the waves near you are drawn, and how finely |
| | **Surf on beaches** | **built** | On or Off; off at Low: near you, waves run up the sand and drain off it |
| | **Cloud quality** | new | How finely the clouds are drawn: always the same clouds |
| Light | **Shadow quality** | new | How sharp shadows are, and how far off things cast one |
| Loading | **Terrain loading** | new | Smooth, Balanced, Fast: Fast brings new land in sooner as you travel, Smooth keeps the frame rate steadier |
| | **Nearby worlds** | new | All ready ahead, or only the one you go to: less of the graphics card's memory, and a longer wait if you turn to another |
| Display | **Display mode** | Window | Full screen, or a window |
| | **Resolution** | Drawn at | Full (the screen's own, or the window's), 1440p or 1080p |
| | **Frame rate limit** | Frame limit | |
| | **Edge smoothing**, **Graphics API** | the same | |

- **Loading is left alone by the presets**: it is no matter of looks. Balanced and All are the game as it is now. On a card of about 4 GB, which holds fewer worlds by itself, Nearby worlds is not listed.
- **Nothing that changes the land itself** is offered (its mountains, its rivers, its caves): two players on one world must stand on the same ground.
- **The rows that come from another** start at the level of the one they were part of, in the settings of a player at Custom: `Settings::read`.

## What each could give up

Read in the code; the sessions that hold the parts say what can go without spoiling them, and the timings what is worth it.

| Setting | What Medium and Low could give up | Where | Whose word |
|---|---|---|---|
| **Terrain from the air** | As today by Land: 2 times finer at Low, 2.5 at Medium, 3 over them | `rust/desk/src/screened.rs` `Gets::of`; `Detail::high`, `rust/world/src/pieces/round.rs` `FINER_FROM` | ours |
| **Ground depth** | As today by Ground up close | `Gets::of`, `Reach::parallax` | ours |
| **Ground textures** | As today; and the colour's own fineness past one's feet, if the timings find what can go: the dearest of all, and the hardest to lighten with no sign of it | `Reach::near`; `rust/draw/shaders/pass/colour.wgsl` | Debug - Sky and space speed |
| **Shadow quality** | The near map's points (4,096 a side), how often it is drawn again, the wide map (out to 800 m), a second sun's, the land's own | `rust/world/src/moment/suns.rs` `NEAR_POINTS`, `FAR_POINTS`, `BESIDE_POINTS`, `TURN`, `WIDE_REACH`; `rust/draw/src/suns.rs`; `rust/world/src/pieces/shade.rs` `SIDE` | World - New light |
| **Cloud quality** | Drawn at half the size as their shade is already; fewer readings of their shapes; the thick clouds near, when they come, have their levels from their first day | `rust/draw/shaders/pass/clouds.wgsl`, `cloudCast.wgsl`, `clouded.wgsl` | World - Weather |
| **Water quality** | World - Water, 2027-01-01: how far off the water is drawn by itself (240 m on a calm, 700 in high waves), its join to be looked at from 2, 20 and 100 m; the looks for what lies under, 4, 2 at Medium, none at Low; the mirror of a calm, when it comes, none at Low | `rust/world/src/moment/waves.rs` `REACHES`; `rust/draw/shaders/pass/water.wgsl` `bentTo_` | World - Water |
| **Rocks and plants** | How far each is drawn, and how soon its model gives way to its picture | `rust/desk/src/lying.rs` `FAR` (3 km for the big, 250 m for the small), `REACH` (models to 420 and 60 m); `quarry.rs`, `sown.rs`; `rust/world/src/strewn.rs` | World - Plant generator |
| **Sun rays and glow** | The rays' steps (32 a point), the glow's sizes (6) | `rust/draw/shaders/pass/rays.wgsl`; `rust/draw/src/glow.rs` | World - New light |
| **Terrain loading** | What a frame may have made of the land, learned from the card itself: how long a frame is to take, and the least the land has of it | `rust/desk/src/allowed.rs` `FRAME`, `LEAST` | Debug - Land bugs |
| **Nearby worlds** | The worlds made ahead: as a small card's, two at the most | `rust/desk/src/ahead.rs` `thrift`, `FEW` | Game - Spaceships |

The sky and the last touches (0.3 to 0.8 ms each) get none: too little to gain.

**Resolution is the player's own pick** (the owner, 2027-01-01, asked whether Low and Medium should take 1080p and 1440p by themselves: "No, resolution should be an independant setting"): no preset changes it, and changing it leaves the
preset as it is. It is still the largest saving there is on a 4K screen (110 m up, Low goes from 38 to 96 frames a second at 1080p): its "?" says so.

## What was measured

GS1, 2027-01-01, in the evening: milliseconds on the card, 2560 x 1440, High, RTX 4060 Ti, world 3000, timed alone, on the game of 11:30 that morning (before the clouds with a thickness, and before the surf's option). Two timings of the same thing differ by up to 0.2.

| View | All | Shadows read once a point, not softened | Clouds read plainly | Under the water, no look | The sun's rays, 12 steps for 32 |
|---|---|---|---|---|---|
| By the gate, day | 14.5 | 0.8 less | 0.2 less | none | none |
| By the gate, dusk | 15.2 | 0.5 less | none | none | none |
| On a shore | 21.4 | 0.6 less | 0.3 less | 0.16 less, in the water's own | none |
| 200 m over the sea | 12.4 | none | none | none | none |
| 12 km up | 15.8 | none | 1.0 less | none | none |
| 900 km up | 15.2 | 0.3 less | 1.2 less | none | none |

- **Sun rays and glow: no row** (rule 3). The rays save nothing that shows, and all the glow is 0.2 to 0.3.
- **The looks under the water: no row by themselves.** What is left of Water quality is how far off the water is drawn by itself, not timed yet: all of the water is 1.9 on a shore.
- **Shadow quality**: softening less gives 0.5 to 0.8 on foot. A drawing of the near map takes 3.8, the far 1.5, the wide 3.2, by the gate: how often each is drawn, and how large, is not timed yet.
- **Cloud quality**: these are the flat clouds' figures; the clouds with a thickness have taken their place since. To be timed again before GS3.
- **The dearest by far is the land's colour on that shore: 12.1**, against 2.5 by the gate. No setting of ours reaches it: for who looks after speed.

## The steps

| Step | What it brings | Done when | Hours |
|---|---|---|---|
| GS0 | **Built**, 2027-01-01. **The page in its groups, with its new names**, Terrain from the air and Ground depth apart from the rows they were in | Each quality draws as before, to the pixel; a file of before read rightly | 1 to 2 |
| GS1 | **Done**, 2027-01-01 ([what was measured](#what-was-measured)). **What each part could save**: each left out in turn, in the views where it is dearest, the shadows, shafts and glow for the first time | Its figures are in the table above, and what is not worth a row is struck out | 1 |
| GS2 | **Shadow quality**, and the way a new setting goes: its row, its numbers in `Gets`, the quality that sets it, a test that High and Ultra are as before | Changed in an open game with no stop; timed at each level | 2 to 3 |
| GS3 | **Cloud quality** | As GS2; the same clouds at each level, seen from the ground and from orbit | 2 to 3 |
| GS4 | **Water quality** | As GS2; no line where the water near gives way to the sheet | 1 to 2 |
| GS4a | **Built**, 2027-01-01, ahead of the rest: the owner wanted it in the coming release. **Surf on beaches**, a row of its own, On or Off: the water simulated near one (`Reach::surf`, `rust/world/src/moment/mod.rs`; 0.3 to 0.56 ms before its last mend, not timed since). It is there or it is not, so four levels would have been alike but one. Its group is called Water until the clouds join it | Changed in an open game with no stop; off, the shore is as it was before the surf | 1 |
| GS5 | **Rocks and plants** | As GS2; nothing pops in nearer than today's fade | 1 to 2 |
| GS6 | **Struck out**, 2027-01-01: Sun rays and glow save too little for a row | | |
| GS8 | **Loading**: Terrain loading, Nearby worlds; before GS7 | Flown fast and low at each: the land comes sooner or later, with no hole in it; its frames timed | 1 to 2 |
| GS7 | **The four qualities set from the timings**: what each holds in the dearest views, at 1080p, 1440p and 4K; a weaker card by its players' runs | On the owner's card Low holds 60 frames a second in every view timed, at 1440p, and at 4K with Resolution at 1080p; and each quality is clearly lighter than the one over it | 1 to 2 |

Each step: pictures of its four levels from one place, for the owner; its timing by Debug - Sky and space speed, who offered it.
