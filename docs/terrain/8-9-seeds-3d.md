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
| 2006 | Each mountain belt's age |
| 2007 | Hot spots, giant shields |
| 2008 | Flood basalts |
| 2010 | The system's bombardment factor |
| 2011 | Each province's rock among the possible |
| 2012 | Ice ages: none, mild, strong (only for a world in an icehouse, 3.9) |
| 2013 | The long phase: seas high or low, whether a closed sea once dried (3.9) |
| 2014 | The planet's orbital eccentricity (4.7, pass 1) |
| 2020 | The planet's real spin |
| 2030 | The gate's place among the fitting ones (section 0) |
| 2041 | A giant's moon's orbital eccentricity, for its tides (in the code: calendar.ts `giantTides`) |
| 2050 to 2055 | Salts of the places' hashes (below): ranges' ridges and valleys (2050), the climate's marks (2051), rivers' shapes (2052), lakes (2053), each volcano (2054), what goes round volcanoes (2055) |
| 2056 to 2058 | Salts of the places' hashes: mountains' features (2056), plants' patches and disturbances (2057), dry lands' patterns (2058) |
| 2040, 2042 to 2049, 2059 to 2099 | Kept for the rest |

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
- **Cost**: inside GROUND_PLAN's room (its "Biomes: more plants, kinds of ground, relief", 1.5 ms a frame): the maps are made in workers and only read
  on the graphics card; measured on the bench at each step.

**The 2D scene is put aside** (the owner's decision 5): it keeps today's recipe by biome (`terrain.ts` `recipe`) with section 10's fixes, and reads
the gate's environment as section 0 gives it. Reading the map (its ranges sliced from levels 2 and 3 at their distances) is for later, if ever.
