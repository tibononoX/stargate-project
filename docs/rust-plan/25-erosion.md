# 25. Erosion over a whole planet

Part of [RUST_PLAN](../RUST_PLAN.md); it is item 9 of [better land](08-better-land.md), step by step. Asked by the owner on 2026-12-26 ("do a detailed, step by step research on your plans first, so you know what you have to do"). Researched the same day by Doc - High Intensity, for World - Better land, who builds it. **Agreed: item 9 itself. Its steps and the four choices below are not answered yet.** Nothing was built, measured or looked at for this page: it is read in the code, reckoned, and looked up.

| Part | What it holds |
|---|---|
| [1. What the land does now](25-erosion/01-what-the-land-does.md) | The map's cells checked; what wears and lays today, by file and function, from the map to the near land; its five faults |
| [2. Map, tiles, figures](25-erosion/02-map-and-tiles.md) | Each form by its size and who can hold it; what the map hands the tiles and the tiles the map; why no finer map; the figures with their sources |
| [3. The steps](25-erosion/03-the-steps.md) | ER0 to ER5 in full: rule, files, checks, hours, risks; the owner's choices; what was looked at and left; sources |

## In short

- **Most of what item 9 named in 2026-12-17 is in the game since**: valleys and ridges from streams (18), gullies, fans at their feet, cliffs and their scree (13, step 6), beds that never climb (24), the ice's saw, loess, lakes filled by their rivers.
- **What is lacking is at the largest size**: the land is not graded to its rivers. A continent's heights come from a rule that knows no river, and a bed may lie at most 150 m under quiet land: so a great river stands as high as the plain it crosses, in a trench all across it, and our low insides stand twice as high as the Earth's (438 m against 241, 200 to 300 km from a quiet coast, world 3000). Read in the code; how often, ER0 measures first.
- **The mend is one sum more up the rivers the map already has** (ER1): each river's falling line, how far a cut has had time to travel up it, and the land brought down to that line and what it keeps over it. Under 1 ms a map, nothing in a frame, and `cut` gives the graded beds by itself.
- **The map keeps the accounts, the tiles draw the forms.** No finer map and no second level: a finer map breaks the 500 ms by its climate alone, and a second level of water would lay the tiles' streams a second way.
- **Three smaller faults**: nothing is laid at a range's foot (ER2); a delta and a fan are not sized by their river's load (ER3); glaciers carved by the map's cell, 58 to 133 km, not by height (ER4).

## The steps

| | Step | Hours | Waits for |
|---|---|---|---|
| ER0 | **The measure, kept**: how deep rivers lie, the land by its distance from the sea, the rock's accounts, the map timed again | 4 to 6 | Nothing: beside Rivers and lakes |
| ER1 | **The land graded to its great rivers** | 10 to 16 | RW2, merged |
| ER2 | **A range's foot**: plains that rise to their mountains | 3 to 5 | ER1 |
| ER3 | **One load**: deltas and fans by what their rivers bring | 4 to 7 | A word with Rivers and lakes (`map/shapes.rs`) |
| ER4 | **Ice by height**: troughs where the ice was, as wide as it was, side valleys too | 10 to 16 | RW5, or agreed: it is in Rivers and lakes' files |
| ER5 | **Shown**, for the owner's yes | 3 to 5 | The others |

34 to 55 hours. **Beside Rivers and lakes, now**: ER0, and ER3 once told. **After RW2**: ER1 and ER2, which touch neither `map/water.rs`, `map/valleys.rs` nor its tiles' rivers (a new `map/graded.rs`, `making.rs`, one plane, `laidAt`). **Its own files**: ER4.

## What holds, and how

| | |
|---|---|
| A map under 500 ms | ER1 and ER2 are one pass over 55,000 cells; ER0 times the map again (the 155 and 360 ms are of 2026-12-17) |
| Nothing in a frame | Everything is the map's or a tile's |
| No river climbs | The land comes down never under the cell its water goes to; a test of the map and the rivers' walk hold it |
| No contour, wavy or marbled pattern | Nothing is drawn by a noise's level: one plane mixed between cells, a parabola across a trough |
| Processor and card the same | One rule in `tile.wgsl`, read by both |
| Ice and water where the climate allows | ER1 by runoff, ER4 by the ice age's own snow line |

## The owner's choices

1. The insides of continents come down by up to some 330 m on every world with rivers (ER1). Advised: yes, once ER0 has shown how much land it touches.
2. No finer map, no second level. Advised: none.
3. Ice by height is in Rivers and lakes' files. Advised: after its falls (RW5), by whichever session is free.
4. A plateau's worn edge as a true scarp rather than a ramp a cell wide. Advised: wait for ER1's pictures.
