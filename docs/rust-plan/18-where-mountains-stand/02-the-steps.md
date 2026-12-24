# 18, part 02: the steps of the option recommended, and the two dearer ones

Part of [18. Where mountains stand](../18-where-mountains-stand.md). **Option A agreed by the owner on 2026-12-23, A1 to A4 first; what is built: [part 03](03-what-was-built.md).** Hours are guesses, given as a
range, for a session that knows the land's code.

## How a step is judged

By the same measures as the Earth's ([terrain 2.15](../../terrain/2.15-where-mountains-stand.md)) and on the same seventeen worlds as
[2.16](../../terrain/2.16-our-mountains-measured.md), before and after; and by pictures of the same places from the same eye: world 3000 at
22.9 N 40.9 E from 400 km, from 30 km and from the ground. A step that moves a figure away from the Earth's without a reason said is not done.
The Earth's figures are a yardstick for rules, never a shape to copy: a world's own numbers may differ, by its plates and its water. Every step
moves every world's land, which is free while the game is in development (CLAUDE.md); the stored copies are made again and the commit says what
moved.

## Option A, recommended: order in what there is

Six steps and a showing. Steps 2 to 4 are the planet's layout, 5 and 6 a range's inside; the two groups do not need each other, and the layout goes first.

| Step | What is built | Done when | Hours |
|---|---|---|---|
| **A1. The measure, kept** (done, 2026-12-23) | The research's script brought into `scripts/`, and its probe of the land a small program of the workspace: the map's cells, the tiles' heights and a window of ground written out with no game opened | One command prints 2.16's tables from today's code in under 5 minutes; the Earth's line comes out as in 2.15 | 4 to 7 |
| **A2. Belts with an inside, each its own** (done, 2026-12-23) | Each belt (a pair of plates) draws its own numbers from the seed: **its age** (2.7's stream 2006, never drawn: today one age a world), its width, its height, which side is steep. **Along it**, high knots and low saddles every 300 to 900 km, by a noise of the distance along the edge. **Across it**, by kind (2.15's rule 5): a low plain in front, foothills, the core, then a plateau with its rim, or a basin; today each is one bell | Young and worn belts on every world with four belts and more; no two belts of a world within a tenth of each other in width and height; rugged land 12 to 28 % of the land on the worlds with plates and seas (today the middle one has 9.1 at the map's scale, the Earth 23.1); slopes one way at the map's scale 0.5 to 0.75 (today 0.87, the Earth 0.61) | 12 to 20 |
| **A3. Old belts as edges that were** (done, 2026-12-23) | A second, older set of plates' edges, drawn once from the seed and laid across the continents as they are now: each an old low belt with its own age, long and arched, cut off at today's coasts. They replace today's old ranges, the level lines of a noise (`worn`). Those lying behind a live collision and roughly along it are raised again, with closed basins between (2.15's rule 6) | No old belt closed on itself; old belts 1,000 km long and more, three times as long as wide and more; 8 to 25 % of the rugged land over 1,000 km from the sea on the worlds with a collision (today the middle one has 2, the Earth 25 at the map's scale) | 8 to 14 |
| **A4. Low land** (done, 2026-12-23) | A continent's inside no longer one noise about one height: low platforms and basins as wide as the old belts leave between them, a plain along each quiet coast (one with no edge of plates along it) 50 to 300 km wide, none on a coast where a plate dives; the land's height checked against the sea's level each world's water sets | Low plains (under 300 m, less than 300 m of relief within 140 km): 15 to 40 % of the land on the worlds with land over two fifths of the globe (today 4 to 12, the Earth 26) | 5 to 9 |
| **A5. Ridges from the streams** (done, 2026-12-24) | Where the map says mountains, a crest is no longer a noise's line. The land stands over its streams' beds by how far it is from the nearest one, up to the slope its rock holds: **the ridges are the divides between streams**. The tiles know streams 30 and 7.5 km apart; a third level, some 2 km apart, comes in the tiles of 1.9 km, in the place the crests and spurs hold today. The lattices (25.6, 5.2 and 2.1 km) are kept to roughen only: each scales that height over the bed, nothing at a valley's floor, in full on its ridge, and draws no line of its own. The tile tells the relief the height over the bed and the way to the stream (two or three numbers more a cell). It begins by measuring the tiles' land with no lattice at all, which the research could not | Land in hollows with no way out, in 2.16's windows: under 3 % (today 19 to 36); no crest closed on itself in shaded relief; ranges still show a lit and a shaded side from 400 km (9b, i's own picture); a tile's making no more than a fifth slower | 14 to 24 |
| **A6. A grain** (**done, 2026-12-24**, otherwise than said here: [how](03-what-was-built.md#valleys-along-their-range)) | Each place of a belt knows two lengths: how far it is from its plates' edge (it does), and **how far along that edge** (new: an angle about the two plates' middles, a few products and one arc tangent). The streams' way down and the ranges' lattice are worked out in those two lengths, stretched along the belt by its kind: foothills 4 to 1, ridges 12 km apart; a core 2 to 1; stretched land 3 to 1, 30 km apart; none on a volcano's land or an old shield (3.8, 3.12's rule 5) | Slopes one way in windows of 550 km on the finer grid, where rugged: 0.45 to 0.7 (today 0.28 on world 3000, the Earth 0.60); where three plates meet, no seam seen from 400 km nor from the ground | 10 to 18 |
| **A7. Shown, for the owner's yes** (**done, 2026-12-24**: [what it showed](04-shown.md); the owner: "Yes, put them in") | The same views before and after, the seventeen worlds' figures beside the Earth's, the costs measured on a quiet machine | The owner's yes, or what to change | 4 to 6 |

**57 to 98 hours guessed.** What the player sees at each step is in [the index](../18-where-mountains-stand.md#the-steps-of-option-a).

**What it costs** (guessed before; measured: [part 04](04-shown.md#what-steps-5-to-7-cost); today's figures are in [relief](../../../rust/docs/systems/relief.md) and
[a planet's map](../../../rust/docs/systems/a-planets-map.md)):

| | Today | A adds (guesses, each to be measured) |
|---|---|---|
| Making a world (its map) | 155 ms on 8 cores, 360 on one | A few ms: A2's numbers a belt; A3's second set of edges looked up once a cell: the plates' lookup done twice (what share of the 155 ms it is was not measured) |
| A tile | Its plates looked up again at every cell | A3: two sets in place of one. A5: two or three numbers more a cell, 34 to 51 kB a tile; its third level of streams is the one cost that could be felt, and is measured first |
| A point of land, on the processor | 360 ns alone, 77 in eights | A5: a few ns (the same lattices, multiplied in place of added, and the tile's numbers read). A6: one arc tangent and a few products where a belt is: some 10 to 20 ns |
| The land on the card | 10 to 14 ms a frame at 2560 by 1440 | As the processor's: within what the ranges added on 2026-12-21 (0.08 to 0.2 ms) |

**Risks.**
- A5 changes the work of the layer the owner chose on 2026-12-21 for ranges seen from orbit ("New layer of relief",
  [06](../06-the-phases.md), 9b, i): its picture from 400 km is the test that it still gives them.
- A6's two lengths jump where three plates meet: belts must fade into each other there. (Done without them: which way a range lies is read off the map.)
- A5 and A6 are in the files the mountains' spurs were worked in (p2-02, done). The spurs made
  there sit on the crests' lines; with A5 they sit on the streams' divides, so part of that work is laid again on a new base.
- A2 to A4 change what the climate, the rivers and the biomes read (heights, where rain falls): each world's weather and woods move with them.
  That is free while the game is in development.
- **No waves**: A2's knots and A6's stretched lattice are the places where a marbled or contour-like pattern could come back (the owner's
  rule): knots by distance along a real edge, never a noise's level line; folds straight for five times their width and more.

## Option B, dearer: the land's large shape from its rivers

A's belts are still drawn heights: bands, however well laid. B makes them **rates of rising**, and lets rivers give the heights (2.15's
rule 11; [2.17](../../terrain/2.17-how-others-lay-mountains.md), way 4).

- **B1.** A grid of the whole world at 30 km (the first level's own: 885,000 cells), made with the map. On it: how fast each cell rises (A2
  and A3's belts), its rivers, then each cell's height as the sum up its river of `u / (k A^m)`, three to five rounds until rivers and heights
  agree. One pass each round, no steps in time: the owner's decision 10 (3.10) holds. 25 to 45 h.
- **B2.** The first level's tiles read from that grid; the map's own cells (110 km) become its means, so that climate and all the rest read
  what they read today. 20 to 35 h.
- **B3.** The same worlds, figures and views; the time to make a world measured. 6 to 10 h.

**What the player sees more than with A**: a range's crest line that wanders between its great rivers; deep valleys right through a belt where
a large river crosses it; plains that slope to their trunk river; plateaus eaten at their edges.
**What it costs**: 51 to 90 h after A2 and A3, which it needs. **One to three seconds more to make a world** (a guess: the nearest published
figure is 8.2 s for a million cells in Python on one core [S258]; ours would be compiled, and settled in fewer rounds), where the map takes
0.16 s today and the load time is being fought for; 14 MB a world.
**Recommended only once A is seen**: the eye may find that A's order is enough at 30 km and over. B is then a choice made on pictures.

## Option C, dearest: plates with a history

Plates moved through some hundreds of steps before the map is made, oceans closing, continents meeting and parting
([2.17](../../terrain/2.17-how-others-lay-mountains.md), way 3). 100 to 180 h guessed, the widest guess of the three because the one paper
that does it could not be opened; a run of some seconds at each world's making; every later number hangs on it.
**What it would give over A3**: strips of foreign land along coasts, continents whose outlines fit each other, island arcs left inland.
**Not recommended**: A3 gives old belts inside continents, the gift most seen, for a tenth of the work, and nothing in the game asks for the
rest.

## What none of them does

- The mountains' look within a few km (spurs, gullies, cliffs, scree): p2-02 and plan 13's.
- Glaciers' work on a range (9b, o) and the snow line's cap (3.8).
- Worlds without plates: their mountains are volcanoes, craters' rims and swells, which 2.12 and 2.9 lay out; only A5 changes them, and for
  the better (their land has streams too).
