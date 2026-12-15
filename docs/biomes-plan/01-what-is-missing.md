# 01. What is missing

Part of [the biomes plan](../BIOMES_PLAN.md). The lists found, compared with what Play in 3D draws, and counted on real worlds (2026-12-12, the
code of commit 58d54de).

## In short

Play in 3D paints its planets with ten covers (`cover.ts` COVERS): ice, bare rock, tundra, taiga, woods, meadows, steppe, savanna, jungle, desert.
Five things are missing, the widest first:

1. **Half of all worlds are painted as another Earth when, by their facts today, they are not** (49 in 100; 35 once the owner's decision B1 gives
   plants to those with oxygen and water). Nothing in the covers asks whether the world has life or water.
2. **Water near the player** (mended 2026-12-15, phase 4: [part 12](12-the-water-near.md)). No lake, river, salt or gravel was drawn within some 210 km of them
   (faded in from there to 400): no wet biome could be.
3. **Thirteen of the 2D game's twenty-two surface biomes** are on no planet: mediterranean, heath, swamp, beach, salt flat, volcanic, geothermal,
   crystal, and the five alien ones (fungal, frond, lantern, floaters, spires).
4. **The finer biomes the climate calls for** (the terrain rules' section 6): monsoon forest, cloud forest, temperate rainforest, alpine meadow, thorn
   scrub, sand sea, cold desert, polar desert, shrub steppe. With the mediterranean, heath, salt and wetlands, 23 % of the land of an Earth-like world.
5. **Their own plants, and the trees' year.** The same four trees (spruce, oak, beech, birch) stand on every cover: oaks on the savanna, birches in
   the jungle. And the trees had no seasons: the painted woods turned orange in autumn while the oaks standing in them stayed green, in leaf all winter,
   against the owner's rule (a biome shown in one season is shown in all of them). Their leaves turn with the paint since the same day (the land up
   close's part 12); still to come: bare branches, larches, and each place's own year.

## Half the worlds are not Earths

Counted over seeds 1 to 20,000 (`seededPlanet`, `planetBody`), then their land as Play in 3D paints it, on the maps of seeds 1 to 360:

| Kind of world | Worlds | Its land today |
|---|---|---|
| Living, Earth-like | 50.8 % | Right, but for the finer biomes |
| Alien life | 14.5 % | Earth's covers, in its plants' colour: no alien biome anywhere |
| Water, but no plants: crystal (9.3 %), volcanic (6.0), desert (4.1), rocky (2.6), salt flat (1.9), ice (1.4) | 25.5 % | 59 % of it savanna, meadow, woods, jungle, steppe, tundra or taiga, with grass and trees |
| No liquid water: rock under an air without water (4.7 %), a Mars (2.5), airless (1.4), hot and dry (0.5), a Titan (0.2) | 9.2 % | 70 % of it ice and snow: wherever the summer is under -1 °C, water or not |

**A fact settled since** (the owner's decision B1, part 06: plants wherever there is oxygen and water): a world's life is read from its gate's 2D
biome (`system.ts` `life`), so a breathable desert world has "no life", though two thirds (65 %) of the worlds without complex life have 10 % of
oxygen or more in their air, which only something living keeps there. 19 % of all worlds have the oxygen and the liquid water, but no plants:
crystal (5.2 %), desert (4.1), volcanic (4.1), rocky (2.6), salt flat (1.9) and ice (1.4) by their gate.

**Seen** (Play in 3D in a browser pane, flying 250 to 1,500 m up): world 161, the terrain rules' Mars, all snow under an orange sky; world 17, a
crystal world of microbes, a green meadow; world 68, a lava world, orange grassland; world 8, a fungal world, red-brown grassland.

## The water that goes when one comes near

(As it was until phase 4, 2026-12-15: [part 12](12-the-water-near.md).)

World 3000 has a salt lake of 2 million km² at 17.66° N, 61.37° E. From 600 km up it is blue, but for a round dry disc centred on the player, desert
with patches of grass; from 1.5 km up, over its middle, there is no water at all. The cause: lakes, rivers, salt, gravel and loess are painted by the
planet's own colours alone (`globeGlsl.ts` `groundAt`), and the near land (`glTrial.ts` `farLand`, `nearGround`) reads none of them; only the sea is
drawn near. The terrain plan's phase 9, "water at one's feet", not started, is this.

## The ten covers, and what should stand on them

| Cover | Share of the land, Earth-like worlds (all) | What stands there today | What should |
|---|---|---|---|
| Meadows | 18 % (12) | Grass, flowers, rocks | That |
| Savanna | 15 (14) | Grass; oaks and birches, a quarter as dense as woods | Acacias, baobabs, thorn bushes, termite mounds |
| Woods | 12 (10) | Oak, beech, birch, spruce | That, with a year of their own |
| Desert | 9 (10) | Sand everywhere, rocks | Mostly stone; sand in its seas; dry shrubs, cacti |
| Bare rock | 9 (7) | Rocks | Scree, lichen, cushion plants |
| Steppe | 9 (6) | Grass | That, shorter; shrubs where it is colder and drier |
| Ice | 8 (23) | Snow | That; blue ice where it is bare |
| Tundra | 7 (5) | Grass, flowers | Moss, dwarf shrubs, cotton grass, boulders |
| Taiga | 6 (6) | Spruce | Spruce, larch, pine; moss and lichen under them |
| Jungle | 6 (6) | Oak, beech, birch | Tall buttressed trees, palms, big-leaved plants |

Earth-like here: 12 to 18 °C, a tilt of 12 to 32°, 0.7 to 1.4 g, complex life: 30 of the 360 worlds. Their climates against Earth's (Köppen, rule
4.8): tropical 14 % (Earth 19), dry 25 (30), temperate 19 (13), continental 15 (25), polar 28 (13): within twice, as rule 5.2 asks, but for too much
polar land. Summer-dry (mediterranean) 0.7 %, a third of Earth's: its rule, made for months, misses it on four moments a year (part 03).

## The terrain rules' list, row by row (docs/terrain/6-7-looks-colours.md, section 6)

| Missing there | Where it is in this plan |
|---|---|
| Stony desert `reg`; cold desert and `steppe`; polar desert `drybare`; `monsoon` forest; temperate `rainforest`; mountain forest and alpine meadow `montane` | Part 03, phases 2 to 7 |
| Oasis and river valley; lakeshore, river, floodplain; tidal flats, salt marsh, estuary, delta | Part 04, phases 4 and 8 (deltas and estuaries already have their shapes) |
| Old lava plains `flows`; shield volcano `shield` | Part 04, phase 9 (the shields stand already: rule 2.12) |
| Cratered plain `craters`; highlands and seas of an airless world; `martian`; Venus-like `hell`; Titan's dunes and lakes; Io's `sulphur` | Part 04: their ground in phase 1, the rest in phases 9 and 11; craters wait on rule 2.9 |
| Ice sheet interior `sheet` | The ice cover as it is; its crevasses with the land up close's phase 7 |
| Badlands; tower karst `karst`; fjord coast; permafrost polygons; coral atoll; coastal fog desert; a locked world's night side and twilight | Named, for later: each needs a shape or a climate the land has not yet (part 04, "Later") |

## The other lists

- docs/terrain/5-biomes.md 5.1: each biome's climate and place. Not drawn from it: mediterranean, heath, swamp, beach, salt flat, geothermal,
  volcanic, crystal, the alien niches (5.3).
- docs/rebuild-plan/05, "New biomes" and "Variants": the 2D game's heath, salt flat, geothermal basin, floaters and spires: drawn there, not here.
- docs/backlog/03, "The terrain rules not yet carried out": the names (step 4), 5.3's niches, section 7's colours. This plan takes these three.
- docs/land-up-close-plan/06, phase 4, "Not done": the covers no class names (bog, shrubland, dune grass, salt marsh, mangrove, reeds), the coast's
  and the water's zones, green ribbons along rivers, the pairs held apart by fire. This plan takes these too (part 06 says what stays there).
- docs/GROUNDS.md: the ground of each biome under a boot (its table by biome and look is used in parts 03 and 04), and the grounds still without a
  sound: lava crust, sinter, shells, needles, peat, heather.

## Where the gate stands

By today's rule (`place.ts`, its first level alone) the 360 gates stand on: ice 81, plains 67, desert 39, savanna 38, forest 31, jungle 27, tundra 26,
taiga 24, rock 17, salt flat 10. None on a beach, in a swamp, on a heath, a volcano or a hot spring, though 75 are by water: the rule has no name for
them. This matters the day the game's own worlds are made this way (the terrain rules' step 7): more than one gate in five would stand on ice.

## How it was counted

Two scripts run on this day, not in the repository (phase 0 adds one): every seed's real map (`globeSteps`, 96 cells a face), each land cell weighed by
its area, each world the same weight. The covers by `coverWeights` at the cell's own climate; the missing biomes by part 03's rules, written as the code
would have them. A first-level cell is some 100 km wide: what is smaller (a floodplain, a beach, a mountain's height zones) is under-counted here, and
decided on the finer tiles in the game.
