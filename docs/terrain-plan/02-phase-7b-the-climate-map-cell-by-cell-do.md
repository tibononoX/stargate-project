# The planet's terrain, in phases: Phase 7b: the climate map, cell by cell (done 2026-12-09)

A part of [TERRAIN_PLAN.md](../TERRAIN_PLAN.md), its index.

## Phase 7b: the climate map, cell by cell (done 2026-12-09)

The owner's request (2026-12-09): "review the new researches done by [the terrain rules' session], and work on improving current generation based
on that", before phase 8: TERRAIN_RULES 4.7 and 4.8 (on the research's branch, commit 58afb92). The map's warmth and rain worked out in its eight
passes, at four moments of the year, nothing iterated: sunlight (the tilt, a new eccentric orbit, stream 2014), the ice's albedo, warmth (the
contrast by the air, the spin and the sea; each place's seasons by how far its windward sea is), winds and belts from the spin (the tropical cell,
jets multiplying on fast spinners, backwards spinners reversed), the sea's currents by coast side (cold upwelling coasts, warm east coasts), rain
(its mean by the warmth and the sea, its belts following the sun, monsoons over land, carried by the wind from its windward sea and lost over
land and ranges), evaporation (Priestley and Taylor) and the aridity it gives, storms; then Köppen's classes. Into the map: its warmth and rain,
each place's seasons' swing, wetness and rain's season for the 3D world's colours, its water's evaporation (water.ts), the gate's biome by its
class (mediterranean now among them), the near land's climate; the star system viewer's "Its climate". The game's worlds stay as they are (its
step 7, when the owner says).
- **How it went**: camera/climate.ts `climateOf`, run once with the first level (globeMap.ts), its four moments the solstices and equinoxes.
  Sunlight each day by latitude, declination and distance (`daylight`; an eccentric orbit, stream 2014, `orbitOf`: 85 % under 0.05, the rest up
  to 0.3). Its mean by latitude as gateTemperature has it, its contrast as Earth's is to Earth's times its spin's (`zonalOf`: (24 h / day)^0.15,
  less the more sea), read off a table (worked out at each cell and moment it cost most of a second). Each cell's seasons: its sunlight's swing
  times 0.02 °C a W/m² over the sea, 0.033 on a coast, up to 3 times that some 2,000 km from its windward sea over the year (Earth's 45° coast
  some ± 7 °C, inland ± 20), less under thick air; subtropical west coasts 5 °C colder with fog where their sea is within 600 km (east coasts on
  a world spinning backwards), tropical east coasts a little warmer; 2 °C colder under ice. Its winds from its spin: the trades from the east,
  the westerlies under its jets (`jetCount`: Earth's one, a 6 h day's two, a 1.5 h day's four; none in one great cell), the polar easterlies,
  all reversed backwards, eased over 4° where one meets the next (`windsAt`: else straight seams along the latitudes). Its rain: Earth's 1 m a
  year at 15 °C, 2.5 % more a degree, less with little open sea, none without liquid; in bands under its rain belt and each jet (`bandsOf`), the
  belt following the sun up to 0.8 of the tilt over land (25° at most), a third of that beyond the tropics; over land swept back along its
  wind (150 km steps, 2,400 km, kept per cell and way, the nearest cell read: `cellOf`), half lost in 1,500 km over forest (500 bare), never
  under 0.45 of it with forests (0.25 bare), less behind what rises upwind, more up its slopes (globeMap.ts rainUp); cyclones on warm coasts of
  seas over 26.5 °C. Evaporation by Priestley and Taylor from the sunlight its clouds let through and its albedo keeps (a hot desert's some
  2 m a year), which water.ts now loses its rivers' water by (Budyko's curve with it). Köppen's classes (`koppenOf`); the quick biomes by the
  same thresholds (biomes.ts biomeAt, globeGlsl.ts groundAt: its swing, its rain over its dry edge, its driest month, from a climate cube on
  unit 14, `GlobeMap.climate`), the gate's game biome mediterranean where its summers are dry (`summerDry`), the near land's woods and grass by
  its rain over its dry edge (`u_here.w`). A dry hollow under the sea's level is land to it, as to the rivers (water.ts `oceansOf`). Seed
  3000's land: tropical 9 %, dry 25 %, temperate 21 %, continental 10 %, polar 35 % (a cold world, 12 °C, much land near its poles); seed 7's
  2, 10, 32, 48, 7. Its cost: some 0.2 s more for a planet's first level, in the worker (0.5 to 0.9 s in all). test/terrainClimate.test.ts.
- **The rain reworked** (the owner, seeing its rain map in straight stripes: "Is that rain distribution showed accurate?", then "Yes, rework it",
  2026-12-09): measured against Earth's, its dry belt was some three times too dry, the same all round the planet, and its continents hardly
  dried inland. Now its dry belt is cut by 35 % (`DRY_BELT`: Earth's mean there some a third of its equator's); a subtropical high over each
  ocean (`HIGHS`): its east and the continents' west coasts beside it up to 85 % drier, its west and the continents' east coasts as much wetter,
  by where each place lies across its ocean along its latitude (6,000 km looked at, in 300 km steps) or which side of its continent its sea is
  (within 1,200 km), the high 8° nearer its pole in summer (west coasts' dry summers and wet winters: mediterranean); the storms that pass draw
  water from any sea near, whichever way the wind blows (`STORMS`: east coasts in the westerlies wetter than inland); monsoons, the other
  hemisphere's trades turned from the west between the equator and the rain belt over land; the belt's year towards the hemisphere with more
  land in its tropics (`OFFSET`, up to 6°); the storm belts following the sun 55 % as far as the rain belt (`FOLLOWS.beyond`); forests' own
  rain judged by the year's belts (`WOODED`), warm rainforests' further (`RAINFOREST`, `CARRIED`: half lost in 3,000 km, 60 % left however
  far: the Amazon's and the Congo's interiors rain as their seas do), dry land's soon lost; west coasts under the storm belts 4 °C milder
  (`MILD_WEST`); clear skies radiating more in Priestley and Taylor (40 + 70 × (1 − cloud) W/m²: deserts' evaporation had been too high). Seed
  3000 against Earth's: over the sea 1.66 m a year at the equator, 0.56 at the tropics' edge, 1.11 at 50°, 0.14 at the poles (Earth's some 2.2,
  0.75, 1.2, 0.25); its land 0.61 to its sea's 0.93 (some 0.75 and 1.1); subtropical east coasts 1.12, west coasts 0.23, interiors 0.32 (some 1.1
  to 1.5, 0 to 0.4, 0.1 to 0.3); mid-latitude coasts 0.91, interiors 1,500 km from any sea 0.37; equatorial land 1.52 to its sea's 1.66. Its
  land: tropical 8 %, dry 33 %, temperate 16 %, continental 10 %, polar 33 %; seed 7's 2, 35, 19, 37, 6. Its land draining to no sea 33 %
  (Earth's some 18 to 20 %; seed 7's 58 %, its thin bright air evaporating much). Some 0.1 s more for a map. Tested on a made-up continent
  (test/terrainClimate.test.ts: its highs, its storms, its monsoon, its rainforest, mediterranean west coasts, mild ones, the belt's offset).
- **Reviewed** (three reviewers, each finding checked by a skeptic; all nine checked held), and fixed: the summer's share of the rain had come
  out doubled (even rain counted all summer's, every dry edge 140 mm too high); two winds a few degrees apart shared a sweep's memo (the
  monsoon and the westerlies: now keyed to a tenth of a degree); an ocean's sides were searched along a great circle, drifting towards the
  equator (now along the parallel); the storms' rain stepped down at 1,200 km (now fading to it, each of the four ways on its own, less over
  what rises between: a range's lee keeps its shadow); a coast's or an island's side of its ocean now its ocean's own (`flank` of the sea cell its
  sweep reaches: a gulf's shores its gulf's); no highs or turned currents on a slow spinner (`turning`, gone as its tropics reach 70°); the
  belt's offset by how much more land one side has over the whole band (one island moves nothing; Earth's some 1.5°); the rain belt over land
  where its rain peaks, 0.6 of the tilt (Earth's 14°), and forests' own rain in their wet season only, so savannas get their dry season (seed
  3000's tropical land: rainforest 3 %, monsoon 1 %, savanna 4 %, where it was 5, 1, 3); the viewer's line by latitude the four moments'
  mean. Seed 3000 then: over the sea 1.66 m at the equator, 0.57 at 25°; land 0.59 to the sea's 0.93; equatorial land 1.64; subtropical east
  coasts 0.92, west coasts 0.24, interiors 0.28; mid-latitude coasts 0.92, interiors 0.38; its land tropical 8 %, dry 27 %, temperate 18 %,
  continental 14 %, polar 33 %; draining to no sea 36 % (seed 7's 64 %).
- **The oceans' gyres** (the owner, 2026-12-09, a picture of the biome map: "The frozen oceans lines is way too straight"): the sea's warmth went
  by its latitude alone, so its ice ended along one. Now each ocean's gyres (climate.ts `GYRES`): its subtropical one warm on its west (the Gulf
  Stream) and cool on its east; its subpolar one, past its last jet, warm on its east (the drift that keeps Norway's sea open) and cold on its west
  (Labrador's current), up to 7 °C; where each cell lies across its ocean found along its parallel within 10,000 km, smoothed over its
  neighbours (its steps left stripes, and a chain of islands is no shore to a current); its currents meandering in swirls some 1,500 km across with
  eddies a third their size, up to 8 °C, from 15° of latitude on; an east coast takes half its ocean's west; each band 8° wide (wider, the warm
  and the cold one cancelled each other). Seed 3000's northern ice edge over the sea now from 42.5° to 58.5°, open water reaching poleward on its
  oceans' east sides; seed 7's southern one, round a pole with no land to turn a current, 51.5° to 59°, by its meanders.
- **Since** (2026-12-12): dry seasons that are dry, measured on the Earth's land ([4.7-dry-season.md](../terrain/4.7-dry-season.md)).
- **Not yet**: the rain belt capped at 25° over land, whatever the tilt (a world tilted 70° keeps a 50 °C summer pole dry); the world's mean rain
  grows with its warmth without an energy limit (hot dim worlds rain more than their sunlight could evaporate); westerlies all the way between a fast
  spinner's jets, where easterlies blow; seed 3000's east coasts in the subtropics some 0.9 m, Earth's 1.1 to 1.5; a locked world's climate by the
  point under its sun (the map turns it as any other, as before); clouds from the climate for the 3D sky (worked out, `Climate.cloud`, not used); the
  far land's look by its class (cloud forest, heath, monsoon woods: the 3D world has its few quick biomes); the game's own worlds' weather and biome
  from their gate's cell (the order of TERRAIN_RULES section 0, its step 7).


## Phase 7c: volcanoes, from the research (done 2026-12-09)

The owner (2026-12-09): "before step 8, can you check the latest work from [the terrain rules' session] about volcanos, and improve ours?" The
research (TERRAIN_RULES 2.12, merged that day) against what the map had: hot spots alone, at most 30, each a chain of 5 round bumps going any way,
each 0.55 of the last; the same on every regime; nothing along the arcs. Now web camera/volcanoes.ts:

- **Its big ones**, with the first level (`bigVolcanoes`, stream 2007), by its regime:
  - **Plates**: `45 × R² × Q` hot spots (at most 80; Earth's some 45; Q with a giant's moon's tides in it since 2026-12-10: the map passed
    none), many weak, few strong (up to its shields' height, 9.5 km over its gravity).
    Each chain carried off along its plate's motion (its turning about its axis, some 6 cm a year a unit), an edifice every 40 to 80 km, each as old
    as its distance over that speed, worn and sunk as it ages (a third of its height left at the last: guyots), up to 80 Myr, none past its plate's
    edge; the youngest active, then dormant to 1.5 Myr. On a continent, a swell and its caldera after another every 80 to 120 km (Yellowstone's),
    the old ones flattened and filled, 16 Myr at the most. Within 300 km of a parting edge, one great island (Iceland's), no chain.
  - **A still lid**: 1 to 5 giants in a row over a bulge some 0.6 of its radius wide (at most 2,500 km, 0.3 of its shields' height), the last off
    its edge (Tharsis and Olympus), their calderas 0.13 of their width; its other plumes each a shield where it rises, in two provinces.
  - **A lid that floods over**: `60 × R² × Q` great shields (3 to 150), low and very broad, some young.
  - **Lava everywhere**: a patera every 100,000 km² (Io's 417), 2.5 to 203 km across (some 22 most often), more and bigger towards the poles, half
    active. **Ice**: none. **Dead**: its last shields, worn and extinct.
- **Its small ones**, each finer level's tiles (`smallVolcanoes`), a lattice each, its places by hash (salts 2054, 2057, 2058), as many a km² all over
  the cube's faces, each worked out once a plan; only on levels whose cells show them:
  - **Arcs**: over where the sinking plate reaches some 100 km down: 120 to 220 km from the plates' edge by segment of some 400 km, a band 40 km
    wide; one every some 40 km (Syracuse and Abers), strato-volcanoes 1.5 to 3.5 km over their gravity, concave, a caldera one in ten; active 60 %,
    dormant 25 % on Earth's heat, the rest extinct and worn lower.
  - **Continental rifts**: along their floor and shoulders, every 30 to 50 km. **Seamounts**: on floors 2 km and more under the sea, some 70 over a
    km a million km², 1 to 4 km high (a power law). **A lid that floods over**: small shields by the tens of thousands, shown from 3 km cells.
- **Their shapes** (`riseOf`): shields and giants broad domes with a summit caldera, strato-volcanoes concave cones with a crater, swells and calderas
  low and broad with their bowl, paterae a low rim round a deep flat floor; one narrower than some of a level's cells spread over them, its volume
  kept (so every level's mean stays its first level's), its crater only where its cells show it.
- **Over the rest**: built faster than ice and rivers cut, on every level they are added after the glaciers wore the land and the valleys carved
  it (they were shaved to the snow line and to the valleys' sides: a 2.8 km cone came out 300 m).
- **In the 3D planet viewer**: "Its relief and volcanoes" rings each by its state (active, dormant, extinct), a chain joined from its youngest; its
  rows count each kind, the active, the arcs' volcanoes along their length. Seed 3000: 80 hot spots, some 2,200 volcanoes along 89,000 km of arcs;
  seed 6 (a lid that floods over) 150 great shields; seed 41 (lava everywhere) 3,890 paterae; seed 86 (a still lid) a giant on its bulge and its
  shields round it.
- **Not yet**: fields of small vents (cinder cones, maars where wet, rows along faults), tuyas where ice lay, flood basalts and their traps, hot
  springs and geysers, mud volcanoes, the ash downwind and fresh lava's black (the 3D planet's colours), back-arc basins, a hot spot's bend where
  its plate turned, coronae; the gate on a volcanic province, the soundscape's eruptions and the plumes from the volcanoes in sight.


## Phase 8: the marks of deep time (done 2026-12-09)

TERRAIN_RULES 3.9, each where its conditions meet (the owner's decision 11). The owner (2026-12-09): "Commit, and do phase 8".

- **Worked out once with the first level** (camera/marks.ts `marksOf`), from its history (shared history.ts), its water, its climate (Köppen's
  classes), its plates and its wind; kept in the plan (`MapPlan.marks`, and what the finer levels read: `benches`, `mantle`); shown in the 3D planet
  viewer as step 15, "Its deep time" (where each lies, how many), and under the pointer.
  1. **Terraces**: on a world whose sea fell (a quarter of its ice ages' fall, or some of its seas' long phase's: 10 to 40 m a step), by every river
     of 50 m³/s and more, the first 4 steps up its valley's sides; none in a glacier's valley nor a canyon.
  2. **Raised beaches**: the land within 2 cells of the sea its last ice sheets lay on: level benches from the sea to 100 m (mild) or 300 m (strong).
  3. **Old shorelines**: round each dry closed basin's lake on a world with ice ages: its old level 30 to 300 m higher (never over its rim), all the
     basin it covered, 3 benches.
  4. **Loess**: 90 m from each cell of its old ice's edge, 25 m from each desert cell (a million km² of desert at least), laid downwind over 8
     cells where plants hold it, up to 300 m; in the first level's heights too (higher, a little cooler, smoother); its ground a pale yellow-brown
     (the water's third number under 0, `LOESS_SHOWS`: globeGlsl.ts groundAt, system/surface.ts).
  5. **Inselbergs**: a continent's crust 1,500 km and more from its plates' edges, Köppen's A, Cw or Cfa, low and flat: a lattice of domes 50 to
     400 m high, some 12 km apart.
  6. **Canyons**: a river of 500 m³/s and more across land over 800 m high (1,500 until the land came down to the Earth's height, 2026-12-12:
     docs/terrain/2.13-land-over-the-sea.md) under less than 400 mm of rain, 2 cells in a row at least, **where its fall lets it cut 250 m and more**:
     its valleys made once with every river that might, then with those alone (valleys.ts `canyon`: its bed down to its fall, 1,800 m at most; walls
     at 50°, no floodplain), their walls in steps of 100 to 150 m. 0 to 11 rivers a world on 20 seeds, 180 to 1,800 m deep.
  7. **A dried sea's gorges**: `History.mayHaveDried`, a sea cut off from the ocean (0.2 to 15 % of all sea cells), its shores under 500 mm of rain:
     its rivers' mouths cut 600 to 2,000 m under it (valleys.ts `dried`). None among the 20 seeds looked at: tested from facts made for it.
  8. **Megafloods**: strong ice ages; three in ten of the rivers of 150 m³/s and more the old ice's edge crossed: 5 cells down them scoured (bare
     rock: the water's gravel) and cut by dry channels up to 60 m.
- **Drawn by the finer levels**, on the processor (globeMap.ts tileOf) and the graphics card (tileGlsl.ts) by the same five rules: the loess with
  its gullies (cells under 1.6 km), a valley's steps (each piece of a river carries its step: `Chord.step`; where a tread is as wide as a cell and
  the valley has cut a step's height at least), the benches (cells under 2 to 6 km; fading out at the edge of their first-level cells), the
  scablands' channels, the inselbergs. On 20 seeds: terraces on 10 worlds, raised beaches and old shorelines on 5, loess on 16, inselbergs on 10,
  canyons on 9, megafloods on 2.
- **The card against the processor** (tileCompare.ts, worlds with each mark, tiles over their thickest loess, their domes, beaches, shorelines,
  canyons and scablands): millimetres to centimetres on average. The first valley steps jumped at a valley's rim (land just inside it dropped a
  whole step): the two makers disagreed on 3 % of such cells, which is how it was found; they now come in with the valley's depth.
- **Not yet**: a megaflood's dry fall and giant ripples, a canyon's side canyons (its tributaries keep their own valleys), the cold's and the
  desert's small marks (screes, yardangs: the near land's, GROUND_PLAN); a mark's ground under one's feet in Play in 3D.


## Checked against the rules (2026-12-10)

The owner (2026-12-09): "check that we comply with TERRAIN_RULES.md and that the TERRAIN_PLAN.md is done". Phases 1 to 8 are done, phase 9 is not
started; where the code departs from the rules, and what of them is not started, is TERRAIN_RULES section 14. Mended that day ("fix the five"):
- **A giant's moon's tides in its volcanoes' heat** (2.2's Q; `globeMap.ts` `heat`): seed 114, a living moon with plates, has 7.5 times its
  rock's own heat, and hot spots to match.
- **The tropics' edge held to 90°**, not 75° (4.3; `climate.ts` `tropicsOf`): a slow spinner's one cell reaches its poles, its dry belt there.
  With the tides, some one world in four moved (giants' moons, slow spinners, locked worlds); the 3D world's own (seed 3000) did not.
- **A stored copy of seven worlds' maps** (section 9; `camera/mapDigest.ts`, test/terrainStored.test.ts): one of every regime, plates twice
  (the 3D world's own and a giant's moon), made small (32 cells a face): their first level, what their finer levels are made from (their rivers'
  beds and patterns, their lake districts, their marks) and up to five finer tiles each. A change meant to move the land stores it anew
  (`npx.cmd vitest run web/test/terrainStored.test.ts -u`). Measured in Node, Chrome and Floorp: the same sums for all seven; at the game's 96
  cells, seed 114 the same in all three, seed 3000 the same in Node and Floorp and one cell of 55,296 a tenth of a degree colder in Chrome (a
  value on a rounding's edge). The viewer's "Its inner heat" row counts the tides too (it left them out).
- **Each plate's pole on stream 2003** (the owner: "go for stream 2003", once told it moves every world with plates): it was drawn on 2002,
  between its centres, and each of a pole's three numbers had a speed of its own, which turned it off its pole; now one speed a plate.
  Centres, weights and which plates carry continents are as they were; where plates close and part is not, so every world with plates has new
  ranges, rifts, coasts and rivers. Seed 3000: sea level 941 m under its raw heights (737 before), 3 % less land, 526 river mouths (575).
  Play in 3D's gate, placed by phase 6's rules, moved from woods at 8° S by water to a salt flat at 21° S, 1,225 m up.


## Phase 9: water at one's feet

The trial's near land: a river or a lake by the gate drawn as the land round it is (its surface, its banks, its sound through the place), and the
far land's water meeting it. Done for the water the map has (docs/biomes-plan/12, 2026-12-15) but for its sound: a river's and a lake's shore are heard
only in one's steps.


## The owner's decisions (TERRAIN_RULES section 13)

- **Carving in one pass** (decision 10): "Do a one pass, but make it good": the flood's ties broken the same everywhere, lakes filled to their
  outlets, the carving from real uplift and rock, hills from their rivers at the slope their rock holds.
- **The rare marks of history** (decision 11): wherever a world's conditions make them.
- **Relief real from space too** (decision 3): never drawn higher; the 3D globe's and far land's shading took its slopes 1.6 times steeper from
  space, now as steep as they are (2026-12-09).
