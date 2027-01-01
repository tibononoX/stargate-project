# A setting for each costly part

Part of [finishing the game](../14-finishing-the-game.md), its "The finishing touches" (F3). By Game - UI.

Asked by the owner on 2027-01-01, typed to Debug - Sky and space speed: **"We'll need individual settings for most of the costly options, with presets changing those options (tell Game - UI for it)"**.
What follows is ours, a proposal; nothing of it is built. Until then quality levels were to come late, as the clouds near, the cliffs and the water still change what a frame costs: the settings come now,
and their levels' numbers are set again when one of those parts changes (GS7).

## What there is

Options, Graphics (`rust/ui/src/pages.rs` `graphics`): a Quality (Low, Medium, High, Ultra; Custom once a part is set by hand) which sets Land, Ground up close, Trees, Grass and small things, and Drawn at.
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
2. **A setting changes how fine or how far a thing is drawn, never whether it is there**: the same clouds, the same sea, the same trees for all, or two players would not see the same world.
3. **A row only for what is worth one**: a part that saves less than some 0.3 ms at Low in every view has no row of its own; it goes with the lighter effects, or stays as it is.
4. **The page is as it is**: a row a setting, what it does behind its "?", its figures taken from the code. Four levels side by side, as the rows there are. Set by hand, Quality says Custom.
5. **A settings file of before** needs nothing: `Settings::read` sets every part at the quality it kept; at Custom, a part it does not name is at High, as the game drew it.
6. **Changed at once**, with no new start and no stop of the game: what has to be made again on the card (a shadow map's size) is made beside, or at the next world.

## The settings proposed

What each could give up, read in the code; the sessions that hold the parts say what can go without spoiling them, and the timings what is worth it.

| Setting | What Medium and Low could give up | Where | Whose word |
|---|---|---|---|
| **Shadows** | The near map's points (4,096 a side), how often it is drawn again, the wide map (out to 800 m) and a second sun's | `rust/world/src/moment/suns.rs` `NEAR_POINTS`, `FAR_POINTS`, `BESIDE_POINTS`, `TURN`, `WIDE_REACH`; `rust/draw/src/suns.rs` | World - New light |
| **Clouds** | Drawn at half the size as their shade is already; fewer readings of their shapes; the thick clouds near, when they come, have their levels from their first day | `rust/draw/shaders/pass/clouds.wgsl`, `cloudCast.wgsl`, `clouded.wgsl` | World - Weather |
| **Water** | How far off it is drawn by itself (240 m on a calm, 700 in high waves), past which the sheet is already there; how closely what lies under is looked for; the mirror of a calm, when it comes | `rust/world/src/moment/waves.rs` `REACHES`; `rust/draw/shaders/pass/water.wgsl` `bentTo_` | World - Water |
| **Stones and small plants** (apart from Grass) | How far each is drawn, and how soon its model gives way to its picture | `rust/desk/src/lying.rs` `FAR` (3 km for the big, 250 m for the small), `REACH` (models to 420 and 60 m); `quarry.rs`, `sown.rs`; `rust/world/src/strewn.rs` | World - Plant generator |
| **Light effects** | The sun's shafts (32 steps a point), the glow's sizes (6) | `rust/draw/shaders/pass/rays.wgsl`; `rust/draw/src/glow.rs` | World - New light |
| **Ground from afar**, if the timings find what can go | The colour's own fineness past one's feet: the dearest of all, and the hardest to lighten with no sign of it | `rust/draw/shaders/pass/colour.wgsl` | Debug - Sky and space speed |

The sky and the last touches (0.3 to 0.8 ms each) get none: too little to gain.

**Waits for the owner**: whether Low and Medium draw at 1080p and 1440p by themselves (ticket 295, its branch kept apart until their answer). It is the largest saving there is on a 4K screen: 110 m up, Low goes from 38 to 96 frames a second.

## The steps

| Step | What it brings | Done when | Hours |
|---|---|---|---|
| GS1 | **What each part could save**: each left out in turn, in the views where it is dearest, the shadows, shafts and glow for the first time | Its figures are in the table above, and what is not worth a row is struck out | 1 |
| GS2 | **Shadows**, and the way a new setting goes: its row, its numbers in `Gets`, the quality that sets it, a test that High and Ultra are as before | Changed in an open game with no stop; timed at each level | 2 to 3 |
| GS3 | **Clouds** | As GS2; the same clouds at each level, seen from the ground and from orbit | 2 to 3 |
| GS4 | **Water** | As GS2; no line where the water near gives way to the sheet | 1 to 2 |
| GS5 | **Stones and small plants**, apart from Grass | As GS2; nothing pops in nearer than today's fade | 1 to 2 |
| GS6 | **Light effects** in one row, and the ground from afar if GS1 finds something | As GS2 | 1 to 2 |
| GS7 | **The four qualities set from the timings**: what each holds in the dearest views, at 1080p, 1440p and 4K; a weaker card by its players' runs | On the owner's card Low holds 60 frames a second in every view timed, at 1440p, and at 4K with Drawn at 1080p; and each quality is clearly lighter than the one over it | 1 to 2 |

Each step: pictures of its four levels from one place, for the owner; its timing by Debug - Sky and space speed, who offered it.
