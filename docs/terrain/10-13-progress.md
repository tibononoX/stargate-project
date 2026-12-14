# Terrain rules: what was done, the order of work, test worlds, the owner's decisions (10 to 13)

Part of the terrain rules: [the index](../TERRAIN_RULES.md) says which section is in which file; the [S…] are in [sources.md](sources.md).

## The owner's requests

The first (2026-12-09): "Have a session study geology, geothermal, volcanism, tectonic plates, crust etc, basically anything that helps understand what shapes the surface
of a planet or a moon, and have it make a set of rules to follow to get the most accurate terrain on our planets based on coherent data, all using
our seeding system." Then, the same day: "add biome repartition to that, and if we miss any biomes, or need more sub-biome variants to make it
coherent"; "that needs to take into account the weather, sunlight etc ... really study anything about planets that could help make ours as
realistic as possible"; "focus on the 3d game, even tho the rules and data can apply to both". And after section 10's fixes: "what does a mountain
range look like and why, how did the weather and atmosphere alter the landscape over millions of years, were there periods of heat and ice ages,
did the sea level rise, creating erosion that could lead to canyons, what about rivers, how do lakes and rivers happen and what shapes them"
(sections 3.8 to 3.11).

Later ones are quoted at the top of the sections they made: 2.12 (volcanoes), 3.12 (mountains up close), 4.7 (the climate map), 5.4
(where biomes meet), all 2026-12-09 and 10.

## 10. Where the code said otherwise, and what was done (2026-12-09)

Counted over seeds 1 to 6,000. The owner, the same day: "Can you fix ALL those issues? It's okay to reseed or change current gates biomes,
persistence isn't mandatory yet." Done the same day (`npm run check` passes), on shared `geology.ts` (`regimeOf`, `innerHeat`, `tidalFlux`,
`rockPossible`, `lapseRate`, `peakHeight`, `shieldHeight`, `spinOf`, `waterLayer`, `seaShare`, `youngRanges`, `globeLand`; test/geology.test.ts):

| Where | What it did | Now |
|---|---|---|
| `system.ts` `tectonics` | Plates for any molten world over 0.4 Earth masses, or a volcanic one: 4,960 of 6,000, 240 of them with no water, Titans too | `PlanetBody.regime` (2.3), `tectonics` its `plates`: 4,596 with plates, none without water; 924 dead, 321 episodic, 117 stagnant lids, 28 Io-like, 14 ice crusts. The facts and the planet info say the regime (`REGIME_WORDS`) |
| `calendar.ts` `tidalHeat` | 1 for any close giant's moon, a living one too (seed 35, a grassland) | By the giant's nearness and the moon's eccentricity (stream 2041): a very close giant 0.3 to 1, close 0.1 to 0.45, far 0.02 to 0.1. Io's (0.8 and over: geology.ts `IO_TIDES`) only on a volcanic hell: `seededPlanet` makes such a moon hostile and volcanic (28 of 6,000), never living |
| `environment.ts` `rockOf` | The rock by biome alone: limestone on 112 dry or airless worlds, granite on 246 without plates | Among the biome's usual rocks, those its crust can make (2.10: granite and slate with plates, limestone where water stood, sandstone with air, basalt else): none now break the rule. A rock chosen by hand is kept |
| `seededPlanet` | Stone pillars on airless worlds (seed 531) | An airless rocky world's look is its barren hills; `terrain.ts` draws an airless world's far land as craters always |
| `terrain.ts` `recipe` | Sharp ranges or worn ones by a coin | Sharp peaks and crags only where plates still raise ranges (geology.ts `youngRanges`, stream 2006: some half of plates worlds), worn ranges elsewhere |
| `terrain.ts` `lift` | Mountains `g^−0.4`, held to 0.8 to 1.4 times | Their height in km as 1 over g (held to a third to three times), on the screen as `g^−0.6` (0.7 to 1.8 times: the sky must keep its room) |
| `terrain.ts` `heightLines` | 6.5 °C a km on every world | `lapseRate` (4.4): 6.5 g × 1005 / c_p, so the snow and tree lines move with gravity and the air's gases |
| `environment.ts` `gateTemperature` | Warmth by latitude only, the tilt ignored | By the tilt (4.1: `P2(cos tilt)`, even at 54°, the poles warmest past it); `Orbit.tilt` carries it to `gateSurvival` |
| `day.minutes` | The game's day the only spin | `PlanetBody.dayHours`, `retrograde` (4.2, stream 2020); shown as "Spin" in the facts and the planet info, the game's day kept as the players' clock |
| `globe.ts`, `globeGlsl.ts` | Continents, mountains and climates by noise with fixed salts, the sea at −320 m, ranges 2,500 m whatever g | Its inputs exist: `globeLand(env, seed, body, age)` gives its noise salt, sea share, peak and shield heights, ocean depth, lapse rate. The globe lives uncommitted in the session building it (the main checkout): wiring it there is that session's (a note in the sessions' shared notes, "globe-land.md") |
| Canon worlds | | Three canon worlds' seeds no longer fit their lore and were found again (`scripts/lore-seeds.ts`): Sahal's first seed, the spares of P3R-118 and P3R-636 |
| `bodies.ts` `nextEclipse` | An eclipse's edges to a 240th of a day | Found between the steps: a grazing one on a new Io (seed 3508130) lasts less than a step |

What changes for players: the facts' words for the crust and a "Spin" line; some 0.5 % of worlds (giants' moons kneaded hardest) are now volcanic
hells; many worlds' bedrock (so their stones' and far rocks' colours and the bare landforms); old worlds' sharp ranges become worn ones; mountains
higher on light worlds and lower on heavy ones, snow lines with them; the gate's warmth on worlds tilted far from Earth's 23° (seed 99, tilt 64°),
so whether a suit is needed there.

## 11. Order of work (cheapest and most visible first)

Each step its own OK, as every plan's phases (the working rules). The 3D world only (the owner's decision 5).

1. **The trial's globe from the seed**: `globe.ts` and `globeGlsl.ts` take the planet's seed in their salts, so two worlds are two globes (shared
   `globeLand` is ready for it: its notes in the side sessions' folder, `globe-land.md`). Minutes; seen at once from space; its relief the real one (section 9).
   *Done further, 2026-12-09, in the trial: its land is its map's, a quick version of steps 5 and 7 (docs/GROUND_PLAN.md, "Its land from its geology"),
   its finer levels round the eye and the map in a worker (lod.ts); sections 3.8 to 3.11 carried on in docs/TERRAIN_PLAN.md's phases.*
   **Where each step stands (2026-12-10; the 3D world: Play in 3D and the 3D planet viewer; section 14 has the detail):** 1, 2: done. 3:
   geology.ts done, the atlas not started (the 3D planet viewer shows one world at a time). 4: not started. 5: done (camera/globeMap.ts), 96
   cells a face. 6: done (TERRAIN_PLAN phases 3, 4, 7). 7: the climate map and its classes done (phase 7b), the gate placed on the 3D world
   (phase 6); the game's own worlds' new order, their weather from the gate's cell, the lore seeds and the share tests not started. 8: craters
   done (docs/CRATER_PLAN.md); volcanoes in part (phase 7c). 9: glaciers' wear and fjords, lakes on frozen ground, and the world's history (phases 1 and 8)
   done; dunes, karst and polygons not started. 10: not started. 11: the region done (lod.ts: four finer levels, to some 0.5 km), deltas, fans
   and meanders drawn (phase 7); the ground (TERRAIN_PLAN phase 9, GROUND_PLAN) and the looks' own art not.
2. ~~Cheap fixes in what exists~~: done (section 10), but for mountains by `1 / g` in 3D, which comes with step 1.
3. **`geology.ts`**: done (section 10). Still to do: a page on the hub, "the atlas", showing many worlds' facts and maps at once (every tool goes in
   the hub, the owner's rule), to judge the model on hundreds of seeds as `skies.html` does the clouds.
4. **The names** (decision 4): section 6's looks and biomes in the shared lists, each drawn as its nearest for now, so the map can name its places.
   Since 2026-12-13 in Play in 3D's own biome table instead: the 2D game is a separate game (the owner; docs/biomes-plan/06, B14).
5. **The global map, its land**: plates, crust, heights by gravity, sea level from water (sections 2.4 to 2.7), uplift for the carving (3.8), in a
   worker, the globe reading it. The most visible change from space: real continents and oceans, ranges where plates meet.
6. **Water's way, in one good pass** (decision 10): the rivers carved from the uplift (3.10's five passes), ranges shaped by them (3.8), lakes and
   salt flats in the hollows the flood finds (3.11).
7. **Climate and biomes on the map**: 4.7's eight passes (sunlight, albedo, warmth, winds and belts from the spin, the sea's currents, rain carried
   by the wind, evaporation, storms) and 4.8's classes, with the real spin (decision 2); then **the new order and the gate placed** (section 0):
   the biome-first draw replaced, `weather.ts` taking its averages from the gate's cell; the lore seeds searched again; the share tests (5.2, 4.8).
8. **Craters** (2.9, by the world's conditions, decision 8; done 2026-12-14, docs/CRATER_PLAN.md); **volcanoes** (2.8, 2.12): arcs, chains, rifts, fields, seamounts, flood basalts by
   the plates and the regime, each edifice's kind, size, state and wear, and what goes round them (hot springs, geysers, maars, tuyas, ash).
9. **Ice, wind, karst, frozen ground** (3.2 to 3.5): glacial valleys and fjords, dune fields, tower karst, polygons; then the world's history (3.9),
   where its conditions meet (decision 11): drowned coasts, terraces, old shorelines, loess, canyons, megafloods, inselbergs.
10. **Colours** by rock, weathering and oxygen (section 7).
11. **The region and the ground** (level 3, then GROUND_PLAN's phases), deltas, fans and meanders drawn, the missing looks' own art (section 6), one
    biome at a time, never a downgrade; the mountains' human-scale shapes (3.12: amplification, the rock's grain, cirques, scree, avalanche paths,
    snow by wind and sun) and the biomes' transitions and mosaics (5.4), checked on the ground and in flight: planned in docs/LAND_UP_CLOSE_PLAN.md
    (2026-12-11).

## 12. Test worlds

Found with today's code (seed: biome and look, then what matters here). Under section 0's new order these seeds' gates may land in other biomes:
the table says what each planet should be; it is checked again, and the worlds found anew, at step 7 of section 11. Each should look like what it is
on the atlas and in 3D:

| Seed | World | What the rules should make of it |
|---|---|---|
| 3000 | The trial's forest, granite, g 1.14, 4.0 Gyr, tilt 14° | An Earth-like world with plates; mountains a little lower than Earth's; continents and seas; the gate in a cold forest |
| 78 | Forest (summer), slate, g 0.85, 4.9 Gyr, tilt 12° | The Earth-like yardstick: biome shares near Earth's (5.2) |
| 68 | Volcanic, lava, basalt, g 0.84, 0.73 Gyr, no life | Young and hot: plates (water in the air), many active arcs and hot spots, few craters, fresh black lava, little soil |
| 531 | Rocky, airless, slate, g 0.31, 9.8 Gyr | An old dead airless world: craters to saturation, regolith, highlands and lava seas, no pillars, mountains only crater rims and old basins' rings |
| 771 | Rocky, airless, limestone, g 0.14, 8.3 Gyr | As 531, its rock what a dead dry crust makes (anorthosite and basalt: no limestone without water, 2.10); huge simple craters (`D_sc` 21 km) |
| 161 | Desert (canyons), granite, 0.07 bar, g 0.38, 7.3 Gyr, solid core | A Mars: dead lid, a few huge extinct shields (up to 25 km), old valleys and dry seas, dust, craters, polar caps |
| 107 | Ice (frozen sea), Titan's air, g 0.77, solid core | A Titan: ice bedrock, linear dunes round the equator, methane seas at the poles, few craters, low hills |
| 41 | Rocky, thin air, a close giant's moon (`tidalHeat` 1), g 0.57 | An Io: heat-pipe, no craters, lava lakes and paterae, sulphur colours |
| 132 | Frond forest, locked to its sun, g 0.83, 7.3 Gyr | A locked world: rings round the point under the sun, the night side ice, the gate in its twilight |
| 15 | Heath (bog), locked round a brown dwarf, g 1.3 | As 132, colder; its twilight a wet moor |
| 99 | Mediterranean, tilt 64°, g 0.93, 6.9 Gyr | High tilt: the poles warmer than the equator over the year, wild seasons, a possible ice belt at the equator |
| 88 | Volcanic, hostile, 5 bar, g 2.6, 11.4 Gyr round a white dwarf | Heavy and old: low mountains (3.5 km at most), a volcanic province over an old lid; Venus-like look |

## 13. What the owner decided (2026-12-09)

1. **The planet is made, the gate is placed** on it as it is: "Worlds can change, don't bend anything, just let the generation do its work and place
   the gate without altering the terrain." Section 0 rewritten.
2. **The real spin**: yes, in the facts (done) and in the generation from the start (4.2, 4.3).
3. **Relief from space**: real, never drawn higher: "from space a planet should look accurate and respect its relief, no x times higher"
   (section 9).
4. **Biomes**: their work later; now their kinds and names, for variety to build on (section 6; section 11, step 4).
5. **The 2D scene**: put aside; the 3D world first (section 9).
6. **Accuracy**: "change whatever you need to make it accurate" (the tilt in the gate's warmth, done in section 10, and what comes).
7. **Earth**: only the SGC; no planet made for it.
8. **Craters**: yes, by each world's conditions: a moon more, an Earth-like world fewer (2.9).
9. **The map's size and the streaming's reach**: **open**, to be decided later (the owner); the options are kept here. What it is about:
   - **The global map** (level 2) is the whole planet at once: 6 faces of `n × n` cells. At `n` = 128, some 98,000 cells, each some 80 km on an
     Earth (40 on a Mars, 20 on a small moon: the cells scale with the planet). It decides what anything smaller than a few cells cannot have: at
     80 km, continents, seas, the great ranges and rivers; no island, lake or valley under some 150 km, which the region then makes up within each
     cell. At `n` = 256 (some 390,000 cells, 40 km), twice as fine, about four times the work and memory (some 6 MB at 16 bytes a cell).
   - **It must be one number for every player**: it decides where the coasts and rivers are, and two players together must stand on the same land.
     So it is not a quality setting: it is fixed by what the slowest machine the game supports builds in about a second in a worker, measured on the
     bench before it is set.
   - **The region** (level 3) is the land round the eye in cells of some 1 km (the 3D trial makes 40 m pieces today), over a reach of some
     100 to 300 km: on foot one sees some 5 km, from a 3 km summit some 200 km, from the free camera's height more. Its reach and detail can be
     quality settings, since they only add detail inside the map's cells, the same for everyone wherever they are drawn.
   - **The options**, to decide once step 5 runs on the bench:

     | Map | Cells | A cell on an Earth | Smallest feature it decides | Work and memory |
     |---|---|---|---|---|
     | `n` = 128 | some 98,000 | some 80 km | some 150 km | 1 (some 1.6 MB) |
     | `n` = 192 | some 221,000 | some 52 km | some 100 km | about 2.3 times |
     | `n` = 256 | some 393,000 | some 40 km | some 80 km | about 4 times (some 6 MB) |
     | `n` = 512 | some 1.6 million | some 20 km | some 40 km | about 16 times (some 25 MB): likely too slow to build in a second |

     | Region | Its cells | Reach round the eye | For |
     |---|---|---|---|
     | Low | some 2 km | some 100 km | weak machines; enough on foot |
     | Medium | some 1 km | some 200 km | the default proposed |
     | High | some 500 m | some 300 km | summits and the free camera |

     The map's row is one for everyone (above); the region's can be a quality level.
10. **Rivers in one pass**: "Do a one pass, but make it good" (3.10). Good means: the flood's ties broken the same everywhere, lakes filled to their
    outlets, the carving from real uplift and rock, hills from their rivers at the slope their rock holds, then each place's shape (meanders,
    braids, fans, deltas) drawn at the region by its hash, never simulated.
11. **The rare marks of history** (3.9): wanted, wherever a world's conditions make them.
12. **What grows, the same at every distance** (2026-12-14, section 9): "The new grass needs to have proper cards for distant display, and maintain
    consistency through its LODs ... each grass type needs that"; "each trees needs octohedral impostors that looks like them, and need to be
    chunked together the further away they are, as the grass does"; "Leaves and accent colors should be maintained throughout those LODs".
