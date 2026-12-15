# 07. The list checked: is it enough?

Part of [the biomes plan](../BIOMES_PLAN.md). The owner's question, 2026-12-12: "Our current list of biomes, is it enough or do we need more to represent
all kind of biomes or every kind of planets we have?"

## The answer

- **For worlds with plants, nearly.** The 31 planned are the right ones, but three are missing: **open woodland** (between the forests and the grass), an
  **evergreen forest** where winters are mild, and **tussock moor** where it is too cold for trees but there is no winter. And two can be one: cold desert and
  shrub steppe.
- **For the world in five without water or without plants, not yet**: one more ground, bare clay the rain cuts into gullies (**badlands**); and their land
  should be told by each planet's past, not by belts of climate (part 04).
- So **34 in all**: 31, less one, and four more. Past that, no biome tried made the Earth half a point better: what will still look the same from world to
  world is something else (below).

## How it was checked

| Against | How | The plan before | With the changes |
|---|---|---|---|
| The Earth's land | 1,421 places of its ecoregions, each with its real climate [S149], run through the chain: does what comes out fit what stands there? | 71 % of the land fits | 79 % |
| Famous landscapes | 84, on every continent: Serengeti, Hoh, the Gobi, Uluru, the Lena delta, Torres del Paine... | 52 right | 69 |
| Our own worlds | 240 made and counted on today's climate (part 02's shares); twelve looked at one by one, of every kind | | |
| The IUCN's list of the Earth's ecosystems [S144] | Its 41 natural groups on land, one by one | 26 have a right row | Those left are lands half wooded or half bare, and coasts' strips |
| The show and the 2D game | Its places and its biomes: the mossy conifer forest it was filmed in has a home (below) | | |

Of the 15 landscapes still wrong, most are near misses (Provence, Cappadocia, Table Mountain); two are plainly wrong, both in Antarctica: ice goes by warmth,
never by how little snow falls.

## The four to add

| Biome | Where | Its land | Phase |
|---|---|---|---|
| **Open woodland**: gum woods, oak and aspen parkland, forest steppe [S144] | Trees' climate, but a little dry for closed woods: w from 1.2–1.5 to 1.5–1.88 by the warmth (part 02). Some six tenths trees standing apart, four tenths glades, in patches | Tall grass, the woods' own trees a third as many, shrubs round the groves; straw-gold from midsummer. No new tree, no new texture | 2; its evergreen trees in 7 |
| **Evergreen forest**: laurel, evergreen oak, gum [S145] | Closed woods whose coldest season stays over 4 °C. Today's woods stand bare there in winter | Dark glossy round crowns over litter, ferns, bamboo; pale gums on its dry side. Two new trees. Green all year | 7 |
| **Tussock moor**: páramo, the islands round Antarctica [S146] | Too cold for trees, hardly a season (H < 6), w > 1 | Tussocks to the knee over black peat, cushion plants, big-leaved herbs by the sea, giant rosettes on high ground in the hot belt. The same all year | 6 |
| **Badlands** (gullied clay) [S147] | Where rain falls and no plant lives: 12 % of worlds have rain but none; and land too hot for leaves | Soft clay in bands, cut by close gullies; dark and slick after rain, then pale and cracked. Painted first, its relief with rule 3.8 | 1 |

## Looks, not biomes

Free unless said: a number in a row that exists already.

- **Deserts**: bushes, cacti or hummock grass thicken with the rain, from none under w 0.2 to a quarter of the ground at 0.5: nine tenths of our deserts.
- **Savanna**: its trees from a tenth to six tenths of the ground as it rains more; a fifth of its patches a low thorny forest, which fire spares.
- **Jungle**: lower where it is drier; thinned to palms and scrub past 31 to 40 °C over the year, hotter than any forest on the Earth.
- **Taiga**: larch where winters are hardest (gold, then bare), spruce elsewhere (dark all year): two rows for the card, for their years differ.
- **Steppe**: short yellow tufts on gravel where summers stay under 12 °C (the Tibetan plateau's): a row for the card.
- **Evergreen forest and rainforest**: on one world in five, by its seed, giant conifers over moss and ferns in the cool half: the show's own forest.
- **Ice**: its thawing edge, grey and wet (a row); blue ice on ridges; bare dirty ice where hardly any snow falls, else a frozen world is one white.
- **The sea's ice**, by the season: floes from −1.8 °C, whole some 3 °C colder, plates and ridges; one can stand on it.
- **Tundra, polar desert**: cracked polygons where the ground stays frozen; round thaw lakes where the map has them already.
- **Others**: grass scorched past 42 to 47 °C; marshes dry half the year in the hot belt; moss over old lava in cool wet lands; pale loess soils.

## What has to be mended for them

| What | Where it stands |
|---|---|
| Seasons by how long the year is; worlds locked to their sun in rings | **Done** 2026-12-12 (docs/terrain/4-climate.md 4.5, 4.7's pass 3) |
| Tundra starts at summers of 3 °C, not 4 [S142]; under that, polar desert: 70 to 100 % stones and earth, brown. Bare rock only on steep ground and mountains | 4 to 3 **done** 2026-12-12 (biomes.ts `BARE_UNDER`); the polar desert with phase 6. Its plants thicken evenly with the summer's warmth, S / 10; green from 3 °C |
| **The dry season**: our hot belt hardly had one (under 10 mm in its driest moment on 1 % of it; the Earth's 24 to 45 %), and hardly any true desert (1 % of an Earth-like world's land; the Earth 9) [S148] | **Done** 2026-12-12 (docs/terrain/4.7-dry-season.md): as the Earth's land has it, latitude by latitude. True deserts 10 %; the hot belt 17 %, and 46 on the Earth's own spin and year |
| **The land's height**: our Earth-like worlds' land stood twice as high as the Earth's over its sea, 3 to 6 °C colder for it, its hot lands and savannas too few [S152] | **Done** 2026-12-12 (docs/terrain/2.13-land-over-the-sea.md), B9: worn down towards its sea as the Earth's is; no coast moved |
| **The coasts**: the sea deep right off most of them, hardly a shelf, the same bays on every world | **Done** 2026-12-12 (docs/terrain/2.14-coasts.md): each from what its plates do there, steep or shallow |
| The wettest forests never bare: jungle where the driest month has 25 mm or the year 2 m, not 60 mm a month (the Amazon would stand bare) [S148] | In part 02's chain |
| No tree past 45 °C summers, no leaf at all where even winter stays over 40 °C | In part 02's chain; guesses, for nothing on the Earth is so hot |
| A row's four seasons fade where the year hardly changes: 41 % of our living land | With phase 1's table. The planet viewer's slider does it already (docs/PLANET_VIEWER_PLAN.md, phase 7): each place by its own year |
| An alien world shows its own family on 1 to 24 % of its land by part 04's niches | Phase 10: its family given its whole kind, 28 to 41 % |
| Worlds without plates have their mountains in the same places (one noise for all): **done** with the coasts (globeMap.ts `ownSalt`). An Io gets lakes: **done** 2026-12-13 (none, its water steam). Valleys are cut on worlds where nothing ever ran | Phase 1 |
| A basin lower than the sea is drawn flat at the sea's level: **done** 2026-12-15 (part 12): land, or its own lake | Phase 4 |
| **The polar caps**: 10 % of the sea frozen all year at the Earth's warmth (the Earth's 2.5), caps on warm worlds too | **Done** 2026-12-13 (docs/terrain/4.9-sea-ice.md): 2.8 %, none on warm worlds |
| **The salt flats**: 6 % of the land, each closed hollow salt up to its rim | **Done** 2026-12-13 (3.11): on their hollows' floors alone, under 1 % |

## What no biome will answer

In the order in which they would change what one sees:

1. **The sea**: over half of a living world's surface. Its shelves, its reefs' shape and its colour by its depth are there since 2026-12-12 (2.14); weed, river
   mud, corals to be seen and each world's own colours are planned nowhere yet.
2. **Craters** on airless and Martian worlds (rule 2.9): a moon without them is no moon.
3. **The colour of rock**: one a world, pole to pole. Red sandstone, white limestone, dark basalt on the same world (rule 2.10).
4. **The land's shapes**: dunes, canyon walls, towers, fjords: what a third of the 84 landscapes are famous for.
5. **The same trees on every living world**: from phase 2 each world bends them its own way (B12, [flora/03](../flora/03-why-plants-look-so.md): its
   autumn, its bark, how wide, which forms it has); a second set of models a world, after phase 10.

## What these figures are worth

The fit to the Earth is judged by a table of our own, rock and ice left out: another judge would move both totals a few points, less so their difference. The
84 landscapes are our choice. The shares come from cells of some 100 km: coasts, wet ground and narrow valleys are under-counted. The heat's limits, the
open woodland's share of trees and the old worlds' lines (part 04) are judgement. Nothing was drawn in the game.
