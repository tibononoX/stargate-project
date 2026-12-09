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

## Phase 2: mountain ranges' look

TERRAIN_RULES 3.8: each range a wedge, steep towards the trench or the plate that dives, long and gentle on the other side; a plateau behind a great
collision, never over 0.55 of the highest its rock bears; where there were ice ages, the land held within some hundreds of metres of the ice age's
snow line and only its peaks a kilometre or two over it (the glacial buzzsaw: a cold world's ranges lower). Seen on the viewer's mountains step.

## Phase 3: water's way on the first level

TERRAIN_RULES 3.10's passes 2 and 3, and 3.11: each place's runoff (its rain less what evaporates by its warmth); a priority flood in from the sea, each
cell's way down; the flows added down the tree; hollows filled to their rim as lakes, fresh where they spill over, salt and shrunk to their balance
where evaporation wins, salt flats where hardly any water stays; the share of land draining to no sea. Kept in the map's data as a second set of
channels (water depth, salt, flow). Seen in the viewer's new step "Its rivers and lakes"; not in 3D yet.

## Phase 4: valleys carved

TERRAIN_RULES 3.10's pass 4 and 3.9's drowned coasts: each river's bed from its mouth up by the stream-power law (its steepness by how fast its land
rises and how hard its rock is), the slopes off it as steep as their rock holds, crests forming between valleys; on worlds with ice ages, mouths cut
to the sea's fall and drowned since (rias; fjords where glaciers were). In the finer levels each river a smooth curve through its cells, its valley
and floodplain carved, as wide and deep as its flow. Seen in the viewer, zoomed in.

## Phase 5: water in 3D

The second set of channels on the graphics card (the first level's cube, the tiles' layers): rivers, lakes, salt lakes and salt flats drawn in the
far land and from space. Its cost measured at the ground, 3 km, 40 km and from space.

## Phase 6: rivers' and lakes' shapes

TERRAIN_RULES 3.10 and 3.11: meanders where plants hold the banks, braids without them or on steep gravel; deltas by what wins, the river, the waves
or the tides (phase 1's tides); fans at range fronts; lakes by kind (rift, crater, the glacial lake districts where ice lay, oxbows), their sizes by
their power law.

## Phase 7: the marks of deep time

TERRAIN_RULES 3.9, each where its conditions meet: terraces in valleys, raised beaches where the ice lay, old shorelines over closed basins, loess
downwind of the ice or a desert, inselbergs on old warm wet continents, canyons through raised plateaus, a dried sea's gorges, megafloods' scablands.
How rare the rare ones are is the owner's (TERRAIN_RULES' decision 11; proposed: about one world in some tens).

## Phase 8: water at one's feet

The trial's near land: a river or a lake by the gate drawn as the land round it is (its surface, its banks, its sound through the place), and the
far land's water meeting it.

## Decisions for the owner

- **Carving or simulating** (TERRAIN_RULES decision 10): the plan carves the rivers' steady state in one pass (exact, the same in every browser).
- **The rare marks' rarity** (decision 11), before phase 7.
