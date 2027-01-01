# A frame's passes

Made from the code by `tools docs`, never by hand.

| | Pass | Programs | Reads | Draws into | Depth and marks | Runs |
|---|---|---|---|---|---|---|
| 1 | air | air |  | FarAir |  | Climbing |
| 2 | pack | pack |  | Packed | Depth, begun anew | Always |
| 3 | hollowed | caveLid, caveHole |  |  | Depth, gone on with | Hollowed |
| 4 | behindIt | cavePack |  | Packed, as it was left | Depth, gone on with | Hollowed |
| 5 | coarse | coarse | Packed | Normal | Depth, read | Always |
| 6 | sort | sort | Packed, Normal, Depth | Tiles, Drawn, Burning |  | Always |
| 7 | mark | mark | Packed, Tiles, Drawn |  | Depth, its marks alone written | Always |
| 8 | early | gate_early, dhd_early, ship_early, trees_early, sown_early | FarAir |  | Depth, gone on with | Always |
| 9 | things | gate, dhd, person, ship, stones, cave, sownFar, stoneFar, blades, cards | FarAir | Colour | Depth, gone on with | Always |
| 10 | trees | trees, sown | FarAir | Colour, as it was left | Depth, read | Always |
| 11 | afar | afar | FarAir | Colour, as it was left | Depth, gone on with | Always |
| 12 | dotted | dotted | FarAir | Dotted |  | Dotted |
| 13 | dots | dots | Dotted | Colour, as it was left | Depth, gone on with | Always |
| 14 | walls | wallsKept, walls | Packed, Normal, Tiles, Drawn, FarAir, WallsWere, Depth | Walls | Depth, read | Always |
| 15 | colour | colour, under, gateLines | Packed, Normal, Walls, Burning, FarAir, Depth | Colour, as it was left | Depth, read | Always |
| 16 | sky | others, sky, over |  | Colour, as it was left | Depth, gone on with | Always |
| 17 | beds | bed |  | Beds |  | Watered |
| 18 | topped | water_early | Beds |  | Topped, begun anew | Watered |
| 19 | behind |  | Colour | Behind, copied from Colour |  | Watered |
| 20 | water | water | Packed, Depth, Beds, Behind, FarAir | Colour, as it was left | Topped, read | Watered |
| 21 | laid | water_laid | Beds |  | Depth, gone on with | Watered |
| 22 | cloudCast | cloudCast | Depth | Cast |  | Clouded |
| 23 | clouds | clouds | Depth, FarAir, Cast | Colour, as it was left | Depth, read | Clouded |
| 24 | through | sheetdeep, sunseen, sheet, lay, beyond, beyondHim, imprint, shipGlass, shipGlow | FarAir | Colour, as it was left | Depth, gone on with | Always |
| 25 | smooth | smooth | Colour, Depth, History | Smoothed |  | Always |
| 26 | rays | rays | Smoothed, Depth | Shafts |  | Always |
| 27 | tone | tone | Colour, Smoothed, Shafts, Depth | View |  | Always |
| 28 | near | near | Depth, View |  | Near, begun anew | Smaller |
| 29 | hud | onland, outlined, sped, hud | Depth, Smoothed | View, as it was left | Near, read | Always |
| 30 | keep | keep | Smoothed | History |  | Always |
| 31 | show | show | View | Screen |  | Shown |

## What they make

Two in one place share its memory: they are never in use at once. Left out: `FarAir`, which lasts from frame to frame (`History` does too, and shares with nothing), the lists (`Tiles`, `Drawn`, `Burning`), 2 MB in all, and the screen's own.

| | Format | Layers | Samples | Bytes a pixel | From pass | To pass | Place |
|---|---|---|---|---|---|---|---|
| Packed | Rgba32Uint | 4 | 1 | 64 | pack | water | 0 |
| Normal | Rg32Uint | 1 | 1 | 8 | coarse | colour | 1 |
| Depth | Depth32FloatStencil8 | 1 | 1 | 8 | pack | hud | 2 |
| Topped | Depth32Float | 1 | 1 | 4 | topped | water | 3 |
| Colour | Rgba16Float | 1 | 1 | 8 | things | tone | 4 |
| View | Rgba8Unorm | 1 | 1 | 4 | tone | show | 5 |
| Smoothed | Rgba16Float | 1 | 1 | 8 | smooth | keep | 6 |
| Behind | Rgba16Float | 1 | 1 | 8 | behind | water | 6 |
| History | Rgba16Float | 1 | 1 | 8 | smooth | keep | 7 |
| Shafts | R8Unorm | 1 | 1 | 1 | rays | tone | 8 |
| Cast | Rgba16Float | 1 | 1 | 8 | cloudCast | clouds | 9 |
