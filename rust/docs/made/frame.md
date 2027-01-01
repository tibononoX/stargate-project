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
| 22 | cloudMarch | cloudMarch | Depth | Marched; MarchedFar |  | Marched |
| 23 | cloudKept | cloudKept | Depth, Marched, MarchedFar, CloudsWere | CloudsNow; CloudsNowFar |  | Marched |
| 24 | cloudsWere |  | CloudsNow | CloudsWere, copied from CloudsNow |  | Marched |
| 25 | cloudCast | cloudCast | Depth | Cast |  | Clouded |
| 26 | clouds | clouds | Depth, FarAir, Cast, CloudsNow, CloudsNowFar | Colour, as it was left | Depth, read | Clouded |
| 27 | through | sheetdeep, sunseen, sheet, lay, beyond, beyondHim, imprint, shipGlass, shipGlow | FarAir | Colour, as it was left | Depth, gone on with | Always |
| 28 | smooth | smooth | Colour, Depth, History | Smoothed |  | Always |
| 29 | rays | rays | Smoothed, Depth | Shafts |  | Always |
| 30 | tone | tone | Colour, Smoothed, Shafts, Depth | View |  | Always |
| 31 | near | near | Depth, View |  | Near, begun anew | Smaller |
| 32 | hud | onland, outlined, sped, hud | Depth, Smoothed | View, as it was left | Near, read | Always |
| 33 | keep | keep | Smoothed | History |  | Always |
| 34 | show | show | View | Screen |  | Shown |

## What they make

Two in one place share its memory: they are never in use at once. Left out: `FarAir`, which lasts from frame to frame (`History` does too, and shares with nothing), the lists (`Tiles`, `Drawn`, `Burning`), 2 MB in all, and the screen's own.

| | Format | Layers | Samples | Bytes a pixel | From pass | To pass | Place |
|---|---|---|---|---|---|---|---|
| Marched | Rgba16Float | 1 | 1 | 8 | cloudMarch | cloudKept | 0 |
| MarchedFar | Rg16Float | 1 | 1 | 4 | cloudMarch | cloudKept | 1 |
| CloudsNow | Rgba16Float | 1 | 1 | 8 | cloudKept | clouds | 2 |
| CloudsNowFar | Rg16Float | 1 | 1 | 4 | cloudKept | clouds | 3 |
| CloudsWere | Rgba16Float | 1 | 1 | 8 | cloudKept | cloudsWere | 4 |
| Packed | Rgba32Uint | 4 | 1 | 64 | pack | water | 5 |
| Normal | Rg32Uint | 1 | 1 | 8 | coarse | colour | 6 |
| Depth | Depth32FloatStencil8 | 1 | 1 | 8 | pack | hud | 7 |
| Topped | Depth32Float | 1 | 1 | 4 | topped | water | 8 |
| Colour | Rgba16Float | 1 | 1 | 8 | things | tone | 9 |
| View | Rgba8Unorm | 1 | 1 | 4 | tone | show | 10 |
| Smoothed | Rgba16Float | 1 | 1 | 8 | smooth | keep | 11 |
| Behind | Rgba16Float | 1 | 1 | 8 | behind | water | 11 |
| History | Rgba16Float | 1 | 1 | 8 | smooth | keep | 12 |
| Shafts | R8Unorm | 1 | 1 | 1 | rays | tone | 13 |
| Cast | Rgba16Float | 1 | 1 | 8 | cloudCast | clouds | 14 |
