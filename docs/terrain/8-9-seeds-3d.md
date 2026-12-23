# Terrain rules: seeds, and how the 3D game carries it (8, 9)

Part of the terrain rules: [the index](../TERRAIN_RULES.md) says which section is in which file; the [S…] are in [sources.md](sources.md).

## 8. Seeds

The rules' draws come from **new streams of their own**, so nothing anyone has changes and adding one never moves another (as `random.ts` and
`system.ts` say). The salts in use today stop below 1,000; these take 2,000 to 2,099:

| Stream | What it draws |
|---|---|
| 2001 | Water inventory `W` within its range |
| 2002 | The plates' count factor and centres |
| 2003 | Each plate's pole of motion |
| 2004 | `c_max`, which plates carry continents, where on them |
| 2005 | The supercontinent phase |
| 2006 | Whether a world's belts are mostly young or mostly worn (each belt's own numbers are places' hashes: Rust, `map/belts.rs`) |
| 2007 | Hot spots, giant shields |
| 2008 | Flood basalts |
| 2010 | The system's bombardment factor |
| 2011 | Each province's rock among the possible |
| 2012 | Ice ages: none, mild, strong (only for a world in an icehouse, 3.9) |
| 2013 | The long phase: seas high or low, whether a closed sea once dried (3.9) |
| 2014 | The planet's orbital eccentricity (4.7, pass 1) |
| 2020 | The planet's real spin |
| 2021 | A locked world's sun: over which of its longitudes it stands (4.5) |
| 2030 | The gate's place among the fitting ones (section 0) |
| 2041 | A giant's moon's orbital eccentricity, for its tides (in the code: calendar.ts `giantTides`) |
| 2050 to 2055 | Salts of the places' hashes (below): ranges' ridges and valleys (2050), the climate's marks (2051), rivers' shapes (2052), lakes (2053), each volcano (2054), what goes round volcanoes (2055) |
| 2056 to 2058 | Salts of the places' hashes: mountains' features (2056), plants' patches and disturbances (2057), dry lands' patterns (2058) (the code's volcanoes took them first: the land up close draws 2090 to 2093 instead) |
| 2090 to 2099 | The land up close (docs/LAND_UP_CLOSE_PLAN.md, 2026-12-11, the owner's D5): mountains' features: cirques, cones, cornices, avalanche paths (2090); plants' patches, ages and tree islands (2091); dry lands' patterns (2092); the ground's choosing field (2093); 2094 to 2099 kept for it |
| 2110 to 2123, 2130 to 2141 | How a braided river parts into threads, and how the rivers near one bend (riverBends.ts `THREADING`, `BENDS`), two numbers a size |
| 2022, 2023 | How high its continents' insides stand over its sea: the plateaus' and lowlands' noise, two sizes of it (2.13) |
| 2024 | Where reefs grow on its coasts (2.14) |
| 2025 | Its older plates, whose edges that met are its old belts (Rust, `map/belts.rs`) |
| 2025 to 2029, 2040, 2042 to 2049, 2059 to 2089 | Kept for the rest |

**As the code draws them** (2026-12-10; the table above is the rule, this is what is there): 2001, 2004, 2007, 2012, 2013, 2014, 2020, 2030 and 2041
as the table says. 2002 also gives the land's noise its salt (its first draw: since 2026-12-12 each world reads its crust's noises in a place of its own
by it, globeMap.ts `ownSalt`; before, all read them in the same one, and had the same bays) and each big plate its weight. 2003 each plate's pole and how fast it
turns, one speed a plate (since 2026-12-10, the owner's word: they came from 2002, between its centres, and each of a pole's three numbers had a speed
of its own, which turned it off its pole; every world with plates moved). 2006 is drawn once a world (its ranges young or worn), not once a belt
(section 14). 2005, 2008, 2010 and 2011 are not drawn: their rules are not started (section 14). The places' salts. A number used twice is used by a
hash or a noise of another kind, but for marks.ts's, shapes.ts's and the lake districts' cell hashes, which are one formula a number apart
(`markHash(c, n + 1)` is `hashOf(c, n)`): there no cell has both uses (a canyon's cell flows on, a mouth's does not; a lake's or a sea's cell has no
river's shape; the domes' and the districts' cells are other lattices'). 2050 the way a place's water runs a little aside of the steepest (water.ts);
2022 and 2023, further along by the world's seed, its continents' plateaus and lowlands (globeMap.ts `standAt`); 2051 the marks of deep time's base
(marks.ts `markHash`: it draws 2054, 2057 to 2059 and 2071 to 2075); 2052 and the few after it rivers' wandering and their mouths' ragged edges
(valleys.ts, shapes.ts; shapes.ts `hashOf` up to 2058, 2061 for a fan's size and 2072 to 2076 for a delta's fingers), 2052 and 2053 also the sea's
swirls and eddies and, further along the same noise by the world's seed, the bends of its rain belts (globeMap.ts); lake districts' lakes on 2053,
2084 and 2115 and the four after each, a scale each (shapes.ts `districtLake`: the last past the 2,099 these rules keep); 2053 and after it the map's
readings aside (globeMap.ts); 2054 arcs' and rifts' volcanoes, 2056 the arcs' segments, 2057 seamounts, 2058 a flooding lid's small shields
(volcanoes.ts); 2055 and 2063 and after them lake districts' edges and islands, 2064 a tidal mouth's islands (shapes.ts); 2070 and after it low coasts
(globeMap.ts); 2081 loess's gullies, 2083 scablands' channels (marks.ts). None of 2055's own rule (what goes round volcanoes) is started.

**What lies at a place** (a crater, a volcano, a dune field's ridges, a boulder) is never drawn in a running sequence, which streaming would make
depend on where the player went first: it comes from a hash of the planet's seed, a salt and the place's cell (a cube-sphere's face, level, column and
row; integers only), so every player finds the same thing at the same place, whatever way they came. Bigger things first (a cell at a coarse level holds
the big craters, finer levels the smaller), each level reading what the coarser one put.

## 9. How the 3D game carries it

The planet in four levels, each from the one above, all pure, all from the seed:

1. **The world's facts** (shared, once): age, heat, regime, water, spin, plates' count (sections 2 and 4). Microseconds.
2. **The global map** (a worker, once a world): a cube-sphere of six faces, some 128 × 128 cells each (about 100,000 cells, some 80 km on an Earth):
   plates, crust, uplift, heights, sea level, the climate's warmth and rain, rivers on the coarse cells (3.10's passes: uplift, the priority
   flood, the flows, the carving), lakes (3.11), biomes, provinces, rocks. Laid out as a texture
   the globe's shaders read (`globeGlsl.ts` works out its land by noise at every pixel today: reading a map is cheaper). Proposed budget: under a second
   in a worker on arriving; the page never waits on it (GROUND_PLAN: "built in a worker").
3. **The region** (a worker, on demand, round the eye): cells of some 1 km over a few hundred km: the global map's heights refined by noise shaped by
   the landform the map says is there (a fold belt's ridges along its strike, a shield's smooth flanks, a dune field's ridges), rivers refined, craters
   and volcanoes placed by their cells' hashes. As the trial makes its pieces today (`land.ts`, 40 m pieces), but off the page's thread.
4. **The ground** (GROUND_PLAN's phase 1 and after): metres round the eye: its materials, stones, plants, water, under the same rules (3.7).

Rules for it:

- **The same for everyone**: decisions are taken on rounded values (heights to the centimetre, climates to a tenth of a degree), so the last bit of a
  browser's `Math.exp` or `Math.sin` never tips a river one way in one browser and another in the next (JavaScript leaves those functions' last digits
  to each engine). No long chaotic simulation (no erosion run for thousands of steps): a few passes at most, each rounded. A test runs the map in Node
  twice and compares; another compares it with a stored copy of a few worlds' maps, so a change that moves the land says so.
  *Done: web test/cameraMap.test.ts (twice) and test/terrainStored.test.ts (2026-12-10: seven worlds, one of every regime and plates twice, the 3D
  world's own and a giant's moon; made small, 32 cells a face where the game's first level is 96; their first level, what their finer levels are
  made from and up to five finer tiles each, in sums and plain figures, camera/mapDigest.ts). Measured that day in Node, Chrome and Floorp (another
  engine): the same sums for all seven. At the game's 96 cells, two worlds compared: seed 114 the same in all three; seed 3000 the same in Node
  and Floorp, and in Chrome one cell of its 55,296 a tenth of a degree colder (−10.4 against −10.3 °C: a value on a rounding's edge, the engines'
  own functions a last digit apart). So rounding alone does not make it the same for everyone, nor do the finer tiles made on the graphics card:
  section 14.*
- **The gate last**: the gate's place (section 0) is chosen at level 2, from what the map has made; levels 3 and 4 round it give it its mount,
  rock and ground. Nothing round it is changed for it.
- **Real heights everywhere, from space too** (the owner's decision 3: "from space a planet should look accurate and respect its relief, no x times
  higher"): the heights are the rules' own (a 9 km peak / g) at every distance, never drawn higher. From orbit real relief is small against a planet
  (Everest is a 700th of Earth's radius): what shows it there is what is true of it, the light (low sun shadows along the terminator, ranges' lit
  and shaded slopes), the snow on the peaks, the colours of the climate zones by height, the coasts. The globe's outline and its shading are the
  map's real heights; nothing is scaled for the eye.
- **The same land at every quality level**: the global map decides the coasts, rivers and lakes for everyone; so its size is one number for all, never
  a setting (two players on two quality levels must walk the same world: GROUND_PLAN's other players). Quality levels only change how much detail
  is drawn and how far (section 13, decision 9).
- **The art**: each province a few flat tones; edges by height, slope and climate, never by a noise's contour lines.
- **What grows looks the same at every distance** (the owner, 2026-12-14, decision 12): each grass type and each tree has its own far forms,
  made from it, never another's: a grass type its own cards, its blades gathered into them and the cards into fewer, larger ones the farther off;
  a tree its own octahedral impostor, the trees then gathered together into chunks the farther off, as the grass is. Its leaves' colour and its
  accents (heads, straw, flowers, fruit, autumn colours) go with it through every level, in its season.
- **Cost**: inside GROUND_PLAN's room (its "Biomes: more plants, kinds of ground, relief", 1.5 ms a frame): the maps are made in workers and only read
  on the graphics card; measured on the bench at each step.

**The 2D scene is put aside** (the owner's decision 5): it keeps today's recipe by biome (`terrain.ts` `recipe`) with section 10's fixes, and reads
the gate's environment as section 0 gives it. Reading the map (its ranges sliced from levels 2 and 3 at their distances) is for later, if ever.
