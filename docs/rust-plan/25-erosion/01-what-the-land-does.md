# Erosion, 1: what the land does now

Part of [erosion](../25-erosion.md). Read in the Rust code on 2026-12-26 (paths from `rust/world/`), nothing built or looked at. **[C]** read in the code; **[sum]** worked out here; **[M]** from memory or a guess.

## The map's cells, checked

Six faces of 96 by 96 cells on a plain cube (`map/ways.rs` `on_cube`: no bending of the faces) [C]. So a cell's side is the radius over 48 at a face's middle and less towards its corners [sum]: on a world the Earth's size **133 km at a face's middle, 94 by 66 at an edge's middle, some 58 at a corner, 96 on the mean** (9,200 km² a cell). The "104 km" of the docs is a quarter of the way round over 96, what `ValleyFacts::spacing` holds; "some 120" in [a planet's map](../../../rust/docs/systems/a-planets-map.md) is the middle cells'. Areas are each cell's own (`Grid::area`), so sums over the map are right.

## What wears and lays today, in the map's own order

| | Where | What it does | Its source |
|---|---|---|---|
| 1 | `map/sea.rs` `Sea::new`, `Worn::stands`; the tile's `madeAt` (`rules/tile.wgsl`) | **The land worn to its sea**: a continent's inside stands as high as a drawn field says (`stand_at`), by how wet the world is and how fast it is lifted. No river is in it | [3.8](../../terrain/3.8-ranges.md) |
| 2 | `Sea::glaciers`; `madeAt`, the same | **Ice saws the ranges down**: land over 300 m is cut by three quarters of what stands over the ice age's snow line and 300 m; its mountains made gentler | [S27] |
| 3 | `map/water.rs` `water_of` | Runoff, the flood in from the sea, flows, lakes ([rivers and lakes, 1](../24-rivers-and-lakes/01-how-they-are-made.md)) | |
| 4 | `water.rs` `flows`, `carrying`; `map/mod.rs` `wear_of` | **The rock carried**: each cell gives `(0.02 + mountains × 1.5)` mm a year (0.15 in old ranges) times a share by its rain, most at 0.3 m a year; added down the rivers, km³ a year | [S31], [S46] |
| 5 | `water.rs` `spills`; `making.rs` `raise` | **Laid in lakes**: a full lake's hollow is filled from its shallows by what came in over 10 million years (15,000 since its ice); a plain where it is full. The only place a river lays anything on the map | |
| 6 | `map/valleys.rs` `cut` | **Beds**: from the mouths up, slope `ks × A^-0.45`, ks 30 (quiet land) to 480 (young ranges): the stream power law's steady answer. A bed lies no deeper than half its land's relief under its cell's ground: **150 m on quiet land**, 1,500 in the highest ranges. Mouths cut to the ice age's low sea, filled again by their rock | [S30] |
| 7 | `valleys.rs` `side_of`, `floor_of` | **A valley's shape**: sides at one slope, `0.08 + 0.52 × mountains` (5 to 31 degrees), 45 where glaciers carved; a floor ten widths of its river where it runs gently, 1.4 km where glaciers carved | [S28] |
| 8 | `map/marks.rs` | What past climates left: terraces, raised beaches, old shores, canyons, dried seas, great floods, inselbergs, **loess laid** downwind (`making.rs` `lay_loess`) | [3.9](../../terrain/3.9-deep-time.md) |
| 9 | `map/shapes.rs` `mouth`, `fan` | **Deltas**: radius `1.1 km × Q^0.5` times a share by its mountains, 200 km at most. **Fans** where a mountain valley opens on flat land: area `0.5 × A^0.9` km², 1 to 20 km, 10 degrees to 2, joined in dry lands | [3.10](../../terrain/3.10-3.11-rivers-lakes.md) |

Then, finer:

| | Where | What it does |
|---|---|---|
| 10 | `tiles/twigs.rs`; `valleys.rs` `bed_under`, `summit_over` | Streams 26 and 6.5 km apart by the same law; in mountains the land stands over its nearest stream's bed, ridges are the divides ([18](../18-where-mountains-stand.md), A5, A6). No stream over its land or over another ([24](../24-rivers-and-lakes/04-what-was-built.md), RW1) |
| 11 | `rules/tileRivers.wgsl` `valleys`, `rise` | A valley cut in the tile's land: flat floor, straight sides, the land's own height beyond |
| 12 | `rules/tile.wgsl` `laidAt`, `markedAt`; `tileShapes.wgsl` `shaped` | The map's laid rock, loess, fans, mouths, benches added to the tile's land, each from a plane or a list of the map's |
| 13 | `rules/gullies.wgsl`, `rules/ledges.wgsl` ([the shapes water makes](../../../rust/docs/systems/water-s-shapes.md)) | Near: side valleys 2.6 km apart, five sizes of gullies from 1,240 to 60 m that run into one another, a low fan at a gully's foot, cliffs of hard layers with their scree told to the paint. A trough's foot sharp, its sides rounder where soil is thick (`round_`) |
| 14 | `rules/glaciers.wgsl` `glacierTrough` | Under today's glaciers and half a tongue past their snouts: the valley's floor worn into a trough |

**A tile does not read the map's heights** [C]: `madeAt` works the plates out again, finer. What the map changed after them reaches a tile only as a plane it adds (`WATERS_`: the lakes' fill; `MANTLE_`: loess, how high the insides stand) or a list (fans, mouths). So anything new the map does to its land needs its plane.

## Its faults

1. **The land is not graded to its rivers** [C; how often: not measured]. A continent's heights come from 1, which knows no river; 6 then lays each bed at most 150 m under quiet land. Where a great river's falling line lies lower than that, the bed is "its ground less 150 m": the river stands as high as the land it crosses and lies in a trench of 150 m all across it. By the code's own law a river that drains 100,000 km² falls 0.34 m a km [sum]: 100 m at 300 km from its mouth. The quiet land there stands at 438 m on world 3000; the Earth's at 241 ([18, what was built](../18-where-mountains-stand/03-what-was-built.md), "Low land"). The Earth's low insides are what graded rivers leave: their line, and some 100 to 150 m of land over it [sum, from 6's own figures]. Nothing lowers ours.
2. **Nothing is laid at a range's foot nor along a river** [C]. The carried rock (4) fills lakes and estuaries, and is then lost. A plain does not rise to its mountains; a river heavy with gravel runs as flat as a clear one.
3. **Two measures of one load** [C]. An estuary is filled by the rock its river carries (`cut`), its delta sized by its flow and a guess of its load (`mouth`), a fan by its basin's area and a draw (`fan`). A river from wet young ranges and one from an old plain of the same flow build the same delta.
4. **Glaciers carved by the map's cell** [C]. A cell is "glacial" whole (`Cut::told`: ice lay there and it is mountainous). Every map's river in it has its 1.4 km floor and 45 degree walls from one cell's edge to the other, whether it lies over the old snow line or far under it; none of its streams has (`twigs.rs`, `side_of(.., false)`): the main valley a trapezoid a hundred km long, its side valleys V's. The floor is as wide for a brook as for the trunk.
5. **Slopes go by "mountains" alone** [C]: no rock, no climate in `side_of`. Left as it is: see [part 3](03-the-steps.md#looked-at-and-left).

What is **not** at fault, by reading: the law of the beds and its exponent; the streams and ridges; the ice's saw; gullies, cliffs and their scree; fans' sizes and slopes; the marks.

Who changes what: rows 13 and 14 are Game - Rust conversion's, the beds and banks of rows 6, 7, 10 and 11 World - Rivers and lakes' ([who builds what](../25-erosion.md#who-builds-what)).
