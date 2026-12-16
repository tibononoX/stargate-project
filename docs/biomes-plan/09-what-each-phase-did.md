# 09. What each phase did

Part of [the biomes plan](../BIOMES_PLAN.md): each phase's account once it is done, what it built, what was checked and what it left, moved
here from [part 05](05-the-phases.md) as they came in (its own text keeps what each was to do).

## Phase 0: how much of each, and each one reachable

**Done** 2026-12-13 (web `camera/coverMap.ts`, `BiomesHere.tsx`, `scripts/biomeShares.ts`; test/biomeShares.test.ts). Each world's land by Play in
3D's covers, the same rule as the near land's at its map's first level; the kind of world by its air, water and life (part 01's). On 120 worlds' maps
(seeds 1 to 120), its living worlds' land, % (the Earth's beside it, rule 5.2):

| ice | bare rock | tundra | taiga | woods | meadows | steppe | savanna | jungle | desert |
|---|---|---|---|---|---|---|---|---|---|
| 12.5 (10) | 4.3 (-) | 4.1 (8) | 4.1 (9) | 13.1 (8) | 11.7 | 5.9 (7 the two) | 14.2 (14) | 11.8 (14) | 18.3 (19) |

Part 01's are found again where nothing changed them; the climate's work since (land as low as the Earth's, the dry season) moved them: deserts 9 % then,
18 now, bare rock 9 then, 4 now. Within half to twice the Earth's but meadows and steppe together (2.5 times: their finer biomes are later phases') and
taiga and tundra (half). In the planet viewer's biomes step, each cover's share and the Earth's, each a link to its nearest place in Play in 3D; in Play
in 3D's Debug tab, "On the planet", each a button that takes one there, flying or on foot, one it lacks greyed. A link chooses a cell with no other
cover round it, on a plain where it can: at a border or in mountains the land near one is painted as its neighbour as often (a taiga link landed on
snow, a desert one on grass, before it).

## Phase 1: the bare worlds, and plants where air and water allow

**Done 2026-12-13** (the owner: "continue onto phase 1 if all goes right", then "go on with phase 1"; web/src/tuner/camera, commits on
`claude/biomes-0046f7`): each world's kit (`kit.ts`: liquid water, plants by its air and its water, B1, its rust, its caps, its old high ground and seas),
carried by its map and handed to every shader (worldGlsl.ts `kit_`, `rust_`, `oldSea_`); the table (`biomeKit.ts`, fifteen rows: today's ten, then
badlands and frost-broken stone where water grows nothing, a dry world's old high ground, lava plains and old sea floors), read by everything that
names a cover; one rule on foot, at the gate, on the viewer's map and from space (biomes.ts biomeAt and the far planet, globeGlsl.ts groundAt and
system/surface.ts, read the covers' chain and their tones; from afar their borders the band the field's ragged ones average to); colours of the
bare grounds by their own rock and rust (cover.ts `bareTone`: no red without oxygen, a Mars's dust red); no ice nor snow without water but a Mars's
caps and frost; no leaves heard where none grow. Checked: on an Earth-like world the same picture on foot and 1 km up (its kit mixes by 0), from
afar a little changed (the deserts even, woods where the land near one has them); 161, 13, 33, 107, 17, 21 near, 1 km up and from space or 300 km,
the same colours at each, and the viewer's maps and globes; over 360 worlds none of what a kit forbids (web/scripts/biomeShares.ts). Not checked:
126 (airless) from Play in 3D, black at every hour on foot and white from space, before as after (a fault of its light, in the backlog). Left to
other phases: young lava (9), sand seas on dry worlds (3), the badlands' gullies and frozen ground's polygons (the land up close's 7 and 8).

## Phase 2: woods, meadows and mountains

**Done 2026-12-13** (the owner: "continue your work up to phase 3", then "up to phase 9"; web/src/tuner/camera: forest.ts, treePlaces.ts and its
card's twin, treeYear.ts, plants.ts, plantsGlsl.ts, forms.ts). The forest's pool is nine of the flora's kinds in three ages (3 young, 5 grown, 2 old to
ten): spruce, oak, beech, birch, larch, pine, dwarf pine, a standing dead tree, a small blossoming tree, at their real height. Their year as the
flora's: leaves turning, then fallen in winter, the larch gold then bare, the woods' painted canopy with them. Conifers take over as it gets colder,
larches where winters are coldest, pines on dry ground, dwarf pines where the woods give out in the cold; a birch in ten among the taiga's conifers;
no beech under a year's 4 °C nor oak under 5; four dead trees in a hundred; blossoming trees where a wood thins. Under them the flora's bush, fern,
flowers in clumps (cup, globe, umbel, and spikes drifting with the globes, one colour), mushrooms, fallen trunk and stump, at today's sizes; new, the
berry shrub, the pale lichen, the cushion plant. The taiga's floor is berry shrubs and no grass; lichen on open cold ground; cushions on the gravel
under the bare rock. Each world has only some of these forms (B12), its own autumn, bark and flowers, its trees one over the cube root of g as high.
Checked: world 3000's woods and taiga on foot, 20 to 30 m and 1 km up in four seasons (autumn orange, winter bare with dark spruces, spring and
summer green; from 1 km the trees and the paint one colour); the card's things the processor's (none apart); a frame at the gate 3.22 ms for 3.11 before (1600 by 900, D3D11, 0.03 asked: the low plants'
faces); 27 trees' pictures some 265 MB (80 px a frame). Not checked: a walk up a mountain; no tree seen swapping, walked. Left: the taiga's moss (its
floor the soil's olive), the meadows' grass through its year (the grass is the other session's), an alpine meadow of its own, each world's pool
holding only its own trees' pictures, the wind (proposed).

## Phase 3: savanna, thorn scrub and deserts

**Done 2026-12-13** (web/src/tuner/camera: treePlaces.ts and its card's twin, thingPlaces.ts, cover.ts, biomeKit.ts, forms.ts). A savanna's trees
the flora's: 9 umbrella thorns to a crooked bush tree in its dry half, 7 bush trees to 3 thorns in its wet half, a baobab among the dry half's on
two worlds in five; as many and as tall as its rain grows them (thorn scrub its driest: small, sparse thorns), none on the patches its fires keep
open (look.ts `fire`, salt 2091). Under them thorn bushes, termite mounds and tussocks. A desert has column cacti on one world in two, tussocks
(hummock grass) on the others, never both, and grey shrubs, the more the wetter. Most of a desert is stone and gravel, painted from its world's
rock with its varnish; its driest, a new cover, sand seas (cover.ts ERG). A tree's word holds 64 trees now (its size in 1 % steps); the pool's
39 trees' pictures 64 px a frame, some 245 MB. Checked: over 80 worlds' maps, on those with the Earth's plants, sand seas 3.9 % of the land
beside 14.3 % stony desert (the Earth's 4 and 15); world 3000's savanna on foot and from 6 to 30 m through its year (green in its rains, gold in
its dry season, its thorn bushes flowering at the first rain), its deserts on foot and 1 km up. Not checked: tree cover against rain measured
(it falls by the woods' own rule, cover.ts grownIn). Not as planned: the sand seas chosen by the driest climate, not by a noise of salt 2094 (a
noise left them streaks). Left: grass to the thigh (B11: the grass is the other session's), small thorns in dry riverbeds (the rivers: phase 4),
sand seas on worlds without water, a stony desert's own ground texture (its ground's ripples are the sand's: groundPaint.ts, the other session's).

## Phase 4: water and salt that stay

**Done 2026-12-15**, after phases 5 to 7 (web/src/tuner/camera; how it works: [part 12](12-the-water-near.md)). The land near the player is made from the map's
lakes, rivers, salt and gravel, where it read only the sea: one rule for the card and the processor (nearWater.ts). Lakes level, with banks and a bed one wades
into; rivers from 3 m wide, from their sources down, meandering, braided over gravel or parted round islands; salt flats with their crust, their wet season's
film and their ring of glasswort (a new thing to plant); ice in the cold; steps in water, on ice, salt and gravel. Hollows lower than the sea are land
now, or their own lake, where the sea's level was drawn flat over them (part 07's line). The gate keeps clear of rivers' valleys and lakes: some worlds' gates
moved (world 3000's from some 11.9° S, 99° W to 10.25° S, 72.95° W), and the stored lands were made again.
Put right on the way: valleys dug where no river runs, as one river's distance was blended into another's; headwalls at streams' sources (the steepest slope
in one place 2.7, now 0.4); rivers broken in beads from high up; a lake district's lakes on the card where its kind of land has none.
Checked: world 3000's great salt lake from 1,500 km to its shore, no disc round the player; the card's heights the processor's on foot to the millimetre, by a
stream, a lake's shore, a salt flat and in a hollow; the tiles of five worlds made both ways, under 0.1 % of their cells apart for most, up to 1.5 % by the
rivers of world 44 (a river just within reach or not, its heights the same but for 0.3 %); the ice, the wet salt and the glasswort each seen at one place; all the web's
tests. Not checked: **the card's time, before and after** (put off, on the owner's word); a world of small lakes on foot (compared in numbers alone); the
jumper landing on a lake; the sound of the steps heard. A piece of the land's slopes keeps one more number a point on worlds with water (some 37 MB).
Left: a river's and a lake's own sound; what grows on banks by height, reeds and willows (phase 8); the great lakes' waves.

## Phase 5: jungles and warm shores

**Done 2026-12-13**, before phase 4 (web/src/tuner/camera: treePlaces.ts and its card's twin, thingPlaces.ts, cover.ts, biomeKit.ts, forest.ts).
A jungle's trees the flora's: 6 trees of the roof to 3 palms and a tree fern, a giant over them one in 60 (`JUNGLE_BY`); where it has a dry season,
7 to a palm and 2 clumps of bamboo (monsoon forest). Its floor open and brown (no grass), big paddle and heart leaves in its gaps alone. Cloud
forest: in woods of the hot belt over 900 m, its year's swing under 5 °C, 9 to 21 °C (part 02's row), 8 mossy trees to 2 tree ferns (`CLOUD_BY`).
The hot belt's trees keep the jungle's year wherever they stand (`TROPICAL`). A new cover, the beach (cover.ts `BEACH`): the first metre over
the sea of a world with water, sand of its own rock (`shore`), palms where its year is over 17 to 20 °C, pines behind colder ones, a tree to ten
of the woods', dune grass and driftwood; on a world where nothing grows its sand alone. On no map, narrower than a cell (coverMap.ts
`NOT_ON_MAPS`). Each world's forest grows, and pictures, only the trees of its covers (B12, `KIND_COVERS`, `poolOn`): world 3000, which has them
all, 57 trees' pictures, some 360 MB. Mended with it: the card's things took the room of the big ones by their place in the big ones' list, not by
their kind's, so a savanna's thorns and mounds took none (4 % more than the processor's); now the same. Checked: the card's trees and things the
processor's in jungle, savanna and on a beach (a few of 15,000 at a beach's edge); world 3000's jungle on foot and 45 m up, a warm beach on
foot and 40 m up, a cold shore's thin beach; the frame at the gate 3.15 ms. Not checked: a mountain of the hot belt from beach to cloud forest
(none walked: world 3000 has 85 map cells of cloud forest), the monsoon's year, lianas (not built: what hangs on trees waits). Left: beaches as
wide as their shore is flat (500 m on a 0.4 % shore: the plan's 50 to 200 m wants each spot's distance to its sea), palms in groves, the
pictures' memory on a world of every cover.

## Phase 6: the cold and dry lands

**Done 2026-12-13**, after merging rebuild in (the rocks redone, the flora's models). Three new covers (web/src/tuner/camera cover.ts and its card's
twin, biomeKit.ts): polar desert, the low land under summers of 3 °C (under 1,100 m, `POLAR`; bare rock stays the mountains'), stones with lichen on
them and a moss cushion now and then; cold desert, a desert whose year is under 12 °C (`COLD_DESERT`), its grey shrubs close, tufts apart; tussock
moor, too cold for trees but with hardly a season and wet (part 02's H < 6, `MOOR`), tussocks over peat, giant rosettes on the hot belt's high
moors alone (`ROSETTES`, a new tree). The tundra's tufts its cotton grass and its sedges' tussocks, its boulders more; half the steppe's its feather
grass; lichen and cushions on bare rock too (`ON_STONE`). No plant, wood nor mushroom on a world where nothing grows, whatever its cover (a desert's
grey shrubs were left there since phase 3). The things are 32 kinds now, all five bits hold. Checked: over 80 worlds' maps, on the 52 with the
Earth's plants, polar desert 3.7 %, cold desert 3.8, tussock moor 1.9, tundra 2.4 (with polar desert and moor 8.0: the Earth's tundra 8); world
3000's polar desert, cold desert, a tussock moor, tundra and steppe on foot. Not checked: tundra against alpine meadow (no alpine meadow yet), the
steppe's year, a giant rosette seen (none found on world 3000's moors, which are not in the hot belt). Not as planned: polar desert by height, not
by "summers under 8 °C with under 150 mm" (the dry tundra stays tundra); no shrub steppe apart from cold desert; no blue ice (its ground is the
grass work's). Left: the cold covers' grounds (polar desert pale, not the dark scree part 03 says; the tundra's russet: groundPaint.ts, the other
session's).

## Phase 7: the mild coasts

**Done 2026-12-13**, in four slices (web/src/tuner/camera: cover.ts and its card's twin, biomeKit.ts, treePlaces.ts and its twin, thingPlaces.ts, things.ts),
each a cover on foot, on the maps and from space, its trees the flora's, both sides compared on world 3000, seen once:

- **Evergreen forest** (`a773e1c`): woods whose winters stay over 4 °C (EVERGREEN_WOODS). Laurels on the wet side over ferns, gums on the dry side,
  half as many, over bracken (new) and tussocks, tree ferns in wet gullies. Green all year, crowns darker (a row's `tint`); a grove of leaves of its
  own, a tree's grove in three bits now (GROVE_BITS). Mended with it: the card's logs the old size since rebuild's fallen trunks (8 % off).
- **Mediterranean** (`40f2376`): 60 % of the rain in winter (the chain told the rain's season, `term`), mild winters, summers over 17 °C, w ≥ 0.75
  (MEDITERRANEAN), woods and open land alike. Stone pines by the sea, olives, holm oaks (the laurel) in valleys, cypresses; its trees thin towards
  its own dry edge (MED_THIN). Maquis, cistus, lavender and thyme (heather, new), tussocks. Straw all summer (`straw`), not from afar.
- **Heath and moor** (`05cd7b1`): mild, wet, windy woods' ground, half of it by the choosing field (HEATH; all of it on the maps). Purple at summer's
  end, brown in winter (`year`, not from afar). A few young hawthorns, birches and junipers (the cypress, a conifer now) at 0.6 of their size in its
  gullies; heather, gorse (new), bracken.
- **Temperate rainforest** (`f77c38a`): over 1.5 m, summers under 23 °C, a year swinging under 11 °C, or dry summers in a mild year over 0.8 m, before the
  mediterranean (RAINFOREST). Giant firs over young hemlocks (the spruce), a mossy maple now and then; ferns in most of its tufts' place, mossy
  stones. A cloud forest's climate stays woods ahead of heath, rainforest and evergreen forest, as part 02's chain has it: the evergreen forest had
  taken it in slice 1.

Shares on the maps of 64 worlds with plants (part 02's for such worlds): woods 5.9 (5.1), evergreen forest 4.1 (3.3), mediterranean 0.5 (0.6), heath
and moor 1.6 (0.7, half of it near one), temperate rainforest 0.9 (1.1). Not done: the mediterranean's and the heath's years from afar (the planet
viewer keeps four changing covers in a texture's four numbers); the rainforest's nurse logs and hanging moss (no models). The far trees' pictures,
measured (6.29 MB a tree: two arrays of 768 px with their mips): world 3000 grows 75 of the pool's 81 trees, 472 MB (360 before); of 64 worlds with
plants the median 66 (415), the most 78 (491), the least 18. Cut for the far ones alone (the owner: "cut them but only the very far ones"; forest.ts
FAR_PX, NEAR_LAYERS): every tree's pictures at half their size for its dots and the far shadows, full ones only for the 32 trees standing nearest within
an impostor's reach, baked one a beat as they come near, a dot in an impostor's place until then: 319 MB on world 3000, 324 at most.

## Phase 8: wet ground

**Done 2026-12-16** (the owner: "do phases 8 & 9"; `wetGround.ts`, `claude/wet-ground`; test/wetGround.test.ts; how it works: [part 13](13-wet-ground.md)).
Built: six covers (marsh, swamp forest, bog, mangrove, salt marsh, green ribbon: 29 now, 32 have room), each place's wetness told from what it already keeps
of its water; willows, poplars, swamp cypresses and mangroves standing; lilies, reeds, cattails, papyrus, flag iris and breathing roots in their order out
of the water; black mud, a bog's brown pools, dark water with the sky on it; two grasses of its own (a wet meadow's, a salt marsh's); its steps in mud, its
frogs the 2D game's swamp's; the ribbons from space too.

Checked in the game on world 3000, at a place of each:
- **The card's plants and the processor's the same**: of some 100,000 trees and 120,000 low plants, a few in ten thousand on a chance's edge, their feet
  to the millimetre. Two faults found so: the card stood them on their water's top, and mangroves grew out over the deep sea; the depth was read at a
  corner of the ground's triangle, not where the plant stands.
- **Its share**: 1 to 2.5 % of the land within 14 km of where each was looked for (wetlands a few % of the land, the Earth 8). Not counted over the planet.
- **Its cost**, 2560 by 1440: the land's the same (7.3 ms by a marsh, as before). A reed bed cost 4 ms where its ground's plants cost 0.6, until its reeds
  had the fewer faces of the other small plants and their pictures sooner: 2 ms, the beat 8.5 ms as before the change. Its trees' pictures: 24 MB more.
- 870 related tests.

Mended on the way: **a salt flat's crust** went by the way up at the gate, not there, so that far from the gate flat ground counted as steep (phase 4's).

Left: hanging moss on its trees (the swamp cypress alone has a little, in winter), a swamp cypress's swollen foot and knees, duckweed, the tide itself, the
creeks of a salt marsh, sundews and pitcher plants, tamarisks behind the poplars; a fen's sounds of its own. A raised bog is told where the land knows its
floor, not from space.

## Phase 9: fire

**Done 2026-12-16** (the owner: "do phases 8 & 9"; `claude/wet-ground`; test/fire.test.ts; how it works: [part 14](14-fire.md)). Built: each live volcano's flows
of lava, real ground some 2 to 13 m thick with their own dates; ash round its vent and downwind; two covers, bare lava (its ash with it) and lava its first plants are on, then the
country's own again: under 150 years where it is hot and wet, thousands where it is cold or dry, never where nothing grows; molten rock in cracked crust, its lake in an erupting
crater, lighting the ground, the trees, the player and the smoke by it, the eye closing for it; hot springs: white sinter, blue pools in rings of microbes (of minerals on a lifeless
world), dead trees at their rim, free of snow; steam over each pool, geysers every 4 to 12 minutes, the same for every player, smoke from an erupting crater seen from 60 km; their
sounds, the 2D game's lava lake's and springs', from their side; ash and crust underfoot. No gate stands on any of it.

Checked in the game on world 3000 (2,083 live volcanoes, 1,604 active, some 6 % of those erupting):
- **The card's plants and the processor's the same** at four places (an old flow, ash, springs, a molten flow): two or three of some 31,000 trees on a
  chance's edge, what lies there none or one, heights within 5 mm.
- **Seen** by day and at night, in summer and in late winter, from 3 m to 80 km up: old flows green in the wet tropics, black in the desert.
- **Its cost**, 2560 by 1440: nothing where no volcano's work lies; by a flow or a crater within the 120 a second it had; over a whole field of springs some 2 ms of the land's,
  at 60 to 120 a second. First some 8 ms more: each pixel drew its volcanoes' flows anew, then asked ten of them each time; now worked out once on the processor, and only asked of the
  pieces of land they lie on.
- **The related tests**, 895; nine files of those that read the sources.

Mended on the way: 33 covers, one more than have room, read ash as ice: ash is bare lava's cover, told apart by its paint and its trees.

Left: sinter **terraces** as steps (its pools keep to level ground, so some third of the fields on steep land have none), mud pots, no hurt from lava or boiling water and no wading in a pool,
lava that flows as one watches, ash falling in the air, lone plants in each crack (they stand as on thin soil), flowers on the ash, the aurora of sparks of an eruption. An Io's and an
episodic world's lava plains are phase 11's. From over some 100 km only the ten nearest volcanoes' work is painted; the planet's own picture from space has none.
Not heard by ear: its sounds were checked by their tests and types alone.

**Mended 2026-12-16** (the owner, flying over world 3000 at 10.319 S, 73.029 W: "the rivers needs improvements, the trees surrounding them aren't the biome's one, and the
trees spawn ON the river itself too"; test/riverBends.test.ts, wetGround.test.ts): phase 8 took a river's bank for a lake's shore, so a belt of swamp cypresses stood along it and
1.5 m deep in it. Now its biome's own trees, none in its water ([part 13](13-wet-ground.md)). Under them it was a straight canal with square pools: every river winds now, and
a braided one parts round long bars of gravel and joins again, as the owner then drew it (its first threads ran aside into the woods: [part 12](12-the-water-near.md)). Seen by eight rivers, 9 to 290 m wide. The card's land and the processor's: 0.6 mm apart at most at the
finest; their trees the same but for 3 in 1,000, as before. Not timed.

(A brook that faded for a stretch where the land's finer pieces end, there before: gone the same day, [DETAIL_PLAN](../DETAIL_PLAN.md) phase 2. A jagged wall across a frozen river at -2.797, -42.757, a tear in the land: gone the same day, [DETAIL_PLAN](../DETAIL_PLAN.md) phase 1.)

Fire's cost from the air, measured 2026-12-16 (world 3000, 2560 by 1440, fire on and off in place): from 700 m to 3 km up, under 1 ms a frame.
