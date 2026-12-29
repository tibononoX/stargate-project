# The crates

Made from the code by `tools docs`, never by hand.

| Crate | Stands on | Built or tried with | Files | Lines |
|---|---|---|---|---|
| `ascended` | `base`, `desk`, `draw`, `forms`, `frames`, `make`, `packet`, `rules`, `sim`, `sound`, `ui`, `world` |  | 180 | 26338 |
| `base` |  |  | 21 | 3841 |
| `desk` | `base`, `draw`, `forms`, `make`, `packet`, `rules`, `sim`, `ui`, `world`, `sound` |  | 291 | 64473 |
| `draw` | `base`, `packet`, `rules`, `world` | `make` | 431 | 34372 |
| `forms` | `base`, `rules` |  | 245 | 50675 |
| `frames` | `draw`, `packet`, `ui` |  | 32 | 8051 |
| `land_given` | `base` | `make` | 2 | 77 |
| `land_ground` | `base`, `land_given` |  | 2 | 10 |
| `land_places` | `base`, `land_given` |  | 2 | 10 |
| `land_rest` | `base`, `land_given` |  | 2 | 19 |
| `make` |  |  | 13 | 2186 |
| `overview` | `ui` |  | 103 | 22889 |
| `packet` |  |  | 4 | 284 |
| `rules` | `base` | `today` | 85 | 16844 |
| `sim` | `base`, `rules`, `forms` |  | 140 | 24218 |
| `site` |  | `base`, `desk`, `sound` | 7 | 440 |
| `sound` | `base`, `rules` |  | 120 | 24796 |
| `today` | `base` |  | 2 | 294 |
| `tools` | `draw`, `make` |  | 101 | 12004 |
| `ui` | `base`, `packet`, `rules`, `sim` |  | 33 | 10319 |
| `world` | `base`, `forms`, `land_given`, `land_ground`, `land_places`, `land_rest`, `packet`, `rules` | `packet`, `today`, `make` | 321 | 56764 |
