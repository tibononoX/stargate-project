# A frame's passes

Made from the code by `tools docs`, never by hand.

| | Pass | Programs | Reads | Draws into | Depth and marks | Runs |
|---|---|---|---|---|---|---|
| 1 | air | air |  | FarAir |  | Climbing |
| 2 | pack | pack |  | Packed; OneOverW | Depth, begun anew | Always |
| 3 | coarse | coarse | Packed | Normal | Depth, read | Always |
| 4 | classify | classify | OneOverW |  | Depth, its marks alone written | Always |
| 5 | sort | sort | Packed, Depth | Tiles, Drawn, Burning |  | Always |
| 6 | mark | mark | Packed, Tiles, Drawn |  | Depth, its marks alone written | Always |
| 7 | colour | colour | Packed, Normal, Burning, FarAir, Depth | Colour | Depth, read | Always |
| 8 | edges | near, far | Depth | Colour, as it was left | Depth, read | Always |
| 9 | sky | sky, over |  | Colour, as it was left | Depth, gone on with | Always |
| 10 | smooth | smooth | Colour, Depth, History | View; Smoothed |  | Always |
| 11 | keep | keep | Smoothed | History |  | Always |
| 12 | show | show | View | Screen |  | Shown |

## What they make

Two in one place share its memory: they are never in use at once. Left out: `FarAir`, which lasts from frame to frame (`History` does too, and shares with nothing), the lists (`Tiles`, `Drawn`, `Burning`), 2 MB in all, and the screen's own.

| | Format | Layers | Samples | Bytes a pixel | From pass | To pass | Place |
|---|---|---|---|---|---|---|---|
| Packed | Rgba32Uint | 4 | 1 | 64 | pack | colour | 0 |
| OneOverW | R32Uint | 1 | 1 | 4 | pack | classify | 1 |
| Normal | Rg32Uint | 1 | 1 | 8 | coarse | colour | 2 |
| Depth | Depth32FloatStencil8 | 1 | 1 | 8 | pack | smooth | 3 |
| Colour | Rgba8Unorm | 1 | 1 | 4 | colour | smooth | 4 |
| View | Rgba8Unorm | 1 | 1 | 4 | smooth | show | 5 |
| Smoothed | Rgba16Float | 1 | 1 | 8 | smooth | keep | 6 |
| History | Rgba16Float | 1 | 1 | 8 | smooth | keep | 7 |
