# The crates

Made from the code by `tools docs`, never by hand.

| Crate | Stands on | Built or tried with | Files | Lines |
|---|---|---|---|---|
| `ascended` | `base`, `desk`, `draw`, `forms`, `frames`, `make`, `packet`, `rules`, `sim`, `sound`, `ui`, `world` |  | 192 | 28019 |
| `base` |  |  | 21 | 3841 |
| `desk` | `base`, `draw`, `forms`, `make`, `packet`, `rules`, `sim`, `ui`, `world`, `sound` |  | 326 | 72142 |
| `draw` | `base`, `packet`, `rules`, `world` | `make` | 470 | 37600 |
| `forms` | `base`, `rules` |  | 259 | 53044 |
| `frames` | `draw`, `packet`, `ui` |  | 32 | 8051 |
| `land_given` | `base` | `make` | 2 | 77 |
| `land_ground` | `base`, `land_given` |  | 2 | 10 |
| `land_places` | `base`, `land_given` |  | 2 | 10 |
| `land_rest` | `base`, `land_given` |  | 2 | 19 |
| `make` |  |  | 13 | 2186 |
| `overview` | `ui` |  | 110 | 24358 |
| `packet` |  |  | 4 | 309 |
| `rules` | `base` | `today` | 86 | 17257 |
| `sim` | `base`, `rules`, `forms` |  | 145 | 26022 |
| `site` |  | `base`, `desk`, `sound` | 7 | 443 |
| `sound` | `base`, `rules` |  | 125 | 25836 |
| `today` | `base` |  | 2 | 294 |
| `tools` | `draw`, `make` |  | 105 | 12452 |
| `ui` | `base`, `packet`, `rules`, `sim` |  | 38 | 12255 |
| `world` | `base`, `forms`, `land_given`, `land_ground`, `land_places`, `land_rest`, `packet`, `rules` | `packet`, `today`, `make` | 348 | 62796 |
