# Erosion, 2: what belongs to the map, what to the tiles, and the figures

Part of [erosion](../25-erosion.md). **[C]** read in the code; **[R]** a page read by a helper that opens pages, its report read by me; **[S]** a search's answer, the page not opened; **[sum]** worked out here; **[M]** from memory or a guess. [S..] are in [the terrain's sources](../../terrain/sources.md).

## Each form by its size

| Form | Its size | Who can hold it |
|---|---|---|
| A continent's low inside, graded to its great rivers | 300 to 3,000 km | **The map** (cells of 58 to 133 km) |
| The plain at a range's foot, a great fan | 50 to 300 km | The map, 1 to 3 cells: as a ramp, no finer |
| How much rock a river carries, where it is laid | a river's length | The map, down its rivers |
| The old ice's reach, its snow line | a range | The map (it has both) |
| A range's valleys and ridges | 5 to 50 km | The tiles' streams, 26 and 6.5 km apart (they do) |
| A glacier's trough | 1 to 5 km wide, 10 to 200 km long | The tiles' finest cells (407 m) and the near rule |
| A delta | 10 to 200 km | The map says how large, the tile draws it (they do) |
| A fan | 1 to 20 km | The same (they do) |
| A cirque | 1 km [R] | The near rule alone |
| Scree, cones | 10 to 500 m | The near rule alone (it has them) |
| A hilltop's rounding | under 100 m (below) | The near rule alone (it has it) |

## The answer

**The map keeps the accounts, the tiles draw the forms.**

- **The map's**: what cannot be known at one point: where each river's falling line lies, how long its rivers have had to cut back, how much rock each carries and where its slope must steepen to carry it, where the old ice lay and how high its snow line stood.
- **The tiles' own rule's**: every form narrower than a cell of the map, drawn from the numbers the map hands down. Down to some 50 m a point they are Better land's to build; finer, Game - Rust conversion's ([who builds what](../25-erosion.md#who-builds-what)).
- **The map hands the tiles**: (1) how far each cell's land was lowered towards its river, m: a plane, new; (2) what was laid: lakes' fill and loess, which it has, a range's foot as part of (1); (3) for fans and mouths, their size from the load: the lists it has; (4) the ice age's snow line, m, a number a cell: it has the ice's reach and summer warmth, the tiles work it out the same way (`madeAt`).
- **The tiles hand the map**: one thing, since 2026-12-26: the land as their rule has it along each river, so that no bed hangs over it (`tiles/beds.rs`, once a world). Nothing more is needed: a lowered cell is lowered in the tile's rule too, so the beds follow by themselves.

## A finer map, or a second level: no

- **A finer map** (192 a side, four times the cells): everything the map does costs four times. Its climate alone is 96 ms of the 360 a map takes on one core: some 380 [sum], over the 500 allowed before anything is added.
- **A second level for water alone** (the first level's 30 km: 885,000 cells): the flood and the flows are some 14 ms on the map, so some 220 ms and 14 MB there [sum]. But the streams of that size are already laid, by rule, a tile at a time (`twigs.rs`), and a flood over a stored grid would lay them otherwise: two answers for one stream, and rivers that climb again. It is [18](../18-where-mountains-stand/02-the-steps.md)'s option B, which the owner did not take.
- **What it would give that the map cannot**: a plateau's edge eaten back as a true scarp, a divide that wanders. On the map those are ramps a cell wide. If the pictures ask for it: a mark of its own on the tiles, as benches are, not a level.
- **The law needs no grid**: where the land has had time, the stream power law's answer is a sum up each river, `bed = mouth + sum of ks × A^-θ × length` [S258]. `cut` and `bed_under` are that sum already. The step proposed is one more sum up the same rivers.

## The figures

| | Figure | From |
|---|---|---|
| **The law** | A river lowers its bed by `K × A^m × S^n`; where rivers have settled, `m/n` is about 0.5 | [R: Wikipedia, Stream power law, whole] |
| | Ours: `θ = 0.45`, `ks` 30 to 480 m^0.9 | [C], [S30] |
| | A step in a bed runs upstream at `K × A^m` (n = 1): a great river is graded far inland, a small one stays hung | [sum from the law] |
| | K: 2e-5 with m 0.4 in one paper's ranges of soft rock; some 1e-6 to 1e-5 for the land at large | [S258]; [M] |
| | By K 2e-6 a year and m 0.45 [sum]: 500 km in a million years where a river drains a million km², 63 km at 10,000 km², 8 km at 100 km² | |
| **How fast land wears** | Active ranges 0.5 to 2 mm a year, the fastest 5 to 10, old ranges 0.02; taking 1 km of rock off lowers the land by a sixth of it | [S31], in [3.8](../../terrain/3.8-ranges.md) |
| | Mountains are built up to 8 times as fast as they wear on the mean; a river's load changes fivefold from year to year | [R: Wikipedia, Denudation, its first two thirds] |
| **Slopes that hold** | Valley sides in fast ranges 30 to 35 degrees, then landslides; soil 25 to 30 | [S28], [3.3](../../terrain/3-surface.md) |
| | Loose stuff: dry sand 34, gravel with sand 25 to 30, crushed stone 45, granite blocks 35 to 40, snow 38, ash 40, wet clay 15 | [R: Wikipedia, Angle of repose, its table] |
| | Rockfall scree 35 to 40, swept by avalanches near 25 | [S217], [S215], in [3.14](../../terrain/3.14-snow-on-things-avalanches-scree.md) |
| **Creep** | Soil moves downhill as `K × slope`; faster and faster near a critical slope | [R: Wikipedia, Hillslope evolution, whole: no figure] |
| | K: 0.003 m² a year in one study's runs; 0.005 in wet wooded mountains; 0.017 on bare frosted tops | [S: Roering and others 1999; an MIT course's notes] |
| | So a ridge's top is round over `side × K / (2 × wear)` each way [sum]: 1 m in a young range, 10 m in an old one or on quiet land, 100 m only where land wears under 0.002 mm a year | |
| **Glaciers' valleys** | Across: `z = a × y^b`, b 2.0 to 2.2 measured on one valley (a parabola), 1 to 2 in theory; a trough is told by b and by its depth over its width | [S: Journal of Glaciology; Graf 1970; Hirano and Aniya 1988] |
| | A V becomes a U in 10,000 to 100,000 years; floors dug 10 to some hundreds of m under their sill; the deepest dug where the ice was thickest and narrowest | [R: Wikipedia, U-shaped valley, whole; Overdeepening, in part] |
| | Sognefjord: 205 km long, 4.5 km wide, 1,308 m under the sea, its sill at 100 m. A valley lake: 120 km by 3.5 km | [R: the same] |
| | A cirque: about 1 km long and 1 km wide, on the shaded side, near the snow line | [R: Wikipedia, Cirque, its first four fifths] |
| **At a range's foot** | The foreland: the Ganges' over 12 km of fill, others 8 to 10 km. No widths given | [R: Wikipedia, Foreland basin, in part]; [2.15](../../terrain/2.15-where-mountains-stand.md) |
| | Fans: a few m to 150 km across, 1.5 to 25 degrees, steepest at the top; the Kosi's 15,000 km², 100 million m³ of rock a year; three fans take 750 km of the Himalaya's front | [R: Wikipedia, Alluvial fan, its first two fifths] |
| | A fan's area goes as its basin's to a power under 1 | [S: Bull 1964, Hooke 1968]; ours 0.5 × A^0.9 [C] |
| | Rock slopes at a dry range's foot: 0.5 to 7 degrees, the mountain rising at 15 and more from them | [R: Wikipedia, Pediment, whole] |
| | A plain worn almost flat: under 10 m a km | [R: the same] |

Not found, and asked of nobody again: K by kind of rock; a trough's width against the ice it carried; a foreland's width; the slope a river needs for a given load (the step that uses it is tuned on our own worlds instead).
