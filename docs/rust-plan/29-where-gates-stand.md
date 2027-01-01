# 29. Where gates stand: a sight as one arrives

Part of [RUST_PLAN](../RUST_PLAN.md). Asked by the owner on 2026-12-27: "how to reseed the stargates, so they appear in interesting places in their worlds. It can be an impressive view, some exotic stuff on the planet, mountains etc, anything that can give a "wow" effect because of the incredible
landscape. Not all gates should tho, some of them still need to spawn in forests, jungles etc, but I'd really like most of them to offer a really pretty sight once you arrive". Researched the same day by Doc - Research and plans. **Agreed by the owner the same day**, 7 gates in 10 with a sight, to begin now. Built since 2026-12-27 by
Game - Wormhole look; how far each step is, under "The steps".

Marks: **[C]** read in the code or counted from its kept answers (paths from `rust/`); **[S]** told by a search's answer, the page not opened; **[sum]** worked out here; **[M]** from memory or a guess.

## In short

- **Today a gate looks for level ground and for nothing else, and faces any way at all.** Of 48 gates kept as answers, every one stands in land that slopes by less than 3.6 degrees: plains. 16 are in deserts, 13 in forests, jungles or taiga.
- **The way**: the seed first draws what one is to see, among the sights its planet really has (a range, a volcano, a canyon, a lake under mountains, a giant in the sky); then the place that shows it best is looked for; and **the gate is turned to face it**, for one comes out looking the way it faces.
- **The game already knows each world's sights**: the jumper's list of places finds them (`world/src/tiles/sights.rs`). They only have to be asked before the gate is placed.
- **The quickest gain**: turning each gate to the best view from where it stands already. Half a day.
- Seven steps, 30 to 46 hours. No land is changed, no download, nothing in a frame.

## What holds a gate today

| | [C] | What it does to the view |
|---|---|---|
| 1 | Its ground under 1 degree over 20 m (the owner's), its region under 10 (`map/place.rs` `Spot::able`) | Right, but the most level places come first: 48 regions of 0.7 to 3.5 degrees |
| 2 | Four times likelier where people could live, twice by water (`KIND`, `BY_WATER`) | Nothing asks for a mountain, a cliff, a sight |
| 3 | It faces any way (`draw`: a share of a turn) | A range behind the gate is not seen as one comes out |
| 4 | **Every gate stands at one same spot of the relief's pattern** (`map/own.rs` `CARVED_AT`), the most level there is | The small land round each gate is one land, only more or less of it: the same hollows and rises at every arrival |
| 5 | Woods are cleared for the ring, the DHD, the kawoosh and the jumper alone (`woods.rs`) | In a wood no view, whatever stands behind it |

## What makes one stop and look

- Coasts, mountains and water are found the most beautiful, plain grass the least, for want of trees or a valley's shape [S: Seresinhe and others, 2017, 200,000 pictures of Great Britain rated by people; the paper itself could not be read]. The more unlike things in a view, the better it is liked [S].
- A wide view from a place that itself feels sheltered pleases more than either alone (Appleton's prospect and refuge) [S]: an edge, a ledge, a wood's end, with something at one's back.
- **How high a mountain must stand in the view** [sum, and M for what it feels like]: 3,000 m over one at 20 km is 8.5 degrees; under 2 it is a line on the horizon, 6 to 15 is a wall, past 25 it closes the view.
- **How far one sees** [sum]: standing, the ground's horizon is 4.7 km off on a world the Earth's size; at 20 km 18 m of a thing are hidden, at 50 km 160 m. On a small moon less by the root of its radius. So mountains show from far, a lake or a canyon only from close or from above.
- Three distances at once (something within 100 m, the land to 5 km, something great behind) give a view its depth [M]: what painters do.

## The rule

**1. The seed draws what kind of arrival it is.**

| Share | Arrival |
|---|---|
| **7 in 10** | **A sight** (below) |
| **2 in 10** | **In its cover**: a forest, a jungle, a mushroom wood, a moor in mist; closed in, its own beauty near: great trees, a glade, a stream |
| **1 in 10** | Anywhere, as today: so that a sight stays one |

**2. If a sight, which**: drawn among those its planet has, the rarer the likelier, the greatest of its kind more often than the next. A dull world gives the best it has: a lone hill, a wide shore, its sky.

| Sight | From where | Found by |
|---|---|---|
| A range like a wall | A plain or a valley 8 to 40 km before it, its tops at 6 to 15 degrees | The map's mountains, `Kind::Peak` |
| One great mountain, a volcano | 10 to 40 km | `Kind::Volcano` |
| A burning volcano, its lava at night | 8 to 20 km, off its ash and lava (`off_fires`) | `Kind::Burning` |
| Over a great drop: a canyon, a valley, a crater, a caldera | Its rim, 30 to 200 m back from the edge, the ground falling away before the gate | `Canyon`, `Crater`, `Caldera`; cliffs once built ([the ground's part 41](20-the-ground/41-cliffs.md)) |
| A lake or a fjord with mountains behind | The shore, 5 to 30 m over the water | `Lake`, `Fjord`, the map's coasts |
| The sea from a height | A coast's top, 30 to 200 m over it | Coasts |
| A glacier's end, ice walls | 1 to 10 km | `Glacier` |
| Strange ground: a dune sea, badlands, a salt flat, hot springs, lava fields | At its edge or within it | The grounds' fields, `SaltFlat`, `Springs` |
| Falls and rapids | 100 to 600 m | [Rivers](24-rivers-and-lakes.md), once RW5 is in |
| The sky: a giant, rings, a great moon, several suns, the northern lights | Where it stands 10 to 35 degrees over the horizon, over land worth seeing | `rules/src/heavens`, `orbits` |

**3. The place**: some 12 places round that sight, at the right distance, that a gate can stand on; each view scored on the land's 1.6 km squares; the best 3 again on the finest, where today's search for level ground runs. The best one stands. None good enough: the next sight, three at the most, then today's draw.

**4. A view's score**, from eyes 1.7 m up at the gate, 48 rays over the 100 degrees before it (none over the rest: no part of the score reads it), out to 60 km, the planet's bend counted. Each part 0 to 1, the weights a first guess [M], set in GP7 on pictures:

| Part | Weight | Full when |
|---|---|---|
| The drawn sight seen, within 25 degrees of the way out | 3 | All its top shows |
| How high the land stands | 2 | Its highest at 6 to 15 degrees |
| How uneven the skyline is | 1 | It strays by 3 degrees |
| Depth: land seen near, to 5 km, and past 10 | 1.5 | All three |
| The land falling away before one | 1.5 | 100 m lower within 2 km |
| Water seen | 1 | Three tenths of the way round what is before one, half a degree of it (a tenth of the whole view, as first written, is more than a flat lake ever fills from eyes 1.7 m up) |
| Unlike covers in view | 0.5 | Three |
| Shut in: ground or woods over the eyes within 200 m, before it | -3 | |

**5. It faces the best 100 degrees**, the sight a little to one side (10 to 20 degrees), so that the DHD does not stand before it. Of two alike, the one lit by day: looking away from its equator, its mountains have the sun on them.

**The same for every player**: the score by our own sums, rounded to a thousandth, the first of equals: a desktop and a browser must find one place.

## The steps

| | What | Touches | Hours |
|---|---|---|---|
| **GP1** | **Done** (2026-12-27). **The measure**: 200 gates as they are, each one's score by part, its cover, its sight; kept to compare | `world/src/worlds/view.rs`, `world/examples/gates/` (new) | 3 to 5 |
| **GP2** | **Done** (2026-12-27). **Each gate turned** to the best view from where it stands | `map/place.rs` `draw`, `worlds/trodden.rs` | 3 to 4 |
| **GP3** | **Done** (2026-12-27). **The sights drawn, the places tried** round them | `map/place.rs`, `worlds/scenes.rs` (new) | 8 to 12 |
| **GP4** | **Done** (2026-12-27). **The near view**: woods and rises before it counted; a glade that opens towards the sight in a wood | `view.rs`, `world/src/woods.rs`, `strewn.rs` | 5 to 8 |
| **GP5** | **Done** (2026-12-27). **Not the same ground at each gate**: 12 level spots of the relief's pattern in place of one, by its world's seed | `map/own.rs`, `examples/flat_spot.rs` | 4 to 6 |
| **GP6** | **On hold** (the owner, 2026-12-28: "Not now"). **The sky's sights** | `scenes.rs`, `rules/src/heavens` | 3 to 5 |
| **GP8** | **Done** (2026-12-27). **Canyons and valleys** (the owner, 2026-12-27: "Don't forget about canyons, valleys between mountains etc, it can also be really nice spots"): on a valley's floor between its mountains, looking along it; in a canyon or on its rim | `scenes.rs`, `view.rs`, `map/place.rs`, `tiles/finest.rs` | 8 |
| **GP7** | **Shown**: 48 arrivals before and after on one sheet, by day, straight out of the gate; the owner strikes out the dull ones, the weights set by it | A driven copy | 4 to 6 |

**What GP1 and GP2 told** (2026-12-27; seeds 1 to 200, `examples/gates`; as they were: `examples/gates/as_they_were.tsv`):

| The 200 gates | A tenth under | A quarter under | Half under | A quarter over | A tenth over | At 2.75 or more |
|---|---|---|---|---|---|---|
| As their seeds faced them | -2.48 | -2.47 | 1.78 | 2.16 | 2.75 | 20 |
| Turned (GP2) | -2.48 | -2.47 | 1.99 | 2.44 | 3.06 | 31 |

- **2.75 is the mark**: what today's best tenth has. The plan asks it of at least 140 of the 200.
- **Turning alone does little**: one gate in four stands in a wood that closes every way (under -2), and hardly any has a named sight in view (1, then 2). Twelve arrivals looked at in an open copy: plains, a low hill or two.
  What is gained comes from GP3.
- **What turning costs** (timed alone, 25 worlds, twice, on one thread): 0.75 s to place a gate in place of 0.38, so 0.37 s more a world, once, as it is made: over the 0.1 to 0.25 planned.
- **A wood hides what is behind it** (14 m of trees, looked at 50, 120, 300 and 1,200 m off): without it jungles scored for hills nobody sees. **A basin is no sight**: hundreds of km wide, one stands in it and sees nothing of it.
- 50 of the 200 are in jungles, forests or taiga. The steepest ground, 1.74 degrees within 20 m, was so before any was turned.

**What GP3 and GP5 told** (2026-12-27; the same 200, `examples/gates`). Looked at in the game, the first measure was wrong: it gave its best marks to flat plains, for a salt flat or a line of water. It was set again on 33 arrivals: **high land makes a fine arrival**, broad and before one, 10 degrees and more the best; water counts where 1.5 degrees of it show; a salt flat, a delta and hot springs are no sights from the ground. **3.5 is a view one stops for.**

| The 138 gates whose seeds ask for a sight | A quarter under | Half under | A quarter over | 3.5 and more | Nothing over 3 degrees |
|---|---|---|---|---|---|
| Put as before this plan | 0.68 | 1.35 | 1.79 | 1 | 121 |
| Before a sight (GP3, GP5) | 2.22 | 3.49 | 4.89 | **68** | 42 |

- (Told last on everybody's work of that evening, the new shores and rivers with it; 70 and 38 before.)
- Of all 200, 105 are over what the best tenth of the old ones have (2.29). **The 140 asked for are not reached.** 48 gates are put deep in their cover, most shut in: GP4's. And many worlds have little high land by level ground: in 14 of 28 looked through, none of 36 regions had any that rises by one in ten.
- **How it looks for one**: by how mountainous the map has a cell and those round it (of the map's figures the one that foretells high land best, told over 1,008 regions; how much higher the next cell stands foretells plateaus), then by the heights of the region, every 6 km, for the level places with the highest land before them.
- Named sights are few: 3 glaciers, 2 volcanoes, one of them burning, a lake, a salt lake. 34 of the 138 stand on ice, for mountains are cold: for the owner's eye in GP7.
- The steepest ground is 1 degree.
- **What it may cost** (the owner, 2026-12-27): "Placing the gate can take as much as 5 seconds it's okay", then "Yes we'll optimize later, focus on great views". So nothing is cut from the search for speed; the time is spent on more tries, for finer views.
- **What it costs now** (GP4, GP8; timed alone, 30 worlds, one by one): half take 3.3 s or less, the mean 3.5, one in ten over 7.4, the longest 8.4. The owner, 2026-12-28: "8 seconds is okay for now, we'll optimize later". To try then, first telling where the time goes (not told yet): `trodden.rs` `drawn_at` makes the squares under a gate one after another where the crew could make them at once, and `hollows` has its squares made again by `under`.
- **What it cost with GP3**: 1.71 s to place a gate (timed alone, 40 worlds, one thread), for 0.28 as its seed alone draws it and some 0.75 turned (GP2): a second more, once a world. The owner, 2026-12-27: "If the placement means you have to wait 1 second more during the wormhole trip or during first loading, it's okay [...] as long as it doesn't make you wait when you're already in game". It does not: a world is placed by a job of its own (`worlds/mod.rs` `World::step`), no frame waits for it. Passing over places that look poor from afar was tried: 36 fine views in place of 70 that day, and no quicker.
- Learnt: a square costs some 50 ms, so the far land is read by squares of 400 km; the small land round a gate turns with it, so it must be open **before** the gate, not anywhere round it; a score is looked at in the game before it is worked for.

**The last look** (2026-12-27, in an open copy, on the lakes' new shores, RW6): nine arrivals, five of them by water (worlds 46, 149, 56, 33, 180): every gate stands dry, on level ground. Worlds 14, 120, 36 and 12 come out before great slopes, 180 before a lake under hills; 46, 149 and 33 are wide flat country with a line of water far off, 56 an ice field with a low rise: among the plain ones still, for GP8 and GP7.

**For GP4**: world 128 shows what it is for: a meadow under tall crimson trees, one of the finest of ten arrivals drawn at random, and marked -2.6 for being shut in: a wood is a sight when it opens before the gate. `woods.rs` `Woods::made` and `strewn.rs` `tile_into` leave out what stands in the gate's room (`clear_of_gate`, `clear_by`): a glade is one more shape there, told by the gate (`worlds/mapped.rs` `Gate`). `view.rs` `ray` counts a wood's trees 50, 120, 300 and 1,200 m off; `scenes.rs` `seen` passes woods over (`WOODS`).

**For GP8** (canyons and valleys; done before GP7, whatever its number). Read in the code on 2026-12-27: three rules keep every gate out of them, none of them the owner's.
1. `tiles/finest.rs` `off_rivers`: none within 800 m of a river, for a valley's hills rise from it. It stands in for "level", from before a gate's ground was judged as it is drawn (`trodden.rs` `drawn_at`): what must stay is dry ground, off the river's own bed and banks.
2. `map/place.rs` `STEEPEST`: none where the country round slopes by more than 10 degrees. The owner's rule is the ground within 20 m, which stays.
3. `scenes.rs` `under_the_high` reads the land every 6 km: it steps over nearly every valley. A valley's river is known to the map (`map/valleys.rs`: its bed, how wide its floor is, how steep its sides; a glacier's trough has a wide flat floor), so its floor can be gone to straight.

And a canyon is no sight by its name (`view.rs` `is_it`), rightly from the plain, where one sees nothing of it: from its floor its walls are high land like any other, from its rim the ground falls away. There are few: 18 on seven of the worlds counted by [plan 25](25-erosion/03-the-steps.md); their walls are being given [their stone](20-the-ground/41-cliffs.md) (C3).

**What the measure told** (2026-12-27, 40 worlds): on a valley's floor, as on its rim, 2 to 4 places in 100 are level by the ground as it is drawn, in four valleys of ten at least one of 40 tried; what refused them all was the guess by the small land's worst. The rivers' own lines were no help: kilometres off, for a map's own places had not been put back
where its land is drawn. **That was a fault of the sights too**: lakes, peaks, glaciers, canyons, deltas, and the names of rivers and ranges on the jumper's glass, all told up to some 30 km from where they are. Mended at its root (`map/ways.rs` `laid`), held by a test: 11 lakes of 11 in water, half of the rivers' points on the river itself.

**Asked next** (the owner, 2026-12-27, to Tool - Merging): "Maybe jungles and forests have lost too many gates yes, and also jungle or dense forest spawn can also be considered as a great sight / For world 3000 keep it in jungle like was (and lock world 3000 as a dev world anyway)". So:

- World 3000's gate is held in its jungle, on the nearest level ground to where it stood (`worlds/held.rs`), whatever the rules or the land become. We read the lock as its gate's alone.
- A jungle or a dense forest is a sight of its own (`scenes.rs` `WOODED_ONES`): some of the gates that ask for a sight have one, where their world has any, a glade always open before them.

**Built** (`worlds/hollows.rs`, `scenes.rs` `among_the_high`): the finest squares of the mountains read for their valleys and their drops. The 200 gates told again, GP4 with them:

| The 138 gates whose seeds ask for a sight | A quarter under | Half under | A quarter over | 3.5 and more | Nothing over 3 degrees |
|---|---|---|---|---|---|
| GP3, GP5 | 2.22 | 3.49 | 4.89 | 68 | 42 |
| With valleys, drops, glades and the sights where they are (GP4, GP8) | 2.66 | 4.30 | 5.62 | **81** | 27 |

| Then more tried, the best five places turned before one is taken, woods as sights; on the land worn to its rivers | 2.59 | 4.71 | 5.89 | **89** | 31 |

- 76 of the 200 stand in a jungle, a forest or a taiga (58 before the land was worn, 44 before this plan). A wood's glade is marked low for being shut in, though it is one of the sights asked for.
- **Learnt**: a place was chosen by its finest way out, then turned to one whose ground is level: worlds 17, 76 and 84 lost half their mark so. The best five are now turned each, and the one that shows the most so stands.
- **Learnt**: more tries at random made as many gates worse as better; reading 16 squares of mountains for their valleys and drops (cheap), and going to the best ten alone, is what paid.
- A third of the gates drawn for a sight still have under 3.5: woods, and worlds with little high land.
- **Looked at** in the game (2026-12-27): world 75 comes out in a meadow between two great cliffs, 164 before red cliffs under snow, 124 in a valley of ice, 134 before a volcano, 133 in a red forest before a lake; 37, 47 and 56 in glades, 3000 deep in its jungle; plain still: 153 (dunes), 155 (tundra), 38.
- Not tried: the browser's version, how long it takes there.

**For GP6** (the sky's sights): `scenes.rs` `chosen` draws what a gate is before, `trodden.rs` `turned` weighs a way by what the land shows (`score`) and the sun on it (`SUNLIT`): a planet, a ring or a sun that stands still in the sky is one more part there, told by its way and its height over the skyline (`view.rs` `Panorama::view`), only on worlds where it does not move.

Scripts and tables: `F:/devWeb/stargate-build/wormhole/gates` (`gp3e.sh` builds and tells, `time.sh` times).

30 to 46 hours. GP1 and GP2 can go now and alone. Each is finished, checked and merged by itself.

**Checked**: GP1's table again after each step (at least 7 gates in 10 over the score that today's best tenth has); every gate's ground still under 1 degree within 20 m and off lava, water and ash (the tests there are); shares of covers told, forests and jungles at least one gate in five; the same places from the page as from the desktop.

**Costs** [sum]: 12 places on one or two of the 100 km squares and 3 on the finest, 64 rays each: 0.1 to 0.25 s a world once, on the job that makes it ahead, while a gate is dialled. A first start waits for it: the one place it is felt, of some 4.4 s today.

## Risks

1. **The land is still changing** (erosion's ER1, cliffs, falls, caves): nothing of a place is kept with the game, so each change places the gates again by the same rule. The weights are set once the great changes are in.
2. **A saved visit keeps its gate** (`desk/src/resume.rs` holds where it stood): a save from before must be told apart and its gate placed anew, or one comes back to a gate on the old spot.
3. **Level ground is rare on rims and ledges**: 1 degree over 20 m stays. If GP3 finds too few, GP5's spots are the first answer; a stone terrace under the gate, the second, to be asked of the owner.
4. **Worlds of the show** keep the cover canon gives them; the sight is then looked for inside it.
5. **Night, fog, a storm**: some arrivals will show nothing. Left so: the next day does.
6. The galaxy's map tells a world by its seed's biome before one has been there (`seeded_planet`), its gate then stands in its place's own: as today, no worse.

## Looked at and left

- **The land shaped round the gate** (a mountain put there): nothing is changed for a gate today, and that is why it looks natural.
- **Every place of a planet scored**: 55,000 cells for one gate; its sights are known, so 12 places do.
- **A picture judged by a trained program**: a download and a dependency; the owner's eye on 48 pictures is better.

## The owner's choices, with our advice

Answered on 2026-12-27: yes, as advised.

1. **How many gates have a sight?** 7 in 10, 2 in 10 in forests, jungles and the like, 1 in 10 anywhere (**advised**); or more, or fewer.
2. **When?** Now for the measure and the turning (GP1, GP2), the rest straight after, the last look once the erosion, cliffs and falls are in (**advised**); or all of it after them.

## Sources

Told by searches, not opened: [Seresinhe, Preis, Moat 2017](https://royalsocietypublishing.org/doi/10.1098/rsos.170170) (its page refused programs; its features by weight not found); [prospect and refuge, and borrowed scenery](https://link.springer.com/article/10.1186/s40410-018-0079-3). Read on Wikipedia: Horizon (the distance by height and radius).
Not found: Higuchi's angles for mountains (*The Visual and Spatial Structure of Landscapes*); ours are guesses, to be set by eye.
