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
| 6b | Each biome its own structure: how its trees stand, how its ground lies (part 10) | All the land with plants | None | 0 | 2 to 3 |
| 7 | The mild coasts: mediterranean, heath, rainforest | 6, the evergreen forest in | 12 (10) | 0.03 | 2 |
| 8 | Wet ground: marshes, swamps, bogs, mangroves, oases | 3 counted, some 8 on Earth | 12 (7) | 0.1, and 4.5 MB | 2 to 3 |
| 9 | Fire: lava, ash, hot springs | Round volcanoes | None of its own | 0.1 near one | 1 to 2 |
| 10 | Alien life, one kind at a time | One world in seven | 14 (10) | As now | 3 to 4 |
| 11 | Crystal lands, Titan, Io | One world in ten | None | As now | 1 to 2 |

**What waits on what**: everything on 1; 8 on 4 (its water), 9 on 8 (what the tiles know); 6b before 7 (the owner, B15). The rest in any order the
owner likes. The land up close's one placement for the trees, better there before 2, is there (its part 12, 2026-12-12): the new trees stand by it.
The land keeps its heights all through, but inside lakes, on the worlds that get plants in phase 1, whose rain changes, and under phase 6b's shapes.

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

**Done 2026-12-13**: what it built and checked, [part 09](09-what-each-phase-did.md).

## Phase 1: the bare worlds, and plants where air and water allow

Builds:
- the table (`biomeKit.ts`) with today's ten rows moved in unchanged, everything that names a cover reading it (part 02); one rule on foot, at the
  gate, on the viewer's map and from space;
- plants wherever there is oxygen and liquid water, crystal worlds apart (B1: `planetBody`'s `life`), and what follows (part 06);
- the stromatolites of worlds with microbes alone: modelled (2026-12-13) in three ages, on the 3D models page only ([FLORA](../FLORA.md));
- the kits: no ice or snow without water; no plant, grass or tree where none can live, soil and rock in their weathering's colour (the rules'
  section 7, with oxygen's); a Mars's poles; no rustling leaves where there are none.

Checked: on an Earth-like world the same picture as before, pixel for pixel but from space; before and after, on foot, 1 km up and from space, the
same colours at each: worlds 161 (a Mars), 126 (airless), 13 (rock, no water), 107 (a Titan), 33 (lava, no oxygen), 17 (crystal), 21 (a desert world
that gets plants); over 360 worlds, no plant on a world without life, no snow on one without water. Alien worlds stay as they are till phase 10.

**Done 2026-12-13**: what it built and checked, [part 09](09-what-each-phase-did.md).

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

**Done 2026-12-13**: what it built and checked, [part 09](09-what-each-phase-did.md).

## Phase 3: savanna, thorn scrub and deserts

Builds: acacia, baobab, the crooked trees of its wet half; grass to the thigh (B11), tufts that stand apart; termite mounds; thorn scrub, its shrubs
green for a few weeks; stone for most deserts, sand for its seas (salt 2094); cacti on some worlds, hummock grass on others (B12), dry shrubs; the
patches fire keeps between grass and trees (salt 2091).
Checked: a fifth of the deserts sand; tree cover falling with the rain; the dry and the rainy season.
**Started** (2026-12-13): its three trees and its eleven small plants modelled in three ages, through the rains and the dry season, on the 3D
models page only ([FLORA](../FLORA.md)).

**Done 2026-12-13**: what it built and checked, [part 09](09-what-each-phase-did.md).

## Phase 4: water and salt that stay

The terrain plan's phase 9, "water at one's feet", for what the map already has.
Builds: the land's maker reading the tiles' water: lakes flat at their level over their beds, rivers wide enough for the map, their gravel, ice on
them in winter; salt flats and their wet season; the shore where one wades in, as at the sea's; steps in water and on the crust; the crust and the
ice; glasswort round the salt.
Checked: world 3000's salt lake from 600 km to a man's height, no disc round the player at any; the heights the same on both sides, nothing moved
outside the lakes; the pieces' time to make. Streams under a kilometre or so wait for the land up close's phase 7.
**Started** (2026-12-13): its glasswort modelled in three ages, green, crimson in autumn, on the 3D models page only ([FLORA](../FLORA.md)).
**Waits on** (2026-12-13, found starting it): the near land draws no water but the sea's. Its maker (terrainGlsl.ts `landAt`) and its CPU twin
(land.ts) read none of the tiles' water; Play in 3D's ground (glTrial.ts) paints the map's lakes, rivers and salt only past 210 to 400 km, so a lake
vanishes round the player. It is a change to the land's maker and to glTrial.ts, which the grass work holds: one session at a time on them.

## Phase 5: jungles and warm shores

Builds: giants with buttresses, the tall trees of the roof, palms, tree ferns, bent mossy trees, bamboo, big leaves; what hangs on them, lianas, moss,
perched plants; jungle, its floor open and dark, monsoon forest with its bare season, cloud forest; the beach, its dune grass, palms, driftwood and
weed, on every shore.
Checked: a mountain of the hot belt from beach to cloud forest; the monsoon's year; beaches as wide as part 03 says.
**Started** (2026-12-13): its eight trees, its big leaves, what hangs on its trees and its shore's plants modelled in three ages, through the year,
on the 3D models page only ([FLORA](../FLORA.md)); ivy and the screw pine (later) not yet.

**Done 2026-12-13**: what it built and checked, [part 09](09-what-each-phase-did.md).

## Phase 6: the cold and dry lands

Builds: tundra's dwarf shrubs, cotton grass, erratics; polar desert; cold desert and shrub steppe; the steppe's year; lichen and cushions on bare
rock; blue ice where the wind sweeps it. One new tree, a cheap one: the giant rosettes of the hot belt's high moors, by phase 5's palm maker.
Checked: tundra against alpine meadow, steppe against shrubs; shares against Earth's on 30 Earth-like worlds, within half to twice.
**Started** (2026-12-13): cotton grass, feather grass, the giant rosette and the tumbleweed modelled in three ages, through the year, on the 3D models
page only ([FLORA](../FLORA.md)).

**Done 2026-12-13**: what it built and checked, [part 09](09-what-each-phase-did.md).

## Phase 6b: each biome its own structure

Builds ([part 10](10-each-biome-its-structure.md)): each biome's woods by the land's shape, not by a noise that ignores it, and by its own make-up:
a closed roof and its gaps, patches of one age after fire, groves on grass, trees apart in small clumps, shrubs evenly spaced, a ribbon of trees
along the dry lands' water; stands of one kind, ages and heights by the place; the ground's own shapes: pits and mounds in old woods, hummocks and
polygons on frozen ground, peat hags, a savanna's mounds, hills rounded where it is wet and sharp where it is dry.
Checked: the same shots before and after from 2, 45 and 300 m in six biomes on three worlds; how evenly the trees stand (Clark and Evans's R), gaps
and patches by size, against part 10; no frame time, the tiles' making measured.
**Planned** (2026-12-13, the owner: B15); turf.ts theirs to change too ("Yes, turf.ts too").
**Started** (2026-12-13), its first slice, each cover's make-up (biomeKit.ts `stand`, cover.ts standOf, standHere, land.ts woodBy, turf.ts woodsBy):
woods, taiga and jungle under one roof with the gaps of fallen trees, 5.9, 3.1 and 4.6 % of the land (the woods' 2.8 a hectare, 230 m² on average,
within [S227] and [S228]; the jungle's smaller), more open on ridges and sunny slopes and closed on valleys' floors, the taiga's sunny sides the other
way; a savanna's trees standing apart, on no wood's groves. The far land, the planet from space, the ground underfoot, the grass and what lies there
stand the same; the card and the processor tree for tree. Their old meadows gone, a wood's blocks hold a third more trees. Its second slice
(treePlaces.ts ONE_KIND, AGES, HEIGHTS, BURNS; canopy.ts firsBy): stands of one kind, three trees in four their stand's (a jungle's each its own: a
lowland rainforest is mixed), painted so from afar; young trees at gaps' and woods' edges, old ones where the trees stand apart; taller on valleys'
floors, lower on ridges; a taiga's patches of one age by its last fire, a quarter young, small and thick with birches, over a third old and taller
(S231 to S233). Its third slice's first half (treePlaces.ts MOUNDS, clumpOf; forms.ts THICKETS): a savanna's termite mounds evenly spaced, one a
square of some 55 m, 3 a hectare; on half the worlds trees and thorns crowd them in thickets (S238), on the others their tops bare of trees (S237);
its trees and thorns on the same small clumps (S236). The ground's own shapes, first (relief.ts FROST): frozen ground cracked into polygons some 18 m
across, their troughs 0.5 m deep and 3 m wide, where the year's mean at the map's height is under -3 °C, whole under -6 (S248), none on lasting ice.
Next: hummocks and the mounds of fallen trees, peat hags, hills by climate.

## Phase 7: the mild coasts

Builds: olive, stone pine, cypress, lavender; laurel (the holm oak too) and gum, for the evergreen forest and the warm woodland; heather, gorse,
bracken; the rainforest's giant firs, mossy maples and great fallen trunks; the mediterranean's year, green in winter; heath and woods in sharp
patches.
Checked: each on the coasts part 03 says, and nowhere else; purple heath at summer's end.
**Started** (2026-12-13): its seven trees and four low plants modelled in three ages, through the year, on the 3D models page only
([FLORA](../FLORA.md)); the araucaria (later) not yet.
**Waits on** (2026-12-13): every tree's pictures on a world of every cover, as world 3000 is, would be some 500 MB (360 now; 6.3 MB a tree). To
measure once its trees are in, then if need be fewer views (10 by 10: some 355 MB), smaller pictures (56 px: 390) or pictures packed four times
smaller. A tree's word held 64 of the pool's trees, phase 7 makes 81: it holds 512 now, the far trees' pictures 256 layers (2026-12-13, the
owner's choice: its leaves moved to its third number, treePlaces.ts POOL_BITS, forest.ts LAYERS).

## Phase 8: wet ground

Builds: how wet each place is, in the tiles and at each vertex; marsh by its zones, its lilies, its reeds and cattails drawn as the grass is; swamp
cypress, willow, poplar, mangrove; the two bogs; salt marsh; ribbons and oases; sand where dry rivers left it; mud laid.
Checked: the zones in order out of the water; a ribbon as wide as its valley's floor; wetlands a few % of the land (Earth 8); half a millisecond more
a tile at most.
**Started** (2026-12-13): its four trees and seven low plants modelled in three ages, through the year, on the 3D models page only
([FLORA](../FLORA.md)); the sundew and the pitcher plant (later) not yet.
**Not started** (2026-12-13): how wet each place is goes in the tiles and at each vertex, the land's maker, as phase 4.

## Phase 9: fire

Builds: each volcano's flows, with their dates (salt 2095); ash; plants coming back on them; lava that glows and lights what is round it; hot springs,
their terraces, rings, steam and geysers.
Checked: only round volcanoes that are there; old flows green in the wet tropics, black in deserts; no light without its source; no flicker.
**Not started** (2026-12-13): its flows are drawn near one from the map's volcanoes, as phase 4 draws its water; not looked into further.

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
