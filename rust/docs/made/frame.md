# A frame's passes

Made from the code by `tools docs`, never by hand.

| | Pass | Programs | Reads | Draws into | Depth and marks | Runs |
|---|---|---|---|---|---|---|
| 1 | air | air |  | FarAir |  | Climbing |
| 2 | pack | pack |  | Packed | Depth, begun anew | Always |
| 3 | coarse | coarse | Packed | Normal | Depth, read | Always |
| 4 | sort | sort | Packed, Normal, Depth | Tiles, Drawn, Burning |  | Always |
| 5 | mark | mark | Packed, Tiles, Drawn |  | Depth, its marks alone written | Always |
| 6 | early | caveLid, caveHole, gate_early, dhd_early, ship_early, trees_early, sown_early | FarAir |  | Depth, gone on with | Always |
| 7 | things | gate, dhd, person, ship, stones, cave, sownFar, stoneFar, blades, cards | FarAir | Colour | Depth, gone on with | Always |
| 8 | trees | trees, sown | FarAir | Colour, as it was left | Depth, read | Always |
| 9 | afar | afar | FarAir | Colour, as it was left | Depth, gone on with | Always |
| 10 | dotted | dotted | FarAir | Dotted |  | Dotted |
| 11 | dots | dots | Dotted | Colour, as it was left | Depth, gone on with | Always |
| 12 | walls | wallsKept, walls | Packed, Normal, Tiles, Drawn, FarAir, WallsWere, Depth | Walls | Depth, read | Always |
| 13 | colour | colour, under, gateLines | Packed, Normal, Walls, Burning, FarAir, Depth | Colour, as it was left | Depth, read | Always |
| 14 | sky | others, sky, over |  | Colour, as it was left | Depth, gone on with | Always |
| 15 | behind |  | Colour | Behind, copied from Colour |  | Watered |
| 16 | water | water | Packed, Depth, Behind, FarAir | Colour, as it was left | Depth, read | Watered |
| 17 | cloudCast | cloudCast | Depth | Cast |  | Clouded |
| 18 | clouds | clouds | Depth, FarAir, Cast | Colour, as it was left | Depth, read | Clouded |
| 19 | through | sheetdeep, sunseen, sheet, lay, beyond, beyondHim, imprint, shipGlass, shipGlow | FarAir | Colour, as it was left | Depth, gone on with | Always |
| 20 | smooth | smooth | Colour, Depth, History | Smoothed |  | Always |
| 21 | rays | rays | Smoothed, Depth | Shafts |  | Always |
| 22 | tone | tone | Colour, Smoothed, Shafts, Depth | View |  | Always |
| 23 | near | near | Depth, View |  | Near, begun anew | Smaller |
| 24 | hud | onland, outlined, sped, hud | Depth, Smoothed | View, as it was left | Near, read | Always |
| 25 | keep | keep | Smoothed | History |  | Always |
| 26 | show | show | View | Screen |  | Shown |

## What they make

Two in one place share its memory: they are never in use at once. Left out: `FarAir`, which lasts from frame to frame (`History` does too, and shares with nothing), the lists (`Tiles`, `Drawn`, `Burning`), 2 MB in all, and the screen's own.

| | Format | Layers | Samples | Bytes a pixel | From pass | To pass | Place |
|---|---|---|---|---|---|---|---|
| Packed | Rgba32Uint | 4 | 1 | 64 | pack | water | 0 |
| Normal | Rg32Uint | 1 | 1 | 8 | coarse | colour | 1 |
| Depth | Depth32FloatStencil8 | 1 | 1 | 8 | pack | hud | 2 |
| Colour | Rgba16Float | 1 | 1 | 8 | things | tone | 3 |
| View | Rgba8Unorm | 1 | 1 | 4 | tone | show | 4 |
| Smoothed | Rgba16Float | 1 | 1 | 8 | smooth | keep | 5 |
| Behind | Rgba16Float | 1 | 1 | 8 | behind | water | 5 |
| History | Rgba16Float | 1 | 1 | 8 | smooth | keep | 6 |
| Shafts | R8Unorm | 1 | 1 | 1 | rays | tone | 7 |
| Cast | Rgba16Float | 1 | 1 | 8 | cloudCast | clouds | 8 |
