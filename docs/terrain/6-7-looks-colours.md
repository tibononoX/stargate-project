# Terrain rules: missing biomes and looks, colours (6, 7)

Part of the terrain rules: [the index](../TERRAIN_RULES.md) says which section is in which file; the [S…] are in [sources.md](sources.md).

## 6. Biomes and looks missing for a coherent world

A whole planet needs places the game has no biome or look for. Proposed, as **looks of an existing biome** where the biome's plants and air fit, as
**new biomes** where they don't. Any new seasonal look is shown in all its seasons (the owner's rule).

The owner's decision 4: the work on biomes themselves is for later; **now the map needs their kinds and names**, so that it can tell every place
what it is and the art can be built on them one by one. So: every name below joins the shared list of looks (`VARIANTS`, environment.ts) or of
biomes as a name and a rule of where it lies (section 5) (since 2026-12-13 in Play in 3D's own biome table instead, the 2D game being a separate
game: docs/biomes-plan/06, B14), each drawn for now as the nearest look the game has (a `reg` as the desert's own, a
`steppe` as the plains', a `craters` as the rocky `barren`), its own art later. Titans are looks of ice. The places that are not looks (an
oasis, a river, a lakeshore, polygons, the twilight ring) are features on the map, not names in the list. How each of them is made and drawn in
Play in 3D, and in what order: docs/BIOMES_PLAN.md (planned 2026-12-12, not started).

| Missing | Where it comes from | Proposed |
|---|---|---|
| Stony desert (pebble pavement, bare rock, dry riverbeds) | Most of every desert (3.4) | Desert look `reg` |
| Cold desert and steppe (Gobi, Patagonia) | Dry interiors and rain shadows of cold and temperate lands | Plains look `steppe` (its four seasons, snow in winter) |
| Badlands (bare eroded clay and soft rock) | Semi-dry lands on soft sediment | Desert look `badlands` |
| Coastal fog desert | Desert belt's western coasts | Desert look `fog` (or the beach's) |
| Oasis, river valley in a desert | Rivers crossing deserts, springs | A place on the desert (a green strip), not a look |
| Temperate rainforest | Cool coasts on the westerlies' windward side (4.4) | Forest look `rainforest` (its seasons) |
| Mountain forest and alpine meadow | Every range between the forests and the snow | Forest look `montane`; the alpine meadow a height zone the 3D walks into (terrain.ts zones already draw it far off) |
| Monsoon forest | Where the rain belt swings far | Jungle look `monsoon` (wet and dry seasons) |
| Tower karst | Limestone in hot wet land (3.5) | Jungle look `karst` |
| Ice sheet interior | The middle of ice sheets: flat white for hundreds of km | Ice look `sheet` |
| Polar desert, dry valleys | The driest cold lands, ice-free | Ice look `drybare` or tundra's |
| Permafrost polygons | Tundra on flat ground (3.3) | A tundra pattern, not a look |
| Fjord coast | Coasts that glaciers carved | Beach look `fjord` |
| Tidal flats, salt marsh, estuary, delta | Calm coasts, river mouths | Beach look `flats`; swamp look `saltmarsh` |
| Lakeshore, river, floodplain | Inland water | A place on any biome; lakes and rivers drawn on the map |
| Old lava plains (weathered flows, no fire) | Every lid world, flood basalts, old volcanic provinces | Volcanic look `flows` |
| Shield volcano | Hot spots, lid worlds | Volcanic look `shield` |
| Cratered plain (regolith, craters, rays) | Every airless world, old thin-air worlds | Rocky look `craters`: today airless worlds are drawn as barren hills or stone pillars |
| Highlands and seas of an airless world | Airless worlds once molten (2.5) | Within `craters`: pale old highlands, dark lava seas |
| Martian world (red dust, old channels, ice caps) | Hostile thin-air deserts, salt flats | Desert look `martian` (its craters, dust, yardangs) |
| Venus-like (folded highlands, lava plains, coronae) | Hostile thick-air volcanic worlds | Volcanic look `hell` (under its overcast) |
| Titan (hydrocarbon dunes, methane lakes, ice bedrock) | Hostile ice worlds | Ice looks `titan-dunes` and `titan-lakes` |
| Io (sulphur plains, lava lakes, plumes) | Rocky worlds with Io's heat (2.2) | Volcanic look `sulphur` |
| Locked world's night side (ice sheet in the dark) | Locked worlds (4.5) | Ice look `nightside` |
| Twilight ring's own lands | Locked worlds (4.5) | Not a biome: the ordinary biomes, lit forever low |
| Coral atoll and reef islands | Warm seas, sinking volcanoes | Beach look `atoll` |

An ice moon like Europa or Enceladus (cracked ice, geysers, chaos) is never a gate's world today (none is drawn); its rules are here for the star map's
moons (`moons.ts` `MoonSurface`) and for later.

## 7. Colours: rock, weathering, air

- **Fresh rock** keeps `ROCK_COLORS` (palette.ts); new: ice `#dfe9f2` (bluer in its depths), anorthosite `#bdbab3`, sulphur yellows to reds,
  organic sand (Titan) dark brown.
- **Weathering by climate** (the soils): hot and wet, iron red and ochre (laterite); temperate, brown; cold and wet under conifers, grey and leached
  pale under a dark top; grassland, black (thick humus); dry, pale, a salt or lime crust, rock darkened by desert varnish; frozen, grey-brown.
- **Oxygen**: rust needs it. A world without free oxygen has no red soils or red deserts: its weathered rock stays grey, green-grey, dark (the early
  Earth's). A thin carbon dioxide air with a trace of oxygen (a Mars) rusts its dust slowly red over billions of years. `gases.o2` decides, from
  some 2 % of the Earth's (red beds); a Mars's trace is its carbon dioxide's, split by its star's ultraviolet, so it rusts where its numbers give none.
  That green-grey is iron worn by water and air: an airless world has none of it, its ground a plain grey with a third of its rock's own hue.
- **Sand**: its rock's: quartz pale gold (most deserts), basalt black (volcanic beaches), gypsum white, coral pink-white, organic dark (Titan).
- **Space weathering**: an airless world darkens and reddens with age; its fresh craters and rays bright, its old ones the ground's.
- **Ice**: white fresh, blue where clear and deep, grey-brown where dusty; tinted by what the star's wind and dust do to it.
- **Plants**: as they are (`plantColor`, `alienPigment`); this only gives what lies under them.
- **The art**: the game's look as it is now (docs/LOOK_RULES.md): a province is one family of colours, never a photograph.
- **Source**: [S9], [S15].
