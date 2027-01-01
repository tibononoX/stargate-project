# 12. Choices, risks, sources

Part of [the coasts' plan](../37-coasts.md), **a proposal, nothing built**.

## The owner's choices

| | The choice | Advised | Why |
|---|---|---|---|
| **1** | **Which comes first: beaches' kinds, or the chalk cliff?** | Beaches' kinds (CO1), then the chalk cliff (CO2) | The sand is in the game since yesterday: giving each world its own costs 10 to 16 hours and shows on half of all coasts. The cliff is the greater sight and takes two to three times as long |
| **2** | **Chalk: a seventh rock, or limestone's own coast?** | Limestone's coast: on a limestone world with long life, where the sea has cut far into gentle land, the cliff is told chalk | No world's rock changes, no biome's list, nothing of the 2D game's; a rock for each province of a world is a plan of its own. The price: chalk only ever at the sea |
| **3** | **How seldom are arches and needles?** | Three times as many as the Earth has: one such place in 10 to 30 km of exposed bedded cliff, and the gates' rule may then choose them as sights | True rarity (one in 30 to 100 km) means most players never see one. Three times is still a find |
| **4** | **May the coast move by kilometres?** | Yes | A cliff is where the sea has cut the land back: on soft rock that is kilometres. The owner's rule already lets the land move; said here because gates by the sea will stand elsewhere and the stored lands are made again |
| **5** | **Sea caves one cannot enter dry** | Built so that their floor is walked when the sea is calm and low; no swimming asked of this plan | Wading and swimming are [the person's](../30-the-person.md) |
| **6** | **Tides** | Nothing new: it is the water's choice 2. This plan lays the band between the marks either way | With tides a platform and a cave's floor are laid bare and drowned; without, they stand at one level |

## For Doc - Research and plans

- **Who builds it.** The sand shore was Game - Rust conversion's and it has stopped there; cliffs are the ground's (part 41); caves are World - Better land's; the sea is World - Water's. Three of the first six steps (CO2, CO3, CO4) are one session's work on the land's rules; CO5 and CO6 lean on the caves' code. Advised: one session for CO1 to CO4 and CO7 on, World - Better land for CO5 and CO6 with its C9.
- **A yes to fetch real coasts' heights** was asked on 2027-01-01 (eight square degrees of the Copernicus model at 30 m, one at a time, deleted once read): with it [part 2](02-ours-measured.md) would set ours beside real ones by one sum, as the mountains were. Not fetched: part 2 sets ours beside figures read.
- **The measure's scripts** are outside the repository (`F:/devWeb/stargate-build/high-intensity/coasts/`). If the plan is agreed they go in as `scripts/coasts/`, beside the mountains', in CO1.

## Risks

| | | What is done about it |
|---|---|---|
| **1** | **Teeth.** Every fault of the canyons' walls can come back, and a sea cliff has one edge more: the water at its foot | The ground's twenty rules hold from the first line ([part 41](../20-the-ground/41-cliffs.md#no-teeth)); its `teeth` tool run on each stone's coast before it is shown |
| **2** | **From afar a cliff is a slope.** Four points wide is 150 m at 3 km | Looked at from 5 km in CO2 before anything else is built on it |
| **3** | **The cliff's pixels on a solid** may not carry over from the land's pass | A day's trial opens CO5; the fallback costs triangles, not the plan |
| **4** | **The shore's cost was never measured**, and each rule here is worked out at every point of land near the sea | CO1 times it first; every step has its budget ([part 11](11-the-steps.md)) |
| **5** | **One bedrock a world** makes every coast of a world the same stone | The coast's rock is the bedrock but in three cases the map already knows: lava, soft beds, chalk ([part 9](09-the-design.md)). More waits for provinces |
| **6** | **The cut goes by the smooth ground's climb**, read from the map's cells: a wrong climb makes a cliff on a plain or none on a mountain | The canyons' smooth reading (`canyonClimb_`), tested against the land's true climb as it was for them; CO2's trial looks at one coast from the air before any paint |
| **7** | **The water's work is moving** (its shore, WA7; curling waves, WA13): the foot of a cliff and the inside of a cave are its | Each step says what it leaves for World - Water and builds none of it |
| **8** | **A sight nobody finds.** One arch in 30 km of one coast | Choice 3; the gates' plan; from the air they show at 3 km |
| **9** | **Hours.** Thirteen steps are a month and more of one session | The first six are the owner's words (beaches, cliffs, Étretat, caves); the rest can wait, each is whole without the next |
| **10** | **A figure taken for a rule.** Retreat rates are measured over decades on today's cliffs; ours are used over thousands of years | They set only how far the sea has cut: a length of tens of metres to kilometres, checked against real cliffs' heights in [part 9](09-the-design.md) |
| **11** | **Cliffs too low.** Measured, our land stands 25 m at 1 km from the water: the cut alone gives chalk 25 to 40 m | CO2's first day tries the hills kept up to the line and the years counted again; if neither gives 60 m and more, the land near such coasts is raised by the map (a tableland), said then |

## Marks

- **[R: name]** Wikipedia's page of that name (English, but "fr"), read whole by a reader on 2027-01-01. **[Rp: name]** the same, its first part alone: the reader gets a page's first 40,000 characters word for word and a summary of the rest, which was not used where the two disagreed.
- **[S]** told by a search's answer, the page itself not opened. **[Coastal Wiki]**, **[Prémaillon]**, **[Universalis]** and the like: below.
- **[C]** read in our code; **[D]** in our docs; **[sum]** worked out here; **[M]** from memory, or a guess: every "how many a km" is one.

## Sources

- **Coastal Wiki**, "Rocky shore morphology" (J. Dronkers), https://www.coastalwiki.org/traits/Rocky_shore_morphology: read whole. It gives Young and Carilli's half and Mao and others' 36.5 % (2022).
- **Prémaillon**, Regard, Dewez and Auda (2018), "GlobR2C2: a global database of rocky coast recession rates", Earth Surface Dynamics 6, 651 to 668, https://esurf.copernicus.org/articles/6/651/2018/: its summary read word for word, the rest told.
- **Young and Carilli** (2019), "Global distribution of coastal cliffs", Earth Surface Processes and Landforms: told by a search (52 %; the old "80 %" is Emery and Kuhn's, 1982, never checked); its file came as noise.
- **Luijendijk** and others (2018), "The State of the World's Beaches", Scientific Reports 8, 6641: told by a search.
- **Universalis**, "Falaise", J.-P. Pinot, https://www.universalis.fr/encyclopedie/falaise/2-types-de-falaises/: the third that is free to read.
- **Costa** and others, on the retreat of Normandy's chalk cliffs: told by a search. **Feder** (1988) and **Mandelbrot** (1967), for the crookedness of coasts: told by a search. **Trenhaile**, on rock platforms: told by a search and by the Coastal Wiki.
- **Paris**, Galin, Peytavie, Guérin and Gain (2019), "Terrain amplification with implicit 3D features", ACM Transactions on Graphics 38 (5): its abstract (https://perso.liris.cnrs.fr/aparis/public_html/projects/paris2019_3D.html) and three files of the code its authors gave (https://github.com/aparis69/Implicit-Volumetric-Terrains: `sea-scene.cpp`, `karst-scene.cpp`, `heightfield.cpp`), read by a reader. The paper's own file is over the reader's size.
- **Project Sandstone**, a cliff tool's page (sidefx.com): read. **"Terrain rendering in 'Far Cry 5'"** (GDC 2018): its summary alone.
- **Wikipedia, read whole**: Cliffed coast, Wave-cut platform, Stack (geology), Seven Sisters (Sussex), Columnar jointing, Old Harry Rocks, Shingle beach, Spit (landform), Black sand, Papakōlea Beach, Coral sand, Logarithmic spiral beach, Storm beach, Beachrock, Driftwood, Pocket beach, Ria, Skerry, Strandflat, Tidal range, Coastline paradox, Emergent coastline, Submergent coastline, Concordant coastline, Discordant coastline, Mudflat, Sabkha, Fringing reef, Wave base, Sea cave (its whole text, the lists cut), Blue Grotto (Capri), Smoo Cave, Sea Lion Caves, Geo (landform), Blowhole (geology), Merlin's Cave, Benagil, Ligeia Mare, Ontario Lacus, Ice shove, Ice dune, Headland, Møns Klint, The Needles, Slieve League, Fingal's Cave, Cove, Lulworth Cove; in French, Valleuse.
- **Wikipedia, the first part alone**: Étretat, White Cliffs of Dover, Chalk, Flint, Coastal erosion, Holderness, Giant's Causeway, Durdle Door, Cliffs of Moher, Beach, Chesil Beach, Tombolo, Barrier island, Lagoon, Sand, Longshore drift (a sixth), Raised beach, Coast (a quarter), Fjord, Estuary, River delta, Mangrove (an eighth), Atoll, Natural arch, Lakes and rivers of Titan, Mars ocean hypothesis, Jasmund National Park, Beachy Head, Twelve Apostles (Victoria); in French, Étretat (a sixth), Falaise, Côte d'Albâtre.
- **Would not open** (not tried again): Trenhaile's paper on platforms' widths (refused), the leaflet on Étretat's cliffs and Peytavie's "Arches" (files that came as noise), Wikipedia's "Headlands and bays", "Kalaupapa Cliffs" and "Dual contouring" (no such page).

**What this did not find**: how far apart chalk's flint rows lie; the width and height of Étretat's arches; how many sea caves a kilometre of cliff has; a notch's depth; any account of a game making its coast by rule. Each is marked [M] where a figure stands in for it.
