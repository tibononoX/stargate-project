# 18, part 02: the steps of the option recommended, and the two dearer ones

Part of [18. Where mountains stand](../18-where-mountains-stand.md). **Nothing is agreed, nothing is built.** Hours are guesses, given as a range, for
a session that knows the land's code; the pace of the phases before has been some three times quicker than such guesses.

## How a step is judged

By the same measures as the Earth's ([terrain 2.15](../../terrain/2.15-where-mountains-stand.md)), on the same eight worlds as part 01, before and
after, and by pictures of the same places from the same eye: world 3000 at 22.9 N 40.9 E from 400 km, from 30 km and from the ground. A step that
moves a figure away from the Earth's without a reason said is not done. Every step moves every world's land, which is free while the game is in
development (CLAUDE.md); the stored copies are made again and the commit says what moved.

## Option A, recommended: order in what there is

Five steps and a showing. Each can be seen alone; 2 and 3 can be done without 4 and 5, and the other way round.

| Step | What is built | Done when | What the player sees | Hours |
|---|---|---|---|---|
| **A1. The measure, kept** | The research's script brought into `scripts/` (its probe of the land a small program of the workspace, or a test that writes the heights out); the eight worlds' figures in part 01 made again by one command | One command prints part 01's tables from today's code, in under 5 minutes; the Earth's line comes out as in 2.15 | Nothing. Every later step is judged by it | 4 to 7 |
| **A2. Noise under the rivers** | Where the map says mountains, the ranges' lattice (25.6 km) and the crests (5.2 and 2.1 km) no longer add height by themselves: they scale how far the land stands **over its streams' beds**, nothing at a valley's floor, in full on its ridge. The tile tells the relief that height (one number more a cell). The streams the tiles already know (30 and 7.5 km apart) become the mountains' skeleton | Land in hollows with no way out, in a window of 84 km of mountains: under 2 % (part 01 has today's); no bump over twice the line in the heights' spectrum between 4 and 60 km; the far light's slopes still right (9b, i's own picture from 400 km) | Valleys one can follow down to a river; ridges that join at passes; no pits; peaks that differ along a crest | 10 to 18 |
| **A3. A grain** | Each place of a belt knows two lengths: how far it is from its plates' edge (it does), and **how far along that edge** (new: an angle about the two plates' middles, a few products and one arc tangent). The streams' way down and the ranges' lattice are worked out in those two lengths, stretched along the belt by its kind: foothills 4 to 1, ridges 12 km apart; a core 2 to 1; stretched land 3 to 1, 30 km apart; none on a volcano's land or an old shield (3.8, 3.12's rule 5) | Slopes one way in windows of 550 km where rugged: 0.45 to 0.7 (the Earth's 0.60; today's in part 01); where three plates meet, no seam seen from 400 km nor from the ground | From orbit and from a jumper, ridges that run with their range and bend with it; long valleys along it, rivers through gaps across it | 10 to 18 |
| **A4. Belts with an inside, each its own** | Each belt (a pair of plates) draws its own numbers from the seed: its age (2.7's stream 2006, which the code never drew), its width, its height, which side is steep. Along it, high knots and low saddles every 300 to 900 km. Across it, by kind (2.15's rule 5): a low plain in front, foothills, the core, then a plateau with its rim, or a basin. The share of land that is mountains checked against the Earth's | Rugged land between 12 and 28 % of the land on the worlds with plates and seas (the Earth's 20); at least a quarter of the high land flat on top where two continents meet; no two belts of a world within a tenth of each other in width and height; a plain 100 km wide and more at the foot of every collision | No two ranges alike on one world; wide plains at the mountains' feet, great rivers along them; high plateaus ringed by ranges; passes | 12 to 20 |
| **A5. Old belts as edges that were** | A second, older set of plates' edges, drawn once from the seed and laid across the continents as they are now: each an old low belt with its own age and its grain, long and arched, cut off at today's coasts. They replace today's old ranges, which are the level lines of a noise. Those lying behind a live collision and roughly along it are raised again, with closed basins between (2.15's rule 6) | Old belts 1,000 km long and more, three times as long as wide and more; none closed on itself; 5 to 20 % of the rugged land over 1,000 km from the sea on worlds with a collision (the Earth's 15) | Low worn ranges running across a continent as the Appalachians and the Urals do; high ranges far inland with deserts and salt lakes between | 8 to 14 |
| **A6. Shown, for the owner's yes** | The same views before and after, the eight worlds' figures beside the Earth's, the costs measured on a quiet machine | The owner's yes, or what to change | The whole | 4 to 6 |

**48 to 83 hours guessed.**

**What it costs** (to be measured at A6; today's figures are in [relief](../../../rust/docs/systems/relief.md) and [a planet's map](../../../rust/docs/systems/a-planets-map.md)):

| | Today | A adds (a guess, marked as one) |
|---|---|---|
| Making a world (its map) | 155 ms on 8 cores, 360 on one | A few ms: A4's numbers a belt, A5's second set of edges looked up once a cell |
| A tile | Its plates looked up again at every cell | A5 looks up two sets in place of one: some tenths more of that part. A2's one number more a cell: 17 kB a tile |
| A point of land, on the processor | 360 ns alone, 77 in eights | A2: nothing (the same lattices, multiplied in place of added). A3: one arc tangent and a few products where a belt is: some 10 to 20 ns |
| The land on the card | 10 to 14 ms a frame at 2560 by 1440 | As the processor's: within what the ranges added on 2026-12-21 (0.08 to 0.2 ms) |

**Risks.** A2 changes the layer the owner chose on 2026-12-21 for ranges seen from orbit ("New layer of relief", [06](../06-the-phases.md), 9b, i): its
picture from 400 km is the test that it still gives them. A3's two lengths jump where three plates meet: belts must fade into each other there, and
this is the part most likely to cost more than guessed. A2 and A3 are in the files the mountains' spurs are being worked in (p2-02): they come
after it, by the same session.

## Option B, dearer: the land's large shape from its rivers

A's belts are still drawn heights: smooth bands, however well laid. B makes them **rates of rising**, and lets rivers give the heights (2.15's
rule 11; [2.17](../../terrain/2.17-how-others-lay-mountains.md), way 4).

- **B1.** A grid of the whole world at 30 km (the first level's own: 885,000 cells), made with the map. On it: how fast each cell rises (A4 and
  A5's belts), its rivers, then each cell's height as the sum up its river of `u / (k A^m)`, three to five rounds until rivers and heights agree.
  One pass each round, no steps in time: the owner's decision 10 (3.10) holds. 25 to 45 h.
- **B2.** The first level's tiles read from that grid; the map's own cells (110 km) become its means, so that climate and all the rest read what
  they read today. 20 to 35 h.
- **B3.** The same eight worlds, figures and views; the time to make a world measured. 6 to 10 h.

**What the player sees more than with A**: a range's crest line that wanders between its great rivers; deep valleys right through a belt where a
large river crosses it; plains that slope to their trunk river; plateaus eaten at their edges.
**What it costs**: 51 to 90 h after A4 and A5, which it needs. **One to three seconds more to make a world** (a guess: the nearest published
figure is 8.2 s for a million cells in Python on one core [S258]; ours would be compiled, and settled in fewer rounds), where the map takes 0.16 s
today and the load time is being fought for; 14 MB a world.
**Recommended only once A is seen**: the eye may find that A's order is enough at 30 km and over. B is then a choice made on pictures.

## Option C, dearest: plates with a history

Plates moved through some hundreds of steps before the map is made, oceans closing, continents meeting and parting
([2.17](../../terrain/2.17-how-others-lay-mountains.md), way 3). 100 to 180 h guessed, the widest guess of the three because the one paper that
does it could not be opened; a run of some seconds at each world's making; every later number hangs on it.
**What it would give over A5**: strips of foreign land along coasts, continents whose outlines fit each other, island arcs left inland.
**Not recommended**: A5 gives old belts inside continents, the gift most seen, for a tenth of the work, and nothing in the game asks for the rest.

## What none of them does

- The mountains' look within a few km (spurs, gullies, cliffs, scree): p2-02 and plan 13's.
- Glaciers' work on a range (9b, o) and the snow line's cap (3.8).
- Worlds without plates: their mountains are volcanoes, craters' rims and swells, which 2.12 and 2.9 lay out; only A2 changes them, and for the better.
