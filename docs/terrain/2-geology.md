# Terrain rules: its geology (2.1 to 2.11)

Part of the terrain rules: [the index](../TERRAIN_RULES.md) says which section is in which file; the [S…] are in [sources.md](sources.md).

## 2. Its geology

### 2.1 Age

- **Says**: a planet is as old as its star, give or take a few tens of million years.
- **Numbers**: `age = star.age` (Gyr), held to 0.05 at least. A white dwarf's planets are its forebear's (its `age` is that already). A pulsar's are
  second-generation, made from what fell back after the explosion: as old as the pulsar.
- **From**: `Star.age`. **Seeded**: no draw. Of 6,000 seeds today, 10 % are under 1 Gyr, 25 % 1 to 3, 30 % 3 to 6, 34 % over 6.

### 2.2 Inner heat

- **Says**: a rocky world is heated from inside by the decay of uranium, thorium and potassium and by its first heat, which both fade with time; and by
  tides where a giant or a close dim star kneads it. Heat drives everything that makes new land: volcanoes, rifts, plates.
- **Numbers**: Earth loses about 47 TW, some 0.09 W/m² [S5]. Heat made per kilogram of rock is about the same everywhere, so the flow per square
  metre grows with mass over area, that is with g:
  `q_inner = 0.09 W/m² × g × exp(−0.25 × (age − 4.5))` (Earth's heat production was about twice today's 3 Gyr ago).
  Tides: Io gives off some 2 to 3 W/m², Enceladus's warm south some 0.1 to 0.2 W/m² locally, Europa a few hundredths [S6]. Proposed:
  `q_tide = 0.3 W/m² × tidalHeat` (0.03, 0.14, 0.3), and Io's 2.5 W/m² only for a hostile airless or thin-aired rocky world with `tidalHeat` 1 (a
  "heat-pipe" world, 2.3); plus `orbit.tides` × the warmth's share for worlds kept warm by a dwarf's tides.
  **Q** = (q_inner + q_tide) / 0.09: the heat against Earth's.
- **Small worlds go cold**: a body's volcanism dies once its interior has cooled, sooner the smaller it is. A rough fit to the Moon, Mercury and Mars:
  active for about `3 Gyr × (R / 0.3)²` after it formed (the Moon some 2.4 Gyr, Mars far longer; Mercury ended sooner, a quirk of its huge core).
  Past it, and with no tides, a world is **dead**: no volcano younger than that.
- **From**: g, R, age, tidal heat. **Source**: [S5], [S6], [S1]. **Seeded**: no draw.

### 2.3 How its crust moves: the regime

- **Says**: a world's outer shell either breaks into plates that sink back into the mantle (Earth), or stays one rigid lid over a convecting mantle,
  volcanoes poking through it (Mars, Mercury, the Moon), or turns over now and then in floods of lava (Venus), or is so heated that lava pours out
  everywhere at once (Io). Water matters most: it weakens the rock so plates can break and bend down, and it makes granite, so continents [S1][S2][S3].
  Whether big worlds have plates more easily or less is still argued [S1][S2]; the game takes the middle way: size helps up to a point, water decides.
- **Rules** (the first that holds):
  1. **Heat-pipe** (Io): Q ≥ 20. No plates, no craters, lava everywhere.
  2. **Dead**: core solid, or past its active time (2.2), and no tides: no volcanism younger than its active time.
  3. **Plates**: mantle convecting (`core` molten), liquid water at the surface (the air holds water vapour, H₂O ≥ 0.0005, and the mean warmth is
     between −30 and 60 °C, or the world has seas, 2.4), mass between 0.3 and 6 Earths, surface under about 120 °C, age over 0.3 Gyr.
  4. **Episodic lid** (Venus): convecting, big (mass ≥ 0.5), but dry or too hot for plates: a lid that floods over every few hundred million years,
     so every place is about the same age.
  5. **Stagnant lid**: the rest that still convects: one lid, a few great volcanoes, rifts and wrinkle ridges.
  6. **Ice shell** (a Titan, and any icy world): an ice crust over water or soft ice; its own volcanoes of water (cryovolcanism) where heated.
- **From**: core, mass, air, warmth, age, Q. **Source**: [S1], [S2], [S3], [S4], [S6]. **Seeded**: no draw (the regime is a consequence).
- Today `system.ts` sets `tectonics` from a molten core and the mass (or a volcanic biome) alone: of 6,000 seeds, 4,960 have plates, 240 of them with no
  water at all (section 10).

### 2.4 Water

- **Says**: how much water a world has at its surface sets how much of it is sea. On a world with plates, water also goes down into the mantle with
  the sinking plates and comes back up at volcanoes; heavier worlds keep more of it down (the sea floor's pressure grows with g), so even a wet
  super-Earth keeps land showing as long as its water is under about 0.2 % of its mass [S7].
- **Numbers**: the inventory as one even layer over the whole world, `W` (km). Earth's oceans would cover it 2.6 km deep. Drawn by seed in a range by
  the world:

  | World | W, km |
  |---|---|
  | Living and wet (forest, jungle, beach, swamp, taiga, heath, alien) | 1.5 to 4 |
  | Living and dry (desert, savanna, mediterranean, plains, saltflat) | 0.4 to 2 |
  | Cold (tundra, ice with breathable air) | 1 to 3 (much of it as ice) |
  | Under the sea (`undersea`) | 4 to 15: an ocean world, few islands or none |
  | Hostile Martian (desert, saltflat, rocky thin air) | none liquid; polar caps a few to 30 m; old shorelines and valleys if age > 3 |
  | Titan (hostile ice) | methane: lakes and seas round the poles, about 1 % of the surface |
  | Airless, volcanic hostile, crystal hostile | 0 |

  On a world with plates, `W` is shared out as Cowan and Abbot say: divided by about √g (heavier, more down below).
- **Sea level** is then where the seas' volume fills the land's lowest parts: the heights of the global map (section 9) sorted, filled from the bottom
  until their volume is `W` × the world's area. The sea's share is a result, never drawn. (In the code with plates: the share first, then the
  continents spread and the ocean floors made as deep as hold that water, [2.14](2.14-coasts.md).)
- **From**: the biome's humidity, the air, g, the regime. **Source**: [S7], [S8]. **Seeded**: stream 2001.

### 2.5 Crust: continents and ocean floors

- **Says**: plates make two kinds of crust. Ocean floor is thin (about 7 km), dense basalt, young (none older than some 200 million years on Earth:
  it sinks back). Continents are thick (about 35 km), light granite, old, unsinkable, grown over billions of years where wet crust melted again
  above sinking plates. Being light, continents float high: their tops some 4.5 km above the ocean floors, whatever the gravity (isostasy).
  Without water there is no granite, so no continents [S3].
- **Numbers** (plates): continental crust covers `c = c_max × (1 − exp(−age / 1.5))` of the world, `c_max` 0.25 to 0.5 by seed (Earth 0.4, the land
  only 0.29 because the sea floods the continents' edges, the shelves). Earth's heights are two-peaked: the land at about +0.8 km on average, the sea
  floor at about −3.7 km [S8] (how high the land stands over its sea, whatever its water: 2.13, [its own part](2.13-land-over-the-sea.md)). The sea
  floor deepens as it ages and cools: about `2.5 km + 0.35 km × √(age in Myr)`, from the ridges' 2.5 km to some 6 km [S9]. How a continent's crust
  ends, and what its rivers build on that edge, is each coast's own: [2.14](2.14-coasts.md).
- **Without plates**: one kind of crust, basalt, its heights one-peaked (Venus: most of it within a kilometre of its mean). A small airless world that
  was once molten all through keeps a light, bright crust that floated on its magma ocean (the Moon's highlands), dark lava plains in its great basins
  (its seas, "maria"). Mars has a two-faced crust: high old south, low smoother north.
- **From**: regime, age, water. **Source**: [S3], [S8], [S9], [S1]. **Seeded**: stream 2004 (`c_max`, where the continents are).

### 2.6 Plates

- **Says**: on a world with plates, the land's great lines follow their edges. Where two meet head on, mountains; where they part, rifts and ridges;
  where they slide past, faults with little relief. Continents gather into one and split again over hundreds of millions of years.
- **Numbers**: major plates `N = round(7 × R² × u)`, `u` 0.7 to 1.4 by seed, held to 3 to 16, plus as many smaller ones again (Earth: 7 major, some 8
  minor, many small). Each plate a region of the sphere round a seeded point (a Voronoi cell, its edges warped so they are never straight), moving
  round its own seeded pole at 1 to 10 cm a year (only the direction is used: which edges close, which open).
  - **Ocean meets continent**: a trench offshore, a cordillera on the coast (the Andes: 200 to 400 km wide), a line of strato-volcanoes 100 to 300 km
    inland of the trench.
  - **Ocean meets ocean**: a trench and an arc of volcanic islands (Japan, the Aleutians).
  - **Continent meets continent**: the highest range and a plateau behind it (the Himalaya and Tibet: 1,000 km wide, its plateau some 5 km high).
  - **Parting in an ocean**: a mid-ocean ridge, 2 to 3 km over the abyss, 1,000 to 4,000 km wide, cut by faults across it.
  - **Parting in a continent**: a rift valley, lakes in it, volcanoes beside it (East Africa).
  - **Old closed edges** (seeded among the continents' insides): worn ranges, the older the lower (the Appalachians, the Urals).
  - **Supercontinent phase** by seed: gathered (one great continent, dry inside) to scattered (many, more coasts, wetter).
- **From**: regime, R, age. **Source**: [S9], [S1]. **Seeded**: streams 2002 (count, centres), 2003 (poles), 2004 (which are continents), 2005 (phase).

### 2.7 How high, how deep: gravity

- **Says**: rock can only bear so much weight before it flows; the highest a mountain can stand goes as 1 over g. Mars, at 0.38 g, has Olympus Mons,
  21 to 22 km over its plains; Earth's highest from its base is Mauna Kea's 10 km [S10]. Erosion also caps ranges well before that on wet worlds.
- **Numbers**: the highest peak a range can reach `H_max = 9 km / g`, a great shield volcano `H_shield = 9.5 km / g` (Mars: 25 km; the Moon's low
  gravity would allow more, but it lacked the lava). An active range on a wet world stands at most at 0.8 `H_max`; its relief then wears down by
  `exp(−t / τ)`, `τ` some 150 Myr where it rains much, 500 Myr in a dry world, 2 Gyr with no rain at all (and never on an airless world).
  The depths (sea floors, basins) hardly depend on g: they come from crust thickness and heat (2.5).
- **From**: g, the range's age, rain. **Source**: [S10], [S9]. **Seeded**: each belt's age by stream 2006.

### 2.8 Volcanoes

- **Says**: what erupts, how much and what it builds depend on the heat (Q), the regime and where on it.
- **Numbers**:

  | Where | What it builds | How many, how big |
  |---|---|---|
  | Plates, above sinking edges | Strato-volcanoes: steep cones of lava and ash, 1.5 to 3.5 km over their base / g, craters, now and then a collapsed caldera | One every 50 to 100 km along an arc |
  | Plates, hot spots (plumes under a moving plate) | Chains of shield volcanoes, the youngest active, the older ones worn and sunk into atolls downstream | Earth has some 40 to 50; `≈ 45 × R² × Q` |
  | Plates, rifts and ridges | Fissures, small cones, lava fields; the ridges underwater | Along every parting edge |
  | Stagnant lid | A few giant shields on broad bulges (Tharsis), lava plains, small shield fields | 1 to 5 giants; small shields by thousands |
  | Episodic lid (Venus) | Lava plains everywhere, tens of thousands of small shields, some great shields, crowns of fractures ("coronae"), folded highlands | Venus: about 85,000 edifices, 99 % under 5 km across [S11] |
  | Heat-pipe (Io) | Lava lakes, flat calderas ("paterae"), plumes, flows over everything; no craters | Io: some 400 volcanoes |
  | Ice shell | Cracks, ridges, smooth plains of frozen water, geysers, chaotic broken plates of ice | Where heated |
  | Flood basalts (any convecting world, rarely) | Plains of stepped lava sheets hundreds of km wide ("traps") | 0 to 3 a world, by seed, more if young |

  How many are still **active** scales with Q and falls with age; a dead world's are all extinct (worn, cratered by its age). A lava's look: basalt
  fluid, broad shields and smooth or ropy flows (pahoehoe) or rough clinker (aa), black when fresh; sticky lavas (above continents' edges) steep cones,
  domes and ash.
- **The volcanic biome**: today any world may be "volcanic". The rule: its gate stands on a volcanic province of its world (a hot spot, an arc, a rift,
  a heat-pipe world, a flood basalt), so the province exists, whatever the rest of the world is; a lava world's lava needs Q ≥ 3 or the province to be
  a hot spot's active centre.
- **In depth**: where each kind stands, how many, their shapes, ages and what goes round them, in 2.12.
- **From**: Q, regime, age, plates. **Source**: [S11], [S6], [S9], [S1]. **Seeded**: streams 2007 (hot spots, giants), 2008 (flood basalts); each
  edifice by its cell's hash (section 8).

### 2.9 Craters

- **Says**: every world is hit, at a rate that was huge in its first 700 million years and has been steady since. Old surfaces are covered; young ones
  (fresh lava, sea floors) are not; air stops small bodies; water, ice, wind and life wear craters away; and on airless worlds small craters reach an
  equilibrium where each new one erases an old one.
- **Numbers**:
  - **How many**: on a surface of age `T` (Gyr), craters over 1 km per km² (the Moon's chronology, Neukum et al.) [S12]:
    `N1(T) = 5.44e−14 × (exp(6.93 T) − 1) + 8.38e−4 × T`. So 0.0008 per km² for 1 Gyr, 0.005 for 3.5 (the Moon's seas), 0.06 for 4 (its highlands).
    Larger ones fall off as `D⁻²` (km) up to some tens of km, rarer beyond; smaller ones as `D⁻³`, until the equilibrium: never more than about
    `0.08 / D²` per km² (some 5 % of the craters a surface could hold packed edge to edge). Other systems' bombardment is unknown: a seeded factor
    0.3 to 3 (stream 2010), a white dwarf's or a pulsar's worlds at the low end.
  - **Surface age** `T` = the world's age, except where something renewed it: plates' sea floors 0 to 0.2 Gyr, their continents patchy 0.1 to 3,
    episodic lid 0.3 to 0.8 (one age for all), heat-pipe 0, stagnant lid 3 to 4 in its old crust and younger on its lava plains, ice by its activity.
  - **Air** (its column, `m = pressure / g`, Earth 1): craters smaller than `D_min` hardly form. Airless: none filtered. Mars (0.016): down to metres.
    Earth (1): few under 100 m. Titan (about 10): few under a few km [S13]. Venus (about 100): none under 2 to 3 km, few under 20 [S13]. Between, by
    `log m`.
  - **Wear**: a crater of diameter D lasts about `τ(D) = D / erosion rate`. Earth's land wears some 0.05 mm a year on average, a mountain's ten times
    more; Mars today a thousand times less; an airless world only by the dust of micrometeorites (a 100 m crater softens over a billion years). The
    craters seen are those made within `min(T, τ(D))`.
  - **Shapes**: simple bowls, as deep as a fifth of their width, a raised rim, ejecta out to about one diameter; complex above
    `D_sc ≈ 3 km / g` (the Moon 18 km, Mars and Mercury 8, Earth 3; ice about half) [S14]: a flat floor, terraced walls, a central peak; past some ten
    times that a ring of peaks; past thirty, basins with rings. Fresh ones on an airless world are bright with rays for about a billion years, then
    darken (2.11). On ice, softer and flatter, the oldest ghosts ("palimpsests").
- **By the world's conditions** (the owner's decision 8): the rules above give each world its own count: a moon more (a giant's gravity draws
  comets and debris onto its moons: the rate times 2 to 4, more on the side facing its way round, an estimate; its old ice or rock surfaces keep them),
  an airless or thin-air world most of all, an Earth-like world few (young sea floors, air, water and life wear them) but never none: its largest and
  youngest stay as worn rings, round lakes in old craters, a basin's arc of hills.
- **From**: age, regime, air, g, rain, a giant. **Source**: [S12], [S13], [S14], [S15]. **Seeded**: stream 2010 (the system's rate); each crater by its cell's
  hash, the largest first, so streaming finds the same craters (section 8).

### 2.10 What breaks the rock: the bedrock

- **Says**: the rock at the surface comes from the regime, the crust and the water, not from the biome alone:
  - **Basalt**: every ocean floor, every lid world's plains, every volcanic province, the Moon's seas. The default of a world without plates.
  - **Granite** and its kin: only on continents (plates and water). Domes and tors where it weathers.
  - **Sandstone**: where rivers, deserts or seas laid sand, on any world that has had wind or water for long (Mars has some).
  - **Limestone**: laid in warm shallow seas, mostly by life; only on worlds that have had liquid water seas, and in bulk only with life.
  - **Slate** (and other rock squeezed and heated): in old ranges where plates met.
  - **Quartz** (quartzite, veins): in old ranges; the crystal biome's own province.
  - **Ice** (a new bedrock): the crust of a Titan or an ice moon, hard as rock in the cold.
  - **Anorthosite** (a new one, pale): an airless world's old highlands that floated on its magma ocean.
- **Rule**: each province of the global map gets its rock from where it is (a continent's shield granite or slate, its basins sandstone and limestone, a
  sea floor basalt), the seed choosing among what is possible there. The gate's bedrock (`rockOf`) stays as it is: it is the rock of the gate's
  country (section 0), and the map is made to agree round it.
- **Source**: [S3], [S1]. **Seeded**: stream 2011.

### 2.11 The surface's skin: regolith and weathering

- **Airless**: the rock is ground into regolith by micrometeorites, metres deep (some 4 to 5 m on the Moon's seas, 10 to 15 on its highlands),
  everything soft-edged, grey; the sun's wind and the dust darken and redden it over time ("space weathering"), so fresh craters and their rays are
  brighter [S15]. No dust is blown, nothing is wet. Near a very active star or a pulsar, faster.
- **Thin air (a Mars)**: dust, rocks sand-blasted, rust-red where there is oxygen to rust with even a little, yardangs (wind-carved ridges), dust devils'
  tracks, frost at night.
- **With water**: soils (section 7), screes under cliffs, rounded stones in rivers.
