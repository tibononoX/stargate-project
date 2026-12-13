# 05. The phases

Part of [the biomes plan](../BIOMES_PLAN.md). **Nothing is started: the owner's word, 2026-12-12 ("None yet").** One phase at a time, each on their
OK, each ending on the same shots before and after, its figures, and a "Done" written here.

Cut as the owner chose that day: **one family of biomes at a time, each finished before the next, trees and all.** Until its family is built, a place
keeps the cover it has today. A family is finished when each of its biomes has, the same on both sides (processor and card):

- its row in the chain and its borders with its neighbours; its ground and its colours in its four seasons;
- its own trees at their real height, in three ages, with their year; its small plants and what lies there; no tree that isn't its own (part 08, a row
  a biome): what grows makes a biome look as it does for the most part (the owner, 2026-12-13);
- its sound and steps; its name at the gate, in the viewer and the explorer.

Times and costs are **estimates**: a session is about an evening of work, some 20 to 25 of them in all; milliseconds are the owner's card's at 1600 by
900, measured when the phase is built and held to the share given. **Models**: the trees and plants to make, the musts in brackets, counted on
2026-12-13 ([FLORA](../FLORA.md), its part 04). The sessions were estimated before that count: with the owner looking at each model (B5), phases 2, 5,
7, 8 and 10 are likely to take one or two more each (a guess).

| Phase | The family | Land it finishes, % of an Earth-like world's | Models (musts) | Card, ms | Time, sessions |
|---|---|---|---|---|---|
| 0 | How much of each, and each one reachable | None | | 0 | Half |
| 1 | The bare worlds, and plants where air and water allow | One world in five, and another one in seven | 1 (0) | 0 | 1 to 2 |
| 2 | Woods, meadows and mountains: the trees' year | 16 | 22 (16), 10 of them there to finish | 0.03 | 2 |
| 3 | Savanna, thorn scrub, deserts | 27 | 14 (8) | 0.03 | 2 |
| 4 | Water and salt that stay | 4, and the lakes | 1 (1) | 0.1 | 2 |
| 5 | Jungles and warm shores | 16, and the beaches | 18 (12) | 0.03 | 2 |
| 6 | The cold and dry lands | 28, its ice and bare rock in | 4 (3) | 0.03 | 1 to 2 |
| 7 | The mild coasts: mediterranean, heath, rainforest | 6, the evergreen forest in | 12 (10) | 0.03 | 2 |
| 8 | Wet ground: marshes, swamps, bogs, mangroves, oases | 3 counted, some 8 on Earth | 12 (7) | 0.1, and 4.5 MB | 2 to 3 |
| 9 | Fire: lava, ash, hot springs | Round volcanoes | None of its own | 0.1 near one | 1 to 2 |
| 10 | Alien life, one kind at a time | One world in seven | 14 (10) | As now | 3 to 4 |
| 11 | Crystal lands, Titan, Io | One world in ten | None | As now | 1 to 2 |

**What waits on what**: everything on 1; 8 on 4 (its water), 9 on 8 (what the tiles know). The rest in any order the owner likes. The land up close's one
placement for the trees, better there before 2, is there (its part 12, 2026-12-12): the new trees stand by it. The land keeps its heights all
through, but inside lakes, and on the worlds that get plants in phase 1, whose rain changes.

**Added on 2026-12-12**, the list checked (part 07): badlands and the old worlds' grounds in phase 1, open woodland and the larch in 2, tussock moor
and the short cold steppe in 6, the evergreen forest and its two trees in 7: some two to three sessions more in all, no new texture. Cold desert and
shrub steppe are one. The dry season phases 3 and 5 waited for is in, the same day (part 07); so is land no higher than the Earth's, and the table's
shares are counted again with both (part 02's).

## Phase 0: how much of each, and each one reachable

Builds (the names for the 2D game it had are dropped: the 2D game is a separate game, the owner, 2026-12-13): `web/scripts/biomeShares.ts`, from the
scripts this plan was counted with: each cover's share of the land by kind of world, beside Earth's (rule 5.2), and a test on a dozen seeds; the
shares in the 3D planet viewer; in Play in 3D's "On the planet", a list of this world's biomes, each taking one to its nearest place; ~~in the Biome
explorer, "In 3D" opens a world and a place for each~~ (the Biome explorer is the 2D game's: the planet viewer's list opens Play in 3D there instead).

Checked: part 01's shares found again; every biome reached by a click, or said absent from that world.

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

Builds:
- the table (`biomeKit.ts`) with today's ten rows moved in unchanged, everything that names a cover reading it (part 02); one rule on foot, at the
  gate, on the viewer's map and from space;
- plants wherever there is oxygen and liquid water, crystal worlds apart (B1: `planetBody`'s `life`), and what follows (part 06);
- the kits: no ice or snow without water; no plant, grass or tree where none can live, soil and rock in their weathering's colour (the rules'
  section 7, with oxygen's); a Mars's poles; no rustling leaves where there are none.

Checked: on an Earth-like world the same picture as before, pixel for pixel but from space; before and after, on foot, 1 km up and from space, the
same colours at each: worlds 161 (a Mars), 126 (airless), 13 (rock, no water), 107 (a Titan), 33 (lava, no oxygen), 17 (crystal), 21 (a desert world
that gets plants); over 360 worlds, no plant on a world without life, no snow on one without water. Alien worlds stay as they are till phase 10.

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

First among the families: it mends what is wrong today (green oaks over orange woods), and its trees' year is every later family's.
Builds: today's oak, beech, birch and spruce at their real height, in three ages, no two of a size (B10: first side by side with today's, for the
owner); leaves in their own colour each season with the paint under them, bare branches in winter (tried first with the same pictures, their leaves
thinned by the season: nothing more in memory); conifers taking over as it gets colder; larch, and pine on dry rock and sand, in the taiga and the
cold woods, its floor of moss and berry shrubs, of pale lichen where its trees thin, no grass; dwarf pines at the alpine meadow's foot, its flowers
and cushion plants; meadows with a year of their own, their flowers in drifts; leafy bushes, ferns, fallen and standing dead trees redrawn; the moss.
Each world's own dials for its trees (B12). **Proposed**: the wind in the trees, bushes and flowers, none of which moves today.
**Started** (2026-12-13): its eight trees and its fourteen low plants modelled in three ages, through their year, on the 3D models page only
([FLORA](../FLORA.md)).
Checked: every cover of the family in its four seasons, on foot and from 1 km, the trees and the paint the same colour; a walk up a mountain from
woods to rock; a wood at real height for what it costs (part 08); six kinds where woods meet taiga, four in memory today: settled here; no tree seen
swapping.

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

Builds: acacia, baobab, the crooked trees of its wet half; grass to the thigh (B11), tufts that stand apart; termite mounds; thorn scrub, its shrubs
green for a few weeks; stone for most deserts, sand for its seas (salt 2094); cacti on some worlds, hummock grass on others (B12), dry shrubs; the
patches fire keeps between grass and trees (salt 2091).
Checked: a fifth of the deserts sand; tree cover falling with the rain; the dry and the rainy season.
**Started** (2026-12-13): its three trees and its eleven small plants modelled in three ages, through the rains and the dry season, on the 3D
models page only ([FLORA](../FLORA.md)).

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

The terrain plan's phase 9, "water at one's feet", for what the map already has.
Builds: the land's maker reading the tiles' water: lakes flat at their level over their beds, rivers wide enough for the map, their gravel, ice on
them in winter; salt flats and their wet season; the shore where one wades in, as at the sea's; steps in water and on the crust; the crust and the
ice; glasswort round the salt.
Checked: world 3000's salt lake from 600 km to a man's height, no disc round the player at any; the heights the same on both sides, nothing moved
outside the lakes; the pieces' time to make. Streams under a kilometre or so wait for the land up close's phase 7.
**Started** (2026-12-13): its glasswort modelled in three ages, green, crimson in autumn, on the 3D models page only ([FLORA](../FLORA.md)).

## Phase 5: jungles and warm shores

Builds: giants with buttresses, the tall trees of the roof, palms, tree ferns, bent mossy trees, bamboo, big leaves; what hangs on them, lianas, moss,
perched plants; jungle, its floor open and dark, monsoon forest with its bare season, cloud forest; the beach, its dune grass, palms, driftwood and
weed, on every shore.
Checked: a mountain of the hot belt from beach to cloud forest; the monsoon's year; beaches as wide as part 03 says.
**Started** (2026-12-13): its eight trees, its big leaves, what hangs on its trees and its shore's plants modelled in three ages, through the year,
on the 3D models page only ([FLORA](../FLORA.md)); ivy and the screw pine (later) not yet.

## Phase 6: the cold and dry lands

Builds: tundra's dwarf shrubs, cotton grass, erratics; polar desert; cold desert and shrub steppe; the steppe's year; lichen and cushions on bare
rock; blue ice where the wind sweeps it. One new tree, a cheap one: the giant rosettes of the hot belt's high moors, by phase 5's palm maker.
Checked: tundra against alpine meadow, steppe against shrubs; shares against Earth's on 30 Earth-like worlds, within half to twice.
**Started** (2026-12-13): cotton grass, feather grass, the giant rosette and the tumbleweed modelled in three ages, through the year, on the 3D models
page only ([FLORA](../FLORA.md)).

## Phase 7: the mild coasts

Builds: olive, stone pine, cypress, lavender; laurel (the holm oak too) and gum, for the evergreen forest and the warm woodland; heather, gorse,
bracken; the rainforest's giant firs, mossy maples and great fallen trunks; the mediterranean's year, green in winter; heath and woods in sharp
patches.
Checked: each on the coasts part 03 says, and nowhere else; purple heath at summer's end.

## Phase 8: wet ground

Builds: how wet each place is, in the tiles and at each vertex; marsh by its zones, its lilies, its reeds and cattails drawn as the grass is; swamp
cypress, willow, poplar, mangrove; the two bogs; salt marsh; ribbons and oases; sand where dry rivers left it; mud laid.
Checked: the zones in order out of the water; a ribbon as wide as its valley's floor; wetlands a few % of the land (Earth 8); half a millisecond more
a tile at most.

## Phase 9: fire

Builds: each volcano's flows, with their dates (salt 2095); ash; plants coming back on them; lava that glows and lights what is round it; hot springs,
their terraces, rings, steam and geysers.
Checked: only round volcanoes that are there; old flows green in the wet tropics, black in deserts; no light without its source; no flicker.

## Phase 10: alien life

One kind at a time: column forest, fronds, lanterns, floaters, spires (part 04). Builds: its ground, its plants in 3D from the 2D game's shapes, its glow at night
that lights the ground by it, its year, its sound; how much of its world it holds (B2).
Checked: each on three worlds, day and night, in its seasons, among Earth-like land and where it holds it all.

## Phase 11: the strange worlds

Builds: crystal lands (B6), their shards and glass; Titan's organic sand, ice pebbles and methane lakes; Io's sulphur; the hot worlds' lava plains.
Checked: one world of each, on foot and from space.

## Every phase also

Its rules compared on both sides; its new trees and plants shown on the 3D models page before they stand (B5); one short run of the card's timer; its own
tests only (the full check before a push); docs/LAYOUT.md's lines, docs/GROUNDS.md for a new ground, the "?" texts that speak of biomes, the journal.
