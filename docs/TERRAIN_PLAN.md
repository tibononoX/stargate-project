# The planet's terrain, in phases

The owner's request, 2026-12-09: implement the terrain research (docs/TERRAIN_RULES.md sections 3.8 to 3.11: mountain ranges, deep time, rivers,
lakes; commit f8e22b7 on the research's branch), "again data driven, add any parameter you need to the planet", "in phases to follow instead of trying
to oneshot everything". What is already there: the planet's map from its geology (frozen plates, continents, ranges, volcanoes, its sea, warmth and
rain; `web/src/tuner/camera/globeMap.ts`), its finer levels round the eye (`lod.ts`, made in a worker), the star system viewer showing each step
(`web/src/tuner/system/`). GROUND_PLAN.md says how the 3D world carries it.

Every phase: data from the world's own facts (shared `geology.ts` and the map), new draws only from their own streams (TERRAIN_RULES section 8),
places by hash, never a running sequence; tests; the viewer shows it; its cost measured where the graphics card or the page pays; its own OK
before the next one (the working rules).

## Phase 1: the planet's history and tides, as data (done 2026-12-09)

TERRAIN_RULES 3.9's parameters and 3.10's tides, in shared `geology.ts`, for the map and anything else to read:
- **Its climate's ages**: a greenhouse (no ice at its poles, high seas), an icehouse (ice caps and ice ages), or frozen for good; by its water, its
  mean warmth (−5 to 20 °C for an icehouse) and whether it has land near a pole (the map says).
- **Its ice ages** (stream 2012): none, mild or strong, one step stronger without a big moon to steady its axis (a moon of a hundredth of its mass);
  how much nearer the equator its ice reached; how far its sea fell (its ice over its ocean, held to its water: 30 to 150 m).
- **Its long phase** (stream 2013): its seas high or low by some hundreds of metres (only with plates); whether a sea nearly closed by land may
  once have dried (rare; the map decides if it has such a sea).
- **Its tides**: its moons' mass over their distance cubed, and its sun's, against Earth's.
- **On the map**: its sea raised or lowered by its long phase (shallow inland seas over the continents' low middles in a high phase).
- **Seen**: the viewer's step "Its history" (its climate's age and why, its ice ages and the dashed line of their reach, its axis, its seas'
  long phase and the land it flooded or bared, its tides).
- **How it went**: shared `history.ts` (`historyOf`, `tidesOf`, `raisersOf`), test/history.test.ts; the map (`globeMap.ts`) finds whether it has land
  for ice near a pole or ranges over an ice age's snow line, then moves its sea by its long phase, and keeps its history (`GlobeMap.history`). The 3D
  world: an icehouse, mild ice ages made a step stronger by its lack of a big moon, its ice 12° nearer the equator at the last, its sea 90 m down then,
  its seas low by 50 m, its tides 8.4 times Earth's (three near moons).

## Phase 2: mountain ranges' look (done 2026-12-09)

TERRAIN_RULES 3.8: each range a wedge, steep towards the trench or the plate that dives, long and gentle on the other side; a plateau behind a great
collision, never over 0.55 of the highest its rock bears; where there were ice ages, the land held within some hundreds of metres of the ice age's
snow line and only its peaks a kilometre or two over it (the glacial buzzsaw: a cold world's ranges lower); rain on a range growing with height up
to 2 to 3 km in the middle latitudes, peaking at 1 to 1.5 km in the tropics. Laid into the heights for now; phase 4 takes them as the uplift its
rivers carve (TERRAIN_RULES 3.8, "for the 3D map"). Seen on the viewer's mountains step.
- **How it went**: `globeMap.ts` `wedge` (a cordillera 110 km steep towards its trench, 300 km gentle inland; a collision's crest on the plates'
  edge, 150 km steep over the plate that dives, 320 km and a plateau over the other, the plateau well under 0.55 of the highest its rock bears),
  `iceCap` and `worn` (300 m over the snow line of its last ice age, a summer 4 °C colder for mild ones, 6 °C for strong ones, today's on a world
  frozen for good; what stood over it kept a quarter as high; its crests lowered with it), `rainUp` (up to 1.6 times at its height, drier above);
  the same on the finer levels (`tileOf`). The 3D world: its glaciers' snow line some 4 km at its equator, 1.8 km at 45°, its sea at 70°; 15 % of
  its land worn, up to 4.5 km taken off; its ice from 11 % of its land to 6 %. Its gate's place moved with its heights (placed by its 2D scene).
  test/terrainRanges.test.ts.

## Phase 3: water's way on the first level (done 2026-12-09)

TERRAIN_RULES 3.10's passes 2 and 3, and 3.11: each place's runoff (its rain less what evaporates by its warmth); a priority flood in from the sea, each
cell's way down; the flows added down the tree; hollows filled to their rim as lakes, fresh where they spill over, salt and shrunk to their balance
where evaporation wins, salt flats where hardly any water stays; the share of land draining to no sea. Kept in the map's data as a second set of
channels (water depth, salt, flow). Seen in the viewer's new step "Its rivers and lakes"; not in 3D yet.
- **How it went**: `web/src/tuner/camera/water.ts`, one pass. Runoff by Budyko's curve (Fu's form), only where the summer thaws, none without liquid
  water. The flood in from the oceans (a sea of under 0.3 % of the planet is a hollow; on a world without one, its biggest sea), its ties by the ground
  under a filled hollow (30 m uneven, so its water gathers along its lowest line), then by arrival (across a flat, the shortest way). The rock its
  rivers carry (`wearOf`: 0.02 mm a year on flat land, up to 1.5 in young ranges; most where it is semi-dry, Langbein and Schumm) built out from a
  hollow's shallows since it is there: a basin some 10 Myr (`BASIN_AGE`), one the last ice age's ice scoured 15,000 years (`ICE_LEFT`), a rift's
  floor sinking 0.5 mm a year (`SINKING`); filled whole, a plain (the first level's heights raised, and the finer levels' by `settled`). Closed
  lakes as TERRAIN_RULES 3.11 sizes them; under 0.3 of its lowest cell, a salt flat; a hollow whose summer is under 0 °C, under ice. Rift floors broken
  into basins along them (`globeMap.ts` shapeAt), as the East African rift's. Rivers end where their water does (their length, what they drain).
  On nine worlds: 3 to 41 % of the land draining to no sea (Earth's 18 to 20 %; a world without plates the most), lakes 0.6 to 2.6 % of the land, the
  biggest fresh one 0.9 million km², the biggest salt one 0.7 to 5.5 (a big world's closed basin draining 109 million km²). Some 0.4 s a map, in its
  worker. test/terrainWater.test.ts.
- **Left for phase 4**: on long even slopes its rivers run side by side a cell apart (the coarse map's own grain); the viewer draws only those from
  1,000 m³/s whose basins span some 25 cells. Carving the valleys from the uplift gathers them, as rivers do.

## Phase 4: valleys carved (done 2026-12-09)

TERRAIN_RULES 3.10's pass 4 and 3.9's drowned coasts: each river's bed from its mouth up by the stream-power law (its steepness by how fast its land
rises and how hard its rock is), the slopes off it as steep as their rock holds, crests forming between valleys; on worlds with ice ages, mouths cut
to the sea's fall and drowned since (rias; fjords where glaciers were). In the finer levels each river a smooth curve through its cells, its valley
and floodplain carved, as wide and deep as its flow. Seen in the viewer, zoomed in.
- **How it went**: `web/src/tuner/camera/valleys.ts`. Its rivers gather first (water.ts: off its hollows each place's water to one of the lower
  places round it, the steepest most often, by its hash now and then aside, Scheidegger's way: down an even slope its streams meet). Each bed from
  its mouth up, `S = k_s A^-0.45`, `ksOf` 30 on quiet land to 480 in a young range; never over its land, nor more than half its relief under it
  (`reliefOf`: 0.3 km on quiet land to 3 km in the highest ranges, its ridges as far over its mean, TERRAIN_RULES 3.8's peaks rising between
  deepening valleys). Its mouths cut to the sea's fall, a glacier's 300 m deeper (`FJORD`), drowned since, unless what its river brought in the
  7,000 years since filled them (`SEA_ROSE`): on the 3D world 45 % of its 3,272 mouths drowned, 163 fjords. In the finer levels (tileOf), each
  river a quadratic curve round its cells' wandering middles, the way bent aside by a noise (6 km over 30, 2 over 8, 0.6 over 2.5, each where the
  level's cells show it), and its tributaries two levels finer (`TRIBUTARIES`: each finer cell's water to its parent's streams, gathering, beds by
  the same law, half as deep at each level), each a valley up to its ridges halfway to the next (`sidesFor`), never steeper than its rock holds
  (31°; a glacier's walls 45°, its floor 1.4 km), its floodplain level with its bed. Each valley averaged over a cell as cut (so that every level's
  mean is the same: within 0.3 km of one another, the first level's within 0.6 km in the highest ranges) and never reaching more than 0.6 of its
  level's cell off its river (so that a tile's edge never shows). A tile some 42 ms in its worker, 28 without.
- **Not seen in 3D yet**: the 3D world's gate stands on low flat land, where its rivers hardly cut; checked from above on shaded maps of its ranges.
  The free camera can't yet be sent elsewhere on the planet.

## Phase 5: water in 3D (done 2026-12-09)

The second set of channels on the graphics card (the first level's cube, the tiles' layers): rivers, lakes, salt lakes and salt flats drawn in the
far land and from space. Its cost measured at the ground, 3 km, 40 km and from space.
- **How it went**: globeMap.ts `wet` (`WET` a cell): the surface of its sea or lake (the sea 0 in and next to its cells; a lake's level in its
  water; next to a lake its ground less 50 m; else `DRY`, so that read between cells, shores lie where the ground goes under them), how much of it a
  river covers, its salt (a closed lake's cells); `tileOf`'s `water`, the same in each finer tile, its rivers as wide as they are (Leopold's
  7.2 Q^0.5; tributaries by their cell's runoff) over each cell as wide as it (`riverIn`), its land under a lake's water never over its floor.
  On the graphics card a cube and an atlas of their own (glSky360.ts `WATER_UNITS`, 12 and 13), read with the land in `mapAt`; `groundAt`
  draws the sea as before, a lake where the map's ground lies under its surface (under the noise drawn over it), rivers by their cover, a salt lake's
  paler water, its white shores and flats; frozen where it is cold all year. Its cost (uncapped, a headless Edge, 1920 × 1080): within the noise of
  one run to the next at the ground (7.7 ms a frame), 3 km (2.4), 40 km (4.8), 300 km (9.9 against 9.8) and from space (0.9); 600 km, 5.0 and 6.4
  with it, 3.5 and 6.4 without. test/terrainWaterDrawn.test.ts.
- **Not yet**: the land under a lake is only coloured, not made level (the far land's mesh and land.ts's heights unchanged: they must stay the same);
  the gate's own country, near it on the ground, has no water drawn (phase 9); rivers narrower than a pixel only tint it.

## Phase 6: the gate placed on the planet as it is (done 2026-12-09)

TERRAIN_RULES section 0, as the owner decided it (2026-12-09: "don't bend anything, just let the generation do its work and place the gate without
altering the terrain"): the trial's gate placed by stream 2030 among the map's places a gate can stand (dry land, a gentle slope, never lava or sea
ice), weighted towards places people could live unprotected and towards land near water (phase 3's rivers and lakes); its biome, look and warmth
whatever that place has; the trial's own clearing and rise round the gate gone. The game's worlds (the biome-first draw) only with TERRAIN_RULES'
own step 7, when the owner says.
- **The owner's request, while it was built** (2026-12-09): "Make sure the area around the gate is flat +/- 3 or 4 degrees, and that there is an
  exclusion zone in front of it to prevent stuff from appearing in front, where the kawoosh would be."
- **How it went**: camera/place.ts. On stream 2030, in the map's worker after the map: every cell's middle as the 3D world draws it there; where the
  gate can stand: dry land (its map, its rolling land and its own hills at the gate over the sea), out of its lakes, its own ground within 20 m under
  3.5° (land.ts `FLAT`, `flatAround`: the trial's hills, uplands and massifs as much as the place has of them, and the planet's own slope), its
  region within 300 m under 10° (`steepAround`); each as likely as its share of the sphere, 4 times where people could live unprotected (shared
  `survival` at its warmth, and its sky's dangers, `dangersOf`, none), 2 times by a coast, a lake or a river of 1,000 m³/s; then anywhere in its
  cell, facing any way. With none, the flattest dry land; with no land, its highest ground. Its biome the quick biome of its climate (biomes.ts, moved
  from the viewer), the game's for it (`gameBiome`: a salt flat where its salt lies dry); the trial's world (planet.ts `ENV`) the seed's with that
  biome and the place's latitude (`placedEnvironment`): its sky, its weather, its colours and its sound follow. Its ground at the gate is where its
  land is (globe.ts `settle`: its sea under it by so much); no rise, no flat circle, no clearing; its finest bumps evened out to their height at the gate
  within 20 m, in full again from 50 m (land.ts `APRON`), so its own ground is as flat as its larger relief there (first evened out to nothing,
  which sank the gate 12.5 m into a pit, the owner saw; test/cameraPlace.test.ts keeps it out); trees, bushes, flowers and grass by the gate's climate (`woodyAt`,
  `grassyAt`, GLSL `u_here`: its summer's warmth at its ground, its rain, its lapse), not up to 700 m over the gate any more; bare rock and snow
  near it by the same climate; nothing within reach of the gate and its DHD, nor in front where the kawoosh comes out (`KAWOOSH`: as long and wide
  as the owner's numbers make it, 7.8 by 7.2 m). The star system viewer's "Its gate": where it can stand, bright, the rest dim; why it stands there.
  The 3D world's gate now stands in woods at 8° S, 1,252 m up, by water (it stood at 54.6° S, placed by its 2D scene). The placing: some 200 ms in
  the worker after the map's 0.4 to 0.7 s. Its frames (uncapped, a headless Edge, 1920 x 1080) at its new place: 11.0 ms on the ground (7.7 at the old
  place; not its trees by the gate: kept back as the old clearing kept them, the same 11.3), 2.4 at 3 km (2.4), 4.3 at 40 km (4.8), 3.9 at 600 km, 0.6
  from space. test/cameraPlace.test.ts.
- **Not yet**: lava (the map has none to keep it off); a tidally locked world's place towards its sun (its `day.locked` kept); the gate's warmth as
  the map has it (its weather goes by its latitude's, `gateTemperature`, a few degrees off where the gate stands high); the near land's things are
  still the forest's (its trees, ferns, flowers: fewer or none where the climate grows none, but no desert's or tundra's own); the game's worlds.

## Phase 7: rivers' and lakes' shapes (done 2026-12-09)

TERRAIN_RULES 3.10 and 3.11: meanders where plants hold the banks, braids without them or on steep gravel; deltas by what wins, the river, the waves
or the tides (phase 1's tides); fans at range fronts; lakes by kind (rift, crater, the glacial lake districts where ice lay, oxbows), their sizes by
their power law.
- **How it went**: camera/shapes.ts, worked out once with the map (`MapPlan.shapes`), drawn in the finer levels' tiles (globeMap.ts tileOf).
  Each river cell's pattern: braided where its channel (its valley's slope over 2, as much as it can wind) is steeper than Leopold and Wolman's
  0.012 × Q^−0.44, or just below a glacier (its outwash), or at 0.3 of that slope without land plants (life not complex); straight where cut into
  its range's rock (mountainous, its valley's floor under 6 widths); anastomosing on very flat wet lowland; else meandering. Seed 3000's big
  rivers: 55 % meandering, 45 % braided; seed 68 (no land plants): braided or straight. Meanders by a phase run up from each mouth
  (valleys.ts `phase`, `MEANDER` 10 widths a bend, `SWAY` 2.5 widths either side), so they go on unbroken from cell to cell; braids over a bed
  of bare gravel 5 widths wide (`WET`'s fourth channel, drawn in globeGlsl.ts groundAt). Mouths of 300 m³/s and more: an estuary where its
  mouth was drowned at its last ice age and not yet filled, else a delta by what wins, the tides where its coast raises the world's tides
  (0.3 to 1.7 times, by place) over 1.2 times Earth's, the river with 8,000 m³/s on a sea of small tides, else the waves; some 1.1 × √Q km
  across by what it carries, at most 200 km; laid out from where its river's way crosses the shore (`laidOut`, `shapeAt`): an arc, fingers
  with a channel down each, a funnel with long islands, an open funnel; built out over its shelf only (200 m deep at most: first over any
  sea, which raised a deep sea's floor by a kilometre in a test), a delta's channels and islands its own plain, laid over land up to some
  300 m (the map has hardly any coastal plain of its own: its cells are 100 km), its edges blended in; higher, the land as it is (first the
  funnels cut through its hills). Fans where a valley opens from a range (mountains 0.4) on flat land
  (0.2): its area 0.5 × A^0.9 km², 1 to 20 km across, 10° to 2° steep, a deposit up to 150 m thick at its apex, bare gravel where dry.
  Lake districts where the last ice age's ice sheets lay on low land (12 % of it lake, ragged, with islands, 4 to 20 m deep) and on frozen
  ground that thaws each summer (7 %, round, 1 to 3 m): three sizes, 16, 4 and 1 km cells, each as likely, so as many of each size as
  N(>A) ∝ 1/A has them (salt 2053; `districtLake`), on the land as it is (their surface over it, nothing dug). The star system viewer's
  "Its rivers' shapes". Their cost: a tile some 5 to 8 ms more in the worker, 52 to some 59 (the lake districts most of it); nothing on the
  graphics card but a mix. test/terrainShapes.test.ts.
- **Not yet**: crater and caldera lakes (no craters drawn yet), oxbows, rift lakes' own long shapes (the map's hollows as they are), fans
  joining into bajadas by themselves (they do where many open side by side); a delta's funnel follows its river's way to its sea cell's middle,
  so where the finer coast lies otherwise it cuts into land a little; the first level shows none of it (from space, only the finer levels).

## Phase 8: the marks of deep time

TERRAIN_RULES 3.9, each where its conditions meet: terraces in valleys, raised beaches where the ice lay, old shorelines over closed basins, loess
downwind of the ice or a desert, inselbergs on old warm wet continents, canyons through raised plateaus, a dried sea's gorges, megafloods' scablands.
Wherever a world's conditions make them (the owner's decision 11).

## Phase 9: water at one's feet

The trial's near land: a river or a lake by the gate drawn as the land round it is (its surface, its banks, its sound through the place), and the
far land's water meeting it.

## The owner's decisions (TERRAIN_RULES section 13)

- **Carving in one pass** (decision 10): "Do a one pass, but make it good": the flood's ties broken the same everywhere, lakes filled to their
  outlets, the carving from real uplift and rock, hills from their rivers at the slope their rock holds.
- **The rare marks of history** (decision 11): wherever a world's conditions make them.
- **Relief real from space too** (decision 3): never drawn higher; the 3D globe's and far land's shading took its slopes 1.6 times steeper from
  space, now as steep as they are (2026-12-09).
