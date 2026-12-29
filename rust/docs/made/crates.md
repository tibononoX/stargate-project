# The crates

Made from the code by `tools docs`, never by hand.

| Crate | Stands on | Built or tried with | Files | Lines |
|---|---|---|---|---|
| `ascended` | `base`, `desk`, `draw`, `forms`, `frames`, `make`, `packet`, `rules`, `sim`, `sound`, `ui`, `world` |  | 178 | 25819 |
| `base` |  |  | 21 | 3727 |
| `desk` | `base`, `draw`, `forms`, `make`, `packet`, `rules`, `sim`, `ui`, `world`, `sound` |  | 289 | 63986 |
| `draw` | `base`, `packet`, `rules`, `world` | `make` | 429 | 34250 |
| `forms` | `base`, `rules` |  | 245 | 50670 |
| `frames` | `draw`, `packet`, `ui` |  | 32 | 8051 |
| `land_given` | `base` | `make` | 2 | 77 |
| `land_ground` | `base`, `land_given` |  | 2 | 10 |
| `land_places` | `base`, `land_given` |  | 2 | 10 |
| `land_rest` | `base`, `land_given` |  | 2 | 19 |
| `make` |  |  | 13 | 2186 |
| `overview` | `ui` |  | 103 | 22889 |
| `packet` |  |  | 4 | 284 |
| `rules` | `base` | `today` | 85 | 16822 |
| `sim` | `base`, `rules`, `forms` |  | 138 | 23897 |
| `site` |  | `base`, `desk`, `sound` | 7 | 440 |
| `sound` | `base`, `rules` |  | 116 | 24237 |
| `today` | `base` |  | 2 | 294 |
| `tools` | `draw`, `make` |  | 101 | 12004 |
| `ui` | `base`, `packet`, `rules`, `sim` |  | 33 | 10275 |
| `world` | `base`, `forms`, `land_given`, `land_ground`, `land_places`, `land_rest`, `packet`, `rules` | `packet`, `today`, `make` | 312 | 55139 |
