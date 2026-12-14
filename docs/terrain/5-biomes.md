# Terrain rules: biomes: where each lies (5.1 to 5.3)

Part of the terrain rules: [the index](../TERRAIN_RULES.md) says which section is in which file; the [S…] are in [sources.md](sources.md).

## 5. Biomes: where each lies

### 5.1 The rule

Each place of the global map gets its climate (section 4: the year's mean warmth, its warmest and coldest seasons, its rain, how long its dry season),
its height, its slope, its distance from the sea, its rock and its water; its biome is read from them, as Whittaker's and Holdridge's charts read
Earth's [S23]. How the map works that climate out, and the classes that turn it into this table's rows, are 4.7 and 4.8; where the two differ in
a threshold, 4.8's (Köppen's) is the one to use. Life decides what can be there: a world without complex life has no forest, grass or alien flora, only its bare biomes (desert,
rocky, ice, salt flat, volcanic, crystal); its microbes colour its wet places (mats round springs, as today's).

| Biome (look) | Its climate and place |
|---|---|
| Ice (glaciers, frozen sea) | Yearly mean under −10 °C, or above the snow line; frozen sea where the sea is |
| Tundra | Warmest month 3 to 10 °C; permafrost; low and flat. Under 3 °C, polar desert: stones and earth, hardly a plant [S142] (biomes.ts `BARE_UNDER`) |
| Taiga | Yearly mean −5 to 4 °C, warmest month over 10 °C, rain over 300 mm |
| Forest (temperate) | 4 to 18 °C, rain over 600 mm, a cold season |
| Heath (moor, bog) | 5 to 12 °C, wet (over 900 mm), windy, on poor acid rock (granite, sandstone); the bog where it is flat and waterlogged |
| Plains (grassland, meadow) | 0 to 18 °C, 250 to 600 mm, inland |
| Mediterranean | 12 to 20 °C, 300 to 900 mm falling in winter: western coasts just poleward of the desert belt |
| Savanna (dry, rainy season) | Over 18 °C, 500 to 1,500 mm with a long dry season: where the rain belt comes part of the year |
| Jungle (lowland, cloud forest) | Over 20 °C, over 1,800 mm, little dry season; cloud forest on tropical mountains between 1 and 3 km |
| Desert (sand sea, canyons) | Under 250 mm, hot or cold; canyons where rivers cut plateaus of layered rock; sand seas where sand gathers (3.4) |
| Salt flat | A closed basin's floor in a dry land (3.1) |
| Swamp (cypress, mangroves) | Flat, waterlogged land: deltas, floodplains, coastal lowlands, over 5 °C; mangroves on tropical coasts |
| Beach (shore, cliffs) | The coast itself, any climate; cliffs where land rises or waves are strong |
| Geothermal | A volcanic province with water: hot spots, rifts, arcs |
| Volcanic (ash, lava) | A volcanic province, active (2.8) |
| Rocky (barren, pillars) | Too cold, dry, steep, young or airless for anything else: mountains above the plants, lava fields, airless worlds; pillars only where wind or water carved them |
| Crystal | A province of its own (argon-rich hostile worlds, hydrothermal fields): kept as it is |
| Under the sea | The sea's floor |
| Cavern, ice cave | Under any place (3.6) |
| Alien biomes | An alien world's flora takes the niches of Earth's (5.3) |

### 5.2 How much of each: what a world's map should show

Not drawn: it is what the climate makes. To check the model, real Earth's land, roughly (WWF's ecoregions, Olson et al. [S24]; FAO for forests): forests
about 31 % (tropical a little under half of them, boreal over a quarter), deserts and dry scrub about 19 %, tropical grasslands and savannas some 14 %,
ice about 10 %, tundra about 8 %, temperate grasslands some 7 %, mediterranean scrub about 2 %, mangroves and swamps a few %. The sea covers 71 %.

Tests over many seeds (the atlas, section 11): an Earth-like world (g near 1, tilt 15 to 30°, a day of 15 to 40 h, W near 2.6 km) gives shares within
about half to twice these; a cold world mostly tundra, taiga and ice; a dry world mostly desert and steppe; a high-tilt world little forest and wide
seasonal belts; a locked world rings; every world's gate in its own biome (section 0).

### 5.3 Alien worlds

An alien world (`ALIEN_BIOMES`) has its own life, not Earth's: its flora fills the niches Earth's would, so its map has its own biomes and the bare
ones. Proposed: fungal forest where Earth would have forest or taiga, especially under a dim red star (its lichen barrens where tundra would be);
frond forest where jungle or warm forest would be (its giant fans on drier ground); lantern marsh where swamps and marshes would be; floater groves
on thick-aired plains and savannas; spire reefs on warm shallow coasts and flats. The gate's alien biome is the one at its place; the others of the
same world are its kin (the same pigments, `alienPigment`).
