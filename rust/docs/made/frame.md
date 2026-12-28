# A frame's passes

Made from the code by `tools docs`, never by hand.

| | Pass | Programs | Reads | Draws into | Depth and marks | Runs |
|---|---|---|---|---|---|---|
| 1 | air | air |  | FarAir |  | Climbing |
| 2 | early | gate_early, dhd_early, ship_early, trees_early, sown_early | FarAir |  | Depth, begun anew | Always |
| 3 | pack | pack |  | Packed | Depth, gone on with | Always |
| 4 | coarse | coarse | Packed | Normal | Depth, read | Always |
| 5 | sort | sort | Packed, Depth | Tiles, Drawn, Burning |  | Always |
| 6 | mark | mark | Packed, Tiles, Drawn |  | Depth, its marks alone written | Always |
| 7 | things | gate, dhd, person, ship, stones, sownFar, stoneFar, blades, cards | FarAir | Colour | Depth, gone on with | Always |
| 8 | trees | trees, sown | FarAir | Colour, as it was left | Depth, read | Always |
| 9 | afar | afar | FarAir | Colour, as it was left | Depth, gone on with | Always |
| 10 | dots | dots | FarAir | Colour, as it was left | Depth, gone on with | Always |
| 11 | colour | colour, under, gateLines | Packed, Normal, Burning, FarAir, Depth | Colour, as it was left | Depth, read | Always |
| 12 | sky | others, sky, over |  | Colour, as it was left | Depth, gone on with | Always |
| 13 | clouds | clouds | Depth, FarAir | Colour, as it was left | Depth, read | Clouded |
| 14 | through | sheetdeep, sunseen, sheet, lay, beyond, beyondHim, imprint, shipGlass, shipGlow | FarAir | Colour, as it was left | Depth, gone on with | Always |
| 15 | smooth | smooth | Colour, Depth, History | Smoothed |  | Always |
| 16 | rays | rays | Smoothed, Depth | Shafts |  | Always |
| 17 | tone | tone | Smoothed, Shafts, Depth | View |  | Always |
| 18 | hud | onland, sped, hud | Depth, Smoothed | View, as it was left | Depth, read | Always |
| 19 | keep | keep | Smoothed | History |  | Always |
| 20 | show | show | View | Screen |  | Shown |

## What they make

Two in one place share its memory: they are never in use at once. Left out: `FarAir`, which lasts from frame to frame (`History` does too, and shares with nothing), the lists (`Tiles`, `Drawn`, `Burning`), 2 MB in all, and the screen's own.

| | Format | Layers | Samples | Bytes a pixel | From pass | To pass | Place |
|---|---|---|---|---|---|---|---|
| Packed | Rgba32Uint | 4 | 1 | 64 | pack | colour | 0 |
| Normal | Rg32Uint | 1 | 1 | 8 | coarse | colour | 1 |
| Depth | Depth32FloatStencil8 | 1 | 1 | 8 | early | hud | 2 |
| Colour | Rgba16Float | 1 | 1 | 8 | things | smooth | 3 |
| View | Rgba8Unorm | 1 | 1 | 4 | tone | show | 4 |
| Smoothed | Rgba16Float | 1 | 1 | 8 | smooth | keep | 5 |
| History | Rgba16Float | 1 | 1 | 8 | smooth | keep | 6 |
| Shafts | R8Unorm | 1 | 1 | 1 | rays | tone | 7 |
