# The crates

Made from the code by `tools docs`, never by hand.

| Crate | Stands on | Built or tried with | Files | Lines |
|---|---|---|---|---|
| `ascended` | `base`, `desk`, `draw`, `forms`, `frames`, `make`, `packet`, `rules`, `sim`, `sound`, `ui`, `world` |  | 178 | 25775 |
| `base` |  |  | 21 | 3727 |
| `desk` | `base`, `draw`, `forms`, `make`, `packet`, `rules`, `sim`, `ui`, `world`, `sound` |  | 275 | 60678 |
| `draw` | `base`, `packet`, `rules`, `world` | `make` | 419 | 33206 |
| `forms` | `base`, `rules` |  | 239 | 48054 |
| `frames` | `draw`, `packet`, `ui` |  | 32 | 8051 |
| `land_given` | `base` | `make` | 2 | 77 |
| `land_ground` | `base`, `land_given` |  | 2 | 10 |
| `land_places` | `base`, `land_given` |  | 2 | 10 |
| `land_rest` | `base`, `land_given` |  | 2 | 19 |
| `make` |  |  | 13 | 2186 |
| `overview` | `ui` |  | 103 | 22882 |
| `packet` |  |  | 4 | 284 |
| `rules` | `base` | `today` | 85 | 16822 |
| `sim` | `base`, `rules`, `forms` |  | 125 | 22265 |
| `site` |  | `base`, `desk`, `sound` | 7 | 440 |
| `sound` | `base`, `rules` |  | 105 | 22060 |
| `today` | `base` |  | 2 | 294 |
| `tools` | `draw`, `make` |  | 100 | 11627 |
| `ui` | `base`, `packet`, `rules`, `sim` |  | 33 | 10210 |
| `world` | `base`, `forms`, `land_given`, `land_ground`, `land_places`, `land_rest`, `packet`, `rules` | `packet`, `today`, `make` | 311 | 55043 |
