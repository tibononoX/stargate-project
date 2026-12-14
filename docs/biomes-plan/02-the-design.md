# 02. The design: how a place gets its biome

Part of [the biomes plan](../BIOMES_PLAN.md). What changes in the generation and in the drawing for every missing biome at once; each biome's own
numbers, plants and seasons are in parts 03 and 04. The planet stays made first, its biomes a result of it (docs/TERRAIN_RULES.md section 0).

## Three questions, in this order

1. **What can this world have?** Its *kit*, worked out once a world from its facts: liquid water, oxygen, life, air, warmth, alien or not.
2. **What does the climate call for here?** Today's chain of thresholds (`cover.ts` `coverWeights`), with its missing rows.
3. **What does the place make of it?** The water table, salt, sand, fresh lava, the sea's edge: they win over the climate.

## One table, a row a biome

Today a cover is named in many places: its tones and seasons (`cover.ts` SOURCES), its trees' share (WOODED), their species (`land.ts`, `forest.ts`),
its textures (`glTrial.ts` GROUND_LAY), its grass, its sound and steps (`hearing.ts` DAMP, TALL), its name at the gate (`place.ts` `gameBiome`), its
colour on the viewer's map (`made.ts` BIOME_COLOURS). They become one table, `biomeKit.ts`, a row a biome:

| Field | What it says |
|---|---|
| name | The biome's, the same in the viewer, the explorer, the debug figures and the gate's |
| after | What it is painted after, one a season: today's ten read their tones, sound and steps from a 2D biome and look (`coverGround`), as now; a new one has its own, copied into Play in 3D where the 2D game has them (part 02, below) |
| tones | Its own where no 2D look has them: plants, canopy, soil, in summer, autumn, winter and spring |
| open, bare | The material of its ground where plants cover it, and where they don't |
| grass, trees | How much of it grows grass, how much of it is wooded |
| species, low, things | Which trees, how much of each and how high; its shrubs and small plants; what lies there: part 08, a row a biome |

A new biome is then one row, one line in the chain and its plants. A test: every row has every field, and everything above reads it from there.

**One rule everywhere.** The same thresholds live in three places today: `cover.ts` (on foot), `biomes.ts` `biomeAt` (the gate, the viewer's map) and
`globeGlsl.ts` `groundAt` with `system/surface.ts` (from space). Every new biome would be written three times. `biomeAt` becomes the chain itself with
its field at 0 (they differ on 1.3 % of the land today), and the planet from space takes the covers' own tones, which also ends the third set of
colours the one-ground plan left (its phase 1, "Not done").

## The chain, with its new rows

As checked on the Earth and on our worlds (part 07; it replaces this plan's first one). Read from the top, the first that holds. S, M, W: the summer's,
the year's and the winter's warmth so high (°C); H half the year's swing; R rain (m a year); w its rain over Köppen's dry edge; G the growing season's
warmth. **Trees' climate**: G ≥ 6.4 and S ≤ 45; *wet* from w 1.88, from 1.5 round a year of 10 °C. In bold, what is new. The last column: its share of the land on
Earth-like worlds, then on all worlds that can have plants (15 and 190 of 240 worlds, on the climate of 2026-12-12, its dry season in and its land as high as the Earth's).

| Row | Where | Share, % |
|---|---|---|
| Ice | S < -1 (its thawing edge from S -4) | 4.1, 12.0 |
| **Salt flat and shore** | Where its closed lakes' salt lies, w < 1 | 3.7, 4.1 |
| **Too hot for leaves** | W ≥ 40: **badlands**, gravel, bare rock, stone | 0, 2.0 |
| Bare rock | Any slope too steep for soil; mountains with S < 4 | 1.7, 2.4 |
| **Polar desert** | S < 3, or S < 8 with R < 0.1 | 2.6, 3.7 |
| **Sand sea** | w < 0.5, flat and low, where the wind drops its sand | 4.2, 4.0 |
| **Cold desert** (shrub steppe with it) | w < 0.5, M < 12; w < 0.65 from the rows after it | 6.3, 3.8 |
| Desert, now **stony** | w < 0.5 | 9.6, 11.3 |
| **Marsh, swamp, bog, mangrove** | Where the water table reaches the ground; which one by the warmth | 3.0, 2.6 |
| **Tussock moor** | No trees' climate, H < 6, w > 1 | 1.5, 2.2 |
| Jungle | Trees' climate, W ≥ 18, w > 1.1, its driest month 25 mm or more, or R ≥ 2 | 13.7, 10.1 |
| Taiga | Trees, wet, M < -1: larch where H ≥ 20.5 or W < -32.5, spruce elsewhere | 4.9, 3.4 |
| **Monsoon forest** | Trees, wet, W ≥ 18, the rest | 1.9, 0.7 |
| **Cloud forest** | Trees, wet, H < 5, M 9 to 21, R > 1.2, over 900 m, its driest month 40 mm or more | 0.8, 0.6 |
| **Heath and moor** | Trees, wet, H < 9, S < 16.5, M > 3, R > 0.9, open to the wind: half of such ground, in patches | 0.5, 0.7 |
| **Temperate rainforest** | Trees, wet: R > 1.5, S < 23, H < 11; or dry summers, M 3 to 13, R > 0.8 | 0.6, 1.1 |
| **Mediterranean** | 60 % of its rain or more in winter's half, W -3 to 18, S 17 to 45, w ≥ 0.75 | 0.8, 0.6 |
| **Evergreen forest** | Trees, wet, W ≥ 4 | 3.8, 3.3 |
| Woods | Trees, wet | 5.5, 5.1 |
| **Alpine meadow** | No trees' climate, S 10 or more at the sea's level, M > -8 | 1.4, 0.6 |
| Tundra | No trees' climate | 3.7, 1.7 |
| **Thorn scrub** | M ≥ 18, w < 0.75 | 2.7, 3.7 |
| Savanna | M ≥ 18, w < 1.1 or a dry season | 10.6, 7.9 |
| **Open woodland** | Trees' climate, w over 1.5 (M ≤ 4) to 1.2 (M ≥ 8): six tenths of such ground, in patches | 2.6, 2.2 |
| Steppe | w under that; short and cold where S < 12 | 8.2, 6.9 |
| Meadows | The rest, and the open woodland's glades | 1.9, 3.5 |

Every threshold keeps its tolerance and is moved by the choosing field, as now: borders crisp up close, as wide as the climate changes slowly. After
it come the place's own rows, too small to count on a map of 100 km cells: beach, gravel, lava, ash and sinter (part 04). **34 biomes in all.** The
dry season and the land's height, both mended that day (part 07), took the monsoon forest from 0.3 % of an Earth-like world to 1.9, its savannas from
6.4 to 10.6, its deserts from 10 to 20, its tundra and polar desert from 12 to 6.

## A world's kit

What the world can't have is taken out of the chain, and what it has instead takes the rows' place: tables alone, no work a pixel.

| World | What changes |
|---|---|
| Without liquid water | No ice, no snow, no plants, and no chain: its land by its past, province by province (part 04): old high ground, lava plains, dried seas, dust, frozen ground |
| Water, but no plants | Ice, salt, sand and stone as the chain has them; in place of its plant rows, rock where it is steep, gravel by its rivers, frost-broken stone in the cold, **badlands** the rest; films of microbes at the water's edge |
| Alien | Over so much of the world as its seed says (B2), each row's place in nature taken by its alien kin (part 04), in one family of pigments (`alienPigment`); Earth-like land between |
| Living, Earth-like | The chain as it is |

## What a place knows

Salt, sand, lava and water come from the planet's own making, not from noise:

- **Already in the tiles**, a water layer beside their land (`globeMap.ts` WET: the lake's or sea's surface, the river's share, salt or loess, gravel).
  Only the far view reads it. The maker of the land's pieces (`terrainGlsl.ts` `landAt`) can read it from the same texture: no new unit.
- **To add to the tiles**, a third layer (phase 8: how wet it is, and the sand its dry rivers brought; phase 9: its fresh volcanic ground), worked
  out by `tileOf` and `TILE_FS` alike from what they already have in hand: the stream's distance and floor, the lakes, the low coasts, the volcanoes
  that reach the tile. Until then, sand lies where a field of its own and flat, low land meet.
- **Carried to each vertex** in the four bytes a vertex already has for where it lies: a floor and a ridge exclude each other and share a signed byte, a
  hollow keeps one, wetness takes one, and the last says which of salt, sand or fire it has, and how much. No more memory.

## Seasons

Each row has four tones, between which its year goes. **By the place's own year, not by its half of the planet** (2026-12-12): the planet viewer's slider
does it (system/season.ts `LEAVES`), Play in 3D not yet: leaves turn as it cools, fall in its cold, come back as it warms, so the colours run from the poles
to the equator and back, and no line of them follows the equator; where the year hardly changes (41 % of living land), nothing turns. Where the year is the
rain's and not the warmth's (savanna, thorn scrub, monsoon forest, mediterranean), they follow the rain's. Evergreen biomes (jungle, cloud forest, rainforest, mangrove) say
so: the same all year. Snow comes by itself where it is cold. **The trees' year comes too** (phase 2): leaves in their season's colour (there since
2026-12-12, by the covers' canopies' tones: the land up close's part 12, canopy.ts `leavesNow`), bare branches in winter or in the dry season, larches
gold, by the same season as the paint under them.

## The ground

Eight materials are painted today, mud laid by nothing yet. A place keeps reading two. New ones (2.8 MB each on the card, two layers of 512 by 512):

| Material | For | Phase |
|---|---|---|
| moss | Tundra, taiga floor, heath, bog, rainforest, cloud forest, the alien forests' floors | 2 |
| crust | Salt flats (plates with raised rims), sinter round hot springs, dried mud | 4 |
| lava | Fresh and old flows: ropes, blocks, cracks | 9 |
| ice | Bare glacier ice, frozen lakes | 4 |
| shards | Crystal lands | 11 |

Ash is sand coloured black, a stony desert's pavement is scree laid flat: no material of their own. Which one a cover lays comes from its row.

**Colours of soils** by docs/terrain/6-7-looks-colours.md section 7, in the tones, so free a pixel: iron red where it is hot and wet, brown where it is
temperate, black under grass, pale and crusted where it is dry, grey under conifers; and no red at all where the air has no oxygen.

## Trees and plants

**Which stand where, how many and how high: part 08**, a row a biome; each one described in [FLORA](../FLORA.md). What grows makes a biome look as it
does for the most part (the owner, 2026-12-13). Trees stand at their real height, in three ages, no two of a size (B10).

Four species stand in memory at a time, as today (a species is three shapes and their far pictures: 42 MB; the four, 170 MB): those of the covers
round the player, grown in their worker and swapped as one travels, never piled up. Six meet where woods meet taiga: to settle in phase 2 (part 08,
"What it asks of the code"). Each species is first shown on the 3D models page for the owner's eye. They stand by one placement, the one-ground plan's
(its phase 3), never a second one.

## The gate, the tools; the 2D game apart

- **The gate's name**: the place's row's own (`name`), so a gate on a coast is on a beach, one by a volcano on volcanic ground; `gameBiome` gives on, as
  now, the nearest of the 2D game's biomes to what still reads one.
- **Sound and steps** follow the row's 2D biome by themselves (`coverGround`, `underFoot`); a biome with none brings its ground's sound with it
  (GROUNDS.md's missing ones: lava crust, sinter, needles, peat, heather), in Play in 3D's own lists.
- **The 2D game is a separate game** (the owner, 2026-12-13: "if we need anything from it we just duplicate it for the 3D version"; CLAUDE.md). This
  plan changes nothing of it, nor the lists of `packages/shared` it reads (its biomes, `VARIANTS`): a biome's name and looks are the table's, and
  whatever it takes from the 2D game (a look's colours, a sound, a plant's shape) is copied into Play in 3D's own code and changed there. Decision 4
  of the terrain rules had the new looks named in the shared lists: no longer.

## What it costs on the card

The land is most of every frame already (3.5 ms of 7.9 at the gate at 2560 by 1440; 8.7 of 13.3 from 1 km up: docs/FRAME_RATE_PLAN.md), and working its
colours out once a piece was put off by the owner (2026-12-12). So:

- a row is one or two thresholds, and the place's rows are skipped where the place has nothing: estimated at 0.15 ms for all of them at 1600 by 900;
- the tones are one upload a beat for every program, in a uniform block (186 colours against 60 today, and no texture unit, of which none is left);
- if the rows cost more than that, each piece is told which of them its climate can reach, a bit a row, and its pixels weigh only those: the cost then
  no longer grows with the number of biomes;
- as many trees, tufts and things as today, of other kinds.

**A ceiling of 32 rows a world**: the 34 biomes and the looks with a year of their own (larch, short steppe, thawing ice) are 37 rows; a world has some 22 of
them, 32 at most before the five its places make (counted, part 07). So each world numbers its own, and leaves to its neighbour any climate under 0.3 %
of its land: 27 at most, 32 with the five. One bit each in that mask; the grass, reworked the same day, has room for as many
(land.ts `COVER_ROOM`).

## Kept the same on both sides

`coverWeights` and its GLSL, `tileOf` and `TILE_FS` (the new layer), `shapeFrom`'s bytes and their reading: each pair compared, as the land's heights
are, at the shots' places. Its numbers come from one TypeScript object. Salts: the patches' 2091; new in `salts.ts`, the sand seas' 2094 and the
lava flows' dates' 2095.
