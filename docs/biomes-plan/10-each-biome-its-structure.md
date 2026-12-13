# 10. Each biome its own structure: where its trees stand, how its ground lies

Part of [the biomes plan](../BIOMES_PLAN.md). The owner, 2026-12-13: "Right now, the placement of those trees and the overall terrain looks rather
similar if not the same, only the tree displayed changes. How can we make each biome have an identity and look unique?"; then, to plan it as a phase
of its own before phase 7, "Yes, plan it" (B15). Phase 6b (part 05). The science is in [terrain 5.4](../terrain/5.4-transitions.md), where biomes
meet; this part is the same, a row a biome, inside each.

## What is the same everywhere today

- **One pattern of woods** for every cover (land.ts `woodIn`, turf.ts `woodsAt`, the same): wooded country by a noise of 150 and 420 m, groves of 38 m
  and glades of 15 m in it. A cover says only how much of it stands (`wooded`: taiga, woods and jungle 1, savanna 0.25, beach 0.1), each tree kept or
  not by chance: a savanna is a wood with three trees in four taken out. The country's noise ignores the land's shape, the first of what never looks
  real (5.4, "What never looks real").
- **One spacing, one range of sizes**: trees apart by half their two crowns (`APART`), 0.75 to 1.2 times their shape's size (`SIZES`), anywhere.
- **Kinds mixed tree by tree**, the firs alone by groves (part 08, "A stand, not a mix"); the three ages by chance (`AGED`), wherever a tree stands.
- **The land's shape is its geology's alone**: no cover changes the ground under it (a row's `rough` is the wind's, for its sound).
- **Measured** (2026-12-13, world 3000, 2 by 2 tiles, glades in), by how evenly the trees stand, Clark and Evans's R: the mean distance to the nearest
  tree over what chance gives, 1 by chance, over 1 evenly spaced, under 1 in clumps [S247]. Woods 0.96 (60 a hectare), jungle 0.99 (75), taiga 1.29
  (163), savanna 0.73 (9): the savanna's trees stand in clumps because they stand where a wood's groves would.

What a biome's trees are is done (phases 2 to 6). How they stand is what makes a taiga, a wood and a savanna known from a hill or from the air before
one sees a leaf.

## Three scales

As part 5.4's "How the map and the ground make it", a row a biome:

1. **Its country**, hundreds of metres to kilometres: where it is wooded at all. By the land's shape, not by noise: valleys, the shaded side and the
   water first; ridges, the sunny sides of dry lands and thin soil last [S107], [S109]. How much, as now, its cover's.
2. **Its make-up**, ten to a few hundred metres: a closed roof and the gaps of fallen trees, patches of one age after fire, groves on grass, trees
   standing apart, shrubs evenly spaced, a ribbon along the water.
3. **Each tree**: its kind (stands of one kind over 30 to 150 m: part 08), its age (young at the edges and in the gaps, old alone in the open), its
   height (tallest on the valleys' floors, lowest on ridges and near its limits: part 08, B10), how far from the next.

## Each biome's make-up

| Biome | Its country | Its make-up | Measured as |
|---|---|---|---|
| Woods | Closed in valleys and on shaded slopes; thinner on dry ridges and sunny sides | A closed roof; gaps of fallen trees, 3 a hectare, 120 to 300 m² on average, none over some 1,200, 3 to 10 % of it [S227], [S228]; young trees in them | R a little over 1 inside; gaps by count and size |
| Taiga | Closed, but for bogs in flat hollows (phase 8) and lichen woodland towards its cold edge [S112] | Patches of one age after fire, burnt every 70 to 140 years [S231], [S232]: their sizes heavy-tailed, edges sharp; a young one lighter, denser, lower, an old one darker, taller, gappy [S119]; unburnt islands inside, most under a hectare, most of their area in the few over 10 [S233] | Patches by size: many small, a few over a kilometre |
| Open woodland | Groves on the shaded sides and in hollows | Groves of 5 to 50 trees of one age on grass (flora/05) | R under 1 |
| Savanna | A gallery forest along each river, its edge abrupt [S110]; forest in fire's shadows where the rain allows it [S113] | Trees apart, their cover under some 50 % [S111], most where it rains most [S113]; small clumps of 1 to 5 m, a tree and its shrubs [S236]; termite mounds evenly spaced 20 to 120 m apart [S237], [F36]: thickets on them on some worlds [S238], bare on others [S237] (B12) | R under 1 at 5 m, over 1 between clumps; mounds evenly spaced |
| Thorn scrub, stony desert | Trees only in dry riverbeds, a ribbon a few metres wide [S110] | Shrubs evenly apart, each with its bare ring [F39]; spots 5 to 20 m across as it dries [S114]; cacti in stands of 44 to 156 a hectare [F38] | Shrubs' R over 1 |
| Jungle | Closed but for gaps and rivers | One roof at some 35 m, emergents over it to 45 to 55 m [S234], the tallest few a km² [S235]; gaps of fallen trees 36 m² in the middle, to some 500, their sizes a power law [S230], a few % a year [S229]; palms and tree ferns in the gaps and by streams (part 08) | Gaps by size; giants a hectare |
| Monsoon forest | As the jungle's, drier ridges open | Bamboo in clumps over half of it (part 08) | Clumps a hectare |
| Cloud forest | Ridges and windward slopes in the cloud's belt | Low and dense, lowest on the crests (part 08) | Height by the ridge |
| Beach | Behind the sand | Palms in groves of 5 to 30, leaning to the sea (part 08) | Groves by size |
| Steppe | Groves only in hollows and on shaded slopes, the forest-steppe [S109] | None elsewhere | Trees by the slope's side |
| Tundra | Willow thickets along its warmest streams (part 08) | None | |
| Tussock moor | | Giant rosettes in stands over a tenth of it (part 08) | Stands by size |
| A tree line, any | Tree islands and bent trees over its last 100 to 300 m of height [S115] | Clustered, never regular (5.4, rule 4) | R under 1 |

The biomes of phases 7 and 8 take one of these make-ups each, named in their rows when they are built: the rainforest and the evergreen forest the
jungle's, the mediterranean's groves, a marsh's zones out of the water (5.4).

## How its ground lies

The land's heights are free to change while the game is made (CLAUDE.md). What a biome adds is small, laid on the land its geology made:

| Biome | Its shapes |
|---|---|
| Woods, taiga, rainforest | Pits and mounds where trees fell: 7 to 12 % of an old wood's floor, 15 to 25 % after a windthrow [S242]; a mound 0.6 m high and 2 m wide in the middle, to 3 m high; its pit 0.25 m deep [S243]; they outlast their log by centuries [S242] |
| Tundra, frozen ground | Polygons 10 to 30 m across, their cracks a low trough (3.3); earth hummocks 0.5 to 2 m across, 20 cm high and more, steep-sided [S241] |
| Tussock moor, blanket bog | Peat hags and gullies, a net of them on gentle slopes, side by side on steeper ones, in peat 1.5 to 2 m deep [S244] |
| Savanna | Its termite mounds (things: there already); low wide mounds 10 to 20 m across under half a metre [S237]; on some worlds earth mounds 0.3 to 20 m across and up to 2 m high, 26 to 61 a hectare [S240] |
| Wet and dry lands | Hills rounded by creeping soil where it is wet, their tops a radius of some 12 to 50 m [S245]; where it is dry, straight slopes over pediments of 0.5 to 7°, the break between them sharp [S246] (land.ts's own hills, by the climate) |

The land's finest pieces have a vertex every 2.4 m (half that at a face's corners): shapes over some 5 m go in its heights, the maker and land.ts the
same, so one walks on what is drawn; the smaller, the hummocks, in the ground's relief pixel by pixel and as a low thing to step on, as the termite
mounds are.

## Left out

- **Tiger bush**, bands along the contours (5.4, [S114]): the owner's no-go on wavy contour-line patterns. Its spots and gaps alone.
- **The air of each biome**: mist in cloud forests, haze over jungles, dust over savannas: for the sky's plans.
- **Dunes, badlands' gullies, karst**: the land's shapes of the land up close's phases 7 and 8.

## What it asks of the code

1. **The country and the burns are seen from afar**: one pattern from space to the gate (the owner, 2026-12-10). They change turf.ts `woodsAt` and
   land.ts `woodIn` together, and the far land's woods: turf.ts is the grass work's, one session at a time on it, or the owner's word.
2. **The make-up and each tree** are the trees' own: treePlaces.ts and treePlacesGlsl.ts, the same on both sides (glWoods.ts compareTrees); the far
   land shows each make-up's mean, measured again (land.ts WOODS_COVER).
3. **A row's fields** (biomeKit.ts): its make-up (gaps, patches, groves, how evenly apart, clumps, its ribbon) and its ground's shapes.
4. **Salts**: SALTS.patches for the ages' patches and tree islands, SALTS.dryland for the dry lands' spots (salts.ts: 2091, 2092, given for them).
   Part 5.4 named 2057 and 2058, which volcanoes.ts took since: put right there the same day.
5. **Cost**: the trees are placed once a tile, no frame time; a tile some percent longer to make, measured. The ground's shapes in the land's maker:
   measured as the own hills were.
6. **The things' 32 kinds were full** (things.ts): widened to 64 for the hummocks and windthrow mounds (thingPlaces.ts KIND_BITS, 2026-12-13).

## What is done (2026-12-13)

Its first slice, each cover's make-up (biomeKit.ts `stand`, cover.ts standOf, standHere, land.ts woodBy, turf.ts woodsBy):
woods, taiga and jungle under one roof with the gaps of fallen trees, 5.9, 3.1 and 4.6 % of the land (the woods' 2.8 a hectare, 230 m² on average,
within [S227] and [S228]; the jungle's smaller), more open on ridges and sunny slopes and closed on valleys' floors, the taiga's sunny sides the other
way; a savanna's trees standing apart, on no wood's groves. The far land, the planet from space, the ground underfoot, the grass and what lies there
stand the same; the card and the processor tree for tree. Their old meadows gone, a wood's blocks hold a third more trees. Its second slice
(treePlaces.ts ONE_KIND, AGES, HEIGHTS, BURNS; canopy.ts firsBy): stands of one kind, three trees in four their stand's (a jungle's each its own: a
lowland rainforest is mixed), painted so from afar; young trees at gaps' and woods' edges, old ones where the trees stand apart; taller on valleys'
floors, lower on ridges; a taiga's patches of one age by its last fire, a quarter young, small and thick with birches, over a third old and taller
(S231 to S233). Its third slice's first half (treePlaces.ts MOUNDS, clumpOf; forms.ts THICKETS): a savanna's termite mounds evenly spaced, one a
square of some 55 m, 3 a hectare; on half the worlds trees and thorns crowd them in thickets (S238), on the others their tops bare of trees (S237);
its trees and thorns on the same small clumps (S236). Its last, the ground's own shapes: frozen ground (relief.ts FROST) cracked into polygons 18 m
across, their troughs 0.5 m deep and 3 m wide, where the year's mean at the map's height is under -3 °C, whole under -6 (S248), none on lasting ice.
Hills by climate (relief.ts FORMED): where it is wet and thaws, crests rounded over 15 m either side, a top's radius some 15 to 50 m (S245); where
it is dry, the relief under what it rises about falling a fifth as steeply, pediments of some 1 to 4° below a sharp break (S246); the land maker, the
processor, the gate's ground, where gates stand and the near ground's shading the same; the far land and the system viewer as they were. A wet, cool
land's peat cut into hags (relief.ts PEAT): gullies 1.6 m deep and 4 m wide round bent blocks some 32 m across, on gentle ground (S244). Earth
hummocks, a third of a tundra's and a tussock moor's tufts' places, some 80 a hectare; windthrow mounds under an old wood's full trees (woods, taiga,
jungle), up to 60 a hectare (things.ts hummock, tipMound; the flora's earthHummock, tipMound). Things now come in 64 kinds, their size in 7 bits
(thingPlaces.ts KIND_BITS, SIZE_STEPS). Left: a mound's pit beside it (under the land's 2.4 m spacing); hummocks in the ground's pixel relief
(groundPaint.ts, the grass work's).

## Checked by

- The same shots before and after, from 2, 45 and 300 m, of woods, taiga, savanna, desert, jungle and tundra, on world 3000 and two others.
- Clark and Evans's R, gaps and patches by size in each, against the table; the covers' shares of trees as before; the card and the processor the
  same (compareTrees).
- From the air: woods in the valleys and on the shaded sides, never in blobs that ignore the land; a savanna's rivers drawn in green.
