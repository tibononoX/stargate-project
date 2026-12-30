# The crates

Made from the code by `tools docs`, never by hand.

| Crate | Stands on | Built or tried with | Files | Lines |
|---|---|---|---|---|
| `ascended` | `base`, `desk`, `draw`, `forms`, `frames`, `make`, `packet`, `rules`, `sim`, `sound`, `ui`, `world` |  | 192 | 28027 |
| `base` |  |  | 21 | 3841 |
| `desk` | `base`, `draw`, `forms`, `make`, `packet`, `rules`, `sim`, `ui`, `world`, `sound` |  | 309 | 68496 |
| `draw` | `base`, `packet`, `rules`, `world` | `make` | 453 | 36912 |
| `forms` | `base`, `rules` |  | 254 | 51823 |
| `frames` | `draw`, `packet`, `ui` |  | 32 | 8051 |
| `land_given` | `base` | `make` | 2 | 77 |
| `land_ground` | `base`, `land_given` |  | 2 | 10 |
| `land_places` | `base`, `land_given` |  | 2 | 10 |
| `land_rest` | `base`, `land_given` |  | 2 | 19 |
| `make` |  |  | 13 | 2186 |
| `overview` | `ui` |  | 108 | 24063 |
| `packet` |  |  | 4 | 284 |
| `rules` | `base` | `today` | 86 | 17257 |
| `sim` | `base`, `rules`, `forms` |  | 145 | 25922 |
| `site` |  | `base`, `desk`, `sound` | 7 | 443 |
| `sound` | `base`, `rules` |  | 125 | 25808 |
| `today` | `base` |  | 2 | 294 |
| `tools` | `draw`, `make` |  | 105 | 12389 |
| `ui` | `base`, `packet`, `rules`, `sim` |  | 38 | 12247 |
| `world` | `base`, `forms`, `land_given`, `land_ground`, `land_places`, `land_rest`, `packet`, `rules` | `packet`, `today`, `make` | 336 | 59727 |
