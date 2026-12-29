# 26. Tracks: what crosses the ground leaves its mark

Part of [RUST_PLAN](../RUST_PLAN.md); it is item 12 of [better land](08-better-land.md), step by step. Asked by the owner on 2026-12-26 ("do a detailed, step by step research on your plans first, so you know what you have to
do"). Researched the same day by Doc - Research and plans, for World - Better land, who builds it. **Agreed: item 12 itself, and [its four choices](#the-owners-choices-answered), on 2026-12-27; T5 is put
off.** Nothing was built, tried or timed for this page.

Marks: **[C]** read in the code that day (paths from `rust/`); **[R]** a page read; **[S]** told by a search's answer, the page itself not opened (three refused programs or were gone); **[sum]** worked out here; **[M]** from memory or a guess.

## In short

- **The way in hand is right**: each print kept by its place, and painted into the near ground's kept pictures (the rings) with the ground itself. A frame then pays nothing for it.
- **One fault to mend first (T2)**: the view reads the ground's depth where it enters it, and its heights elsewhere. A print deeper than its ground would sink the ground round it. The mend reads nothing more.
- **The jumper presses less than a boot**, not more: 7.5 kPa on its belly against 60 to 80 under a walking man. The draft has it the other way round.
- **No weather is in the game**, so how long a print lasts comes from its climate, its mean wind above all, by one rule the weather can take over later.
- Nine steps, 29 to 45 hours; one sees prints after the fourth.

## What there is

| | |
|---|---|
| **The rings** (`draw/src/rings.rs`) | Six pictures round the eye, each 2,048 points a side: 8 m across at 3.9 mm a point, then twice as wide each. A boot of 29 cm is 74 points long in the first, 37, 19, 9, then under 5 [sum]. Painted by tiles of 512 points, four a frame at the most, two as one walks on |
| **What a tile costs** | Some 2.5 ms (four took 10 ms over a moor, 2026-12-23: [the ground, 10](20-the-ground/10-in-layers.md)) |
| **What a point holds** | Its colour; its slopes; its height, a share of its depth; its depth, up to 25 cm; its wet (`draw/shaders/made/ring_paint.wgsl`, the end of `main_`) |
| **How deep the ground's own relief goes** | 1.5 to 6 cm by its look; snow 3, mud 3, sand 1.5 (`G_DEPTH`, `world/rules/made/groundPaint.wgsl`) |
| **How far one sees into it** | 10 m; 0, 6 or 15 by the setting (`desk/src/screened.rs:358`). Past it, its slopes and colours alone |
| **A step** | `desk/src/footfalls.rs` tells the heel, then the sole; `sim/src/person/feet.rs` `Foot` has where each foot is planted (`on`) |
| **The boot in soft ground** | It stands on the top of it: nothing sinks |
| **Grass** | Pushed aside and up again within 8 s (`world/src/moment/trodden.rs`): it stays as it is |
| **The jumper** | 10 t; six points of its belly, 2 m by 6.5 (`sim/src/ship.rs` `FEET`); `touching` |
| **Wind** | The prevailing wind at a place, m/s (`world/src/bend.rs`); no rain, snowfall or storm yet |
| **Crashes, fire on the ground** | None in the game: the draft's "burnt" waits till something burns |

## What a print is: figures

| Ground | A boot goes in | Its edge | How long | From |
|---|---|---|---|---|
| **Snow, fresh** | Nine tenths of its depth: 9 cm in 10 | Sharp walls, a small rim | Till it drifts or snows | Depth lying × (1 − density ÷ 1.186), density 0.1 [S: Richmond 2019]. Prints of 26 to 37 cm are measured in deep snow [S] |
| **Snow, settled** | Three quarters: 7 to 8 cm in 10 | Sharp | The same | The same rule, density 0.3 [R for the density, sum] |
| **Snow, wind-packed; ice under it** | 0 to 2 cm | Sharp | The same | [M] |
| **Mud** | 2 to 4 cm; to the ankle where soaked | A raised rim; soaked, it slumps within minutes to hours | **The sole's pattern some 1.3 days; half the prints gone in a week**; two dry weeks change little, rain much | Lengths [S: 188 prints followed; a second study for the dry weeks]; depths [M] |
| **Damp sand** | 1 cm | Sharp | A day or two, as it dries; then as dry sand | [M] |
| **Dry sand** | 2 to 3 cm | Slumped: no pattern | By the wind, below | [M]; a study measured it, its figures were not reached |
| **Dust on an airless world** | **0.8 cm** | Very sharp, the whole sole | **For ever** | 7.6 mm, the mean of 776 of Apollo's prints; the ground gives a mm for 920 Pa [S: Connolly and Carrier 2023] |
| **Crust (salt, dry mud)** | 0.5 to 1 cm, broken through | Cracked plates | Till it is wet again | [M] |
| **Earth, humus, moss** | 0.5 to 1.5 cm | Soft | Days | [M] |
| **Litter, grass** | Pressed, a little darker | None | Hours to a day | [M]: studies of trampling count hundreds of passes and months |
| **Gravel, scree, rock, ice, clinker** | **None** | | | |

**Pressures**, kPa [R, Wikipedia, "Ground pressure"]: a man standing 17, walking 60 to 80; a car 205. The jumper, its weight spread on 13 m²: **7.5** under the Earth's pull [sum].

**The wind's part** [sum, on the formula of Bagnold, whose constant 1.8 is from memory]. Dry sand moves from a wind of some 6.5 m/s [from a threshold of 0.28 m/s at the ground, S]; snow from 7.5 fresh, 8 old [S: Li and Pomeroy 1997].
Once it moves, a print 2 cm deep is filled in minutes: six at 8 m/s, three at 10. **So what counts is not how fast it fills but how long till such a wind comes**: the share of hours above that wind, `e^(−0.785 × (that wind ÷ the mean)²)`.
At a mean of 3 m/s a sand print lasts some 40 hours, at 4 some 8, at 6 some 2.5; a snow print at 4 some 16. That is the whole rule, one line, and each place has its own.

## The steps

Each is finished, checked and merged by itself. Before T3, look whether `claude/rust-game-looks-6` is in rust-conversion: it changes how many rings are kept and which layer each lies in (`ringLayer_`, `points[k].y`).

**Agreed on 2026-12-26 between World - Better land and Game - Rust conversion**, whose branch that is: a mark is painted by one call before `ring0 =` in `ring_paint.wgsl`; no deeper than a decimetre; and only in the rings that are not wide (`ringWide_`: points over
10 cm). There are ten rings there, six kept at a time by the eye's height; the first five take marks, points of 4 mm to 6 cm, out to 64 m from the eye on foot [sum].

| | What | Touches | Hours |
|---|---|---|---|
| **T1** | Where each mark is | `sim/src/tracks.rs` (new), `desk/src/footfalls.rs`, `flown.rs` | 3 to 5 |
| **T2** | The view reads a depth where it reads a height | `draw/shaders/rings.wgsl`, `made/near_kept.wgsl` | 2 to 3 |
| **T3** | Prints painted with the ground | `draw/shaders/ground/tracked.wgsl` (new), `made/ring_paint.wgsl`, `draw/src/tracked.rs` (new) | 6 to 9 |
| **T4** | A new print paints its own small box | `draw/src/rings.rs` | 5 to 7 |
| **T5** | The boot goes into soft ground: **put off** to the snow's own plan (the owner, 2026-12-27) | `desk/src/walking.rs` | 2 to 4 |
| **T6** | They fade, by the climate | `sim/src/tracks.rs`, `draw/src/tracked.rs` | 3 to 5 |
| **T7** | There again on coming back | `desk/src/resume.rs` or beside it, `site/page/page.js` | 3 to 5 |
| **T8** | The jumper's marks | `sim/src/tracks.rs`, `tracked.wgsl`, `flown.rs` | 4 to 5 |
| **T9** | Heard underfoot | `desk/src/heard.rs` | 1 to 2 |

**Names**: "marks" is taken twice already (`world/src/map/marks.rs`, the mountains' year; `desk/src/displays/marks.rs`, the HUD's places). `tracks` is free.

### T1. Where each mark is

**Done, 2026-12-26** (`sim/src/tracks.rs`; kept by world in `Flown::tracks`, `desk/src/beats.rs` `afoot`): nothing is seen of it yet. Two things are not as written below: a print is left by any foot that stood and leaves the ground (`desk/src/personed.rs` `treads`), so the two feet one
sets off from leave theirs too, which `Foot::Flat` alone missed; its place is the drawn boot's as it lies flattest, since a foot of the recorded walk does not tell where it left from; and the sixteen worlds are kept as one plays, not yet in a file (T7). Tried in an open copy on world 3000: 84 prints after a walk by its gate, none added aboard the jumper; `here all` counts them. The gate's stone and
water are in the rule, not tried: they will be seen with T4. The draft of T3 (its list told to the card, its shader) is in the commit 23445c07a, taken out of the branch till T3 begins.

- The draft's list is good as it is: a place on the planet, a way, what left it, how hard, when; the oldest let go; tested. Take out `Burnt`, and `Slid` until T8.
- **Written as the foot leaves**, not as it lands: when `Foot::Flat` becomes `Up` in `Footfalls::keeps`. The boot hides its print while it stands there, and T4 has a third of a second to paint. Its place is the planted foot's own (`person/feet.rs`
  `Foot::on`), its way that foot's `at.heading` (`forms/src/person/pose.rs` `FootAt`), not the body's. **That place is the ankle's**: the sole goes from 7 cm behind it to 22 ahead (`BODY`), so the print's middle is 7.6 cm ahead.
- None aboard, on a rock, on the gate's stone (`raised`), in the wormhole, or in water over 3 cm (`desk/src/lay.rs` `SPLASHES`).
- **Checked**: the draft's two tests; and a walk of 20 m has as many marks as it had steps heard, each within 1 cm of the planted foot. *Done*: 0.5 cm at a walk, 1.0 at a run, on a slope and turning.

### T2. The view reads a depth where it reads a height

**Ours to make, agreed with Game - Rust conversion on 2026-12-26** (`near_packed.wgsl` too, if it reads the same height), once `claude/rust-game-looks-6` is in rust-conversion. A ground with no print must look as it does today (a pair of pictures: a wet
clay, a cobble); the wide rings hold no height, nothing of it there.

- **The fault** [C]: `near_kept.wgsl` takes `kDepth` once, where the ray meets the ground, then reads heights along the ray as shares of that one depth. Where the depth changes on the way, the height is wrong by as much: bare snow 3 cm deep beside a print of 9
  would look up to three times as deep, a sunken ring round each print that moves as one walks. (Where two kinds of ground meet it does so today, by a centimetre or two.)
- **The mend**: height and depth lie in the same point of the same picture. `ringHigh` becomes `ringDown(k, p)`: `0.25 × s.w × (1 − s.z)`, in metres. Used in the steps of the view, of the sun's shade and in `ringOpen`. **No reading more.**
- `kDepth` stays as how far the ray looks. So the ground within some 25 cm of a print must say the print's depth too, its height raised to match (the draft's `near`, 10 cm, is too short: at 25° over the ground a ray goes 19 cm along while it sinks 9).
- Not taken: heights kept in metres in the 8 bits there are. Steps of 1 mm, an eighth of the sun's shade on sand: it would show in bands.
- **Checked**: pictures of four grounds before and after (snow, sand, stones on earth, a meadow), at 2 m and lying low: the same but where two kinds meet. A timing: no change.

**Built, 2026-12-27** (`rings.wgsl` `ringDown`, `near_kept.wgsl`): `near_packed.wgsl` reads no kept height, nothing to mend there. Compared by eye before and after on sand, snow, hard snow with stones, a savanna and a bog: no difference seen.

### T3. Prints painted with the ground

**Built, 2026-12-27**: `draw/shaders/ground/tracked.wgsl` (`TAKES_`, a card a look; `tracksLaid_`), called once before `ring0` in `ring_paint.wgsl`; `draw/src/tracked.rs`, the list on the card; `desk/src/tracked.rs`, which tells it. Other than below: the ground's
colour there is kept level (the view darkens a hollow by its share of the depth: round a print it would have been a lighter ring); damp sand and dust with no air over it have cards of their own by the wet and the air. Where there is no air, gravel and fine scree lie in dust and take a print too (`dusty_`). Not on lava: no ring holds it.

- **Where**: in `ring_paint.wgsl`, after `stonesLaid_` and `leavesLaid_`, before `ring0` to `ring2` are written: a print presses the base, and stones stay ([the ground, 14](20-the-ground/14-what-layers-change.md)).
- **How a point finds its prints**: the draft's list, by squares of 2 m, sixteen a square, read only while painting. One read tells an empty square, so bare ground pays next to nothing. Leave out the "broad" list till T8.
- **What each ground takes**: a card a look, from the table above: how deep, how soft its edge, its rim, how much of the sole's pattern it keeps. The draft's own cards are within these figures but for snow's share of what lies: make it `0.9` of the snow's
  depth there, 3 cm at the most for now (9 with the snow's own plan), as snow thins to nothing at its edges.
- **What one sees of it**: its depth and its slopes, then its colour. Pressed snow a little bluer and darker, damp sand darker, mud shining where wet, dust and frost darker; grass and litter a tone only. No drawn outline: its edge is a slope.
- **From how far**: the sole's pattern goes when a point is over 6 mm (the second ring), its shape past the fourth ring; beyond, a line of prints is a faint darker way.
- **Checked**: a test that each of the 28 looks has a card, and that those of stone take none; the numbers the shader and the Rust code share are equal (the draft has it). Pictures of one walk of ten steps over snow, mud, dry sand, damp sand, an airless world
  and a meadow, at noon and with a low sun, from the eye's height and from 6 m.

### T4. A new print paints its own small box

**Built, 2026-12-27** (`rings.rs` `again`, `parts_within`, `painted_part`): boxes of 0.9 m, two a frame, in the five rings down to 6 cm a point. Prints left together are not painted together: each its own box. The strong test holds, to the byte, prints told at once too. **Timed**, a walk over snow at 1600 x 900, before and after, twice: 60 frames a second held in all, the longest 17.2 to 17.4 ms before, 17.1 to 17.2 after.
With the limit of 60 on, so what it takes under that is not told; nor at 2560 x 1440.

- Now a tile is painted whole or not at all: 2.5 ms for a 30 cm print, in each ring. **Instead**: a box of 0.8 m round the print, cut out by a scissor in both passes (`lay` and `paint` of `rings.rs`), the tile's own view kept. In the first ring that is 205 points
  a side, a sixth of a tile, 0.4 ms; a quarter of that in the next; 0.55 ms in all four rings [sum].
- **A queue of boxes**, the finest ring first, after the tiles that wait and never in a frame that paints two of them. A box over a tile's edge is two, or four. At a sprint three prints a second.
- Prints of one second are painted together where their boxes touch.
- **Checked by a strong test**: a tile painted whole with a print in it, and the same tile painted without, then its box: the same to the byte. Then a **timing** of a run over snow: no frame longer by over 0.6 ms, the mean unmoved.
- **Risk**: the box shows as a square if anything painted depends on when it is painted (a season's turn, a tile painted `rough`). A box in a tile that is rough or waits is dropped: the tile will bring it.

### T5. The boot goes into soft ground: put off

The owner, 2026-12-27: snow gets a plan of its own. Till then a print in snow is 3 cm at the most, in mud 2, so that nobody is seen standing over his own prints (built so: `TAKES_` in `tracked.wgsl`). What follows is for that plan.

- Without it he stands on top of the snow and leaves a hole behind him: seen at once.
- In `walking.rs`, `stood` (what the body's feet reach for) is lowered by what the ground there takes, eased over the last 10 cm of a snow's edge; the walker himself, his eyes and what he meets are not. The land's surface then hides the boot up to there,
  which is how a boot in snow looks. The legs' own rule (`holds.rs` `sinks`) bends to it.
- The ground's kind under a foot is known roughly on that side (`desk/src/lay.rs` `underfoot`, by the place's cover). So: snow and mud alone, 6 cm and 2 cm at the most.
- **Checked**: `person` tests as they are; a picture from the side, in snow, mud and on rock; walking from snow onto rock shows no jump.

### T6. They fade, by the climate

**Built, 2026-12-27** (`sim/src/tracks.rs` `lasts`, `Track::left`; `desk/src/tracked.rs` `lasts_there`; `draw/src/tracked.rs` `faded`): how long one lasts is worked out once, as it is left, and kept with it, in hours of the world's own time (its day is as many of them as it
has, however fast the game's clock turns it). Mud 10 days, crust 20, earth 4, damp sand a day and a half, grass and litter 18 hours; dry sand and snow by the wind.

- **Worked out for each mark, not for each point**: as the marks are told to the card, each is told how much of it is left, 0 to 1. The draft works it out in the shader, by hours fixed for each ground: that can know neither the place's wind nor, later, a shower.
- The rule: `left = e^(−age ÷ life)`; `life` from the table, and for dry sand and snow from the wind's line above. No air: for ever. First the sole's pattern goes (at a fifth of the life in mud), then the edge softens, last the depth.
- A mark's box is painted again when it has lost a quarter, one box a second at the most, only within 16 m.
- **For the weather, later**: `life` is one function of the place; rain, snowfall and a storm become a loss added to it.
- **Checked**: tests of the rule at four winds, and that a clock set back makes none older than it is; two pictures a day apart on one beach, the clock moved.

### T7. There again on coming back

**Built, 2026-12-27** (`desk/src/walked.rs` `Walked`; `sim/src/tracks.rs` `written`, `read`): a file a world in `rust/tracks/`, beside `settings.json` (a driven copy's in its own folder), 19 bytes a print (how long it lasts with it), so 156 KB a full world,
2.5 MB sixteen of them. Timed: 0.15 ms of a frame at the most as it is written, 1.5 ms beside it, some 6 ms once as one comes back to a full world. Read as one comes to a world; written on a thread of its own each half minute if anything new was left, as one goes to another world, as the game closes. Seen in an open copy closed and opened again: the prints on snow and on sand are there. In a browser
nothing is kept past the page: to be done with the browser version, if it is wanted (and then said in /legal).

- A file a world, beside `settings.json`, written on leaving it and as the game closes, through the way files are kept safely there (`desk/src/files.rs` `keep`). Never each step.
- **Smaller than the draft's 47 bytes**: a place in two numbers of six bytes, its way in one, what and how hard in one, when in four: 18 bytes. 8,192 marks, six km of walking, are 150 KB; sixteen worlds 2.4 MB, the world left longest ago let go.
- A world whose land has moved keeps them: they have no height.
- **The browser's version**: how `site/page/page.js` keeps things was not read. What is kept in a browser is said in /legal in the same change (`web/src/pages/LegalPage.tsx`).
- **Checked**: written and read back; cut short, it is none; one walks, leaves by the gate, comes back, and a picture shows them.

### T8. The jumper's marks

**Built, 2026-12-27** (`sim/src/tracks.rs` `leave`, `What::Hull`; `desk/src/tracked.rs` `hull_lies`, called by `beats.rs` `step`; `draw/shaders/ground/tracked.wgsl` `oneHull_`). Left as it touches, then each 1.5 m it slides, so a scrape comes by itself; one
set down within half a metre of an older one takes its place, however long ago. None on stone, ice or water. Its belly evens the ground it lay on: the sand's ripples and the gravel's grain are gone under it, their light and dark with them.
Looked at in an open copy, the jumper down till the ground stopped it, then away: on snow, on a dune, in grass (nothing seen, the grass stands over it) and on a moon's gravel. Timed at 2560 x 1387 (a window on a screen of 2560 x 1440), the limit of 60 on, as it touches, on snow and on sand, twice each: 60 frames a second, the longest frame 17.2 to 17.4 ms, the same as hovering over nothing new (17.1 to 17.4). Not seen: bare rock, by the code left without. Small stones it stands on are still there after it.

**Each ship its own since 2026-12-29** ([16, part 10](16-flying-better/10-what-a-ship-presses-down.md)): `What::Hull` says which, and it marks the ground where that one bears (`Spec::marks`): the Tel'tak's long belly and its two skids, no longer the jumper's.

What was asked of it, and how it differs: no list of its own (it lies in the boots' list), and its swept ring reaches some 2 m, in dry sand and fresh snow alone.

- **Its belly**: a smooth flattened shape, 2.5 by 7.4 m, 1 cm at the most in mud and sand; in fresh snow 3 to 4 cm, for snow gives under so little; ripples, frost and small bumps pressed out; its edge soft. The draft's 1.6 times a boot's depth is wrong by the pressures above.
- **Its breath**: loose snow and dust swept from a ring of some 3 m round it, in streaks away from it, the ground there darker or barer. None on wet ground.
- **Dragged as it lands** (it touches with speed along the ground): a scrape as long as it slid.
- **From how far**: its fifth ring is painted till the eye is some 370 m up [sum, from the heights each is left out at today], so one sees where one stood as one climbs away; from higher, and from over 64 m off on foot, nothing. **Advised: leave it at that.** A mark 7 m long
  is then a few points of the screen. If its end is seen to jump, half its strength in the fifth ring. Only if the owner misses it: the last few landings told to the far land's colour as soft ovals, which costs every far pixel a little.
- Its own list, 24 a world, painted by whole tiles over several frames: it is 7 m wide, and nobody sees under it.
- **Checked**: a landing and a take-off on snow, sand, a meadow and rock, from outside; a timing of the frames after it lands.

### T9. Heard underfoot

**Built, 2026-12-27** (`desk/src/heard.rs` `trod_again`, `desk/src/tracked.rs` `trodden`): a step within 20 cm of a print still there is heard at three quarters of its force, in fresh snow as on packed snow. Tested, not listened to.

- A step on ground already pressed sounds firmer: `tracks.near(way, 0.2)` told with the step in `heard.rs` `body_heard`, the same sound a little shorter and duller for snow, wetter for mud. Straight in, no choice of the owner's.

## Risks, in the order to fear them

1. **The rings are being changed by another session**: T2 to T4 stand on the same three files. Merge first, build once, then begin.
2. **Too much**: a camp trodden all over turns to noise. Marks take the deepest, never add up; where over ten lie in a square, the ground there is one trodden patch, no pattern.
3. **A print that floats or is cut** on steep ground: none past 35°, where the kept ground is read by its side.
4. **The tiles' cost** where many marks lie: held by the sixteen a square, and by T3's timing.

## Looked at and left

- **A picture of marks round the player** (Arkham Origins, Horizon, Red Dead 2: [render tricks 10](../render-tricks/02-snow.md)): a reading more at each pixel of each frame, and it forgets what lies past it. Our ground is painted once: they have no such pictures to paint into.
- **Marks stamped over the kept ground** with no painting anew: it cannot deepen a height that is a share of a depth, nor heal.
- **The land's mesh moved**: refused by the owner (relief by parallax, never by the mesh). So knee-deep snow shows prints, no trench: 25 cm is the most there is.
- **Animals' tracks**: no animal walks yet. **Other players' prints**: the list is ready for it; with [playing together](23-playing-together.md).

## The owner's choices, answered

On 2026-12-27:

1. **How long do prints stay?** As they really would, by each world's wind and ground, "as long as it's not costing huge amounts of resources". Their fading is worked out a mark, not a pixel (T6): if it is ever felt in a frame, fewer are painted again, never a dearer way.
2. **On worlds without air, for ever?** Yes.
3. **In snow**: "don't bother too much with it for now": the owner wants a plan of its own for snow with a real depth, that covers and gathers ([what waits](../backlog/02-the-worlds.md#snow-with-a-real-depth-the-owner-2026-12-27)). So a light print, no deeper than the snow's own relief of 3 cm; nothing sinks; T5 is put off to that plan.
4. **How many are kept?** The last six km, on each of the last sixteen worlds; "if it costs too much space or time, cut it down": 150 KB a world, 2.4 MB in all [sum]; T7 says what it really came to.

## Sources

Read on 2026-12-26: [Ground pressure](https://en.wikipedia.org/wiki/Ground_pressure), [Bagnold formula](https://en.wikipedia.org/wiki/Bagnold_formula), [Snow](https://en.wikipedia.org/wiki/Snow) (in part). Told by a search, not opened:
[Richmond et al. 2019, walking over snow](https://pubmed.ncbi.nlm.nih.gov/30487109/); [Connolly and Carrier 2023, Apollo's prints](https://ntrs.nasa.gov/api/citations/20220018853/downloads/LPSC%202023%20Abstract_Connolly_Carrier_v2.pdf);
[human tracks in mud, 188 followed](https://pmc.ncbi.nlm.nih.gov/articles/PMC4873780/figure/f3); [prints under dry weather and rain, LJMU](https://researchonline.ljmu.ac.uk/id/eprint/7468/); [snow's threshold wind](https://www.cambridge.org/core/product/A05D76C2F32B1A71D3577B7D0B2FBAC7);
[sand's threshold in a model of dunes](https://arxiv.org/pdf/cond-mat/0101377). Refused or gone: the study of walking on sand (Grant et al. 2024) and that of tracks in an estuary (Strehlau et al. 2026).
