# A frame's passes

Made from the code by `tools docs`, never by hand.

| | Pass | Programs | Reads | Draws into | Depth and marks | Runs |
|---|---|---|---|---|---|---|
| 1 | air | air |  | FarAir |  | Climbing |
| 2 | pack | pack |  | Packed; OneOverW | Depth, begun anew | Always |
| 3 | coarse | coarse | Packed | Normal | Depth, read | Always |
| 4 | sort | sort | Packed, Depth | Tiles, Drawn, Burning |  | Always |
| 5 | mark | mark | Packed, Tiles, Drawn |  | Depth, its marks alone written | Always |
| 6 | things | gate, dhd, person, ship, things, stones, plant, specks, sownFar, stoneFar, blades, cards | FarAir | Colour | Depth, gone on with | Always |
| 7 | early | trees_early, sown_early | FarAir |  | Depth, gone on with | Always |
| 8 | trees | trees, sown | FarAir | Colour, as it was left | Depth, read | Always |
| 9 | afar | afar | FarAir | Colour, as it was left | Depth, gone on with | Always |
| 10 | dots | dots, sunseen | FarAir | Colour, as it was left | Depth, gone on with | Always |
| 11 | colour | colour, gateLines | Packed, Normal, Burning, FarAir, Depth | Colour, as it was left | Depth, read | Always |
| 12 | sky | others, sky, over |  | Colour, as it was left | Depth, gone on with | Always |
| 13 | through | sheetdeep, sheet, lay, shipGlass, shipGlow | FarAir | Colour, as it was left | Depth, gone on with | Always |
| 14 | smooth | smooth | Colour, Depth, History | View; Smoothed |  | Always |
| 15 | rays | rays | View | Shafts |  | Always |
| 16 | shafts | shafts | Shafts | View, as it was left |  | Always |
| 17 | hud | hud |  | View, as it was left | Depth, read | Always |
| 18 | keep | keep | Smoothed | History |  | Always |
| 19 | show | show | View | Screen |  | Shown |

## What they make

Two in one place share its memory: they are never in use at once. Left out: `FarAir`, which lasts from frame to frame (`History` does too, and shares with nothing), the lists (`Tiles`, `Drawn`, `Burning`), 2 MB in all, and the screen's own.

| | Format | Layers | Samples | Bytes a pixel | From pass | To pass | Place |
|---|---|---|---|---|---|---|---|
| Packed | Rgba32Uint | 4 | 1 | 64 | pack | colour | 0 |
| OneOverW | R32Uint | 1 | 1 | 4 | pack | pack | 1 |
| Normal | Rg32Uint | 1 | 1 | 8 | coarse | colour | 2 |
| Depth | Depth32FloatStencil8 | 1 | 1 | 8 | pack | hud | 3 |
| Colour | Rgba8Unorm | 1 | 1 | 4 | things | smooth | 4 |
| View | Rgba8Unorm | 1 | 1 | 4 | smooth | show | 5 |
| Smoothed | Rgba16Float | 1 | 1 | 8 | smooth | keep | 6 |
| History | Rgba16Float | 1 | 1 | 8 | smooth | keep | 7 |
| Shafts | R8Unorm | 1 | 1 | 1 | rays | shafts | 8 |
