# Erosion, 3: the steps, the owner's choices, what was left

Part of [erosion](../25-erosion.md). Hours are of work for one session, World - Better land's. Marks as in [part 2](02-map-and-tiles.md). **Agreed by the owner on 2026-12-27, [its four choices too](../25-erosion.md#the-owners-choices).**

## The steps

Each is finished, checked and merged alone. The first moves nothing; each of the others moves every world's land, which is free: the kept answers are made again (`STARGATE_KEEP=1`) and the commit says what moved.

| | Step, and what the player sees | Hours | Waits for |
|---|---|---|---|
| ER0 | **Done on 2026-12-26.** **The measure, kept.** Nothing | 4 to 6 | Nothing |
| ER1 | **Built on 2026-12-27. The land graded to its great rivers.** From orbit, continents with low insides tilted to their rivers and high land kept far from them and in dry country. From a jumper, a great river level with its plain, no more in a trench all across it | 10 to 16 | RW2, merged |
| ER2 | **Measured on 2026-12-27, not built: ours rise already.** **A range's foot.** Plains that rise to their mountains over one to three hundred km; gravel rivers run steeper on them | 3 to 5 | ER1 |
| ER3 | **Built on 2026-12-28.** **One load.** A delta, a fan, as large as what its river brings: wide below wet young ranges, small below old plains | 4 to 7 | A word with Rivers and lakes |
| ER4 | **Built on 2026-12-29.** **Ice by height.** A glacier's trough from its range's heads down to where the ice ended, wide for a great glacier and narrow for a small one, round across; side valleys carved too, hanging over it | 10 to 16 | Rivers and lakes: RW5, and its word on its files |
| ER5 | **Done on 2026-12-29** ([shown](04-shown.md)). **Shown, for the owner's yes.** The same views before and after, the figures beside the Earth's, the costs | 3 to 5 | The others |

34 to 55 hours.

### ER0. The measure, kept

- **Touches**: `rust/world/examples/heights/main.rs` and `scripts/mountains/` ([18](../18-where-mountains-stand/03-what-was-built.md#the-measure)'s own measure), which read and write nothing of the game's.
- **Prints, a world**: (a) by the land a river drains (under 1,000 km², to 10,000, to 100,000, over), how far its bed lies under its cell's ground, and how often that is the most allowed (`cut`'s `deep`); (b) the land's middle height by its distance from the sea and from the nearest river draining over 100,000 km², beside the Earth's row; (c) the rock: worn, kept by lakes, brought to the sea, km³ a year, and each delta's radius beside what its load would build; (d) of the valleys told as glaciers', how many km lie under the ice age's snow line; (e) on four windows of ground, the share of land steeper than 35 and than 45 degrees; (f) its canyons: how many, and how far each cell's bed lies under its ground. Row (e) is for Game - Rust conversion, whose finer forms it measures.
- **On**: the seventeen worlds of [2.16](../../terrain/2.16-our-mountains-measured.md) for (a) to (d); for (e) worlds 3000 and 114 and one dry, one cold of them.
- **The map timed again** here, by World - Better land, in a timing turn (`a_map_is_the_same_whoever_makes_it` prints it): the 155 and 360 ms are of 2026-12-17, before plans 18 and 24.
- **Risk**: none. It decides how much ER1 is worth: if (a) shows few rivers at the most allowed, ER1 shrinks to a ticket.

**Measured on 2026-12-26**, on the seventeen worlds (`world/examples/graded.rs`, a program of its own beside `heights.rs`; `scripts/mountains/steep.mjs` for row (e)). The middle world, then the least and the most; world 3000 beside:

| | The middle one | Least to most | World 3000 |
|---|---|---|---|
| (a) Great rivers (over 100,000 km²): their bed under its land, m | 66 | 0 to 117 | 53 |
| **As deep as they are let, of their cells** | **19 %** | 6 to 34 | 19 |
| The same, 10,000 to 100,000 km² | 22 % | 6 to 39 | 22 |
| (b) Quiet land's middle height, m: 0 to 100 km from the sea | 48 | 14 to 173 | 48 |
| 200 to 300 km | 310 | 78 to 554 | 318 |
| 500 to 1,000 km | 396 | 190 to 730 | 402 |
| Quiet land 0 to 100 km from a great river, m | 326 | 98 to 559 | 335 |
| 300 to 500 km from it | 435 | 166 to 704 | 571 |
| (c) Rock worn, kept by lakes, brought to the sea, km³ a year | 2.6, 0.5, 1.9 | to 33, 13, 20 | 14.7, 4.5, 10.3 |
| A delta's reach against what its load builds | 2.8 times | 1.8 to 7.6 | no delta: all drowned or tidal |
| (d) Glaciers' valleys with their bed under the ice age's snow line, of their length | 48 % | 3 to 81 | 11 |
| (f) Canyons | 0 | 0 to 7, on seven worlds, 18 in all | 4 |

Row (e), four windows 20 km across read every 20 m, the land steeper than 35 degrees and than 45: world 3000 at the owner's picture (22.9, 40.9) 0.0 % and 0.0; where the map has most mountains, world 114 10.8 and 4.5, world 4 (dry, seven canyons) 33.0 and 9.6, world 14 (cold,
the most glaciers) 0.5 and 0.0: from none at all to a third.

The map timed again, alone on the computer: 156 ms with the pool's threads, 427 on one (155 and 360 on 2026-12-17).

What it says. **ER1 is worth its hours**: one cell in five of a great river lies as deep as it is let, one in three on the worst worlds, so it does not shrink to a ticket. The land within 100 km of a great river stands at 326 m, only some 110 m under what is 300 km off it:
it hardly knows its rivers. ER3 is needed too: our deltas are nearly three times too wide for what their rivers bring. ER4: half the length we carve as glaciers' valleys lies under the snow line, where only a glacier's tongue could have reached. No cell of the map drains under 1,000 km² (each is some 10,000 wide), so row (a) has no such class.

### ER1. The land graded to its great rivers

**Built on 2026-12-27** (`map/graded.rs` `graded_of`; `making.rs` `Top::new`; a seventh plane, `LOWERED_`, read by `laidAt`). The rule below is what was planned; what was built differs in five points, each set on figures or on pictures:

- **Mountains keep their height, all of them, by a rule of their own** (`HELD`: the whole of it up to 0.05 mountainous, none from 0.35). The two reasons given below did not hold them: high ranges came down by a fifth and more on most worlds, world 4's from 3,018 m to 2,096, its snow gone from orbit. A range that rises is held up as fast as it wears; an old one is already drawn as low as its age has left it (`belts.rs`), and was worn twice. So `Λ` no longer goes by the world's age.
- **Great rivers fall more gently** (`valleys.rs` `fall_of`): 20 in place of 30 from 3,000 to 100,000 km² drained, on quiet land, as the Mississippi's 82 m over its last 1,535 km give. Small streams keep theirs (`ks_of`). With 30 the rule did next to nothing. Agreed with World - Rivers and lakes.
- **Dry land comes down too, three tenths as much** (`DRY`): over a hundred million years it had its wet ages. A world with no running water at all is left as it is.
- **A sixth of the wear, three quarters of its height at the most** (`LOST`, `MOST`).
- Cells whose rivers' rock settled there are left, as lakes, canyons and what lies round them are.

Its figures, on the seventeen worlds (the middle one; world 3000 beside), before and after:

| | Before | After | 3000 before | 3000 after |
|---|---|---|---|---|
| Quiet land's middle height, m: 200 to 300 km from the sea | 310 | 264 | 318 | 261 |
| 300 to 500 km | 375 | 328 | 384 | 319 |
| Quiet land 0 to 100 km from a great river, m | 331 | 309 | 335 | 317 |
| 300 to 500 km from it | 435 | 426 | 562 | 476 |
| High ranges' middle height, m | 2,773 | 2,773 | 3,083 | 3,083 |
| Great rivers' bed over their line, one in four more than, m | 56 | 22 | 92 | 36 |
| Canyons, on all seventeen | 18 | 19 | 4 | 4 |

The Earth's quiet land 300 to 500 km from the sea stands at 290 m, on a finer grid. **What it does not do**: a great river's bed still lies some 107 m under the middle of its cell's land (69 before): it is the hills' height over it, half of `relief_of`, and one bed in four still lies as deep as it is let. A plain as flat as the Mississippi's own, a cell wide, is a valley floor's work, not this rule's.

**Left of it**: nothing. The seven tests whose places the land moved have places of their own again (Debug - Tickets, 2026-12-28), and how long world 3000 takes to open is the loading's own work since (the session `optimization`).

**What it costs**, timed alone, three times each, the same code without it and with it: a map 152 to 162 ms with the pool's threads and 160 to 179 with it, 427 to 443 and 429 to 442 on one; a square of land 2.6 to 2.8 ms and 2.7 to 2.8. Nothing is added to a frame: the seventh plane is read only as a square is made.

**Tried and taken out**, both against streams left on walls, which turned out to be no more than before (world 3000, 600 places: 1.3 % and 1.4 %; six other worlds alike): a range's foot held up with it over one to three cells, and a range's rivers held at their height. Neither moved a figure. For ER2: a foot held by how near the mountains are is not enough by itself; it wants the river's load, as its rule says.

**The rivers on it**, walked from 150 places of world 3000: 13 of 455 stretches climb by over half a metre or say their end is farther again, 47 m of climbing in all; on the land as it was, 13 of 445 and 47 m. So none of it is this rule's. (Since the rain's lines were mended, 2026-12-29, walked from the same places without that mend and with it: world 3000 within 45 degrees of its equator, 15 of 690 stretches climb by over half a metre, then 9 of 655; world 14 whole, 11 of 678, then 13 of 667. Two lands are compared from the same places only: `picked`, `examples/rivers/walk.rs`. One great river of world 3000 climbs a hill, near -55.46, -69.50: ticket 211.) The worst, 33 m and 29 m, looks to be one river on both; the kinds and the places are [Rivers and lakes](../24-rivers-and-lakes.md)'s to look at.


**Settled with World - Rivers and lakes on 2026-12-26** (read in the code by it, not tried). Its RW2 is `d0c8c527f`, handed to be merged; it says when it is in.

- **Where**: after `raise` and before `Cut`, as below. `water_of` is not run again there, so: no cell goes under the one its water goes to (`w.next(c)`, else `w.into[c]`), since a dip across a river pulls down all of it below; a lake's own cells are left, and no land beside a lake goes
  under its level (this in place of point 4's lake that comes down with its outlet); no land crosses the sea's level; `water.ground` is changed with `cells`, the cell cooled as `cooler` does, `summer` taken after.
- **Beds follow by themselves**: `tiles/beds.rs` asks the finished tile's rule and brings a bed to 4 m under its land, never up; `bareAt` calls `laidAt`, which may be ours for ER2.
- **Its checks**: `rivers <threads> <world> 60` on 3000 and 66 ("stretches that come back up by over 0.5 m": 0 of 96 and 0 of 80 now), `rivers <threads> 3000 3000 lakes`; `--test rivers --test closed_lakes`, which see what the walk does not. Kept answers made again: map, numbers, place, sky_hours, levels;
  `tests/shallows.rs` has a fixed shore on world 53 that may have to move.
- **Its files next**: RW6 `map/valleys.rs` and tile.wgsl `filledAt` (it tells us before), RW7 `map/shapes.rs`, RW8 `map/water.rs`. We tell it before ER3 touches `map/shapes.rs`.

- **The rule**, one sum more up the rivers, in the order `cut` goes (from the mouths):
  1. `G`, the falling line: the sea's level or the lake's a river ends in, then `G = G(next) + ks × A^-0.45 × length`, `ks` and `A` as `cut` has them [C].
  2. `X`, how far a cut has to travel: `X = X(next) + length / A^0.45` (m^0.1). 1,000 km of a river draining 100,000 km² is 11; 100 km more up a branch draining 1,000 km², 9 more [sum].
  3. `t`, how far the cell is graded, 1 to 0 as `X` goes from half of `Λ` to `Λ`. `Λ` is `K × years`: 200 for old quiet land (2e-6 a year over 100 million years), 20 where the world's land is young (`land.young`), times its runoff over 0.3 m a year, 1 at the most; none where no water runs [M: the two figures are where to begin; set on ER0's row (b)].
  4. `W`, how far the land comes down: `t × (ground - G - stand)` where that is over nought, `stand` half the land's relief (`relief_of / 2`: 150 m on quiet land, 1,500 in the highest ranges) [C: `cut`'s own figure, so the bed then lies on `G`]. No more than its wear over those years, a sixth of it [S31]: 330 m on quiet land. Never under the land of the cell its water goes to; never under 1 m over the sea; a lake's hollow and its level come down together, by its outlet's `W`.
  5. **Canyons keep their land.** A canyon is a deep bed under land that stands high: `marks.rs` `canyons` wants dry quiet land over 600 m, a river of 500 m³/s and a bed 250 m under it, and `cut` then lets that bed lie up to 1,800 m down (`CANYONS`) [C]. Points 1 to 4 alone would bring that land down to 150 to 490 m over its line, and the canyon with it. So: the canyons are chosen first, on the ground not yet lowered, and a cell marked a canyon and the cells round it have no `W` (land raised lately: its rivers have not had the time). The cells round it too, since the plane is mixed between cells. The land above a canyon then stays no lower than it, by point 4's "never under the land of the cell its water goes to".
- **Why it holds the mountains** (it did not: see above): there `ks` is up to 480 and `stand` up to 1,500 m: the line lies near the land, `W` is nought. Dry insides and hollows with no way out keep their height: no runoff, or a lake for a base.
- **Touches**: a new `map/graded.rs`; `map/making.rs` `Top::new`, after `raise` and in three moves: the canyons chosen on the ground as `raise` left it, as `Cut::told` chooses them today (`marks.rs` `canyons`, the valleys cut once for their beds, `canyons` again with those beds); then `graded`, given them; then `Cut::told` on the lowered ground, its canyons given and not chosen again (`MarkFacts`, a kept list where it has `canyon_bed`; every other mark from the lowered ground). No pass of `valleys_of` more than today. The ground and its warmth are changed as `raise` does it (`cooler`); `globe_steps` the same; `map/marks.rs` `MarkFacts`, `marks_of` (the canyons given); `MapPlan`, one list more; `tiles/` `Planes::new`, one plane more; `rules/tile.wgsl` `laidAt` (the land less `W`, never under the sea for it). **Not** `map/water.rs`, `map/valleys.rs` nor the tiles' rivers: `cut` gives the graded bed by itself, from the lowered ground. Worlds held to today's (`Facts::ranges` off) have none.
- **Checked by**: a test of the map (no cell's ground under the bed of the cell its water goes to; no cell crosses the sea's level; a lake's level never over its outlet's ground); `examples/rivers`' walk on worlds 3000 and 66 (no stretch climbs over 0.5 m, as now); ER0's rows (a) and (b) before and after, beside the Earth's; the map's time; three worlds from orbit and one great river from a jumper and on foot, before and after, in an open copy. As many canyons as before on each of ER0's worlds, and none shallower (ER0's row (f), before and after): downstream land only comes down, so a canyon's bed can only lie as low or lower.
- **Costs**: a pass over 55,000 cells, under 1 ms [sum]. Nothing in a frame.
- **Risks**: (1) the ramp between lowered and kept land is a cell wide, 100 km: if it reads as a tilted table from orbit, its edge wants a mark of its own (choice 4); (2) climate is not worked out again on the lowered land, only its warmth, as for the lakes' fill: lowlands 200 m lower keep their rain; (3) gates, woods and the stored answers all move. (4) a canyon's plateau stands over lowered land on its lower side, by a ramp a cell wide as in (1); where a world has many canyons much of its dry high land is held: ER0's row (f) says how much.

### ER2. A range's foot

**Measured first, on 2026-12-27** (`scripts/mountains/foot.mjs`): the middle height, m, of land that is no mountain and 150 km or more from the sea, by how far off the nearest range is, km, on grids of 28 km:

| | 60 to 100 | 100 to 150 | 150 to 200 | 200 to 300 | 300 to 400 | 400 to 600 | It rises by |
|---|---|---|---|---|---|---|---|
| The Earth | 710 | 660 | 506 | 398 | 334 | 316 | 394 |
| World 3000 | 903 | 812 | 764 | 694 | 611 | 579 | 324 |
| World 114 | 1,043 | 986 | 934 | 856 | 807 | 791 | 252 |
| World 66 | 813 | 528 | 493 | 446 | 383 | 320 | 493 |
| World 4 | 910 | 672 | 611 | 560 | 512 | 492 | 418 |

So the plains rise to their mountains as they are, by the Earth's own measure of it: the rule below would add nothing one sees, and is **not built**. What still differs is how high worlds 3000 and 114 stand far from any range (579 and 791 m for 316): a world's own sea, not its foot.

- **The rule**: a river's line cannot be flatter than its load lets it: in ER1's sum the slope is the greater of `ks × A^-0.45` and `a × load / flow` (rock over water, by volume), so the line climbs faster where a river leaves its range, and `W` ends there in a ramp. A Himalayan river of 1,500 m³/s from 50,000 km² wearing 1.5 mm a year carries 1.6 parts in a thousand [sum]; with `a` 0.3 its plain falls 0.5 m a km [M: to be set on our worlds; the one figure found is the Kosi's fan, 15,000 km²].
- **Touches**: `map/graded.rs`; reads `Water::silt` and `flow`.
- **Checked by**: the land's middle height by distance from the mountains' foot, beside the Earth's ("By mountains" in 18's table); a range's front from orbit and from a jumper.
- **Risk**: the load today counts no rock laid on the way, so a plain's ramp may run too far: held by a longest reach, 300 km.

### ER3. One load

**Built on 2026-12-28** (`map/shapes.rs` `mouth`, `fan`), as below. On the seventeen worlds, before and after:

| | Before | After |
|---|---|---|
| A delta's reach, the middle one of the middle world | 27 km | 9 |
| The least and the widest | 20 and 200 km | 5 and 171 |
| Against what its load builds, the middle one | 2.8 times | 1 |
| A fan's reach, the middle one; one in ten under and over | 14.6 km; 10.2, 18.8 | 15.4; 10.7, 19.1 |

- 5 km is the least a delta reaches (`REACHES`): 664 of 1,349 are held at it, on worlds 2, 3 and 16. A fan's basin gives by the root of how fast it wears, 0.05 mm a year (the middle one's) giving as before, from 0.6 to 1.25 times.
- **Seen**, four worlds' greatest mouths from 420 and 600 km up: a river that brings much (world 3, 12.84 N 131.71 W, 0.058 km³ a year) keeps its bird's foot of 156 km; those that bring little (world 2, 5.83 N 83.93 W, as much water as the Congo and more, 0.005 km³) no longer send bars 200 km out, their delta filling the drowned flat behind the shore.
- **Deltas are on five of the seventeen worlds alone**, as before: elsewhere mouths are tidal funnels (5,907 of 11,342) or drowned valleys (4,086). Not looked into: whether so many tides are right.

- **The rule**: a delta's area is its river's rock since the sea stood still (`SEA_ROSE`, 7,000 years) over the depth it is laid in, 30 m [M]; 0.1 km³ a year gives 23,000 km² [sum]. `mouth`'s radius `R` is no circle's: it is how far the delta reaches from its mouth, as `tileShapes.wgsl` `shaped` draws it [C]. A wave's delta is half an ellipse, `R` each way along the coast and 0.55 `R` out to sea: 0.86 `R²`, so `R = sqrt(area / 0.86)`, 164 km here, 90 km out to sea (half a circle of that area would be 122 km) [sum]. A river's delta is fingers 0.7 to 1 `R` long over some 1.5 radians (`fingered`): about 0.55 `R²` round them, so `R = sqrt(area / 0.55)`, 206 km here, held at the 200 km of `DELTA_MOST` [sum]. A tide's funnel and an estuary's are `R` long inland: left by their flow as now, the estuary's fill being by its load already (`cut`). A fan's radius by its basin's area as now, times its basin's wear and rain's share in place of the draw's full range (a third of the draw kept).
- **Touched**: `map/shapes.rs` `mouth`, `fan` only. Rivers and lakes changes the same file's lake districts (RW7): told by a note before it is begun.
- **Checked by**: ER0's row (c); the widest and the smallest delta of two worlds from orbit.
- **Left for Rivers and lakes**: a valley's floor wide where its river is overloaded (`valleys.rs` `floor_of`): theirs to take or leave.

### ER4. Ice by height

**Built on 2026-12-29** (`map/ice.rs`, `map/valleys.rs`, `tiles/twigs.rs`, `tiles/twigs/beside.rs`, `rules/tileRivers.wgsl` `rise`), with Rivers and lakes' word on each file of its. As below but for what follows:

- **Where**: a piece of a river is a glacier's where its bed stands over the ice age's snow line less the reach of its tongues, 3 to 8 °C of warmth by its rain (`line_of`). On seventeen worlds none lies lower any more; before, 13 % (world 3000) to 84 % of the glaciers' valleys lay under their snow line.
- **How wide**: half a trough is `120 × A^0.3` m, `A` the km² over the snow line that fed it, 150 m to 2 km (`trough_of`). By `75 × A^0.4`, tried first, all were at the widest.
- **Side valleys hang**: a stream that ends in a trough wider than its own ends a quarter of the difference of their half widths over that one's bed (`hangs_by`), some 100 to 400 m, half way up to its own land at the most; then it falls down the wall by two turns of the U (`way_down`), in a gully as steep as fresh rock (`ROCK`). Without it the U was there and could not be seen: every side stream was laid straight down to the main river's bed, a notch through the wall.
- **What it took for no water to stand in the air**, each found by naming the streams that did: a fall goes to the first river its way meets (`falls_to`: it went over a nearer one, 350 m up); no point of its way down stands over the straight line from its brink (it climbed 190 m by a nearer valley's wall); a stream that hangs is no more there past its brink for those that would run into it (`as_they_fall`); all that runs into it is free of the trough's wall (`lay` `over`, Rivers and lakes' point).

| World 3000's streams, 268 cells | Before | After, with the small lakes and the mended rain |
|---|---|---|
| Go over another | 57, by 119 m at the most | 51, by 68 m |
| Climb by over 1 m | 4 | 3 |
| Stand over 30 m above another's valley, of 76,000 pieces | 22 | 17 |

On the land without those two, 46 stood so: most of the 24 more by valleys whose sides are all but level for kilometres, some ten truly, by deep troughs.

| The land as drawn, up to 30 valleys a world, the middle one | 150 m up its walls | 600 m up |
|---|---|---|
| World 7, glaciers' and rivers' own | 890 m out and 940 | 2,170 m out and 2,460 |
| World 8 | 1,200 and 880 | 3,020 and 2,080 |
| World 9 (no river's own so deep) | 920 | 1,600 |

- **Seen**, before and after from the same eyes, on worlds 3000, 7, 8 and 9: a stream leaves its high valley and comes down 400 m of dark wall to a green floor (world 7, 43.466 N 71.288 E), a small glacier comes down steeply onto a great one (world 3000, 4.158 N 47.452 E). **Odd, left as it is**: where a small glacier ends at its brink its front stands as a block of ice over the land beside it (world 3000, 51.131 S 21.126 E): the ice's own thickness does it, as it did.
- **What it costs**, timed alone, three times, the small lakes, the mended rain and ER4 together: a map 178 to 196 ms with the pool's threads (160 to 179 before the three) and 459 to 485 on one (429 to 442), under the 500 of the bar; a square of land's rule 3.4 to 5.5 ms by its level, its lists 0.5 to 1.7. How much of it each took is not known. Nothing is added to a frame: `rise` is read only as a square is made.
- **Tests**: all of `world` and `desk:sea`, `desk:opening` pass, but `world:bamboo` (5 worlds of 60 with bamboo in their cloud forests, more than 5 asked): it failed on the shared game before ER4 was in it, and is World - Weather's, for the mended rain.
- **To find them**: `rivers <threads> <world> falls <valleys>`, the widest falls into its deepest troughs; `… troughs <valleys>`, how much of a U each is.
- **For Game - Rust conversion**: how wide a trough is, a cell (`Valleys::trough`) and a piece of river (`Chord::trough`); the near troughs under today's glaciers (`rules/glaciers.wgsl` `glacierTrough`) have still to meet it.

- **The rule**: a piece of a river or a stream is a glacier's where the ice lay in its cell and its bed stands over the ice age's snow line less the tongue's reach below it (the tile has both: `madeAt`'s `cap`); its floor's half width by the land it drains over that line, 150 m to 2 km in place of 700 for all [M: no figure found]; across, a parabola (b = 2) in place of a flat floor and straight walls; where a small one meets a great one it hangs (`hung_over` does it).
- **Touches**: `tiles/chords.rs`, `tiles/twigs.rs` (who is a glacier's), `rules/tileRivers.wgsl` `rise` (a third shape), `map/valleys.rs` `floor_of`. A trough is a square's form, so Better land's; these files are Rivers and lakes', where beds and banks are made.
- **Waits on Rivers and lakes**: its falls merged (RW5), and its word on `rise` and `floor_of` before they are touched; a river's bed and banks inside the trough stay theirs.
- **Hands Game - Rust conversion**: where the ice lay and how wide its trough is, for the finer forms that follow it: cirques at the valleys' heads, troughs under 1 km, the near troughs under today's glaciers (`rules/glaciers.wgsl` `glacierTrough`). None of those is a step here.
- **Checked by**: ER0's row (d) to nought; one glaciated range on a cold world and one on world 3000, from 20 km up, from a jumper in the trough, on foot at a hanging valley's lip; a tile's time.
- **Risks**: the near troughs (`glacierTrough`) must meet the tile's: told to Game - Rust conversion before ER4 is merged; the finest cells are 407 m, so a trough under 1 km wide is not this step's.

### ER5. Shown

**Done on 2026-12-29: [what is seen, and the figures](04-shown.md).** As it was planned:

As [18](../18-where-mountains-stand/04-shown.md)'s step 7: the same eyes before and after on four unlike worlds, ER0's tables beside the Earth's, the map's and a tile's time.

**What it needs**: the tables, `cargo run --profile live -p world --example graded` (`world/examples/graded.rs`) and `rivers` (`world/examples/rivers/troughs.rs`); a "before" is a build of `rust-conversion` from before ER1, and the lands' rivers have moved since: eyes over ranges and coasts, which stand still, not over a river. The times are in ER1 and ER4. ER3's and ER4's own before and after are looked at already.

## The owner's choices

1. **ER1: the insides of continents come down, by up to some 330 m, on every world with rivers.** Climate, woods and gates move with it; the look from orbit changes. My advice: yes, once ER0 has shown how much of the land it touches.
2. **No finer map and no second level.** My advice: none; [part 2](02-map-and-tiles.md#a-finer-map-or-a-second-level-no) says why.
3. **Ice by height (ER4) is written in files Rivers and lakes holds.** My advice: Better land builds it after its falls (RW5), which want the same hanging valleys, with Rivers and lakes' word on each change there.
4. **A plateau's worn edge as a true scarp**, not a ramp a cell wide. My advice: wait for ER1's pictures.

## Looked at and left

- **A simulation in steps of time** (rain drops, grids worn step by step): seconds a world, cannot be asked at one point, and the law's settled answer is had without it [S258].
- **Finer forms, Game - Rust conversion's** (hilltops' rounding, scree and cones, cirques, cliffs): not planned here. For them, what was found: creep rounds a ridge's top over 1 to 10 m each way where land wears as ours does, so nothing wider is owed; scree rests at 35 to 40 degrees, near 25 where avalanches sweep it; a cirque is about 1 km, on the shaded side, near the old snow line; the angles by material are in [part 2](02-map-and-tiles.md#the-figures).
- **Slopes by rock and climate** (`side_of`): sides reach the angle that holds only in fast ranges, and 31 degrees is that angle [S28]. Left as it is.
- **What an ice sheet leaves on low land** (moraines, drumlins, eskers): the lake districts carry that look; the rest is the ground's.
- **Coasts** ([2.14](../../terrain/2.14-coasts.md)), **wind** (the ground's plan), **karst** (caves, item 13).
- **The climate worked out again** after ER1: 96 ms more for a few tenths of a degree.

## Sources

Wikipedia pages, read by a helper on 2026-12-26: Stream_power_law, Hillslope_evolution, U-shaped_valley, Pediment_(geology) whole; Cirque, Overdeepening, Foreland_basin, Alluvial_fan, Angle_of_repose, Denudation cut short at 40,000 characters (https://en.wikipedia.org/wiki/ and the name).
Searches' answers only: J. Roering, J. Kirchner, W. Dietrich, "Evidence for nonlinear, diffusive sediment transport on hillslopes", Water Resources Research 35 (1999); MIT course 12.163, "Hillslope evolution" (ocw.mit.edu); "Is the cross-section of a glacial valley a parabola?", Journal of Glaciology; W. Graf (1970); M. Hirano and M. Aniya (1988); W. Bull, USGS Professional Paper 352-E (1964), https://pubs.usgs.gov/pp/0352e/report.pdf.
From memory, marked [M]: K's range (Stock and Montgomery 1999); a delta's depth; the Kosi's slope.
