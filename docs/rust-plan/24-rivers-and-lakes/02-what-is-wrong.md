# Rivers and lakes, 2: what is wrong, and why

Part of [rivers and lakes](../24-rivers-and-lakes.md). Each fault with its cause in the code ([part 1](01-how-they-are-made.md) says where each function is). **[proved]**: read in the code, it cannot be otherwise. **[seen]**: measured on 2026-12-26 with no window, below. **[suspected]**: likely by the code, not shown. Nothing here was looked at in the game.

## The measure

A throwaway program (never committed; kept beside the notes, see the end) walked rivers on the land as the game stands on it (`worlds/ground.rs` `Ground::here`): it finds a river's water by crossing it, follows its middle 10 to 40 m at a time for up to 40 km, and writes down the height of the water's top. Where the river's kept width jumps (a meeting point, or the walk taking another river) the walk is cut, and **each stretch of one river is judged alone, the way it falls on the whole**: so the figures are the least the fault can be. Two worlds, 28 walks, 842 km, some 50 s a world.

| | Walked | Falls | Climbs | Uphill |
|---|---|---|---|---|
| World 3000, rivers where the map stands over 100 m | 364 km | 2,359 m | **699 m** | 19 % of their length |
| World 66, the same | 368 km | 578 m | **229 m** | 14 % |
| Both worlds, under 100 m | 110 km | 44 m | 0 m | 0 % |

Two kinds of climb, on rivers 6 to 380 m wide:

| | How much | Where (world: from, to) |
|---|---|---|
| **Long and gentle** | 109 m up over 14.3 km (a river 90 m wide, 1,120 m up) | 3000: 1.34219, -36.22756 to 1.34846, -36.12401 |
| | 81 m over 11.9 km (41 m wide, 690 m up) | 3000: 4.04183, -1.66776 to 4.09807, -1.73196 |
| | 80 m over 12.4 km (13 m wide, 750 m up) | 3000: -13.58149, -36.25315 to -13.50419, -36.22191 |
| | 21 m over 11.9 km (55 m wide, 230 m up) | 3000: -36.32742, -21.07301 to -36.24309, -21.10288 |
| | 28 m over 19.8 km, 29 m over 16.4 km (18 m wide, some 220 m up) | 66: -41.67885, 85.18851 to -41.60465, 85.04145; -43.57474, 172.85695 to -43.54896, 173.00393 |
| **Short and steep** | 23 m up within 0.6 km | 3000: 26.65213, 38.33912 to 26.64901, 38.34266 |
| | 20 m within 0.1 km | 3000: 32.30786, -15.01485 to 32.30848, -15.01536 |
| | 16 m within 0.9 km | 66: -22.62516, 101.07713 to -22.62925, 101.07228 |
| | 8 to 14 m within 0.1 to 0.4 km, 2 to 12 such a river | most upland walks |

So the owner's "uphill and downhill then uphill again" is the rule on every river over some 100 m of height, not a rare place.

## Why the water climbs

1. **The water has no height of its own. [proved]** `waterOn` (`made/rivers.wgsl`) sets `surface = h - bank`: the land's height on the river's line, as `landAt` has just made it, less the bank. Whatever lifts or lowers the land there lifts or lowers the water. The river's own falling line (its bed, `r.z`) is only one of the things `h` is made from.
2. **The rolling land is laid on the line whole. [proved; seen]** `landAt` adds `midHere × banks.y`, and `banks.y` is `w.calm`, which only a lake lowers (`banksAt` gives back `w.calm`, never the rivers' `rises`). `midHere` (`made/inputs.wgsl`) is four sizes of soft noise, 80, 38, 18 and 8.6 km long (`ROLLING`, `numbers/mod.rs`), each way up to 350, 175, 87 and 44 m, times the height over the sea over 600 m (`rolled`, at most 1). The valley's floor and its water ride it together. What was measured fits it: long climbs of 20 to 110 m over 8 to 20 km, the larger the higher the river stands (21 to 29 m at 220 m up, 80 to 109 m at 700 m and more), none under 100 m. The far rule has the same layer (`midAt`).
3. **The land is lowered to the line, never raised. [proved; its share not told apart]** `banksAt` takes `min(0, bed - height)`; `carvedAt` (`tile.wgsl`) leaves when `v_low >= g_h`. Where the tile's land lies under the river's line (the map's rivers are laid on cells 104 km wide, the land between them is drawn far finer), the land stays low and the water follows the dip. The measure cannot tell this from 2: once 2 is mended it shows what is left.
4. **Other things laid on the line after the banks. [proved; sizes not measured]** The hills' own low: on the bed `hills.x` is `lowOf(...)` (`0.6 × the relief's mean - 20 - 60 × how rugged`), which changes along a river as its country does. Craters (`cratersOf`), lava (`fireThick_`), a glacier's trough are added with no regard for the river. The finest bumps, frost and peat are stilled (`banks.w`).
5. **Short steep climbs. [seen; cause not found]** Three places where the code lets the water leave its line, any of which may be it: a river is "not yet a river" for 3.5 km from its source (`HEAD`: `banksAt` pulls the land only by that share, so a young brook rides the hills) [proved that it does]; a river known to some only of the nine cells mixed (`waterThere`, `known`); two rivers meeting (`bankMet`, the smaller one's bank over 220 m). To be looked at where the table says, in an open copy.

**The beds themselves fall all the way. [proved]** A map's bed is never under the next one down (`cut`), a curve's three beds are means of those (`Bent`), a stream's bed is at least its base (`bed_under`, and `base.max(...)` in the old look). With three exceptions:

- **The dry part of a closed lake's hollow. [proved; not counted]** The flood leaves every cell of a hollow draining to its rim (`flood`), which is right while the hollow is full. When `closes` shrinks the lake to its lowest cells, the dry cells keep that way out, their bed is their ground (`cut`: "level with them"), and their flow is whole (`settle` takes the lake's loss off the outlet's cell and below, not off the hollow's own cells). So a river is laid from the salt lake **up** the hollow's side to its pass, as wide as all that came in, and ends there. A hollow is hundreds of km wide, so its slope is faint; from a jumper it is a river running to a divide.
- A hollow under ice (`frozen`) is cut as plain land: the same.
- A cell whose ground is under the next bed down: `min(ground, ...)` wins. Only in hollows under 0.5 m deep, which `hollows` does not count.

**The cases asked about, one by one:**

| Case | Answer |
|---|---|
| The water's level itself rises | Yes: 1 and 2, the main cause |
| The level falls but land or bed pokes through | The other way round: there is no level, so nothing pokes through; the water rides over what should poke through (4) |
| Two levels of detail or two tiles disagree | Not found. Rivers are told by the finest tiles alone and mixed between cells; where no finest tile is in, a coarser one's are read (`mapThere`), with wider cells. The measure read the finest only |
| A course crosses a ridge, laid on a coarser map than the land | Half: a ridge across is cut through (the land is lowered), a dip across is not filled (3). Streams of 26 and 6.5 km cannot cross a ridge in a world's own land: its ridges are made from them (plan 18, A5) |
| The course is changed afterwards and its height not worked out again | No rise by itself: `aside` moves land and rivers together; `bendsAt` moves the rivers alone by up to some 480 m in all (six sizes, the longest, 2.1 km, by 210 m), but the bed read aside is still the bed of a point of the line, and `banksAt` cuts the land there. It does put the river off the valley floor the tile cut, onto its side. A wandering river's written wave (`riverKept`, 2.5 widths each way) moves it across only: its bed stays the straight line between its piece's two ends, by how far along the piece the cell is, and those ends never rise downstream (above) |

## Lakes

- **Tickets 166 and 178 are mended** (in the game since 2026-12-26, 8cbde0ba0), and neither had the rivers' cause, by the tickets session's own words: 178 was no lake at all (a few cells of a coastal mountain lay far under the sea in the levels' means, and the sea stood in them); 166 was a small lake's bank, made gentle. I had suspected the water's edge for 178 and was wrong.
- **A map lake's shore is drawn from cells 104 km apart. [proved; not looked at]** `lakeAt` mixes its cells' share between four cells, `filledAt` pulls the land to its floor by that share and holds a sill 2 m over the water where the share ends. So a great lake's outline is a smooth figure of the map's cells, its bays and capes only what the land's noise makes of the band where the share runs out.
- **Its way out is not a place on its shore. [proved]** No river is told inside a lake's water (`cut` returns), and the outlet's river begins as the curve from the lake cell's middle to the next cell's, its bed the lake's level: right in height, but where the shore is lowest plays no part.
- **Small lakes only where ice lay or the ground is frozen. [proved]** `ShapeFacts::district` knows two kinds. No tarn in a cirque, no lake in a crater or a caldera, none behind a landslide or a moraine, no oxbow, no pond: [3.11](../../terrain/3.10-3.11-rivers-lakes.md) lists ten kinds.
- **The water's edge is found between the mesh's points. [proved; a risk, not a fault seen]** Land and water are one sheet (`landAt` gives `max(h, surface)`), and a pixel is wet where the depth mixed between kept points is over nought; a point over its water keeps no more than 60 m of it. On a steep shore that line climbs the first triangle; `groundByWater` already leaves still water out of steep faces for that reason ("drew it in teeth").

## The rest

| | Today | What is wrong | |
|---|---|---|---|
| **Moving water** | The sea's wind waves, a lake's wind | Nothing runs: no current, no eddy, no foam. A river reads as a long pond | [proved] |
| **Rapids and falls** | None. A bed is straight between a cell's ends | No step in any river; sound cannot tell a rapid ([the sound](../21-the-sound/09-what-was-built.md): "the land does not tell how steep a river runs") | [proved] |
| **Width** | `7.2 × Q^0.5`, as [3.10](../../terrain/3.10-3.11-rivers-lakes.md) | Right on the whole, but it changes in steps: one flow a map's cell (104 km), one a stream's cell. The walk met kept half widths of 7.9 then 62.6 m. Never wider in a pool, narrower in a gorge | [proved; seen] |
| **Depth** | `0.5 + 0.035 × W` m in the middle, 12 at most | Near Leopold's (3 m for a river 70 m wide against a mean of 1.6): fine. The same all along: no pool, no ford | [proved] |
| **Bends** | A written wave 10 widths long for meandering rivers, plus the bends read aside | The wave swings 2.5 widths, a band 6 wide where real ones wander over 15 to 18 ([river flats](../20-the-ground/35-river-flats.md)). A bend has no inside and outside: both banks alike | [proved] |
| **Meeting points** | The smaller ends in the greater, its bed the other's there | Nothing wrong found by reading; some short climbs may be here | [suspected] |
| **Mouths, deltas, fans** | Made (`map/shapes.rs`, `tileShapes.wgsl`) | Not looked into | |
| **The year** | One flow all year; ice by the season | No high water, no low water with bare bars, no bed that runs some days a year: a dry land's river is full or absent | [proved] |
| **From space down** | A share of a pixel, then of the mesh, by one rule | Nothing wrong found by reading; not looked at | |
| **Sound, swimming** | `Here` tells the nearest river's distance and width | No speed, no steepness: nothing to carry a swimmer by, or to make a rapid heard | [proved] |

## Where the measure is

Outside the repository, with this group's notes: `rivers-2026-12-26/river_walk.rs` (an example for the crate `world`, 250 lines) and `walk-3000-66.txt` (what it printed). It could become the test of step RW1. Its limits: it follows water it can find by crossing (rivers some 6 m wide and more), it loses brooks, it stops at wide water, and it judges each stretch the way it falls on the whole, so a stretch that is wrong from end to end counts as right.
