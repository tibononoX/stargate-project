# Canon planets (lore data): In short

A part of [LORE_PLANETS.md](../LORE_PLANETS.md), its index.

## In short

- **236 worlds with a gate**, out of GateWorld's 310 planet pages: 183 in the Milky Way,
  47 in Pegasus, 2 in Ida, 4 in Destiny's galaxies.
- **105 have a canon address** of some kind; **72 have six known Milky Way glyphs** (stored
  as game letters), and **50 of those can be reserved as they are**.
- **55 are flagged** (`problems`): partial, 8-chevron, other galaxies' glyphs, sources that disagree, the same
  address as another world, or an address the game's rules refuse (`checkAddress`).
- **15 have a point of origin** that is one of the game's glyphs (Earth 1, Abydos 40, and 13 others).
- **119 biomes are still guesses** (marked \* below): GateWorld says nothing about those worlds' land. There were 150, and
  the game's own list still has them; the episodes have settled the others (†).
- **Every glyph name maps**: none of the 38 constellations is missing. What can't map is other galaxies' glyph sets and
  the point-of-origin symbols unique to one gate (see below).
- The game's built-in Earth (`bZEjKc`) and Abydos (`aGOfLd`) already have exactly their canon addresses, which confirms
  the glyph mapping.


## Sources and what each gave

| Source | What it gave |
|---|---|
| [GateWorld Omnipedia, Category:Planets](https://www.gateworld.net/wiki/Category:Planets) | The list (310 pages, 31 of them redirects), the names, and what is said of each world's land, sky and air. **No addresses**: the Omnipedia names no glyph anywhere (its search finds no constellation name; its "Address" article only explains how addresses work). Its automated-fetch answer was HTTP 403, so the pages were read in the app's browser, through the wiki's own API, 50 pages per request. |
| [Stargate Wiki](https://stargate.fandom.com) (English), planet infoboxes | Most addresses: glyph numbers in templates (`sgad` Milky Way, `sgaad` Pegasus, `Sgaud` Destiny; `qu` for a glyph never seen; pictures for Earth's and Abydos's glyphs), and some points of origin. Its Milky Way numbers 1 to 39 are the game's glyph ids. |
| [RD Anderson, "Glyphs & Addresses"](https://www.rdanderson.com/stargate/glyphs/index.htm) | 36 addresses read off the screen, as the same numbers. Its glyph names are exactly the game's `LABELS` (Bootes, Scorpio, Cra, Mic, Capricorn, Pisces Austrinus): the game's glyph table most likely came from this page. |
| [Stargate Wiki (French), "Adresse"](https://stargate.fandom.com/fr/wiki/Adresse) | A table of addresses with points of origin as glyph numbers, the list Jack O'Neill wrote with the Ancients' knowledge ("The Fifth Race"), and a few Pegasus and Destiny addresses. |
| [Stargate Initiative, Planets](https://www.stargateinitiative.com/en/base-de-donnees/planetes) | No addresses. 78 entries (some are not planets: Area 51, Cheyenne Mountain, the galaxies); a Climate only for Abydos (desert), Lantea (oceanic) and Praclarush Taonas (volcanic surface), which agree with the biomes here. Some entries mix worlds up (Velona is given Latona's Sentinel), so it was only a cross-check. |

When sources disagree on an address, the majority wins, then the Stargate Wiki; the entry is flagged
`sources_disagree` and `addressNote` gives every reading.


## Glyph names

GateWorld names no glyph, so the mapping goes through the glyph numbers the other sources use, which are the game's ids.
Where the usual (Stargate Wiki) name differs from the game's `LABELS`, it is given.

| Id | Letter | Game label | Stargate Wiki name | | Id | Letter | Game label | Stargate Wiki name |
|---|---|---|---|---|---|---|---|---|
| 1 | `A` | Earth | point of origin of Earth (Giza) | | 21 | `U` | Pisces |  |
| 2 | `B` | Crater |  | | 22 | `V` | Andromeda |  |
| 3 | `C` | Virgo |  | | 23 | `W` | Triangulum |  |
| 4 | `D` | Bootes | Boötes | | 24 | `X` | Aries |  |
| 5 | `E` | Centaurus |  | | 25 | `Y` | Perseus |  |
| 6 | `F` | Libra |  | | 26 | `Z` | Cetus |  |
| 7 | `G` | Serpens Caput |  | | 27 | `a` | Taurus |  |
| 8 | `H` | Norma |  | | 28 | `b` | Auriga |  |
| 9 | `I` | Scorpio | Scorpius | | 29 | `c` | Eridanus |  |
| 10 | `J` | Cra | Corona Australis | | 30 | `d` | Orion |  |
| 11 | `K` | Scutum |  | | 31 | `e` | Canis Minor |  |
| 12 | `L` | Sagittarius |  | | 32 | `f` | Monoceros |  |
| 13 | `M` | Aquila |  | | 33 | `g` | Gemini |  |
| 14 | `N` | Mic | Microscopium | | 34 | `h` | Hydra |  |
| 15 | `O` | Capricorn | Capricornus | | 35 | `i` | Lynx |  |
| 16 | `P` | Pisces Austrinus | Piscis Austrinus | | 36 | `j` | Cancer |  |
| 17 | `Q` | Equuleus |  | | 37 | `k` | Sextans |  |
| 18 | `R` | Aquarius |  | | 38 | `l` | Leo Minor |  |
| 19 | `S` | Pegasus |  | | 39 | `m` | Leo |  |
| 20 | `T` | Sculptor |  | | 40 | `n` | Abydos | point of origin of Abydos (no number on the wikis) |

- **Not mappable, and not in the game**: Pegasus's own 36 glyphs (Subido, Bydo, Robandus…) and Destiny's; such addresses
  are kept in `canon` as written (`Pegasus …`, `Destiny …`) with `address: null`.
- **Points of origin**: every gate has its own symbol on its DHD. The wikis show some as one of the 39 glyphs (Chulak 7,
  Tollan and Tollana 2, P2X-416 and Tagrea 25, P3X-562 14, P3R-233 21, P4M-328 33, P7S-441 29, Pangar 18, Icarus 30, the
  Tok'ra homeworld 11, the medieval planet 15): those are `poo`. P7J-989's is a symbol of its own: `poo: null`.


## Flags (`problems`)

| Flag | Meaning | Worlds |
|---|---|---|
| `duplicate_address` | same address as another world | Abydos, Altair, Hanka, Juna, P3X-116, P4G-881, P5C-353 |
| `partial` | some glyphs were never seen | Alpha Site, Heliopolis, P3S-114, P3X-234, P3X-584, P4M-523, P6G-452, PX3-595, Hala |
| `repeated_glyph` | a glyph appears twice | BP6-3Q1, Khonsu's planet, Vorash |
| `sources_disagree` | sources disagree | Cimmeria, Edora, Land of Light, P3X-888, Proclarush |
| `exclusive_glyph` | uses Earth's or Abydos's glyph | Hathor's planet, M4C-862, Madrona, Orban, P9J-333, Vyus |
| `poo_in_address` | its point of origin is also in the address | Pangar |
| `other_galaxy` | another galaxy's glyphs | Asuras, Athos, Dagan, Eldred's planet, Ford's outpost, Genii homeworld, Hoff, Lantea, Lucius's planet, M1B-129, M4D-058, M4F-788, M4X-337, Olesia, Planet of the Cloister, Proculus, Sateda, Taranis, Wraith homeworld, Hala, Othala, Cloverdale planet, Lime planet, Pulsar planet, Water planet |
| `eight_chevrons` | 8 chevrons (another galaxy) | Lantea, Hala, Othala |

Notes for the integration:
- **Same address twice**: Abydos's address is also given to P4G-881 and P5C-353, Juna's to Altair, Hanka's to P3X-116:
  most likely the same dialling footage reused. Reserve it once (Abydos, Juna, Hanka) and give the others a seeded address.
- **Partial addresses** can still collide with `matchDestinations`' substring rule: where known, the Alpha Site's glyphs
  match Vorash's, P6G-452's match Abydos's (see `addressNote`).
- **Earth and Abydos** are built in already (Abydos with seed 12487): keep them as they are.


## Seeds

The list has no seeds: they are found when it is integrated (a seed the players never roll whose world has the entry's
`biome`). What canon says to match besides the biome is in the data: `hostile` (an air that can't be breathed: Altair,
Castiana, Euronda, Kallana, P3R-233, P3W-451, P3Y-229, P5C-353, PGG-002, Tollan, the Water planet), `moons` (Abydos 3;
M35-117 5; Zaddik's planet at least 2; Delmak, Hathor's planet and P4S-237 at least 1) and `suns` (a double star:
Chulak, P9Q-281).

