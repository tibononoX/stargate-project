# The land of every world: rules from geology and climate (the owner's request, 2026-12-09)

"Have a session study geology, geothermal, volcanism, tectonic plates, crust etc, basically anything that helps understand what shapes the surface
of a planet or a moon, and have it make a set of rules to follow to get the most accurate terrain on our planets based on coherent data, all using
our seeding system." Then, the same day: "add biome repartition to that, and if we miss any biomes, or need more sub-biome variants to make it
coherent"; "that needs to take into account the weather, sunlight etc ... really study anything about planets that could help make ours as
realistic as possible"; "focus on the 3d game, even tho the rules and data can apply to both".

**A study and a set of rules.** Section 10's fixes are done (2026-12-09); the rest is not started. It is written for the 3D world (docs/GROUND_PLAN.md, "What the 3D world is
to become": a whole planet, several biomes, streamed round whoever travels; the free camera's globe, `web/src/tuner/camera/globe.ts`), from the
planet as a whole down to the ground under a boot. The 2D scene reads the same model at the gate's place (section 9).

## How to read it

The model runs top-down, as the planetary model does (docs/PLANET_PLAN.md, "the pyramid"):

1. **What a world already has** (section 1): the seed's stars, the body, the air, the warmth, the year, the gate's biome.
2. **Its geology** (section 2): its age and heat, its water, how its crust moves (plates or one lid), its crust, its heights.
3. **What shapes the surface** (section 3): mountains, volcanoes, craters, water, ice, wind, each by its own rules.
4. **Its climate over the whole globe** (section 4): sunlight by latitude and season, the air's belts, rain, winds, rain shadows.
5. **Its biomes, where each lies** (section 5), with the biomes and looks the game still lacks (section 6).
6. **Its colours** (section 7), **its seeds** (section 8), **how the 3D game carries it** (section 9).

Each rule says **what it says**, its **numbers** (with units), **from** what data, its **source** (listed at the end, [S1] and so on) and how it is
**seeded**. Where today's code says otherwise, section 10 lists it and what changing it would take. Section 11 is the order of work, section 12 the test
worlds, section 13 what the owner must decide.

Figures are approximate where science is: a rule gives the range real worlds show, the seed picks within it. "Earth's" values are the yardstick:
g in Earth's gravity, R in Earth's radius, ages in billions of years (Gyr).

## 0. The first rule: no world changes, the gate is placed

Today a world is made **biome first**: `seededPlanet` picks the gate's biome by its star's light, then `seededWorld` makes an air and a warmth that
suit it, and the body follows (`system.ts`). Everything below comes after, from new seed streams of its own (section 8), so **no existing world
changes its biome, look, air, star, warmth, day or gate address**: the geology and the climate are worked out round them.

The gate's biome becomes a **constraint, not a result**: the whole planet is made from its seed, then the gate is put on it where the planet itself
makes the gate's biome, at the gate's latitude (`day.latitude`) or on a locked world at its place towards the sun (`day.locked`). The rule:

- Among the places of the global map (section 9) at the gate's latitude (within 2°), keep those whose biome is the gate's (and its look, where the
  look is a place, not a season: a canyon, a cliffed coast, a frozen sea); take the one the seed picks among them (stream 2030).
- If there is none, the nearest place whose climate is within one step of it (section 5's table) is made the gate's country: its own climate nudged
  over some 100 km, faded into the planet's own beyond (`globe.ts` `home` does this already for the trial: the gate's country blended into the planet
  between 210 and 400 km).
- A canon world (shared `loreWorlds.ts`, `loreFit.ts`) keeps what canon says of it the same way: Abydos's sands are the place its gate stands.

This keeps every promise made to players (their seed is final, and with it their world) and still lets the rest of the planet be whatever its
geology and climate make.

## 1. What a world already has

| Data | Where | What it drives below |
|---|---|---|
| Surface gravity g, radius R, mass, density, iron share, escape speed | shared `system.ts` `PlanetBody` | Mountain heights, crater shapes, plate count, heat, how far a sea spreads |
| Core molten or solid, magnetic field | `PlanetBody.core`, `.magnetic` | Whether the mantle still convects; how much of the star's wind reaches the air |
| `tectonics` (a flag) | `PlanetBody.tectonics` | Replaced by the regime of section 2.3 |
| The star's age (Gyr), kind, activity, light | `stars.ts` `Star` | The planet's age; space weathering; the light plants use |
| Distance, light received, `orbit.tides`, locked | `system.ts` `Orbit` | Tidal heat; the climate's pattern |
| Tidal heat from a giant (0, 0.1, 0.45, 1) | `calendar.ts` `tidalHeat` | Heat flow, volcanism |
| Air: pressure (bar), gases (H₂O, CO₂, CH₄, O₂, SO₂, N₂, Ar), dust, haze, clouds | `environment.ts` `Atmosphere` | Erosion by water and wind, craters filtered, rust colours, the lapse rate |
| Mean warmth and the gate's | `surfaceTemperature`, `gateTemperature` | Ice, permafrost, glaciers, biomes |
| Year: length, tilt, offset | `calendar.ts` `yearOf` | Sunlight by latitude, seasons, the rain belts' swing |
| Day: game minutes, latitude, locked place | `environment.ts` `day` | The gate's place; see section 4.2 for the planet's real spin |
| Biome, look (variant), bedrock, mount, detail | `environment.ts` | The gate's country (section 0); the bedrock of its province |
| Life, habitability | `PlanetBody` | Soils, karst, colours, where plants may grow |
| Storm power, wind, rain rates | `weather.ts` | Erosion strength, dunes |
| Moons and the giant | `moons.ts`, `giant.ts` | Tides, eclipses (the climate barely) |

What is **missing**, and section 2 derives (pure functions, shared, say `geology.ts`): the planet's age, its inner heat, its water inventory, its
tectonic regime, its crust, its volcanism, its surface age, its impact history, its real spin.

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
  until their volume is `W` × the world's area. The sea's share is a result, never drawn.
- **From**: the biome's humidity, the air, g, the regime. **Source**: [S7], [S8]. **Seeded**: stream 2001.

### 2.5 Crust: continents and ocean floors

- **Says**: plates make two kinds of crust. Ocean floor is thin (about 7 km), dense basalt, young (none older than some 200 million years on Earth:
  it sinks back). Continents are thick (about 35 km), light granite, old, unsinkable, grown over billions of years where wet crust melted again
  above sinking plates. Being light, continents float high: their tops some 4.5 km above the ocean floors, whatever the gravity (isostasy).
  Without water there is no granite, so no continents [S3].
- **Numbers** (plates): continental crust covers `c = c_max × (1 − exp(−age / 1.5))` of the world, `c_max` 0.25 to 0.5 by seed (Earth 0.4, the land
  only 0.29 because the sea floods the continents' edges, the shelves). Earth's heights are two-peaked: the land at about +0.8 km on average, the sea
  floor at about −3.7 km [S8]. The sea floor deepens as it ages and cools: about `2.5 km + 0.35 km × √(age in Myr)`, from the ridges' 2.5 km to some
  6 km [S9].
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
- **From**: age, regime, air, g, rain. **Source**: [S12], [S13], [S14], [S15]. **Seeded**: stream 2010 (the system's rate); each crater by its cell's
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

## 3. What shapes the surface, place by place

### 3.1 Water: rivers, lakes, coasts

- **Says**: rain that is not evaporated runs down the steepest way, gathers into streams, then rivers, which cut valleys and carry the land to the sea or
  to a closed basin. A river grows longer with the land it drains: Hack's law, length about `1.3 × A^0.6` (km, A in km²). Valleys are V-shaped where
  rivers cut, flat-floored where they wander and flood; rivers meander on flat land (bends about ten widths long), fan out at mountain feet (alluvial
  fans), build deltas at calm coasts. A basin with no way out (a desert's, behind ranges) fills to a salt lake or dries to a salt flat.
- **Numbers**: runoff = rain − evaporation (section 4); a river shows where it drains over 100 km² in a wet land, 1,000 km² in a dry one; wadis,
  dry most of the year, in deserts. Lakes where ice scoured the land (3.2), in rifts, in craters, behind lava flows, and thousands in thawed
  permafrost.
- **Other liquids**: Titan's rivers and seas are methane and ethane; its land is carved by them the same way, more slowly.
- **Coasts**: rocky and cliffed where land rises or waves are strong (westerly storms), sandy where rivers bring sand, muddy and marshy in calm deltas
  and estuaries; fjords where glaciers met the sea (high latitudes with mountains); coral reefs and atolls in warm clear shallow seas where life builds.
- **Source**: [S16], [S9]. **Seeded**: by the global map (section 9), no draw.

### 3.2 Ice: glaciers and ice sheets

- **Says**: snow that does not melt in summer becomes ice; on land it flows as glaciers and ice sheets. They carve U-shaped valleys, cirques, sharp
  ridges and horns, scour lakes, leave moraines and drumlins; where they reach the sea, fjords. A sheet over a whole region (Antarctica) is a
  white dome some 2 to 4 km thick, flat inside, its edges glaciers between mountains.
- **Numbers**: ice stays above the line where the summer's mean is about 0 °C (the equilibrium line), which follows the lapse rate (4.6); an ice sheet
  where the yearly mean is under about −10 °C and snow falls; on a world whose whole year is under about −15 °C, ice to the coasts and frozen seas.
  Valleys that glaciers held lie where the mountains reach some 1,000 m over the summer snow line, and in the last ice age's reach on a world whose
  climate the seed has swung (stream 2012: none, mild or strong, its ice reaching 10° to 20° nearer the equator than today's).
- **Source**: [S16], [S9]. **Seeded**: stream 2012.

### 3.3 Frozen ground

- Where the yearly mean is under about 0 °C, the ground is frozen below (permafrost): its surface in summer cracks into polygons 10 to 30 m across, heaves
  into mounds (pingos), and thaws into lakes; on slopes, soil creeps down in lobes. The tundra's "thaw lakes" look is this.

### 3.4 Wind: dunes and desert pavement

- **Says**: wind moves sand where it is dry, bare and windy enough; the thinner the air, the stronger the wind must be (Mars needs gusts of tens of
  m/s; Titan's thick air moves its grains easily) [S17]. Most of a desert is not sand: stony plains (desert pavement, a skin of pebbles left when the
  wind took the fine dust), bare rock, dry riverbeds; sand seas are some 20 % of Earth's deserts.
- **Dune shapes** by how much sand and how the wind turns: little sand and one wind, crescents (barchans); much sand and one wind, ridges across it
  (transverse); two winds, long ridges along their mean (linear, seif: Titan's, some 100 m high, 1 to 3 km apart, along its equator); winds from all
  sides, stars. Giant dunes some 1 to 3.5 km apart, which the air's lowest layer may limit [S18] (argued).
- **Rule**: dunes where the yearly rain is under some 250 mm, the plants sparse, sand is there (sandstone or granite land upwind, or old sea and river
  beds) and the wind's strength (`stormPower`, the belts' winds) passes the threshold for the air's density and g; their kind from the belts' winds
  (trade winds steady: barchans and transverse; where two belts meet: linear).
- **Source**: [S17], [S18]. **Seeded**: by the map, each field's ridges by its cell's hash.

### 3.5 Dissolving rock: karst

- Limestone in a wet land with carbon dioxide in its soil (life breathing) dissolves: sinkholes, dry valleys, caves and underground rivers; in hot wet
  climates, towers and cones (Guilin, Halong Bay). Needs limestone, rain over some 500 mm, and soils with life; none on a dry or lifeless world.

### 3.6 Caves

- Three kinds: solution caves in limestone (karst, 3.5), lava tubes in basalt shields (wider under low gravity: on the Moon, possibly a kilometre),
  ice caves in glaciers and in cold volcanic ground. The game's caverns (`cavern`, `icecave`) are kept rare (the owner's rule: about 1 world in 500
  each); the rule only says which kind a cave is from the province it is under.

### 3.7 Slopes and hillsides (the land one walks on)

- **Says**: loose material lies at most at its angle of repose, about 30 to 35° for dry sand, scree and gravel, whatever the gravity; soil-covered
  hills rarely over 25 to 30°; only solid rock stands steeper, cliffs only in strong rock. Hilltops are rounded where soil creeps, hill feet concave
  where water washes; rivers' long profiles concave, steep at their heads, flat at their mouths. Screes and fans gather at the foot of every cliff.
- **Rock by rock**: granite in domes, tors and rounded boulders; basalt in columns, steps and dark blocky fields; sandstone in flat-topped mesas,
  buttes, arches and banded cliffs; limestone in pale crags, pavements and towers; slate in jagged sharp crags and thin flat shards; ice smooth, cracked,
  blue in its depths.
- **Rule** (3D): no slope steeper than its material holds (as GROUND_PLAN's tests ask); the heightfield worn by water's way (section 9) rather than
  pure noise; "no marbled patterns" (the owner's): warped noise kept to folds under a fifth of their length.

## 4. Climate over the whole globe

### 4.1 Sunlight by latitude and season

- **Says**: the year's sunlight at each latitude comes from the axis's tilt: a low tilt makes the equator far warmer than the poles; at about 54° every
  latitude gets the same light over a year; beyond, the poles get more than the equator, with wild seasons; at 90° each pole has months of sun and
  months of dark [S19]. A high-tilt world may have ice in a belt round its equator instead of caps at its poles [S19].
- **Numbers**: the year's mean sunlight at latitude φ, as a share of the world's mean, `s(φ) = 1 + S2 × P2(sin φ)`, with `P2(x) = (3x² − 1) / 2` and
  `S2 = −(5/8) × P2(cos tilt)` (Earth: −0.48). The seasons' swing at each latitude grows with the tilt (the sun's declination ±tilt, as `calendar.ts`
  already has it).
- **Warmth**: `T(φ) = T_mean + ΔT × (s(φ) − 1) / 0.48`, `ΔT` the contrast that thick air spreads away (today's `60 / (1 + 0.35 × pressure)` in
  `gateTemperature`), plus the season's swing, larger inland (4.4).
- **From**: tilt (`yearOf`), the air. **Source**: [S19], [S20]. **Seeded**: no new draw.

### 4.2 The planet's real spin

- **Says**: the air's belts depend on how fast the planet turns. The game's day (12 to 60 real minutes) is a clock for players, not the spin; the
  planet needs a physical day for its climate, as its year has a physical period beside the game's (`orbit.periodDays`).
- **Numbers**: by seed, log-even between 10 and 60 hours; a giant's moon turns once per orbit round its giant (days); a locked world once per year;
  now and then (5 %) slowly or backwards (a Venus: 100 to 250 days). **Seeded**: stream 2020. Shown in the facts beside the game's day (an owner's
  decision, section 13).

### 4.3 The air's belts: where it rains

- **Says**: warm air rises where the sun is strongest, rains there (the tropical rain belt), flows poleward high up and sinks dry at the edge of its
  cell (the deserts' belt); beyond, storms ride the westerlies (wet middle latitudes); the poles are cold and dry. The faster and bigger the planet, the
  narrower the cells and the more of them; a slow turner has one cell from the equator to the pole, rain and deserts spread wide (Titan, Venus)
  [S21]. The rain belt follows the sun through the year: the higher the tilt and the more land, the farther it swings (monsoons).
- **Numbers**: the edge of the tropical cell `φ_H ≈ 30° × √(Ω_E / Ω) × √(1 / R)`, held between 12° and 90° (Earth 30°). Rain over the year by
  latitude, as a share of the world's mean: a peak at the rain belt (±10°), a low at `φ_H` (its desert belt, deserts from `φ_H − 12°` to `φ_H + 5°`),
  a second peak in the storm belt (`φ_H + 10°` to `φ_H + 30°`), dry poles. Savannas where the rain belt comes part of the year only (between its
  furthest reach and a few degrees from the equator), mediterranean climates on the western coasts just poleward of the desert belt (dry summers, wet
  winters). The world's mean rain grows with its warmth and water: about 1,000 mm a year on Earth, more on a warm wet world, little on a cold one
  (`climate` in `weather.ts` already rains by biome; this sets it by place).
- **Winds**: trade winds from the east in the tropics, westerlies in the middle latitudes, east winds round the poles; a backwards turner's the other
  way.
- **From**: spin, R, tilt, warmth, water. **Source**: [S21], [S20]. **Seeded**: stream 2020 (spin), nothing else.

### 4.4 Mountains, coasts and currents

- **Rain shadows**: wind blowing over a range rains on its windward side (up to 2 to 3 times the plains' rain, rising to a height of some 2 to 3 km),
  and is dry beyond (a third or less): the westerlies' ranges have wet western and dry eastern sides, the trade winds' the other way.
- **Inland**: rain fades with distance from the windward sea (about half every 1,000 to 2,000 km); summers hotter, winters colder (the season's swing
  grows inland up to three times a coast's).
- **Cold currents**: on the western coasts of continents in the desert belt, cold water and fog make coastal deserts (the Atacama, the Namib); warm
  currents make the eastern coasts wetter.
- **Height**: the air cools with height by the lapse rate, `Γ ≈ 0.65 × g / c_p` (c_p the air's heat capacity by its gases: nitrogen 1,040, carbon dioxide
  about 850, methane 2,200 J/kg/K; Earth 6.5 °C a km). Low gravity, gentler cooling, higher snow lines.
- **Source**: [S20], [S16].

### 4.5 Locked worlds

- **Says**: one face always to its sun: the warmth peaks under it, falls with the angle from it; the air rises there in a great storm of rain and cloud,
  flows to the night side high up and comes back along the ground; the night side is cold, dry, its water frozen out into ice; the twilight ring between
  is where the climate is mildest [S22]. Clouds over the point under the sun keep it from boiling (a reason such worlds can be habitable farther in).
- **Rule**: the climate's coordinate is the angle from the point under the sun (`day.locked` gives the gate's), not the latitude: rain at the middle,
  a ring of drier land round it, the twilight ring's own climates, then ice; seas only on the day side and in the twilight, the night side an ice sheet.
  Biomes in rings, not belts.
- **Source**: [S22].

### 4.6 A giant's moon

- Its spin is its orbit (slow: a single cell, broad belts), its giant eclipses its sun daily (a little cooler), its tides heat it (2.2): more geysers and
  hot springs, more volcanoes, and with `tidalHeat` 1 on a hostile rocky world, an Io.

## 5. Biomes: where each lies

### 5.1 The rule

Each place of the global map gets its climate (section 4: the year's mean warmth, its warmest and coldest seasons, its rain, how long its dry season),
its height, its slope, its distance from the sea, its rock and its water; its biome is read from them, as Whittaker's and Holdridge's charts read
Earth's [S23]. Life decides what can be there: a world without complex life has no forest, grass or alien flora, only its bare biomes (desert,
rocky, ice, salt flat, volcanic, crystal); its microbes colour its wet places (mats round springs, as today's).

| Biome (look) | Its climate and place |
|---|---|
| Ice (glaciers, frozen sea) | Yearly mean under −10 °C, or above the snow line; frozen sea where the sea is |
| Tundra | Warmest month 0 to 10 °C; permafrost; low and flat |
| Taiga | Yearly mean −5 to 4 °C, warmest month over 10 °C, rain over 300 mm |
| Forest (temperate) | 4 to 18 °C, rain over 600 mm, a cold season |
| Heath (moor, bog) | 5 to 12 °C, wet (over 900 mm), windy, on poor acid rock (granite, sandstone); the bog where it is flat and waterlogged |
| Plains (grassland, meadow) | 0 to 18 °C, 250 to 600 mm, inland |
| Mediterranean | 12 to 20 °C, 300 to 900 mm falling in winter: western coasts just poleward of the desert belt |
| Savanna (dry, rainy season) | Over 18 °C, 500 to 1,500 mm with a long dry season: where the rain belt comes part of the year |
| Jungle (lowland, cloud forest) | Over 20 °C, over 1,800 mm, little dry season; cloud forest on tropical mountains between 1 and 3 km |
| Desert (sand sea, canyons) | Under 250 mm, hot or cold; canyons where rivers cut plateaus of layered rock; sand seas where sand gathers (3.4) |
| Salt flat | A closed basin's floor in a dry land (3.1) |
| Swamp (cypress, mangroves) | Flat, waterlogged land: deltas, floodplains, coastal lowlands, over 5 °C; mangroves on tropical coasts |
| Beach (shore, cliffs) | The coast itself, any climate; cliffs where land rises or waves are strong |
| Geothermal | A volcanic province with water: hot spots, rifts, arcs |
| Volcanic (ash, lava) | A volcanic province, active (2.8) |
| Rocky (barren, pillars) | Too cold, dry, steep, young or airless for anything else: mountains above the plants, lava fields, airless worlds; pillars only where wind or water carved them |
| Crystal | A province of its own (argon-rich hostile worlds, hydrothermal fields): kept as it is |
| Under the sea | The sea's floor |
| Cavern, ice cave | Under any place (3.6) |
| Alien biomes | An alien world's flora takes the niches of Earth's (5.3) |

### 5.2 How much of each: what a world's map should show

Not drawn: it is what the climate makes. To check the model, real Earth's land, roughly (WWF's ecoregions, Olson et al. [S24]; FAO for forests): forests
about 31 % (tropical a little under half of them, boreal over a quarter), deserts and dry scrub about 19 %, tropical grasslands and savannas some 14 %,
ice about 10 %, tundra about 8 %, temperate grasslands some 7 %, mediterranean scrub about 2 %, mangroves and swamps a few %. The sea covers 71 %.

Tests over many seeds (the atlas, section 11): an Earth-like world (g near 1, tilt 15 to 30°, a day of 15 to 40 h, W near 2.6 km) gives shares within
about half to twice these; a cold world mostly tundra, taiga and ice; a dry world mostly desert and steppe; a high-tilt world little forest and wide
seasonal belts; a locked world rings; every world's gate in its own biome (section 0).

### 5.3 Alien worlds

An alien world (`ALIEN_BIOMES`) has its own life, not Earth's: its flora fills the niches Earth's would, so its map has its own biomes and the bare
ones. Proposed: fungal forest where Earth would have forest or taiga, especially under a dim red star (its lichen barrens where tundra would be);
frond forest where jungle or warm forest would be (its giant fans on drier ground); lantern marsh where swamps and marshes would be; floater groves
on thick-aired plains and savannas; spire reefs on warm shallow coasts and flats. The gate's alien biome is the one at its place; the others of the
same world are its kin (the same pigments, `alienPigment`).

## 6. Biomes and looks missing for a coherent world

A whole planet needs places the game has no biome or look for. Proposed, as **looks of an existing biome** where the biome's plants and air fit, as
**new biomes** where they don't. Any new seasonal look is shown in all its seasons (the owner's rule).

| Missing | Where it comes from | Proposed |
|---|---|---|
| Stony desert (pebble pavement, bare rock, dry riverbeds) | Most of every desert (3.4) | Desert look `reg` |
| Cold desert and steppe (Gobi, Patagonia) | Dry interiors and rain shadows of cold and temperate lands | Plains look `steppe` (its four seasons, snow in winter) |
| Badlands (bare eroded clay and soft rock) | Semi-dry lands on soft sediment | Desert look `badlands` |
| Coastal fog desert | Desert belt's western coasts | Desert look `fog` (or the beach's) |
| Oasis, river valley in a desert | Rivers crossing deserts, springs | A place on the desert (a green strip), not a look |
| Temperate rainforest | Cool coasts on the westerlies' windward side (4.4) | Forest look `rainforest` (its seasons) |
| Mountain forest and alpine meadow | Every range between the forests and the snow | Forest look `montane`; the alpine meadow a height zone the 3D walks into (terrain.ts zones already draw it far off) |
| Monsoon forest | Where the rain belt swings far | Jungle look `monsoon` (wet and dry seasons) |
| Tower karst | Limestone in hot wet land (3.5) | Jungle look `karst` |
| Ice sheet interior | The middle of ice sheets: flat white for hundreds of km | Ice look `sheet` |
| Polar desert, dry valleys | The driest cold lands, ice-free | Ice look `drybare` or tundra's |
| Permafrost polygons | Tundra on flat ground (3.3) | A tundra pattern, not a look |
| Fjord coast | Coasts that glaciers carved | Beach look `fjord` |
| Tidal flats, salt marsh, estuary, delta | Calm coasts, river mouths | Beach look `flats`; swamp look `saltmarsh` |
| Lakeshore, river, floodplain | Inland water | A place on any biome; lakes and rivers drawn on the map |
| Old lava plains (weathered flows, no fire) | Every lid world, flood basalts, old volcanic provinces | Volcanic look `flows` |
| Shield volcano | Hot spots, lid worlds | Volcanic look `shield` |
| Cratered plain (regolith, craters, rays) | Every airless world, old thin-air worlds | Rocky look `craters`: today airless worlds are drawn as barren hills or stone pillars |
| Highlands and seas of an airless world | Airless worlds once molten (2.5) | Within `craters`: pale old highlands, dark lava seas |
| Martian world (red dust, old channels, ice caps) | Hostile thin-air deserts, salt flats | Desert look `martian` (its craters, dust, yardangs) |
| Venus-like (folded highlands, lava plains, coronae) | Hostile thick-air volcanic worlds | Volcanic look `hell` (under its overcast) |
| Titan (hydrocarbon dunes, methane lakes, ice bedrock) | Hostile ice worlds | Ice looks `titan-dunes` and `titan-lakes`, or a biome of their own (section 13) |
| Io (sulphur plains, lava lakes, plumes) | Rocky worlds with Io's heat (2.2) | Volcanic look `sulphur` |
| Locked world's night side (ice sheet in the dark) | Locked worlds (4.5) | Ice look `nightside` |
| Twilight ring's own lands | Locked worlds (4.5) | Not a biome: the ordinary biomes, lit forever low |
| Coral atoll and reef islands | Warm seas, sinking volcanoes | Beach look `atoll` |

An ice moon like Europa or Enceladus (cracked ice, geysers, chaos) is never a gate's world today (none is drawn); its rules are here for the star map's
moons (`moons.ts` `MoonSurface`) and for later.

## 7. Colours: rock, weathering, air

- **Fresh rock** keeps `ROCK_COLORS` (palette.ts); new: ice `#dfe9f2` (bluer in its depths), anorthosite `#bdbab3`, sulphur yellows to reds,
  organic sand (Titan) dark brown.
- **Weathering by climate** (the soils): hot and wet, iron red and ochre (laterite); temperate, brown; cold and wet under conifers, grey and leached
  pale under a dark top; grassland, black (thick humus); dry, pale, a salt or lime crust, rock darkened by desert varnish; frozen, grey-brown.
- **Oxygen**: rust needs it. A world without free oxygen has no red soils or red deserts: its weathered rock stays grey, green-grey, dark (the early
  Earth's). A thin carbon dioxide air with a trace of oxygen (a Mars) rusts its dust slowly red over billions of years. `gases.o2` decides.
- **Sand**: its rock's: quartz pale gold (most deserts), basalt black (volcanic beaches), gypsum white, coral pink-white, organic dark (Titan).
- **Space weathering**: an airless world darkens and reddens with age; its fresh craters and rays bright, its old ones the ground's.
- **Ice**: white fresh, blue where clear and deep, grey-brown where dusty; tinted by what the star's wind and dust do to it.
- **Plants**: as they are (`plantColor`, `alienPigment`); this only gives what lies under them.
- **The art**: flat, crisp, a few tones each (the owner's): a province is one family of colours, never a photograph.
- **Source**: [S9], [S15].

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
| 2012 | Ice ages: none, mild, strong |
| 2020 | The planet's real spin |
| 2030 | The gate's place among the fitting ones (section 0) |
| 2040 to 2099 | Kept for the rest |

**What lies at a place** (a crater, a volcano, a dune field's ridges, a boulder) is never drawn in a running sequence, which streaming would make
depend on where the player went first: it comes from a hash of the planet's seed, a salt and the place's cell (a cube-sphere's face, level, column and
row; integers only), so every player finds the same thing at the same place, whatever way they came. Bigger things first (a cell at a coarse level holds
the big craters, finer levels the smaller), each level reading what the coarser one put.

## 9. How the 3D game carries it

The planet in four levels, each from the one above, all pure, all from the seed:

1. **The world's facts** (shared, once): age, heat, regime, water, spin, plates' count (sections 2 and 4). Microseconds.
2. **The global map** (a worker, once a world): a cube-sphere of six faces, some 128 × 128 cells each (about 100,000 cells, some 80 km on an Earth):
   plates, crust, uplift, heights, sea level, the climate's warmth and rain, rivers on the coarse cells, biomes, provinces, rocks. Laid out as a texture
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
- **The gate first**: the gate's place (section 0) is chosen at level 2, and levels 3 and 4 round it agree with its biome, mount, rock and the 2D scene's
  near ground.
- **Real relief, real heights**: in 3D the heights are the rules' own (a 9 km peak / g); seen from space, relief is tiny against a planet (Everest is a
  700th of Earth's radius): the owner decides whether it is ever exaggerated (section 13).
- **The art**: each province a few flat tones; edges by height, slope and climate, never by a noise's contour lines.
- **Cost**: inside GROUND_PLAN's room (its "Biomes: more plants, kinds of ground, relief", 1.5 ms a frame): the maps are made in workers and only read
  on the graphics card; measured on the bench at each step.

**The 2D scene** reads the same: its ranges are the land seen from the gate towards the equator (as the 2D's view faces it), sliced from levels 2 and 3
at their distances, instead of today's recipe by biome (`terrain.ts` `recipe`). That changes every world's 2D look: the owner decides when (section 13).
Until then it can take the cheap fixes of section 11, step 2.

## 10. Where the code said otherwise, and what was done (2026-12-09)

Counted over seeds 1 to 6,000. The owner, the same day: "Can you fix ALL those issues? It's okay to reseed or change current gates biomes,
persistence isn't mandatory yet." Done the same day (`npm run check` passes), on shared `geology.ts` (`regimeOf`, `innerHeat`, `tidalFlux`,
`rockPossible`, `lapseRate`, `peakHeight`, `shieldHeight`, `spinOf`, `waterLayer`, `seaShare`, `youngRanges`, `globeLand`; test/geology.test.ts):

| Where | What it did | Now |
|---|---|---|
| `system.ts` `tectonics` | Plates for any molten world over 0.4 Earth masses, or a volcanic one: 4,960 of 6,000, 240 of them with no water, Titans too | `PlanetBody.regime` (2.3), `tectonics` its `plates`: 4,596 with plates, none without water; 924 dead, 321 episodic, 117 stagnant lids, 28 Io-like, 14 ice crusts. The facts and the planet info say the regime (`REGIME_WORDS`) |
| `calendar.ts` `tidalHeat` | 1 for any close giant's moon, a living one too (seed 35, a grassland) | By the giant's nearness and the moon's eccentricity (stream 2041): a very close giant 0.3 to 1, close 0.1 to 0.45, far 0.02 to 0.1. Io's (0.8 and over: geology.ts `IO_TIDES`) only on a volcanic hell: `seededPlanet` makes such a moon hostile and volcanic (28 of 6,000), never living |
| `environment.ts` `rockOf` | The rock by biome alone: limestone on 112 dry or airless worlds, granite on 246 without plates | Among the biome's usual rocks, those its crust can make (2.10: granite and slate with plates, limestone where water stood, sandstone with air, basalt else): none now break the rule. A rock chosen by hand is kept |
| `seededPlanet` | Stone pillars on airless worlds (seed 531) | An airless rocky world's look is its barren hills; `terrain.ts` draws an airless world's far land as craters always |
| `terrain.ts` `recipe` | Sharp ranges or worn ones by a coin | Sharp peaks and crags only where plates still raise ranges (geology.ts `youngRanges`, stream 2006: some half of plates worlds), worn ranges elsewhere |
| `terrain.ts` `lift` | Mountains `g^−0.4`, held to 0.8 to 1.4 times | Their height in km as 1 over g (held to a third to three times), on the screen as `g^−0.6` (0.7 to 1.8 times: the sky must keep its room) |
| `terrain.ts` `heightLines` | 6.5 °C a km on every world | `lapseRate` (4.4): 6.5 g × 1005 / c_p, so the snow and tree lines move with gravity and the air's gases |
| `environment.ts` `gateTemperature` | Warmth by latitude only, the tilt ignored | By the tilt (4.1: `P2(cos tilt)`, even at 54°, the poles warmest past it); `Orbit.tilt` carries it to `gateSurvival` |
| `day.minutes` | The game's day the only spin | `PlanetBody.dayHours`, `retrograde` (4.2, stream 2020); shown as "Spin" in the facts and the planet info, the game's day kept as the players' clock |
| `globe.ts`, `globeGlsl.ts` | Continents, mountains and climates by noise with fixed salts, the sea at −320 m, ranges 2,500 m whatever g | Its inputs exist: `globeLand(env, seed, body, age)` gives its noise salt, sea share, peak and shield heights, ocean depth, lapse rate. The globe lives uncommitted in the session building it (the main checkout): wiring it there is that session's (a note in the sessions' shared notes, "globe-land.md") |
| Canon worlds | | Three canon worlds' seeds no longer fit their lore and were found again (`scripts/lore-seeds.ts`): Sahal's first seed, the spares of P3R-118 and P3R-636 |
| `bodies.ts` `nextEclipse` | An eclipse's edges to a 240th of a day | Found between the steps: a grazing one on a new Io (seed 3508130) lasts less than a step |

What changes for players: the facts' words for the crust and a "Spin" line; some 0.5 % of worlds (giants' moons kneaded hardest) are now volcanic
hells; many worlds' bedrock (so their stones' and far rocks' colours and the bare landforms); old worlds' sharp ranges become worn ones; mountains
higher on light worlds and lower on heavy ones, snow lines with them; the gate's warmth on worlds tilted far from Earth's 23° (seed 99, tilt 64°),
so whether a suit is needed there.

## 11. Order of work (cheapest and most visible first)

Each step its own OK, as every plan's phases (the working rules).

1. **The trial's globe from the seed**: `globe.ts` and `globeGlsl.ts` take the planet's seed in their salts, so two worlds are two globes. Minutes;
   seen at once from space. *Done further, 2026-12-09, in the trial: its land is its map's, a quick version of steps 4 and 5 (docs/GROUND_PLAN.md, "Its land from its geology").*
2. **Cheap fixes in what exists** (no world's biome or air changes): the lapse rate by g and the air (4.4), mountains by `1 / g` in 3D (2.7), the tilt
   in the climate (4.1) for the globe only. The facts' plates by the regime (2.3).
3. **`geology.ts`** (shared, pure, tested): age, heat, regime, water, spin; a page on the hub, "the atlas", showing many worlds' facts and maps at
   once (every tool goes in the hub, the owner's rule), to judge the model on hundreds of seeds as `skies.html` does the clouds.
4. **The global map, its land**: plates, crust, heights by gravity, sea level from water (sections 2.4 to 2.7), in a worker, the globe reading it.
   The most visible change from space: real continents and oceans, ranges where plates meet.
5. **Climate and biomes on the map** (sections 4, 5), the gate placed (section 0); the share tests (5.2).
6. **Craters** (2.9) on airless and thin-air worlds; **volcanoes** (2.8) by regime.
7. **Water's way**: rivers, lakes, salt flats in closed basins, deltas (3.1); coasts by kind.
8. **Ice, wind, karst, frozen ground** (3.2 to 3.5): glacial valleys and fjords, dune fields, tower karst, polygons.
9. **Colours** by rock, weathering and oxygen (section 7).
10. **The region and the ground** (level 3, then GROUND_PLAN's phases), the missing looks (section 6), one biome at a time, never a downgrade.
11. **The 2D scene** reading the map (section 9), when the owner says.

## 12. Test worlds

Found with today's code (seed: biome and look, then what matters here). Each should look like what it is on the atlas and in 3D:

| Seed | World | What the rules should make of it |
|---|---|---|
| 3000 | The trial's forest, granite, g 1.14, 4.0 Gyr, tilt 14° | An Earth-like world with plates; mountains a little lower than Earth's; continents and seas; the gate in a cold forest |
| 78 | Forest (summer), slate, g 0.85, 4.9 Gyr, tilt 12° | The Earth-like yardstick: biome shares near Earth's (5.2) |
| 68 | Volcanic, lava, basalt, g 0.84, 0.73 Gyr, no life | Young and hot: plates (water in the air), many active arcs and hot spots, few craters, fresh black lava, little soil |
| 531 | Rocky, airless, slate, g 0.31, 9.8 Gyr | An old dead airless world: craters to saturation, regolith, highlands and lava seas, no pillars, mountains only crater rims and old basins' rings |
| 771 | Rocky, airless, limestone, g 0.14, 8.3 Gyr | As 531, its limestone kept only at the gate (section 0), the rest anorthosite and basalt; huge simple craters (`D_sc` 21 km) |
| 161 | Desert (canyons), granite, 0.07 bar, g 0.38, 7.3 Gyr, solid core | A Mars: dead lid, a few huge extinct shields (up to 25 km), old valleys and dry seas, dust, craters, polar caps |
| 107 | Ice (frozen sea), Titan's air, g 0.77, solid core | A Titan: ice bedrock, linear dunes round the equator, methane seas at the poles, few craters, low hills |
| 41 | Rocky, thin air, a close giant's moon (`tidalHeat` 1), g 0.57 | An Io: heat-pipe, no craters, lava lakes and paterae, sulphur colours |
| 132 | Frond forest, locked to its sun, g 0.83, 7.3 Gyr | A locked world: rings round the point under the sun, the night side ice, the gate in its twilight |
| 15 | Heath (bog), locked round a brown dwarf, g 1.3 | As 132, colder; its twilight a wet moor |
| 99 | Mediterranean, tilt 64°, g 0.93, 6.9 Gyr | High tilt: the poles warmer than the equator over the year, wild seasons, a possible ice belt at the equator |
| 88 | Volcanic, hostile, 5 bar, g 2.6, 11.4 Gyr round a white dwarf | Heavy and old: low mountains (3.5 km at most), a volcanic province over an old lid; Venus-like look |

## 13. What the owner must decide

1. **The gate is placed, the world is not bent** (section 0): every world keeps what it has; the rest of its planet follows the rules. Or should some
   worlds change (their bedrock, a Titan's look, a grassland with Io's heat)?
2. **A real spin** beside the game's day (4.2): shown in the facts, or kept inside the model only.
3. **Relief from space**: real (a planet nearly smooth from orbit) or exaggerated there only, never near the ground.
4. **The new looks and biomes** (section 6): which, as looks or as biomes; Titans as an ice look or a biome of their own.
5. **The 2D scene** reading the map (section 9): when, knowing it redraws every world's ranges.
6. **The tilt in the gate's warmth** (section 10): it changes high-tilt worlds' weather and snow today.
7. **Earth**: its real land from real elevation data (a large dataset, a new file to serve, credits on /legal), or Earth as its seed's rules would
   make it, or no 3D Earth outside the SGC.
8. **Craters on living worlds**: the rules keep few (erosion, air); whether old basins and impact lakes should still show now and then.
9. **The map's size and the streaming's reach**: 100,000 cells and 1 km regions are proposals, to set with the bench and an ordinary laptop
   (GROUND_PLAN's "quality levels").

## Sources

- [S1] C. O'Neill and A. Lenardic, "Geological consequences of super-sized Earths", Geophysical Research Letters 34 (2007); D. Valencia, R. O'Connell and
  D. Sasselov, "Inevitability of plate tectonics on super-Earths", ApJ Letters 670 (2007), https://arxiv.org/abs/0710.0699; J. Korenaga, "On the
  likelihood of plate tectonics on super-Earths", ApJ Letters 725 (2010), https://iopscience.iop.org/2041-8205/725/1/L43.
- [S2] On water inside super-Earths and plates: https://pmc.ncbi.nlm.nih.gov/articles/PMC5394257 (Phil. Trans. R. Soc. A, 2017).
- [S3] I. Campbell and S. R. Taylor, "No water, no granites, no oceans, no continents", Geophysical Research Letters 10 (1983),
  https://scilit.com/publications/95fd2b7221771de675743514262a0ef1.
- [S4] Venus's resurfacing and its craters: R. Phillips et al. and G. Schaber et al., J. Geophys. Res. 97 (1992) (the Magellan crater counts).
- [S5] J. H. Davies and D. R. Davies, "Earth's surface heat flux", Solid Earth 1 (2010).
- [S6] Tidal heating of Io, Europa, Enceladus: Keck Institute for Space Studies, "Tidal Heating: lessons from Io and the Jovian system" (final report),
  https://kiss.caltech.edu/final_reports/Tidal_Heating_final_report.pdf; Europa's heat flux, https://arxiv.org/pdf/2311.11718.
- [S7] N. Cowan and D. Abbot, "Water cycling between ocean and mantle: super-Earths need not be waterworlds", ApJ 781 (2014),
  https://arxiv.org/abs/1401.0720.
- [S8] Earth's hypsometry: Britannica, "Ocean: major subdivisions" (land 840 m, ocean 3,688 m), https://www.britannica.com/science/ocean/Major-subdivisions-of-the-oceans;
  https://en.wikipedia.org/wiki/Hypsometry.
- [S9] D. Turcotte and G. Schubert, Geodynamics (Cambridge, 3rd ed. 2014): plates, isostasy, the sea floor's depth by age (after Parsons and Sclater,
  1977), erosion.
- [S10] Mountain height and gravity: https://www.arxiv.org/pdf/1511.04297 (h × g constant for one material, after V. Weisskopf, "Of atoms, mountains,
  and stars", Science 187, 1975).
- [S11] R. Hahn and P. Byrne, "A morphological and spatial analysis of volcanoes on Venus", JGR Planets (2023), https://profiles.wustl.edu/en/publications/a-morphological-and-spatial-analysis-of-volcanoes-on-venus/.
- [S12] G. Neukum, B. Ivanov and W. Hartmann, "Cratering records in the inner solar system", Space Science Reviews 96 (2001); the chronology's formula as
  given in https://arxiv.org/pdf/2003.03292 and compared in https://arxiv.org/pdf/2303.17736.
- [S13] Craters filtered by air: Titan's and Venus's small-crater deficits, Mars's small impactors: https://arxiv.org/pdf/2503.22632,
  https://arxiv.org/pdf/1407.4521; E. Kite et al. on old Mars's air from its small craters, https://www.arxiv.org/abs/1304.4043.
- [S14] H. J. Melosh, Impact Cratering: a geologic process (Oxford, 1989), ch. 6 (https://sseh.uchicago.edu/doc/Melosh_ch_6.pdf); Britannica,
  "Variations in craters across the solar system", https://www.britannica.com/science/meteorite-crater/Variations-in-craters-across-the-solar-system.
- [S15] H. J. Melosh, Planetary Surface Processes (Cambridge, 2011): regolith, space weathering, wind, water and ice on every world.
- [S16] Fluvial and glacial landforms: J. T. Hack, "Studies of longitudinal stream profiles in Virginia and Maryland", USGS Professional Paper 294-B
  (1957); D. Benn and D. Evans, Glaciers and Glaciation (2010).
- [S17] J. Kok et al., "The physics of wind-blown sand and dust", Reports on Progress in Physics 75 (2012), https://arxiv.org/pdf/1201.4353.
- [S18] B. Andreotti et al., "Giant aeolian dune size determined by the average depth of the atmospheric boundary layer", Nature 457 (2009),
  https://www.nature.com/articles/nature07787.pdf; challenged by A. Gunn et al., Nature Communications (2022), https://link.springer.com/10.1038/s41467-022-30031-1.
- [S19] D. Williams and J. Kasting, "Habitable planets with high obliquities", Icarus 129 (1997), https://wwwuser.oats.inaf.it/exobio/climates/WilliamsKasting97.pdf;
  https://ar5iv.arxiv.org/html/0807.4180 (obliquity and climates); the year's mean sunlight as a Legendre series: G. North, R. Cahalan and J. Coakley,
  "Energy balance climate models", Reviews of Geophysics 19 (1981).
- [S20] R. Pierrehumbert, Principles of Planetary Climate (Cambridge, 2010).
- [S21] Y. Kaspi and A. Showman, "Atmospheric dynamics of terrestrial exoplanets over a wide range of orbital and atmospheric parameters", ApJ 804 (2015),
  https://www.weizmann.ac.il/EPS/kaspi/sites/EPS.kaspi/files/publications/Kaspi-Showman-2015.pdf; A. Showman et al., "Atmospheric circulation of
  terrestrial exoplanets", https://arxiv.org/pdf/1306.2418.
- [S22] J. Yang, N. Cowan and D. Abbot, "Stabilizing cloud feedback dramatically expands the habitable zone of tidally locked planets", ApJ Letters 771
  (2013), https://arxiv.org/pdf/1307.0515; the substellar continent, https://arxiv.org/pdf/1802.00378.
- [S23] R. Whittaker, Communities and Ecosystems (1975); L. Holdridge, Life Zone Ecology (1967), https://epa-dccs.ornl.gov/documents/Holdridge_LifeZones.pdf.
- [S24] D. Olson et al., "Terrestrial ecoregions of the world", BioScience 51 (2001); FAO, Global Forest Resources Assessment 2020.
