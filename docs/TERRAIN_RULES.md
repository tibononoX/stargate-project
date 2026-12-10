# The land of every world: rules from geology and climate (the owner's request, 2026-12-09)

"Have a session study geology, geothermal, volcanism, tectonic plates, crust etc, basically anything that helps understand what shapes the surface
of a planet or a moon, and have it make a set of rules to follow to get the most accurate terrain on our planets based on coherent data, all using
our seeding system." Then, the same day: "add biome repartition to that, and if we miss any biomes, or need more sub-biome variants to make it
coherent"; "that needs to take into account the weather, sunlight etc ... really study anything about planets that could help make ours as
realistic as possible"; "focus on the 3d game, even tho the rules and data can apply to both". And after section 10's fixes: "what does a mountain
range look like and why, how did the weather and atmosphere alter the landscape over millions of years, were there periods of heat and ice ages,
did the sea level rise, creating erosion that could lead to canyons, what about rivers, how do lakes and rivers happen and what shapes them"
(sections 3.8 to 3.11).

**A study and a set of rules.** Section 10's fixes are done (2026-12-09); the rest is not started. Sections 3.8 to 3.11 (ranges, deep time, rivers, lakes) were added the same day,
and the owner took the decisions of section 13 that evening: the planet is made first and the gate placed on it (section 0), the 3D world alone
(the 2D scene put aside), Earth only in the SGC. It is written for the 3D world (docs/GROUND_PLAN.md, "What the 3D world is
to become": a whole planet, several biomes, streamed round whoever travels; the free camera's globe, `web/src/tuner/camera/globe.ts`), from the
planet as a whole down to the ground under a boot. The 2D scene reads the same model at the gate's place (section 9).

## How to read it

The model runs top-down, as the planetary model does (docs/PLANET_PLAN.md, "the pyramid"):

1. **What a world already has** (section 1): the seed's stars, the body, the air, the warmth, the year, the gate's biome.
2. **Its geology** (section 2): its age and heat, its water, how its crust moves (plates or one lid), its crust, its heights; its volcanoes placed and
   counted (2.12).
3. **What shapes the surface** (section 3): mountains, volcanoes, craters, water, ice, wind, each by its own rules; then mountain ranges' look
   (3.8), the climates a world has lived through and what they left (3.9), rivers (3.10) and lakes (3.11) in depth; mountains as one sees them
   from the ground and the air (3.12).
4. **Its climate over the whole globe** (section 4): sunlight by latitude and season, the air's belts, rain, winds, rain shadows; then the climate
   map worked out cell by cell from the spin, the air, the sea's currents and the land (4.7) and read into classes (4.8).
5. **Its biomes, where each lies** (section 5), how they meet and mix, from the ground and from the air (5.4), with the biomes and looks the game
   still lacks (section 6).
6. **Its colours** (section 7), **its seeds** (section 8), **how the 3D game carries it** (section 9).

Each rule says **what it says**, its **numbers** (with units), **from** what data, its **source** (listed at the end, [S1] and so on) and how it is
**seeded**. Where today's code says otherwise, section 10 lists it and what changing it would take. Section 11 is the order of work, section 12 the test
worlds, section 13 what the owner decided.

Figures are approximate where science is: a rule gives the range real worlds show, the seed picks within it. "Earth's" values are the yardstick:
g in Earth's gravity, R in Earth's radius, ages in billions of years (Gyr).

## 0. The first rule: the planet is made, then the gate is placed on it

The owner's decision (2026-12-09): "Worlds can change, don't bend anything, just let the generation do its work and place the gate without altering
the terrain."

Today a world is made **biome first**: `seededPlanet` picks the gate's biome by its star's light, then `seededWorld` makes an air and a warmth that
suit it, and the body follows (`system.ts`). That is turned round: **the whole planet is made from its seed by the rules, then the gate is put on
it, and the gate's biome, look, rock, warmth and weather are whatever that place has.** Nothing of the land is changed to suit the gate, and no
world's gate is promised a biome any more.

- **The new order**: the stars (`seededStars`) → the orbit, its light and its tides → the body (radius, mass, core) → the air and the water the body
  can hold under that light (Jeans escape, `withinLimits`, the water layer of 2.4) → the geology (section 2) → the global map (section 9: plates,
  heights, rivers, lakes) → the climate on it (section 4) → its biomes (section 5) → the gate's place → the gate's own environment, read off its
  place. This replaces `seededPlanet`'s biome-first draw; every world's look may change (the owner: "persistence isn't mandatory yet").
- **What stays**: the seed (a player's is final), and with it the gate address and point of origin (`address.ts` `seededAddress`), the stars, and
  every draw of a seed's existing streams that the new order still makes (kept in order, as `system.ts` says).
- **Where the gate stands** (stream 2030): a draw among the map's places where a gate can stand: dry land, a slope its platform can sit on (under
  some 10° at the region's scale), never in lava or on a sea's ice; weighted towards places people could live unprotected (`survival`) where the
  world has any (a proposal: four times the weight; the builders chose kind places), and towards land near water (a coast, a river, a lake: twice).
  On a world with no such place, anywhere the gate can stand.
- **The rare gates** keep the owner's odds (`UNDERSEA_ODDS`, `CAVERN_ODDS`, about 1 world in 500 each): under the sea, a place of the map's sea
  under some tens of metres of water (coral, kelp or abyss by the place's depth and warmth); in a cave, a place whose rock holds caves (3.6:
  limestone, a lava shield, ice), `icecave` where the ground there is frozen.
- **A world set by hand** (`world: 'chosen'`, the admins' full editor): what is set by hand is an input to the generation (an air set by hand is the
  air). A biome picked by hand picks the gate's place among those that have it; if the planet has none, the editor says so and offers the nearest.
- **Canon worlds** (`loreWorlds.ts`, `loreFit.ts`): a seed fits a canon world when its map has a place that fits canon (Abydos: a sand desert), and
  the gate stands there; `scripts/lore-seeds.ts` searches the seeds again under the new order.
- **Earth** is only the SGC (the owner's decision 7): no planet is made for it.

## 1. What a world already has

Under section 0's order, the biome, look, bedrock, air and warmth below become **results** of the planet, read at the gate's place; the seed, the
stars, the orbit and the body stay inputs.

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
| Biome, look (variant), bedrock, mount, detail | `environment.ts` | Results now (section 0): read off the gate's place on the map |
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

### 2.12 Volcanoes in depth: where, how many, what shape

The owner's request (2026-12-09): "make a new research about volcano formations and all the details related to that, so we can distribute and place
them accurately and in right numbers." 2.8 says which kinds a world's regime has; this is how the map (section 9) places each one, how many, how
big, in what state, and what it leaves round it.

#### Earth's yardstick

- **Counts**: some 1,200 to 1,400 volcanoes have erupted in the last 12,000 years (the number moves between releases of the Smithsonian's list,
  and with what one calls one volcano); some 64 to 89 eruptions a year since 2000, 78 on average [S76]. Of those volcanoes, about 54 % are
  strato-volcanoes, 11 % fields of small vents, 9 % shields, 7 % calderas, the rest complexes, domes, cones and others [S76] (a secondary count
  of the list).
- **Under the sea**: tens of thousands of seamounts taller than 1 km (some 24,000 found from the gravity seen by satellites; estimates up to some
  100,000), many more smaller [S77]: about 70 taller than 1 km per million km² of sea floor, more on older floor. Some 65,000 km of mid-ocean
  ridges, volcanic all along, almost all under water.
- **Sizes of eruptions** follow a power law: by the explosivity index (each step ten times the ash), size 4 or more every year or two, 5 about once
  a decade, 6 a few times a century, 7 one or two a millennium, 8 about twice in 100,000 years [S78].
- **A world's**: Earth's counts scaled by the area, the inner heat and the regime: `N_active ≈ 1,300 × R² × Q` for a world with plates (Q, the heat
  of 2.2 in Earth's units), each setting's share below; for other regimes their own rules.

#### Where each kind stands, and how many

- **Arcs** (plates: where one sinks under another; 2.6):
  - **Where**: on the upper plate, in a band some 20 to 50 km wide, above where the sinking plate reaches some 100 km down (65 to 130 km by arc
    segment; the same to within a few km along one segment, jumping from one segment to the next) [S79]: some 150 to 300 km from the trench, nearer
    where it dips steeply. Arcs are long ribbons, broken into segments of some 200 to 500 km.
  - **How many**: Syracuse and Abers counted 839 volcanic centres along 33,000 km of arcs: one every 40 km on average [S79]. Not regularly spaced:
    their gaps are scattered as if at random, with a minimum (a gamma distribution) [S80]. **Rule**: along each segment, centres placed by the
    place's hash with a mean gap of 40 km and none closer than some 10 km.
  - **What**: strato-volcanoes (most), calderas (some one in ten), domes, small cones round them; on an ocean plate over an ocean plate, a chain of
    volcanic islands (Japan's, the Aleutians').
  - **Behind the arc** (some 100 to 400 km further), fields of small vents and, where the upper plate is stretched, a back-arc basin.
- **Hot spots** (a plume under any regime):
  - **How many**: Earth's lists hold some 49, of which some 7 look deeply rooted [S81]; `≈ 45 × R² × Q` (2.8), at places drawn by stream 2007.
  - **On a moving plate**: a chain. The plume stays, the plate moves over it, so a new volcano rises every so often while the last ones ride away
    and die: Hawaii's chain young to the south-east, old to the north-west, made at some 9 cm a year, 81 Myr long, with a bend where the plate
    turned [S82]. **Rule**: the chain runs from the plume against the plate's motion (stream 2003's pole); an edifice every some 40 to 80 km; its
    age its distance over the plate's speed; its state by age (below). On a continent, a plume under thick plate makes great calderas instead,
    one after the other along its track (Yellowstone's), and its first arrival a flood basalt.
  - **On a lid that never moves** (stagnant): the plume builds in one place for billions of years: the giant shields of 2.8 (Mars's Tharsis: three
    shields 9 to 25 km over their plains on a bulge thousands of km wide, Olympus Mons off its edge, some 600 km across) [S83].
  - **Where one meets a ridge**: a great volcanic island on the ridge (Iceland), its rift running across it.
- **Ridges and rifts** (plates parting):
  - Under the sea, along every ridge: the sea floor itself; nothing stands out above it but where a hot spot sits.
  - In a continent (a rift, 2.6): volcanoes along its floor and shoulders, some every 30 to 50 km, fissures, lava fields, maars; the biggest beside
    it (Kilimanjaro beside East Africa's).
- **Fields of small vents** (anywhere the crust lets small batches of magma through: behind arcs, round continental hot spots, on rifts' flanks,
  over the stagnant lids' bulges):
  - Hundreds of vents, each built in one eruption (a cinder cone, a maar, a small shield, a lava flow), the field alive for millions of years:
    the San Francisco field, some 600 vents over some 5,000 km²; densities some 0.08 to 0.2 vents a km² [S84]. Vents gather in clusters of 10 to
    100 and line up along faults (rows of some 10 cones over 20 to 40 km) [S84].
  - **Rule**: a field 1,000 to 10,000 km², its vents by the place's hash in clusters, some rows along the field's strike, 0.02 to 0.2 a km²; the
    youngest crisp and black, the oldest worn (below).
- **Seamounts and volcanic islands** (all sea floors, more on old ones): by the sea floor's area and age, its sizes by a power law, only the
  tallest reaching the surface as islands. Under-the-sea gates stand among them.
- **Flood basalts** (rare, any convecting world): on Earth one every 20 to 30 Myr, without a rhythm, each over more than 100,000 km², some
  1 to 2.5 million km³ (the Siberian traps 1.2 million, an ocean plateau up to 40 million), most of it in a million years [S85]. **Rule**: a world
  shows those its surface has kept (2.9's surface age): 0 to 5, the youngest least worn; each a plateau of stepped flows (each step a flow 10 to
  50 m thick: "traps").
- **Heat-pipe worlds** (Io): everything is volcanic; its 417 known calderas ("paterae") are 2.5 to 203 km across, 41 km on average, most 15 to 20
  km; more of them and bigger towards the poles; the largest a lava lake (Loki, some 200 km) [S86]. **Rule**: one patera per some 100,000 km² of
  surface, their sizes from that list, half of them active at a time, lava flows between, plumes over some.
- **Episodic lids** (Venus): some 85,000 edifices, 99 % under 5 km across, scattered over its lava plains, great shields and crowns of
  fractures among them (2.8, [S11]). Under such thick air the gas hardly escapes from the lava: few explosive eruptions, little ash, mostly flows
  and domes (a "pancake" dome's flat top) [S87] (by the physics; Venus's own record argued).
- **Ice shells**: cracks, ridges, plumes of water vapour from the warmest cracks (Enceladus's south pole), flows of slush; for the star map's moons.

#### Other volcanic things, and where they go

- **Maars**: where rising magma meets groundwater, it explodes into a broad crater below the ground's level with a low rim: 60 m to 8 km across,
  most 1 to 2 km, 10 to 200 m deep; most hold a lake (3.11) [S88]. **Rule**: a vent of a field or a rift becomes a maar where the ground is wet
  (rain over some 500 mm, a valley floor, a coast or frozen ground): up to half of the vents there (the Eifel's 75 maars); none in a dry desert.
  At the shore, tuff rings and cones.
- **Under ice**: a volcano under an ice sheet melts a vault and builds into it; if it melts through, lava caps it: a **tuya**, flat-topped and
  steep-sided, a table mountain as tall as the ice was thick [S89]. **Rule**: where a volcanic province lies under an ice sheet now or did in the
  last ice age (3.9: Iceland's, British Columbia's); a volcano under ice now melts lakes under it and floods out now and then.
- **Hot water**: hot springs, fumaroles and mud pots round almost every young volcano and caldera where the ground is wet; geysers need heat,
  water and a rare plumbing of silica-rich rock, so they are rare: fewer than 1,000 on Earth, half of them in Yellowstone's caldera, the rest in
  a handful of fields (Iceland, New Zealand, Chile, Kamchatka) [S90]. **Rule**: hot springs by the volcano's activity and the rain; geysers only in
  a few fields a world (0 to 5), in calderas of continental hot spots and in arcs; the geothermal biome is such a place (5.1).
- **Mud volcanoes** (not magma: mud and gas squeezed up from thick young sediments): some 700 to 1,800 on Earth, about half round the Caspian,
  where thick sediments, gas and a closing range meet [S91]. Cones of grey mud metres to a few hundred metres high, mud flows, burning gas now and
  then. **Rule**: in deep sedimentary basins at the foot of collision ranges and on shores of closed seas, on worlds with plates and life (gas).

#### Shapes and sizes, by kind and by gravity

| Kind | Shape | Size on Earth | Gravity and air |
|---|---|---|---|
| Shield | Broad, gentle, slopes some 2 to 6°, a summit caldera, rift zones radiating with lines of cones | 10 to 120 km across, up to 9 km from the sea floor (Mauna Loa); Mars's 600 km | Higher and broader as `1 / g` (2.7's `9.5 km / g`) |
| Strato-volcano | Concave cone, 6 to 10° at its foot steepening to some 30° near the top, a summit crater; more than half ash and rubble; often a young cone on an older one's ruins, scars of flank collapse | 1.5 to 3.5 km over its base, up to some 20 km across | Taller on light worlds (`/ g`), held by the slope its rubble holds (3.7) |
| Caldera | A collapsed bowl after a great eruption, steep walls, a flat floor, often a lake, a new cone inside | 1 to 20 km (Tambora's 6 km wide, 1.1 km deep), a few 30 to 100 km (Yellowstone's, Toba's) | Wider on light worlds |
| Cinder cone | A small steep cone of cinders, 30 to 33° when fresh, a crater on top, a lava flow breaching its foot | 50 to 300 m high, 0.3 to 2 km wide; height over width some 0.11 when young, 0.09 after half a Myr, 0.06 after a few Myr; the crater some 0.4 of the cone's width [S92] | Wider and lower on light worlds (the cinders fly farther) |
| Lava dome | A steep bulging pile of sticky lava, blocky | Tens to hundreds of metres | Flatter under thick air ("pancakes") |
| Maar, tuff ring | Broad crater below the ground, low rim, lake | 0.06 to 8 km, most 1 to 2 km | As on Earth |
| Fissure and lava field | Lines of spatter cones, flows spreading from them | Flows km to tens of km; in tubes tens to hundreds of km [S93] | Longer on light worlds (some 6 times on Mars for the same lava) [S94] |

- **The lava's skin**: fluid basalt flows as smooth ropy **pahoehoe** when it comes out slowly, as rough clinker **aa** when it pours fast (in
  Hawaii above some 5 to 10 m³/s) [S93]; sticky lava as blocky flows and domes. Fresh lava black, its oxides turning it brown and red in years to
  centuries where there is oxygen and water (section 7).
- **Its ash**: carried downwind of each volcano (the map's wind, 4.7 pass 4): a lobe of grey ash and pumice, fertile soil once weathered (the
  volcanic slopes the greenest of their land where it rains); farther in thin air, little in thick air.

#### Ages and states

- **States**: active (erupted within some 10,000 years), dormant, extinct (worn). The share active goes with Q and falls with the world's age
  (2.8); a dead world's are all extinct.
- **Lifetimes**: a cinder cone one eruption (days to years); a strato-volcano some 100,000 years to a million; a shield's growth about a million
  years over hundreds of thousands of eruptions [S95]; a field millions of years; a hot spot hundreds of millions.
- **Wear**: young volcanoes wear fast (loose ash and cinders), then far slower: in the dry Andes some 10 m a Myr, a tenth of their first rate
  after a few Myr; faster in the wet [S96]. A strato-volcano goes from a cone with its crater, to a cone cut by radial valleys, to a lowered
  stump with deep valleys and flat remnants between, to the hard plugs and dykes of its throat standing alone over a plain (a volcanic neck).
  A hot spot's island: steep cliffs and deep amphitheatre valleys within a few Myr in the wet (Kaua'i, some 5 Myr), then worn and sinking; in
  warm seas, its reef left as an **atoll** once it has sunk; older than some 30 Myr, a flat-topped seamount under the sea (a guyot) [S82].
- **Snow and ice on them**: by the lapse rate (4.4): high volcanoes carry caps and glaciers even in the tropics (Kilimanjaro's, Chimborazo's).

#### How the map places them (section 9, levels 2 and 3)

1. **From the plates** (level 2): arcs along every edge where a plate sinks, on its upper side at its segment's distance; ridges and rifts along
   the parting edges; hot spots by stream 2007, each with its chain or its giant by the regime.
2. **Fields, seamounts, flood basalts, paterae, Venus's edifices** by their rules, each as an area on the map.
3. **Each edifice** (level 3, by the place's hash, salt 2054): its kind, its size within its kind's range (a power law: many small, few big), its
   age and state, its shape by g and the air, its flows (their length by g and its lava), its crater or caldera, its lake where wet (3.11), its
   snow by height, its wear by its age and the climate (4.7).
4. **What goes round it** (salt 2055): its ash downwind, hot springs, geysers in their few fields, maars where wet, tuyas where ice lay, mud
   volcanoes in their basins.
5. **The gate**: placed like any other (section 0); a volcanic or geothermal gate is one whose place is in such a province, its lava only where
   2.8 allows it. The soundscape's far eruptions (`ambience/ground.ts`) and the plumes (`plumes.ts`) take their rate and distance from the active
   volcanoes the map has within sight of the gate.
- **Source**: [S76] to [S96], [S11]. **Seeded**: stream 2007 (hot spots), 2008 (flood basalts), 2003 (the plates' motion, for chains); places by
  hash (salts 2054, 2055).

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
- **In depth**: rivers in 3.10, lakes in 3.11, coasts drowned or built out by the sea's history in 3.9.
- **Source**: [S16], [S9]. **Seeded**: by the global map (section 9), no draw.

### 3.2 Ice: glaciers and ice sheets

- **Says**: snow that does not melt in summer becomes ice; on land it flows as glaciers and ice sheets. They carve U-shaped valleys, cirques, sharp
  ridges and horns, scour lakes, leave moraines and drumlins; where they reach the sea, fjords. A sheet over a whole region (Antarctica) is a
  white dome some 2 to 4 km thick, flat inside, its edges glaciers between mountains.
- **Numbers**: ice stays above the line where the summer's mean is about 0 °C (the equilibrium line), which follows the lapse rate (4.6); an ice sheet
  where the yearly mean is under about −10 °C and snow falls; on a world whose whole year is under about −15 °C, ice to the coasts and frozen seas.
  Valleys that glaciers held lie where the mountains reach some 1,000 m over the summer snow line, and in the last ice age's reach on a world whose
  climate the seed has swung (stream 2012: none, mild or strong, its ice reaching 10° to 20° nearer the equator than today's; when a world may have
  them at all, and what else they leave, in 3.9).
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

### 3.8 Mountain ranges: what they look like, and why

A range is a balance: rock pushed up by the plates, worn down by water, ice and gravity. Everything one sees in it follows from that balance, from
the whole belt down to one valley's sides. The rules below take the range's kind and age (2.6, 2.7) and give it its shape.

- **In plan**: a belt as long as the plate edge that made it (hundreds to thousands of km), its width by kind (2.6), curving as the edge curves (the
  Alps, the Himalaya and the Andes are arcs, never straight). Its main crest (the divide) runs along it, but **not in its middle**: a range is a wedge,
  short and steep on one side, long and gentle on the other [S25]. The steep side faces where the rock is pushed up fastest: the ocean and the trench
  on a coast's cordillera (the Andes' Pacific side), the plate that dives under in a collision (the Himalaya's south front). If the wind brings its
  rain to that side, it stays steep: rain wears it faster, the rock rises faster to make up for it (New Zealand's Southern Alps, wet and steep in the
  west, broad and dry in the east) [S25].
- **Its valleys, at the scale of the belt**: big rivers leave a linear range at **regular intervals**: their mouths at the range front are spaced at
  about half the distance from the front to the main divide (the ratio 1.9 to 2.2 in 11 ranges) [S26]. So a range 200 km wide (100 km from front to
  divide) sends out a large river some every 50 km, each draining a basin about twice as long as it is wide, set across the range. Inside the belt,
  where the rock is folded in parallel ridges, rivers run **along** the ridges in the soft rock and cut **through** them now and then in narrow gaps
  (the "trellis" pattern: the Appalachians, the Zagros).
- **Its valleys, at the scale of a hillside**: small valleys are evenly spaced too, at a distance set by how fast soil creeps compared with how fast
  running water cuts: 30 to 300 m in the places measured [S29]. Wet soft land, closely spaced; dry or hard land, wider spaced. Smooth rounded hills
  where creep wins (little rain, much soil), a fine branching net of gullies where water wins (badlands).
- **Its slopes**: in a range rising fast, the valley sides do not get steeper and steeper; they reach the angle the rock can hold (about 30 to 35° on
  average, the threshold) and from there landslides take away what is pushed up [S28]. So young high ranges have straight steep sides of about that
  angle, sharp crests, deep V valleys; more uplift makes them higher, not steeper. Only strong rock stands in cliffs, and only in pieces.
- **Its height**: ranges are capped three ways, whichever comes first: the rock's strength (`H_max = 9 km / g`, 2.7); erosion catching up with
  uplift; and, where glaciers have been, **the snow line**: ice wears down whatever rises much above it, so a glaciated range's land gathers within a
  few hundred metres of the snow line of its last ice age and only its peaks stand a kilometre or two higher (the "glacial buzzsaw"; across Earth's
  ranges, the highest peaks follow the snow line's height better than the tectonics) [S27]. So a cold world's ranges are lower, a warm world's higher,
  all else equal. Behind a great collision lies a **plateau**, flat, high, dry (Tibet about 5 km, the Altiplano about 3.8 km): the thickened crust
  cannot stand higher and spreads sideways. Rule: at most `0.55 × H_max`.
- **By kind** (2.6), what one sees:
  - **Collision** (Himalaya, Alps): the highest, glaciers and sharp horns, a steep front, a plateau behind if long-lived; parallel zones (foothills,
    the high range, the plateau) each a few tens to 100 km wide.
  - **Cordillera on a coast** (Andes, Cascades): a range with a line of volcanic cones standing over it 100 to 300 km from the trench, each cone its
    own shape (2.8); a narrow coastal plain on the trench side, a broad low foreland on the other.
  - **Fold-and-thrust belt** (Zagros, Jura): long parallel whaleback ridges, 5 to 15 km apart, tens to a couple of hundred km long, their ends
    plunging into the plain like ships' hulls; rivers through their gaps.
  - **Stretched crust** (Basin and Range): tilted blocks some 20 to 40 km apart, each a range with one steep straight face (its fault) and one gentle
    back slope, between them flat dry basins filled with fans and salt flats; closed drainage is common (3.11).
  - **Rift** (East Africa): a long trough 30 to 60 km wide, steep walls, lakes along its floor, volcanoes on its shoulders.
  - **Old closed edges**, as they wear: first rounded ridges, the valleys broad; then only the hardest beds stand as long straight ridges with soft-rock
    valleys between (the Appalachians' ridge and valley); in the end a plain with isolated hills (3.9, inselbergs).
- **How fast**: active ranges wear away at about 0.5 to 2 mm a year, the fastest some 5 to 10 mm (Taiwan, the Himalaya's great bends); old ranges
  some 0.02 mm (the Appalachians) [S31]. Because the crust floats, taking 1 km of rock off a range lifts the rest some 0.8 km: the mean height falls
  only about a sixth as fast as rock is removed, and peaks between deepening valleys can even rise. That is why old ranges last hundreds of millions
  of years (models give 1 to 10 Myr without it, hundreds of Myr with it and a threshold before water can erode) [S31]. The `τ` of 2.7 stands.
- **Rain on the range** (4.4): in the middle latitudes the rain grows with height up to 2 to 3 km; in the tropics it peaks lower, at 1 to 1.5 km,
  higher slopes drier [S51]. The windward side's forest climbs higher than the lee's; the lee may be a desert at the range's foot.
- **From**: the plate edge (2.6), g, the belt's age (stream 2006), the climate (rain, wind, the last ice age's snow line: 3.9). **Source**: [S25] to
  [S31], [S51]. **Seeded**: which side is steep by the edge (no draw); each range's ridges and valleys by the place's hash (salt 2050).
- **For the 3D map** (section 9): the range is laid out at level 2 as an uplift field (a wedge across the belt, steep side by the rule above), not as
  heights: the heights come from water's way (3.10), which then puts the valleys where they belong and the crests between them. Peaks are capped as
  above. This is the approach of [S49]; kept to a few passes (section 9's rule).

### 3.9 Deep time: what climate did to the land

A landscape is the record of all the climates it has lived through, not only today's. Earth's land was shaped in turns by ice ages and warm ages,
by seas rising and falling, by a sea that dried; the rules give each world a short history drawn from its facts, and its land shows it.

- **Two clocks**:
  - **Slow** (tens to hundreds of Myr): a world lives in a warm "greenhouse" age (no ice at the poles, high seas) or a cold "icehouse" one (ice caps,
    ice ages). Earth has had some five icehouses in 3 Gyr; today's began some 34 Myr ago. What tips it: carbon dioxide (set over millions of years by
    the weathering of rock, which pulls it out faster when warm: a thermostat that needs **water and rock exposed to rain**, so plates [S52]) and
    land near a pole for ice to sit on. Twice Earth froze almost whole ("snowball", ice to the equator for millions of years) and thawed by the
    volcanoes' gas building up while weathering stopped [S52].
  - **Fast** (tens of thousands of years), only inside an icehouse: the orbit's slow swings, its tilt (Earth: 41,000 years), its eccentricity
    (100,000), the wobble of its axis (some 20,000), make the ice sheets grow and melt again and again: dozens of ice ages in the last 2.6 Myr, every
    41,000 years at first, every 100,000 since about 1 Myr ago (why, still argued) [S32].
- **A world's tilt without a big moon**: a large moon holds a planet's axis steady; without one, the tilt can wander chaotically over tens of degrees
  (Earth's could range from 0 to 85° without the Moon; Mars's swings by tens of degrees) [S33]. So a moonless world's climate swings harder: stronger
  ice ages, its ice reaching farther and leaving more marks. The rule reads `moons.ts`: no moon over about a hundredth of the planet's mass, its ice
  ages drawn one step stronger.
- **The rule** (stream 2012, now with conditions): ice ages only for a world in an icehouse: liquid water, a mean warmth between about −5 and 20 °C,
  and land within 30° of a pole or ranges over the cold snow line; then none, mild or strong by the draw (one step stronger without a big moon). A
  greenhouse world (warmer, or no land near its poles) has none; a world colder than that is in a lasting ice age already (its ice where 3.2 puts it).
  Stream 2013 draws the long phase: its seas high or low (below), whether a closed sea once dried (below).
- **Sea level falls and rises**:
  - **With the ice ages** the sea falls as the ice sheets take its water: some 120 to 130 m on Earth at the last one (26,000 to 19,000 years ago),
    laying bare the shelves (which is why Earth's shelves end at about that depth: they were the coast again and again) [S34]. Rivers then ran out
    across the shelves and **cut valleys into them**; as the ice melted the sea came back up and **drowned those valleys**: branching bays with
    steep sides where the land was not glaciated (rias: Galicia, Brittany, Chesapeake Bay), fjords where glaciers had carved them [S34]. Islands
    that were hills; straits that were land bridges. **Rule**: on a world with ice ages, coasts are drowned: rias, fjords, estuaries, many islands
    close to shore, deltas small (the rivers have had only some 7,000 years to build them since the sea stopped rising). Without ice ages, coasts are
    straighter, deltas built far out, coastal plains wide. The sea's fall is `ice volume / ocean area`: a strong ice age on a mostly-ocean world
    lowers it less, on a land world more; from 30 m (mild) to 150 m (strong), held to the world's water.
  - **Where the ice lay**, the land was pressed down by its weight and still rises once it is gone: beaches raised up to some 300 m over today's sea
    round where the great sheets were (Scandinavia, Hudson Bay), stepped like stairs up the slopes [S34]. **Rule**: raised beaches within the last
    ice sheets' reach, on coasts.
  - **Over tens of Myr** the sea rises and falls by a few hundred metres as plates speed up or slow (fast plates, young swollen ridges, a high sea):
    in Earth's warm Cretaceous it stood some 100 to 250 m higher and shallow seas covered the continents' insides. **Rule** (stream 2013): a world
    in a high-sea phase has shallow inland seas over its continents' low middles (more coasts, wetter interiors); in a low-sea phase, wide plains
    of limestone and chalk where such seas were (karst, 3.5, needs them).
- **A sea that dried, and the canyons it left**: some 6 Myr ago the Mediterranean was cut off from the ocean and largely evaporated for some 600,000
  years; the rivers falling into it cut deep canyons, the Nile's hundreds of metres to perhaps 2.5 km below today's sea (how far the sea really fell
  is argued: 600 m to more than 2 km), then the ocean came back and filled them with sediment [S35]. Titan has canyons hundreds of metres deep, steep
  walled, flooded by methane to the level of the sea they flow into: the land rose or its sea fell [S47]. **Rule** (stream 2013, rare): on a world
  with a sea nearly closed by land and a dry climate round it, that sea once dried; the rivers falling into it have **gorges cut far below the sea's
  level**, now drowned (long narrow deep inlets) or, if the sea is gone for good, dry (a salt basin far below the sea, its walls cut by canyons).
- **Every fall of the base level cuts**: when the sea, a lake or a fault's block drops, the river steepens at its mouth and the steep part (a
  knickpoint: rapids, a waterfall) travels up the river, the valley below it deepened and narrowed [S30]. Each swing leaves a **terrace**, a flat
  step on the valley's side where the old floor was: valleys of worlds with ice ages have flights of terraces.
- **Canyons**: a river cuts a canyon where the land rises under it faster than its sides wear back. The Grand Canyon: the plateau lifted flat, a
  river from wetter mountains crossing it, some 1.5 km cut in some 6 Myr (90 to 300 m a Myr), in a dry climate that keeps its sides steep [S36].
  **Rule**: canyons where (1) a plateau or block was raised (the regime's uplift, or a base-level fall above), (2) a river crosses it that is fed
  from wetter land upstream (an "exotic" river), (3) the climate over the canyon is dry (rain under some 400 mm: in a wet climate the sides soften
  to a V and fill with forest), (4) the rock is layered: hard beds stand as cliffs, soft ones as slopes between, so the walls go down in steps
  (sandstone, limestone, basalt flows). Their depth: uplift × time, at most the plateau's height over the river's mouth. Rivers older than a range
  rising across them keep their course and saw through it in a gorge (the Arun through the Himalaya).
- **What the ice ages leave besides valleys**:
  - **Megafloods**: ice dams a river, a lake fills behind it, the dam breaks: at the end of the last ice age, Lake Missoula emptied dozens of times
    across Washington at up to some 10 million m³/s, stripping the soil to bare basalt, cutting dry canyons and dry falls (Dry Falls: some 120 m high,
    5 km wide), leaving current ripples many metres high (the Channeled Scablands) [S37]. Mars's outflow channels are the same writ larger.
    **Rule**: rare, on worlds with strong ice ages, downstream of where the ice sheet's edge crossed a river valley.
  - **Pluvial lakes**: in cold wet phases, desert basins filled with great lakes (Lake Bonneville, some 300 m deep and 50,000 km², overflowed and
    fell by 105 m in one flood; its remnant is the Great Salt Lake) [S37]. **Rule**: on a world with ice ages, a desert's closed basins have
    **old shorelines** as level benches round the hills over their salt flats, the biggest ones some tens to hundreds of metres up.
  - **Loess**: dust blown off the bare outwash plains of the ice and off deserts, laid as deep soft silt (the Chinese Loess Plateau, some 640,000 km²,
    up to some 300 m thick, cut into steep gullies) [S53]. **Rule**: downwind of the old ice's edge or of a big desert, smooth hills of loess, steep
    gullied valleys.
- **What weather does to rock over millions of years**:
  - **Hot and wet**: rock rots in place tens of metres deep (red and yellow laterites, 30 to 60 m and more); where the rotten rock is stripped, the
    sound rock under it shows as smooth domes and isolated hills rising sharply from a plain (inselbergs, bornhardts: Uluru, Rio's Sugarloaf), on old
    stable continents that have been warm and wet for tens of Myr (etchplains) [S45]. **Rule**: an old stable continent's inside (no plate edge for
    some 100 Myr) in a warm wet or seasonally wet climate: a plain with inselbergs, red soil.
  - **Cold**: frost splits rock along its cracks: angular blocks, screes under every cliff, boulder fields on flat tops, shattered crests (3.3).
  - **Dry**: salt crystals and heat break rock grain by grain: honeycomb hollows, arches in sandstone, a dark varnish on old stones; the wind sands
    rock into ridges along it (yardangs) where it blows one way and sand is about.
  - **Semi-dry erodes most**: rain wears the land most where there is just enough to run off but too little for plants to hold the soil (some 250 to
    350 mm a year), so the semi-arid lands have the sharpest gullies and the most badlands [S46].
  - **No air**: nothing of this; only impacts, the sun's wind and the day's heat (2.11).
- **From**: water, warmth, land near the poles, the regime, moons, the year's tilt. **Source**: [S32] to [S37], [S45], [S46], [S52], [S53].
  **Seeded**: streams 2012, 2013; places by hash (salt 2051).

### 3.10 Rivers: how they form, what shapes them

- **Where a river begins**: rain that soaks in comes out lower as springs; what runs over the ground gathers in rills, rills in gullies. A channel
  begins where enough water gathers on a steep enough slope: the area it drains times the slope squared stays about constant at the channel heads of
  one place [S54]; on the ground, streams start from some 0.01 to 1 km² drained (sooner in wet, bare or steep land). Rivers that show on the global
  map are those over 100 km² (wet) to 1,000 km² (dry) (3.1).
- **The network**: rivers join in a tree. Counting from the sources up (Strahler's orders: two first-order streams make a second-order one, and so on),
  each order has 3 to 5 times fewer streams than the one below, each 1.5 to 3.5 times longer, draining 3 to 6 times more [S42]. Its pattern shows
  the rock: **branching like a tree** on even rock (the commonest); **trellis**, long parallel streams joined at right angles, on folded ridges;
  **radial**, out from a volcano or a dome; **rectangular**, along a jointed rock's cracks (granite, sandstone); **centripetal**, into a closed
  basin or a crater; **deranged**, lakes and swamps strung together without order, on land the ice left only lately (3.11). A river's length goes
  with its basin by Hack's law (3.1).
- **Its long profile**: steep at its head, flatter downstream, concave: its slope falls as a power of the area it drains, `S = k_s × A^(−θ)`, `θ`
  about 0.45 (0.4 to 0.6); `k_s`, its steepness, is higher where the land rises faster or the rock is harder [S30]. A step in that curve (a
  knickpoint: rapids, a waterfall) marks a hard bed, a fault, or a fall of the base level still travelling up (3.9). This is the rule the map carves
  rivers with (below).
- **Its size**: its water is the runoff (rain − evaporation, section 4) over the area it drains: 1 mm a year over 1 km² is some 0.00003 m³/s, so
  300 mm over 10,000 km² is some 95 m³/s. Its width and depth grow with it: width ≈ `7.2 × Q^0.5` m, depth ≈ `0.27 × Q^0.39` m (Q in m³/s, the
  year's mean) [S39]: a 100 m³/s river some 70 m wide and 1.6 m deep; 10,000 m³/s some 700 m and 9 m. Its speed hardly changes downstream.
- **Its pattern** [S38], [S40]:
  - **Meandering**: on gentle slopes, with fine sediment and banks held by roots or clay. Its bends repeat every 7 to 12 widths, each bend's radius
    2 to 3 widths; bends grow and migrate, and when two meet the loop is cut off and left as an **oxbow lake** (3.11). A meandering river lies on a
    flat floodplain some 10 to 20 times its width, with natural levees along it and swamps behind them.
  - **Braided**: on steeper slopes with much coarse sediment and weak banks: many shallow channels splitting and joining across a wide bed of gravel
    bars. In front of glaciers (outwash plains), on mountain fans, in deserts after a storm. At the same flow, braids need a steeper slope than
    meanders do [S38].
  - **Anastomosing**: in very flat wet lowlands, several stable channels round long wooded islands.
  - **Straight**: only for short stretches, or held by rock or a fault.
  - **Without land plants**: banks are weak, so rivers braid more, wander faster (up to ten times) and spread wider; meanders were long thought
    impossible before plants, now only rarer (argued) [S40]. **Rule**: on a world whose land has no plants (no life, or life only in the sea),
    rivers braided or wide and shallow, meanders few and loose; with plants, meandering wherever the slope is gentle.
- **Where it ends**:
  - **At the sea, a delta** if it brings more sediment than the sea takes away; its shape by what wins [S41]: the river (long fingers of land along
    its branches, the "bird's foot": the Mississippi), the waves (a smooth arc or a point, its sides beaches: the Nile, the São Francisco), or the
    tides (a wide funnel with long islands along the flow: the Ganges). Else an **estuary**, a drowned mouth (3.9). The tides come mostly from a
    moon: their height goes as its mass over its distance cubed (the Moon makes about twice the Sun's on Earth); **rule**: a world with a big close
    moon has wide funnel mouths and tidal flats; a moonless one smooth wave-built deltas and small tides (the sun's only).
  - **At a mountain front, a fan**: where a steep valley opens on a flat basin, the river drops its load in a cone some 1 to 20 km across, sloping 2
    to 10°, its channels shifting over it; in dry lands fans join along the whole front (bajadas).
  - **In a closed basin**: a lake, a salt lake or a salt flat (3.11), or it dries out on the way (in deserts, rivers lose water to the ground and the
    air; wadis run only after storms). Some 18 to 20 % of Earth's land drains to no sea [S44]; most of it in the dry belt behind ranges.
  - **Exotic rivers** cross deserts fed from wet mountains far off (the Nile, the Colorado, the Indus): a green ribbon through dry land.
- **Other worlds**: Titan's rivers are methane and ethane; they cut steep canyons into its ice bedrock and run into its polar seas (Vid Flumina: over
  400 km long, canyons 240 to 570 m deep with walls over 40°) [S47]. Mars kept, from its wet youth, branching valley networks (rain or snowmelt),
  hundreds of crater lakes (some 210 with an outlet, some 205 without), deltas in craters (Jezero), and huge outflow channels from floods [S48].
  **Rule**: on a world that once had water and no longer does (Mars's kind: a solid core, thin air, its water gone), old dry valleys, deltas and
  crater lakes as dry beds, worn and cratered as its age says.
- **How the map makes rivers** (section 9, level 2 then 3), in a few passes, nothing iterated to convergence:
  1. **Uplift, not heights**: from the plates (2.6), the volcanoes (2.8) and the rock: how fast each cell rises, and how hard its rock is.
  2. **Where water goes**: flood the land inward from the sea (a "priority flood"), each cell taking as its downstream neighbour the one the flood
     came from, ties broken by the cell's index; hollows found on the way are lakes or closed basins (3.11) [S50]. One pass, exact, the same in
     every browser on rounded heights.
  3. **How much water**: each cell's runoff (rounded to whole units) added down the tree: the drained area and the flow of every river, integers.
  4. **Carve**: from every mouth up the tree, the river's height follows its steady-state profile (`S = k_s × A^(−θ)`, `k_s` from the uplift and
     the rock): one pass, as in [S49] and [S30]. Cells off the rivers rise from their river at the slope their rock can hold (3.7, 3.8), so crests
     form halfway between valleys by themselves.
  5. **Shape**: meanders, braids, deltas, fans, canyons and lakes as above, by each place's hash (salt 2052): drawn at level 3 and on the ground,
     never simulated.
- **Source**: [S30], [S38] to [S42], [S44], [S47] to [S50], [S54]. **Seeded**: no draw of its own; places by hash (salt 2052).

### 3.11 Lakes: how they form, what holds them

- **Says**: a lake needs a hollow with no way out lower than its rim, and more water coming in than evaporates. Lakes are short-lived in geological
  time: most fill with sediment in some 10,000 to 100,000 years, only rift lakes last millions (Baikal, some 25 Myr and 1,600 m deep). So a world's
  lakes are mostly from its last ice age, its active rifts and volcanoes, its rivers' wandering.
- **Kinds by what made the hollow** (Hutchinson counted 11 kinds and 76 types; glaciers, faults and rivers make some nine in ten) [S43]:
  - **Glacial**, the most numerous: on old rock scoured by ice sheets, thousands of irregular lakes with many islands, strung along the scour
    (Canada, Finland: lakes a tenth of the land); long deep narrow lakes in glacial troughs and behind moraines at their mouths (the Alps' and the
    Finger Lakes); small round ones in mountain cirques (tarns); round kettle ponds in the outwash where buried ice melted. Only where the ice lay
    (3.2, 3.9).
  - **Tectonic**: long, narrow, very deep lakes on rift floors (Tanganyika, Baikal); great shallow or deep ones in basins between ranges (the
    Caspian).
  - **Volcanic**: round, deep, steep-walled lakes in craters and calderas (Crater Lake); lakes behind lava flows that dammed a valley.
  - **Rivers'**: crescent oxbows beside meanders, floodplain lakes behind levees.
  - **Dissolved rock**: round sinkhole lakes in limestone (Florida) (3.5).
  - **Landslides**: a valley blocked by a fallen slope; deep, but short-lived (the dam breaks or is cut).
  - **Wind**: pans scooped out between dunes or on dry plains, filling after rain.
  - **Shore**: lagoons behind sand bars and spits along low coasts.
  - **Impact**: round lakes in craters on worlds with water.
  - **Thaw**: thousands of shallow lakes in frozen ground (3.3).
- **Their shapes by origin**: round (craters, calderas, sinkholes, kettles), long and narrow (rifts, glacial troughs), crescent (oxbows), widest at
  the dam (landslides, moraines, lava), ragged with many islands (scoured shields), long and parallel to the coast (lagoons).
- **How many, how big**: many small, few large: the number bigger than an area `A` falls about as `1 / A` [S43]. Lakes cover some 3 % of Earth's land,
  far more on glaciated shields, almost none on old dry land. **Rule**: the map places lakes by their kind's conditions; within a cell's land, by the
  power law (salt 2053).
- **Open or closed, fresh or salt**: where the rain over its basin can fill the hollow, the lake overflows at its lowest rim and a river leaves it:
  it is fresh. Where evaporation wins, it shrinks until the water lost over its surface equals what comes in: its area is `A_lake = runoff × A_basin
  / (E − P)` (E, the evaporation over open water, some 1 to 2.5 m a year in hot dry lands; P, the rain on it); if that area is less than the hollow's
  at its rim, the lake is closed and **salty**, its shores white with salt; if it is tiny, the basin is a **salt flat** that floods now and then.
  The map takes this rule at step 2 of 3.10: every hollow the flood finds is a lake at that level, or a full one spilling over. Closed lakes swing
  with the climate (Lake Chad); old shorelines over them on worlds with ice ages (3.9).
- **Other liquids**: Titan's methane lakes and seas lie round its poles, where its air's methane rains [S47]; the same rule with methane's
  evaporation.
- **Source**: [S43], [S44], [S47], [S50]. **Seeded**: by the map; each lake's shape by its place's hash (salt 2053).

### 3.12 Mountains at the human scale: what one sees, and why

The owner's request (2026-12-10): "Do researches about mountains and specifically what they look like, what shapes them and how we can improve
their looks in smaller level of grandeur (starting to think about human perspective views and visuals now, the end result of why we built this
whole thing)."

Sections 2.7 and 3.8 make the ranges; this is what they must look like to someone standing in them or flying over them. Realism here is of
**form and placement**, drawn in the game's own style (the owner's rules: flat, crisp, one coherent look, never photographic, never marbled): the
right shapes in the right places, each in a few flat tones.

#### Why generated mountains look false, and the rules against it

1. **Noise is the same upside down; land is not.** Turn a noise field over and it is still a plausible noise field; turn real land over and it is
   absurd: its ridges are sharp and branching, its valleys smooth, rounded or flat-floored (filled by rivers, ice and rubble), and they all drain
   [S97]. Smooth noise also has no crests at all, and "ridged" noise only makes them everywhere alike [S97]. **Rule**: the heights come from water's
   way (3.10) and ice's (below), never from noise alone; noise only adds detail within what they made, and differently on ridges (sharper) and in
   valleys (smoother, filled).
2. **A range is a skeleton of peaks, saddles and ridges.** Every peak is joined to a higher one through a saddle; how far a peak stands above its
   saddle (its prominence) and how far it is from a higher one (its isolation) follow distributions that differ from range to range and that
   viewers judge by, whether they know it or not; terrain made to match them was judged more plausible [S98]. **Rule**: the atlas (section 11)
   measures each world's peaks' prominence and isolation against Earth's ranges of the same kind; the carving's uplift is adjusted until they agree.
3. **Roughness is not the same everywhere.** Real land is smooth low down and rough high up, smooth where soil lies and rough where rock shows;
   a single fractal everywhere ("mono-fractal") is one of the commonest tells of generated land [S97]. **Rule**: detail by height, slope and rock.
4. **Slopes gather near a limit.** In a range rising fast, most hillsides stand near the steepest their material holds (some 30 to 35°: 3.7, 3.8,
   [S28]); steeper only where rock stands as cliffs. A real range's slopes pile up just under that angle; noise spreads them evenly. **Rule**: the
   amplification (below) wears every slope down to its material's angle, as a talus would; only rock steeper, and only where the rock allows (4).
5. **Rock has a grain.** Layers, folds and cracks steer everything one sees close up [S99]:
   - **Tilted layers** make lopsided ridges: a steep front where the soft layer under a hard one wears back, a gentle back along the hard layer
     itself; a **cuesta** where the layers dip gently, a **hogback** where they dip over some 30 to 40°, **flatirons** where a hard layer's back
     leans on a range's flank. Ridges then run along the layers' strike, valleys in the soft ones between [S99].
   - **Flat layers** (sandstone, limestone, basalt flows) make **cliff bands**: the hard beds stand as cliffs at the same height all along a valley,
     the soft ones as slopes of rubble between; seen as level lines across a whole mountainside (the Grand Canyon's steps).
   - **Cracks** (joints) cut cliffs into faces, towers and pinnacles along their directions; granite splits into domes and rounded blocks.
   - **Rule**: each province of the map has its beds' strike and dip (fold belts along their range, flat layers on plateaus and old seas' floors,
     none in granite or lava fields), its hard and soft layers by its rock (2.10); the region (level 3) sets the land into steps where hard beds
     outcrop, and turns ridges along the strike.

#### A range as one comes closer

- **50 to 150 km**: overlapping ridgelines, each farther one paler, lower in contrast and bluer (aerial perspective: the air scatters blue light
  between the eye and the far slopes; it shows beyond about a kilometre, stronger in thick or hazy air) [S100]; the crest a sawtooth of peaks
  spaced like its valleys; the snow line roughly level along the range, lower on its shaded side; clouds caught on its windward side (4.4).
  The game's air already does this for the 2D ranges (`skyDecks.ts` `airThrough`, `among.ts`): the 3D view takes the same air.
- **5 to 20 km**: the valleys and the spurs between them; the forest's upper edge a ragged line (below); the bare rock above it in bands and
  gullies, a grey cone of scree at the foot of each gully; snow lingering in gullies, cirques and on the shaded faces; fans of rubble where side
  valleys open onto the main one; moraines as long ridges along a glacier's old edges.
- **0.5 to 2 km**: the shapes that name a mountain:
  - **Glaciated**: **cirques** (armchair hollows, floors under 20°, headwalls steeper than 31 to 36°, often a lake), **arêtes** (knife-edge ridges
    between two cirques), **horns** (where three or four cirques meet: a pyramid of three or four faces), **cols** (passes where two cirques cut
    through the ridge between them) [S101]; U-shaped valleys with side valleys hanging over them and waterfalls from those; lakes behind moraines.
  - **Couloirs**: steep gullies between rock ribs, holding snow [S101]; **cornices** overhanging the lee side of crests (below).
  - **Scree and talus**: loose rubble under every cliff at some 31 to 36° [S101], gathered into cones whose tip is the gully above; big blocks roll
    farthest, so a cone is fine at its top and bouldery at its foot (fall sorting).
  - **Cold rubble that creeps**: **rock glaciers**, tongues and lobes of blocks with ice inside, furrowed and ridged across, ending in a steep
    front; **ramparts** of debris at the foot of lasting snow patches; both on cold dry mountains above the trees [S102].
- **At the foot**: boulders sized by what fell, lichen on the old ones (section 7), grass and alpine plants between, water running under the
  scree and out at its foot.

#### Mountains by their climate (each the same rock, a different look)

| Climate (4.8) | What its mountains look like |
|---|---|
| Glaciated now or in its last ice age (3.9) | Cirques, arêtes, horns, U valleys, hanging valleys and waterfalls, lakes, moraines, bare polished rock |
| Wet, never glaciated | V valleys, sharp branching ridges, everything under plants but the steepest, fresh landslide scars, waterfalls at knickpoints, cloud on the slopes |
| Wet tropics | Knife-edge ridges, slopes fluted by gullies into steep green walls (Hawaii's pali), landslides, cloud forest |
| Dry | Bare rock in coloured layers, sharp break at the range's foot onto gentle rock slopes and fans, few valleys but deep ones, inselbergs |
| Cold and dry | Rubble everywhere, rock glaciers, frost-shattered crests, little snow but in hollows |
| Volcanic | 2.12 |

#### Snow on them

- **Wind** moves it: lee slopes hold about twice the snow of the windward ones beside them, the ridge as a whole no more than flat ground; on lee
  edges steeper than some 25°, **cornices** grow with each storm; windward crests are scoured bare [S103]. The wind's way is the map's (4.7,
  pass 4) and the weather's (`windAt`).
- **The sun**: shaded faces (pole-facing) keep snow longer and lower; in summer only patches stay, in hollows, gullies and couloirs.
- **Avalanches** run down the steep slopes (some 30 to 45°) below cornices and couloirs, each in its own path: through a forest it leaves a
  stripe of shrubs and grass from top to bottom, ending in a fan of debris. **Rule**: avalanche paths where such slopes hold snow above the trees;
  each a stripe through the forest below.

#### The side the sun is on

- Slopes facing the equator get more sun: warmer, drier. In dry lands the slopes facing the pole are greener and wooded while those facing the
  equator are grassy or bare; in cold lands the other way round (the sunny side greener, its trees higher) [S104]. The difference is seasonal in
  most places (70 % of the catchments measured swap at some time of year) and fades in the driest (under some 400 mm) [S104].
- **Rule**: each cell's sunlight on its own slope (4.7, pass 1, by slope and aspect), so its warmth and dryness (pass 3, pass 7), so its plants:
  ranges in dry lands striped by their valleys' sides, forest on one side and grass on the other.

#### Cold air in the valleys

- On clear calm nights cold air drains down the slopes and pools in hollows and valley floors; frost comes there weeks earlier than on the hills,
  and the plants are inverted: cold-loving trees in the bottoms, warmth-loving ones above [S105]. Morning fog lies in the same hollows
  (`among.ts`'s valley fog).
- **Rule**: a frost pocket where the ground is concave and closed (the flood of 3.10 finds them); its belt of plants shifted one step colder.

#### Scale, from the ground

- What tells the eye how big a mountain is: things of known size (trees, 10 to 40 m; boulders; the gate; people), the layers of aerial
  perspective, and detail that thins with distance at the right rate. **Rule**: trees and rocks drawn at their real sizes at every distance (never
  enlarged far off), the air's veil by the real distance, and the land's detail by the eye's distance (level 3, then 4), never a uniform texture.

#### How the 3D map builds it (levels 3 and 4)

1. **The skeleton**: from the carving (3.10), peaks, saddles and ridges; checked against Earth's prominence and isolation (rule 2).
2. **Amplification** in a few passes, each once (section 9's rule: no long simulation): the fast approximations of thermal erosion (slopes down
   to their material's angle, rubble to their feet), of river cutting and of deposition used at several scales by Schott and others [S106], and
   glacial shaping where ice was (a U valley's cross-section, cirques at the heads on the shaded side above the old snow line) [S106].
3. **The grain**: steps where hard beds outcrop, ridges along the strike, cliffs by the cracks (rule 5).
4. **Features placed by rules** (salt 2056): cirques, horns, cols; talus cones under cliffs at gully mouths; fans where valleys open; moraines at
   old glacier ends; rock glaciers on cold dry slopes; avalanche paths; snow by wind and sun; frost pockets.
5. **Tests**: the slopes' histogram peaks just under their material's angle; every cell drains; the peaks' prominence and isolation like Earth's;
   views from the ground and from the air checked by eye at each step (the owner's).
- **Source**: [S97] to [S106], [S28], [S29], [S49]. **Seeded**: no draw; places by hash (salt 2056).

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
  now and then (5 %) slowly or backwards (a Venus: 100 to 250 days). **Seeded**: stream 2020. Shown in the facts beside the game's day (done:
  `spinOf`, `PlanetBody.dayHours`), and taken into the generation from the start (the owner's decision 2): the cells' width (4.3), the winds' way,
  the climate's map.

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

### 4.7 The climate map, cell by cell: how the weather's averages place the biomes

The owner's request (2026-12-09): "Do another research pass focused on weather, wind currents, effect of planet rotation on it etc, so the weather
average influences the biome locations, rain map, warmth etc."

Sections 4.1 to 4.6 say what shapes a climate; this is how the global map (section 9, level 2) works one out for every cell, in a fixed number of
passes, nothing iterated to convergence (section 9's rule), every value rounded. Its result for each cell: the mean warmth of its warmest and coldest
seasons, its rain in each season, the evaporation its sun and air can drive, its wind (way and strength) in each season, its clouds, its storms. The
biome is read from those (5.1, 4.8); and the gate's weather (shared `weather.ts`) draws its days round the same averages, so the weather a player
lives through at the gate **is** the climate that chose the gate's biome, not a second guess at it (today `climate` in `weather.ts` takes its
averages from the biome: under section 0's order it takes them from the gate's place).

**Seasons**: the map is worked out for four moments of the year (the two solstices, the two equinoxes), each a whole pass of the steps below; a
cell's year is those four. Enough for the rain's season (mediterranean, monsoon, savanna) and for the warmth's swing.

#### Pass 1: sunlight

- Each cell's daily mean sunlight at each of the four moments, from its latitude, the sun's declination (± the tilt, `yearOf`) and the distance from
  its star(s) (two suns add up, as the scene's do).
- **An eccentric orbit** (new, stream 2014: most worlds under 0.05, a few up to 0.3, never so much that the planet leaves its star's habitable
  band unless it already does): the sunlight swings by `((1 + e) / (1 − e))²` between the far and the near point; the year's mean grows as
  `1 / √(1 − e²)`; one hemisphere's summer is short and hot, the other's long and mild [S61]. Earth's 0.017 swings it by some 7 %.
- **A locked world**: the angle from the point under the sun, no seasons (4.5).

#### Pass 2: what the ground sends back (its albedo)

- Ocean some 0.06, forest some 0.12, grass and soil some 0.2, desert sand some 0.35, fresh snow and sea ice 0.6 to 0.8, clouds over all of it
  (pass 6). The ice's whiteness feeds itself: a little colder, more ice, more sunlight sent back, colder still [S62]. Two rules come from it:
  - **The ice line jumps**: a small polar cap (some 10 to 20° from the pole, by the models' numbers) is not stable in such models (it grows or melts away), so a world has
    either a real cap or none; a world a little too far from its star freezes whole (a 2 % dimmer sun can do it for Earth in those models) [S62].
  - **No iteration**: the map takes the ice line in one step from the first warmth (pass 3 without ice), lowers the warmth under the ice by its
    albedo, and stops; if the ice reaches the tropics (within some 25° of the equator), the world is frozen over (a snowball: 3.9).

#### Pass 3: warmth

- **Along the latitude**: 4.1's `T(φ)`, its contrast `ΔT` set by how much heat the air and the sea carry to the poles: more air, smaller contrast
  (Kaspi and Showman: the contrast falls as the air's mass grows; Venus's, under 90 bar, almost none) [S21]; a faster spin, a larger contrast (the
  belts are narrower, heat crosses them less easily) [S21]. Rule: `ΔT = 60 °C / (1 + 0.35 × p) × (Ω / Ω_E)^0.15` (p in bar; today's
  `gateTemperature` contrast, times the spin's), held between 2 and 90 °C. A sea carries some of the heat: a world with more sea, a little smaller
  contrast (× `1 − 0.2 × sea share`).
- **Height**: minus the lapse rate times the cell's height (4.4, `lapseRate`).
- **Sea and land**: the sea warms and cools slowly, so a coast's seasons are small and an inland cell's large. The season's swing grows with the
  distance from the windward sea (the sea the cell's wind comes from, pass 4), from the sea's own to some three times it some 2,000 km inland; a
  coast whose wind comes off the land is continental even at the sea (Earth's east coasts in the middle latitudes) [S55].
- **The day's swing** (for the ground, the plants and `weather.ts`'s daily course): large where the air is thin or dry and the day long (Mars: some
  60 °C; a desert: 20 to 25; a wet coast: 5 to 8), small under thick air or over the sea [S63]. Rule: some `12 °C × √(day hours / 24) / (1 + p) ×
  (1.5 if the cell is dry)`, held to 1 to 120 °C.

#### Pass 4: winds and belts, from the spin

- **The tropical cell's edge** `φ_H` (4.3). Theory gives it growing as the spin slows: as `1 / Ω` in the simplest model (Held and Hou), nearer
  `Ω^(−1/3)` when eddies are counted (Mitchell and Hill), wider on a bigger hotter contrast [S57]. 4.3's `√(Ω_E / Ω)` sits between: kept, held
  between 12° and 90°.
- **Storm belts and jets**: beyond the tropical cell, the westerly jet and its storm track: one a hemisphere on Earth. On a fast spinner (or a big
  world) the eddies are small against the planet and the jets multiply, banded like a giant's: `n ≈ round(√(Ω / Ω_E × R))` per hemisphere (Earth 1;
  a 6-hour day 2; a 1.5-hour day 4: an estimate after the GCM runs of Chemke and Kaspi, up to 16 times Earth's spin) [S58]. Each jet a band of
  westerlies and storms (wet), between them bands of high pressure (dry): the rain map in stripes, the biomes in more belts than Earth's.
- **Slow spinners** (a day over some 100 Earth days, and locked worlds): one cell from the equator, or the point under the sun, to the poles; on the
  day side a broad sheet of thick clouds where the sun is high, which keeps such worlds cooler than their light would make them (they stay habitable
  nearer their star) [S59]; Venus's and Titan's air even outruns their ground (super-rotation). Rule: rain under the sun's path and its broad cloud
  deck, deserts only near the poles or on the night side, small contrasts, weak surface winds.
- **The surface winds**: from the east in the tropical cell (trade winds, curving towards the equator), from the west under each jet, from the east
  round the poles. **A backwards spinner's all reversed** (east for west): its trade winds blow from the west, its west coasts and east coasts change
  climates; a model of Earth turned backwards greened the Sahara and dried the Americas' east [S60].
- **Strength**: stronger in thin air (the same push moves less mass) and faster near the jets; `weather.ts` keeps its own gusts and storms round it.

#### Pass 5: the sea's currents

- **In each ocean basin** (the sea between continents, found on the map by flooding the sea's cells from each other), the winds turn the water in
  great loops: a subtropical one under the trade winds and the westerlies (turning clockwise in the north on a forward spinner), a subpolar one
  beyond. They are lopsided by the spin: narrow, fast and warm along their western side, the ocean's west (the Gulf Stream, the Kuroshio), a broad
  slow cool drift along the east [S64]. Along the ocean's east (continents' west coasts) in the subtropics, the wind pushes the surface water out
  to sea and cold deep water rises (upwelling): cold sea, a low lid of cloud and fog, no rain (pass 6).
- **Rule** (by coast side, latitude band and the spin's way):
  - **Continents' west coasts, subtropics** (from `φ_H − 15°` to `φ_H + 5°`): sea 3 to 8 °C colder than its latitude; fog, low cloud, very little
    rain: coastal fog deserts (the Atacama, the Namib, Baja) [S65].
  - **Continents' east coasts, subtropics and tropics**: warm sea; wet, humid, hurricanes.
  - **Continents' west coasts, storm belts**: mild winters and cool summers, rain all year, the sea's warmth brought by the westerlies (the main
    reason western Europe is milder than Canada's east, more than the Gulf Stream itself) [S66].
  - **Continents' east coasts, storm belts**: winds off the land, cold winters, hot summers (Boston, Beijing), wetter than the inland.
  - **The equator's east ocean**: a cold tongue where water rises along the equator; drier islands.
  - On a backwards spinner, east and west swap. On a world of one ocean with no continent across it, no loops: currents flow along the latitudes.
- **Heat to the poles**: a world with oceans open towards a pole has its pole milder (pass 3's `ΔT` smaller by a little more where a warm current
  reaches high latitudes).

#### Pass 6: water in the air, and where it falls

- **The world's water cycle**: the mean rain grows with the warmth, but slower than the air's water: some 2 to 3 % a degree, not the 7 % the air's
  capacity grows (the rain is limited by the heat the air can lose) [S67]. Rule: `P_mean = 1,000 mm × exp(0.025 × (T_mean − 15)) × min(1,
  sea share / 0.5)^0.5`, Earth's 1,000 mm; less on a world with little open water, none where there is no liquid (a dry world rains only from
  its lakes, once). Methane on a Titan by the same rules with methane's numbers.
- **The bands**: the rain over the year by latitude (4.3) as a share of `P_mean`, now with the belts of pass 4 (one rain peak under each jet, a dry
  band between).
- **The rain belt follows the sun**: under the warmest band, lagging the season by a month or so. Over the sea it swings little (some 5 to 10°);
  over a big continent far more, up to some 20 to 25° on Earth, drawing the sea's wind in behind it: a **monsoon** (wind and rain reverse with the
  season) [S68]. Its year's mean lies a few degrees towards the warmer hemisphere (Earth's at some 6° north, because the ocean carries heat north)
  [S69]. Rule: each moment's rain belt at the latitude of the warmest cells of pass 3, over land up to `0.8 × tilt` from the equator (Earth: 19°);
  a monsoon where a continent spans from the tropics to the subtropics: wet summers, dry winters.
- **Carried by the wind over the land** (one sweep a row, along the season's wind of pass 4, from the windward sea): the air starts with the sea's
  moisture (by the sea's warmth: a cold current's air carries little and rains less); each cell takes rain from it by its band and its uplift and
  gives back what its plants and soil evaporate:
  - **Inland**: the air's water falls off along the wind, by half in some 500 km over bare or dry land, over 1,500 km over forest that breathes it
    out again (the forests' part is argued: some find no fall at all over the great forests) [S70].
  - **Mountains**: rising air rains 2 to 3 times more on the windward slopes, highest at some 1 to 1.5 km in the tropics, 2 to 3 km in the middle
    latitudes; what crosses the crest has lost most of its water: a third or less beyond (4.4, [S51]).
  - **A cold sea**: air off it is stable, so its coast is dry even with an onshore wind (pass 5).
- **Snow or rain**: by the season's warmth at the cell; snow lies where the coldest season is under 0 °C (`weather.ts` decides the day's own).
- **Clouds**: the map's mean cloud cover by cell: high under the rain belts and the storm belts, low lids over cold seas, clear in the dry bands;
  their albedo used by pass 3 in one step (no loop). `skyDecks.ts`'s decks take their year's mean from it.

#### Pass 7: what the air can take back (evaporation)

- What the sun and the air could evaporate from wet ground (potential evaporation, PET): for alien worlds a rule by the energy is safer than
  Earth's temperature fits (Thornthwaite's, Hargreaves's `0.0023 × Ra × (T + 17.8) × √(Tmax − Tmin)`, fitted on Earth) [S71]: Priestley and
  Taylor's, from the sunlight the ground absorbs and the warmth: `PET = 1.26 × Δ / (Δ + γ) × R_n / λ` (Δ the slope of the vapour's saturation
  curve at the warmth, γ the air's constant by its pressure, R_n the absorbed sunlight less the heat radiated, λ the vapour's heat) [S72]. Earth's
  deserts some 1,500 to 2,500 mm a year, its tundra some 200.
- **The aridity**, rain over PET (UNEP's): under 0.05 hyper-arid, 0.05 to 0.2 arid, 0.2 to 0.5 semi-arid, 0.5 to 0.65 dry sub-humid, over 0.65
  humid [S73]. With the warmth, this is what places deserts, steppes and savannas, more truly than rain alone: 300 mm is a steppe in the cold and a
  desert in the heat.

#### Pass 8: storms

- **Tropical cyclones** (hurricanes, typhoons) form over seas warmer than some 26.5 °C, more than some 5° from the equator (they need the spin's
  turning), where the winds aloft do not tear them, mostly in the oceans' warm west [S74]; they track west then poleward and drench coasts and
  islands. None on a slow spinner (too little turning) or a world without warm seas. **Rule**: their tracks raise the coastal cells' rain in their
  season and `stormPower` for `weather.ts` there; their coasts get the wind-thrown look and the floods.
- **The storm belts' storms**: under each jet (pass 4), in its cold season.
- **Thunderstorms**: where the land is warm and wet in summer and the air rises (the rain belt, monsoons, warm continents' interiors in summer).

### 4.8 From the climate map to the biome: the classes

The biome table of 5.1 is read from the map through the classes Köppen made for Earth's, which are built from exactly these averages (the warmth of
the months and the rain and its season) and agree well with where the plants are [S75]. Thresholds, from pass 3 and pass 6:

- **Dry** (B) when the year's rain `r` (mm) is under the threshold: `20 × T` if 70 % of it falls in the winter half, `20 × T + 280` if 70 % falls in
  summer, else `20 × T + 140` (T the year's mean, °C); a **desert** (BW) under half of it, a **steppe** (BS) between [S75]. Hot (h) if `T` ≥ 18 °C,
  cold (k) below. Pass 7's aridity confirms it (an alien world's sun may differ from Earth's: where the two disagree, the aridity wins).
- **Tropical** (A): every month over 18 °C. Rainforest (Af) with every month wet (over 60 mm); monsoon (Am) with a short dry season; savanna (Aw)
  with a long one.
- **Temperate** (C): coldest month between −3 (or 0) and 18 °C. Summer-dry (Cs, mediterranean), winter-dry (Cw, monsoon), wet all year (Cf);
  hot summers (a, warmest over 22), warm (b), cool (c).
- **Continental** (D): coldest under −3 °C, warmest over 10 °C. The same s, w, f and a to d.
- **Polar** (E): warmest month under 10 °C: tundra (ET) above 0, ice (EF) under.
- **To the game's biomes and looks** (section 6's names where they are new):

| Class | Biome (look) |
|---|---|
| Af | Jungle (lowland; cloud forest on mountains 1 to 3 km) |
| Am | Jungle (`monsoon`) |
| Aw, As | Savanna (rainy season), dry savanna towards the steppe |
| BWh | Desert: `reg` mostly, sand seas where sand gathers (3.4), `badlands` on soft rock, `fog` on cold coasts (pass 5), canyons (3.9) |
| BWk | Desert, cold: `reg`, sand, `steppe` at its edges |
| BSh | Savanna (dry) or plains (grassland) |
| BSk | Plains (`steppe`) |
| Csa, Csb | Mediterranean |
| Cwa, Cwb | Forest (warm, monsoon); savanna where drier |
| Cfa | Forest (warm temperate, evergreen in the warm) |
| Cfb, Cfc | Forest; `rainforest` on wet windward coasts (over some 1,500 mm); heath on wet windy poor rock (granite, sandstone) |
| Dfa, Dfb, Dwa, Dwb, Dsa, Dsb | Forest (mixed, its seasons); plains where drier |
| Dfc, Dfd, Dwc, Dwd | Taiga |
| ET | Tundra |
| EF | Ice (`sheet` inside, glaciers at its edges) |

- **Then the place's own** overrides the class: swamp on flat waterlogged land (deltas, floodplains, coastal lowlands); salt flat on a dry closed
  basin's floor (3.11); beach on the coast; geothermal and volcanic on their provinces (2.8); rocky where too steep, high, young or airless; the
  height zones (montane forest, alpine meadow, snow) by the lapse rate; under the sea on the sea floor; alien flora in the niches of 5.3; crystal as
  it is. Life decides what can grow at all (5.1).
- **Alien light**: the thresholds are Earth's plants'; under a dim red star or a hot blue one the plants differ (shared `palette.ts`
  `usableLight`), but where they can grow is still set by warmth and water: the classes stand.

#### What this changes, and what to test

- **The gate's weather** (`weather.ts`) takes its averages from the gate's cell: its season's rain, warmth, wind, cloud, storms; the daily weather
  stays seeded as today round them. A desert gate on a cold coast gets fog; a monsoon gate, a wet and a dry season.
- **Today's `yearOf`** raises the tilt to 12° for seasonal biomes: under section 0's order the biome is a result, so that clamp goes (the tilt is
  drawn first, the seasons follow from it).
- **Tests** on the atlas (section 11): the share of each class over Earth-like seeds near Earth's (Köppen's land shares, roughly: B some 30 %, A
  some 19 %, D some 25 %, C some 13 %, E some 13 % [S75], the deserts' belt on west sides, the wettest coasts windward); a backwards spinner's deserts on
  the other side; a fast spinner's banded climates; a slow spinner's even, cloudy day side; a thick-air world's small contrasts; a thin-air world's
  big swings.
- **Cost**: eight passes over some 100,000 cells (section 13, decision 9) four times, plus one sweep per row: tens of milliseconds in a worker;
  measured on the bench at step 7 of section 11.
- **Seeded**: stream 2014 (the orbit's eccentricity); nothing else is drawn: the climate is what the planet makes.

## 5. Biomes: where each lies

### 5.1 The rule

Each place of the global map gets its climate (section 4: the year's mean warmth, its warmest and coldest seasons, its rain, how long its dry season),
its height, its slope, its distance from the sea, its rock and its water; its biome is read from them, as Whittaker's and Holdridge's charts read
Earth's [S23]. How the map works that climate out, and the classes that turn it into this table's rows, are 4.7 and 4.8; where the two differ in
a threshold, 4.8's (Köppen's) is the one to use. Life decides what can be there: a world without complex life has no forest, grass or alien flora, only its bare biomes (desert,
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

### 5.4 Where biomes meet: transitions and mosaics, from the ground and from the air

The owner's request (2026-12-10): "do extensive researches on how real life biomes connect to each other, how the transition between biomes happens
and how can we make it look as real as it gets from a human point of view on the ground, and flying above."

#### Two kinds of edge

- **Gradual**, where the climate changes smoothly and nothing else decides: plants change one kind at a time, the trees thin out and shrink, the
  ground's cover changes before the trees do. Such a transition is wide: the prairie-forest border of Minnesota some 100 km (a sigmoid across it);
  the forest-tundra some 145 km on average in north-west Canada (tens to several hundred km, narrow on wet sea coasts); Eurasia's forest-steppe a
  belt some 400 km wide over 9,000 km [S107], [S108], [S109].
- **Sharp**, where something switches: a feedback (fire), water, a change of rock, a cliff, a frost pocket, the coast, a lava flow's edge. A
  gallery forest along a river in a savanna ends in a few metres [S110]; savanna and forest at the same rain are two stable states held apart by
  fire: tree cover is either low (under some 50 %) or high (over some 60 to 75 %), rarely between [S111].
- **How wide**: a transition's width is how far one must go for the climate to change by what its plants tolerate: `width ≈ tolerance / the
  climate's gradient`. Earth's warmth falls some 0.5 to 1 °C per 100 km poleward in the middle latitudes, so a tolerance of 1 °C makes a belt some 100 to
  200 km wide (the forest-tundra's own); on a mountain, 6.5 °C a km of height makes the same 1 °C some 150 m of height, some 300 m of ground on a 30° slope;
  the sagebrush-to-forest transition measured from 30 m to 43 km wide, narrower the steeper the land [S108]. **Rule**: never a fixed width: it
  falls out of the gradient.

#### Inside a transition: a mosaic, each patch where it does best

The climate sets how much of each; the land decides where. Within a transition the two biomes interlock as patches, each holding the places that
suit it best, the last of each surviving in its best refuges [S107]:

- **Trees go first, and stay longest, in**: valleys and along water, hollows, the slopes facing the pole in a dry land (the equator in a cold one:
  3.12), sheltered lee sides, deep soils. **Grass, shrubs or bare ground** hold the ridges, the sunny slopes of dry lands, the flat dry
  interfluves, thin soils over rock, the burnt places, the frost pockets.
- **Forest-steppe**: steppe on the plateaus and the sunny slopes, groves and forest on the shaded slopes and in the valleys [S109].
- **Forest-tundra**: going north, the forest opens into lichen woodland (erect trees standing apart over a pale carpet of lichen), then into
  tundra with tree islands and stunted, wind-cut trees (krummholz), the last trees along rivers and in sheltered places [S112].
- **Savanna-forest**: where rain allows forest (over some 650 mm in Africa; below it the most tree cover a savanna can have grows in step with the
  rain [S113]), fire decides: a mosaic of savanna and forest patches with sharp edges, the forest in fire's shadows (along rivers, on rocky
  outcrops, on the wet side of hills).
- **Dry lands going drier**: the plant cover breaks into patterns that the water itself arranges: first gaps, then labyrinths, then stripes along
  the contours on gentle slopes ("tiger bush"), then spots 5 to 20 m across ("leopard bush"), then bare ground; bands some 10 to 50 m wide
  [S114]. Seen from the air, the most striking transition of all.
- **The mountain treeline**: over some 100 to 300 m of height the forest thins and shortens, breaks into tree islands, crouches into krummholz,
  then gives way to alpine meadow [S115]. Its height is where the growing season's mean warmth is some 6.4 °C (worldwide, ± 0.7) [S115]; higher on
  great mountain masses than on lone peaks (the "Massenerhebung" effect: by hundreds of metres) [S116]; lower down avalanche paths and in frost
  pockets, higher up sheltered gullies. Its form is either **abrupt** (a wall of forest, often where something else cuts it: avalanches, rock,
  grazing) or **diffuse** (thinning gradually, where the climate alone limits it), with or without islands and krummholz [S115].
- **The coast**: zoned by the distance from the sea: the beach, bare; embryo dunes with a few grasses; the foredune's tall marram grass; the grey
  dune, its cover closed by mosses and lichens; wet hollows between dunes (slacks) where the water table reaches the surface; scrub; forest [S117].
  A salt marsh is zoned by height in the tide's range: bare mud, pioneer plants, the low marsh, the high marsh, reeds where fresh water comes in;
  mangroves by the same rule on warm coasts.
- **Water's edge inland**: by the water table's depth, within a metre or two of height: open water, floating plants, reeds, sedges, wet meadow or
  wet woodland, then the dry land's own.
- **Rivers through dry land**: a ribbon of trees and green along every river and wadi, its edge abrupt, its width the floodplain's (a few metres
  along a wadi, kilometres along a great river) [S110]; seen from the air, the dry land's drainage drawn in green.
- **Edges of forests** are built, not cut: tall herbs, then a mantle of shrubs, then trees whose branches reach the ground on the open side; the
  forest's inside changes for some 30 to 240 m in from the edge (light, damp, its undergrowth) [S118].
- **Disturbance** makes a mosaic of ages inside every biome: burns, windthrows, landslides, avalanche paths; their sizes heavy-tailed (many small,
  a few huge) [S119]; a young stand lighter in colour, denser, lower; an old one darker, taller, gappy. **Rule**: each biome's own patches of
  ages, their sizes heavy-tailed, their edges sharp, by hash (salt 2057).
- **Cold air**: the frost pockets' inverted plants (3.12) [S105].

#### What it looks like on the ground, and from the air

- **On the ground** (metres to a kilometre): a transition is a mixture, not a line: plants of both sides side by side, one kind fading as another
  takes over; trees thinning and shrinking towards their limit; the ground cover (grass to shrubs, needles to lichen) changing before the canopy;
  patches of the other biome showing up where the land favours it (a grove in a shaded hollow, a meadow on a knoll). Lines appear only where
  something sharp is: a riverbank, a burn's edge, a rock edge, the coast, a lava flow. Looking out from the ground, the mosaic is laid on the land
  by its shape: forest filling the valleys and the shaded sides, grass on the ridges.
- **From the air** (a few hundred metres to tens of km up): the mosaic's patterns: forest branching along the streams, a range's valleys striped
  by their two sides, burns as irregular sharp-edged blobs of another tone, dryland bands and spots, the treeline and the snow line following the
  contours raggedly, colour shifting slowly over hundreds of km.
- **What never looks real**: a straight boundary; a smooth crossfade of two grounds (in a flat style, a band of in-between tones); a boundary along
  a line of latitude; blobs of noise that ignore the land's shape; the same width everywhere; every plant of one biome stopping at once.

#### How the map and the ground make it (levels 2 to 4)

1. **How much of each, everywhere**: at every cell and sub-cell, each biome's suitability from its climate class (4.8) made soft: a sigmoid across
   each threshold, its width the plants' tolerance (some 1 °C of warmth, some 15 % of rain), so widths follow the gradient by themselves.
2. **Local conditions** shift it place by place: sunlight on the slope (aspect), wetness (the drained area and the slope: 3.10's flows), soil
   depth (thin on steep ground and ridges, deep in hollows), frost pockets, wind exposure, snow (3.12), distance from the coast and the water table.
3. **Choose**: at each spot, the most suitable biome; for pairs held apart by a feedback (savanna and forest by fire, also forest and bog,
   grassland and shrubland in dry lands) the choice by a patch field instead (salt 2057): patches with heavy-tailed sizes and sharp edges,
   their share following the climate, so the edge is sharp where nature's is.
4. **Plants within it**: each plant's kind, size and density from the suitabilities at its spot: towards a limit fewer, smaller, clustered (tree
   islands: a clustered placement, never a regular one); krummholz at the treeline; patterns where water arranges them (dry lands' bands and
   spots by their wavelength, salt 2058).
5. **The ground**: every spot one material (soil, grass, sand, rock, snow), switching in patches and tufts, never a blend of two.
6. **Precomputed, not simulated**: a library of how each biome's plants spread under each condition, read at each spot (as EcoBrush and its kin
   do [S120]), rather than growing a forest for years: section 9's rule. The Ecoclimates work shows the edges, the Foehn and the vegetation's
   patterns such feedbacks make, a guide for the library's rules [S120].
7. **Tests**: transitions' widths proportional to their gradients on the atlas; tree cover's histogram two-humped where fire rules; the coast's
   zones in order; and the owner's eye, on the ground and flying, at each step.
- **Source**: [S105], [S107] to [S120]. **Seeded**: no draw; places by hash (salts 2057, 2058).

## 6. Biomes and looks missing for a coherent world

A whole planet needs places the game has no biome or look for. Proposed, as **looks of an existing biome** where the biome's plants and air fit, as
**new biomes** where they don't. Any new seasonal look is shown in all its seasons (the owner's rule).

The owner's decision 4: the work on biomes themselves is for later; **now the map needs their kinds and names**, so that it can tell every place
what it is and the art can be built on them one by one. So: every name below joins the shared list of looks (`VARIANTS`, environment.ts) or of
biomes as a name and a rule of where it lies (section 5), each drawn for now as the nearest look the game has (a `reg` as the desert's own, a
`steppe` as the plains', a `craters` as the rocky `barren`), its own art later. Titans are looks of ice. The places that are not looks (an
oasis, a river, a lakeshore, polygons, the twilight ring) are features on the map, not names in the list.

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
| Titan (hydrocarbon dunes, methane lakes, ice bedrock) | Hostile ice worlds | Ice looks `titan-dunes` and `titan-lakes` |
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

Each step its own OK, as every plan's phases (the working rules). The 3D world only (the owner's decision 5).

1. **The trial's globe from the seed**: `globe.ts` and `globeGlsl.ts` take the planet's seed in their salts, so two worlds are two globes (shared
   `globeLand` is ready for it: its notes in the side sessions' folder, `globe-land.md`). Minutes; seen at once from space; its relief the real one (section 9).
2. ~~Cheap fixes in what exists~~: done (section 10), but for mountains by `1 / g` in 3D, which comes with step 1.
3. **`geology.ts`**: done (section 10). Still to do: a page on the hub, "the atlas", showing many worlds' facts and maps at once (every tool goes in
   the hub, the owner's rule), to judge the model on hundreds of seeds as `skies.html` does the clouds.
4. **The names** (decision 4): section 6's looks and biomes in the shared lists, each drawn as its nearest for now, so the map can name its places.
5. **The global map, its land**: plates, crust, heights by gravity, sea level from water (sections 2.4 to 2.7), uplift for the carving (3.8), in a
   worker, the globe reading it. The most visible change from space: real continents and oceans, ranges where plates meet.
6. **Water's way, in one good pass** (decision 10): the rivers carved from the uplift (3.10's five passes), ranges shaped by them (3.8), lakes and
   salt flats in the hollows the flood finds (3.11).
7. **Climate and biomes on the map**: 4.7's eight passes (sunlight, albedo, warmth, winds and belts from the spin, the sea's currents, rain carried
   by the wind, evaporation, storms) and 4.8's classes, with the real spin (decision 2); then **the new order and the gate placed** (section 0):
   the biome-first draw replaced, `weather.ts` taking its averages from the gate's cell; the lore seeds searched again; the share tests (5.2, 4.8).
8. **Craters** (2.9, by the world's conditions, decision 8); **volcanoes** (2.8, 2.12): arcs, chains, rifts, fields, seamounts, flood basalts by
   the plates and the regime, each edifice's kind, size, state and wear, and what goes round them (hot springs, geysers, maars, tuyas, ash).
9. **Ice, wind, karst, frozen ground** (3.2 to 3.5): glacial valleys and fjords, dune fields, tower karst, polygons; then the world's history (3.9),
   where its conditions meet (decision 11): drowned coasts, terraces, old shorelines, loess, canyons, megafloods, inselbergs.
10. **Colours** by rock, weathering and oxygen (section 7).
11. **The region and the ground** (level 3, then GROUND_PLAN's phases), deltas, fans and meanders drawn, the missing looks' own art (section 6), one
    biome at a time, never a downgrade; the mountains' human-scale shapes (3.12: amplification, the rock's grain, cirques, scree, avalanche paths,
    snow by wind and sun) and the biomes' transitions and mosaics (5.4), checked on the ground and in flight.

## 12. Test worlds

Found with today's code (seed: biome and look, then what matters here). Under section 0's new order these seeds' gates may land in other biomes:
the table says what each planet should be; it is checked again, and the worlds found anew, at step 7 of section 11. Each should look like what it is
on the atlas and in 3D:

| Seed | World | What the rules should make of it |
|---|---|---|
| 3000 | The trial's forest, granite, g 1.14, 4.0 Gyr, tilt 14° | An Earth-like world with plates; mountains a little lower than Earth's; continents and seas; the gate in a cold forest |
| 78 | Forest (summer), slate, g 0.85, 4.9 Gyr, tilt 12° | The Earth-like yardstick: biome shares near Earth's (5.2) |
| 68 | Volcanic, lava, basalt, g 0.84, 0.73 Gyr, no life | Young and hot: plates (water in the air), many active arcs and hot spots, few craters, fresh black lava, little soil |
| 531 | Rocky, airless, slate, g 0.31, 9.8 Gyr | An old dead airless world: craters to saturation, regolith, highlands and lava seas, no pillars, mountains only crater rims and old basins' rings |
| 771 | Rocky, airless, limestone, g 0.14, 8.3 Gyr | As 531, its rock what a dead dry crust makes (anorthosite and basalt: no limestone without water, 2.10); huge simple craters (`D_sc` 21 km) |
| 161 | Desert (canyons), granite, 0.07 bar, g 0.38, 7.3 Gyr, solid core | A Mars: dead lid, a few huge extinct shields (up to 25 km), old valleys and dry seas, dust, craters, polar caps |
| 107 | Ice (frozen sea), Titan's air, g 0.77, solid core | A Titan: ice bedrock, linear dunes round the equator, methane seas at the poles, few craters, low hills |
| 41 | Rocky, thin air, a close giant's moon (`tidalHeat` 1), g 0.57 | An Io: heat-pipe, no craters, lava lakes and paterae, sulphur colours |
| 132 | Frond forest, locked to its sun, g 0.83, 7.3 Gyr | A locked world: rings round the point under the sun, the night side ice, the gate in its twilight |
| 15 | Heath (bog), locked round a brown dwarf, g 1.3 | As 132, colder; its twilight a wet moor |
| 99 | Mediterranean, tilt 64°, g 0.93, 6.9 Gyr | High tilt: the poles warmer than the equator over the year, wild seasons, a possible ice belt at the equator |
| 88 | Volcanic, hostile, 5 bar, g 2.6, 11.4 Gyr round a white dwarf | Heavy and old: low mountains (3.5 km at most), a volcanic province over an old lid; Venus-like look |

## 13. What the owner decided (2026-12-09)

1. **The planet is made, the gate is placed** on it as it is: "Worlds can change, don't bend anything, just let the generation do its work and place
   the gate without altering the terrain." Section 0 rewritten.
2. **The real spin**: yes, in the facts (done) and in the generation from the start (4.2, 4.3).
3. **Relief from space**: real, never drawn higher: "from space a planet should look accurate and respect its relief, no x times higher"
   (section 9).
4. **Biomes**: their work later; now their kinds and names, for variety to build on (section 6; section 11, step 4).
5. **The 2D scene**: put aside; the 3D world first (section 9).
6. **Accuracy**: "change whatever you need to make it accurate" (the tilt in the gate's warmth, done in section 10, and what comes).
7. **Earth**: only the SGC; no planet made for it.
8. **Craters**: yes, by each world's conditions: a moon more, an Earth-like world fewer (2.9).
9. **The map's size and the streaming's reach**: **open**, to be decided later (the owner); the options are kept here. What it is about:
   - **The global map** (level 2) is the whole planet at once: 6 faces of `n × n` cells. At `n` = 128, some 98,000 cells, each some 80 km on an
     Earth (40 on a Mars, 20 on a small moon: the cells scale with the planet). It decides what anything smaller than a few cells cannot have: at
     80 km, continents, seas, the great ranges and rivers; no island, lake or valley under some 150 km, which the region then makes up within each
     cell. At `n` = 256 (some 390,000 cells, 40 km), twice as fine, about four times the work and memory (some 6 MB at 16 bytes a cell).
   - **It must be one number for every player**: it decides where the coasts and rivers are, and two players together must stand on the same land.
     So it is not a quality setting: it is fixed by what the slowest machine the game supports builds in about a second in a worker, measured on the
     bench before it is set.
   - **The region** (level 3) is the land round the eye in cells of some 1 km (the 3D trial makes 40 m pieces today), over a reach of some
     100 to 300 km: on foot one sees some 5 km, from a 3 km summit some 200 km, from the free camera's height more. Its reach and detail can be
     quality settings, since they only add detail inside the map's cells, the same for everyone wherever they are drawn.
   - **The options**, to decide once step 5 runs on the bench:

     | Map | Cells | A cell on an Earth | Smallest feature it decides | Work and memory |
     |---|---|---|---|---|
     | `n` = 128 | some 98,000 | some 80 km | some 150 km | 1 (some 1.6 MB) |
     | `n` = 192 | some 221,000 | some 52 km | some 100 km | about 2.3 times |
     | `n` = 256 | some 393,000 | some 40 km | some 80 km | about 4 times (some 6 MB) |
     | `n` = 512 | some 1.6 million | some 20 km | some 40 km | about 16 times (some 25 MB): likely too slow to build in a second |

     | Region | Its cells | Reach round the eye | For |
     |---|---|---|---|
     | Low | some 2 km | some 100 km | weak machines; enough on foot |
     | Medium | some 1 km | some 200 km | the default proposed |
     | High | some 500 m | some 300 km | summits and the free camera |

     The map's row is one for everyone (above); the region's can be a quality level.
10. **Rivers in one pass**: "Do a one pass, but make it good" (3.10). Good means: the flood's ties broken the same everywhere, lakes filled to their
    outlets, the carving from real uplift and rock, hills from their rivers at the slope their rock holds, then each place's shape (meanders,
    braids, fans, deltas) drawn at the region by its hash, never simulated.
11. **The rare marks of history** (3.9): wanted, wherever a world's conditions make them.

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
- [S25] Critical-taper orogens and erosion: S. Willett, "Orogeny and orography: the effects of erosion on the structure of mountain belts", JGR 104
  (1999), https://www.tectonics.caltech.edu/meetings/journal_club/session4/Willett1999JGR.pdf; J. Stolar, G. Roe and S. Willett, "Controls on the patterns
  of topography and erosion rate in a critical orogen", JGR (2007), https://earthweb.ess.washington.edu/roe/Web/GerardWeb/Publications_files/StolarEtal_Patterns_JGR07.pdf;
  G. Roe, K. Whipple and J. Fletcher, "Feedbacks among climate, erosion, and tectonics in a critical wedge orogen", AJS (2008),
  https://earthweb.ess.washington.edu/roe/Publications/RoeEtal_ClimateWedge_08.pdf.
- [S26] N. Hovius, "Regular spacing of drainage outlets from linear mountain belts", Basin Research 8 (1996),
  https://scilit.com/publications/610d74ad091f2730f71a993377a6af90; P. Talling et al., Basin Research 9 (1997),
  https://wpg.forestry.oregonstate.edu/sites/default/files/seminars/1997_Tallingetal.pdf.
- [S27] D. Egholm et al., "Glacial effects limiting mountain height", Nature 460 (2009), https://doi.org/10.1038/nature08263; its critique in
  Quaternary Research, https://www.cambridge.org/core/journals/quaternary-research/article/glacial-and-periglacial-buzzsaws-fitting-mechanisms-to-metaphors/4828F3C917E238FD0405E6A0B9AF51CF.
- [S28] D. Montgomery and M. Brandon, "Topographic controls on erosion rates in tectonically active mountain ranges", Earth and Planetary Science
  Letters 201 (2002) (threshold hillslopes); D. Burbank et al., "Bedrock incision, rock uplift and threshold hillslopes in the northwestern
  Himalayas", Nature 379 (1996).
- [S29] J. T. Perron, J. Kirchner and W. Dietrich, "Formation of evenly spaced ridges and valleys", Nature 460 (2009),
  https://planetarygeoscience.uchicago.edu/doc/Perron_et_al_2009.pdf.
- [S30] The stream power law and river profiles: K. Whipple and G. Tucker, JGR 104 (1999); J. T. Perron and L. Royden, "An integral approach to
  bedrock river profile analysis", ESPL 38 (2013); B. Gailleton et al. on the concavity index, https://esurf.copernicus.org/articles/6/505/2018/.
- [S31] J. Baldwin, K. Whipple and G. Tucker, "Implications of the shear stress river incision model for the timescale of postorogenic decay of
  topography", JGR 108 (2003), https://umimpact.umt.edu/en/publications/implications-of-the-shear-stress-river-incision-model-for-the-tim/; the
  Appalachians' erosion, https://authors.library.caltech.edu/46529.
- [S32] NASA, "Milankovitch (orbital) cycles and their role in Earth's climate",
  https://science.nasa.gov/earth/climate-change/milankovitch-orbital-cycles-and-their-role-in-earths-climate/; C. Berends et al., "The
  Mid-Pleistocene Transition: a review", Reviews of Geophysics (2021), https://epic.awi.de/54254/1/berends2021rg.pdf.
- [S33] J. Laskar, F. Joutel and P. Robutel, "Stabilization of the Earth's obliquity by the Moon", Nature 361 (1993); J. Laskar et al., "Long term
  evolution and chaotic diffusion of the insolation quantities of Mars", Icarus 170 (2004).
- [S34] The last glacial maximum's sea level and the shelves' incised and drowned valleys: https://en.wikipedia.org/wiki/Incised_valleys;
  https://progearthplanetsci.springeropen.com/articles/10.1186/s40645-021-00411-0; the Sunda shelf, https://eprints.whiterose.ac.uk/143288/1/wang%20et%20al_2019_sedimentology.pdf;
  glacial rebound and raised shorelines: W. R. Peltier, "Global glacial isostasy and the surface of the ice-age Earth", Annual Review of Earth and
  Planetary Sciences 32 (2004).
- [S35] The Messinian salinity crisis: https://en.wikipedia.org/wiki/Messinian_salinity_crisis; Z. Gvirtzman et al., "Limited Mediterranean
  sea-level drop during the Messinian salinity crisis inferred from the buried Nile canyon", Communications Earth & Environment (2022),
  https://www.nature.com/articles/s43247-022-00540-4.
- [S36] Grand Canyon's incision: USGS, "Steady incision of Grand Canyon at the million year timeframe",
  https://pubs.usgs.gov/publication/70155928; https://pubs.usgs.gov/publication/70204800; NPS, https://home.nps.gov/grca/learn/nature/grca-geology.htm.
- [S37] USGS, "The Missoula and Bonneville floods: a review of ice-age megafloods in the Columbia River basin",
  https://pubs.usgs.gov/publication/70217223; https://en.wikipedia.org/wiki/Bonneville_flood.
- [S38] L. Leopold and M. G. Wolman, "River channel patterns: braided, meandering, and straight", USGS Professional Paper 282-B (1957),
  https://pubs.usgs.gov/pp/0282b/report.pdf; "River meanders", GSA Bulletin 71 (1960), https://pubs.usgs.gov/publication/70185557.
- [S39] L. Leopold and T. Maddock, "The hydraulic geometry of stream channels", USGS Professional Paper 252 (1953),
  https://pubs.usgs.gov/publication/pp252; the global fit of width and depth: K. Andreadis, G. Schumann and T. Pavelsky, "A simple global river
  bankfull width and depth database", Water Resources Research 49 (2013).
- [S40] M. Gibling and N. Davies, "Palaeozoic landscapes shaped by plant evolution", Nature Geoscience 5 (2012),
  https://sseh.uchicago.edu/doc/Gibling_and_Davies_2012.pdf; its challenge, M. Lapôtre et al., Nature Reviews Earth & Environment (2022),
  https://www.nature.com/articles/s43017-021-00249-6; https://pmc.ncbi.nlm.nih.gov/articles/PMC6575162.
- [S41] W. Galloway, "Process framework for describing the morphologic and stratigraphic evolution of deltaic depositional systems" (1975), as
  presented in https://geo.libretexts.org/Bookshelves/Oceanography/Coastal_Dynamics_(Bosboom_and_Stive)/02%3A_Large-scale_geographical_variation_of_coasts/2.07%3A_Process-based_classification/2.7.3%3A_Classification_of_deltas.
- [S42] R. Horton, "Erosional development of streams and their drainage basins", GSA Bulletin 56 (1945); A. Strahler (1957); D. Tarboton, "Fractal
  river networks, Horton's laws and Tokunaga cyclicity", Journal of Hydrology 187 (1996), https://hydrology.usu.edu/dtarb/TarbotonFractalRiverNetworksJH96.pdf;
  Britannica, "River: drainage patterns", https://britannica.com/science/river/Drainage-patterns.
- [S43] G. E. Hutchinson, A Treatise on Limnology, vol. 1 (1957), its lake kinds as summarised in https://web.pdx.edu/~sytsmam/limno/Limno09.2.Origins,48.1mb.pdf;
  J. Downing et al., "The global abundance and size distribution of lakes, ponds, and impoundments", Limnology and Oceanography 51 (2006),
  https://www.caryinstitute.org/sites/default/files/public/reprints/Downing_et_al_2006_Limnol_Ocean.pdf.
- [S44] Endorheic basins: https://en.wikipedia.org/wiki/Endorheic_basin; a global map of them, Scientific Data (2024),
  https://www.nature.com/articles/s41597-023-02875-9.pdf.
- [S45] Etchplains and inselbergs: https://en.wikipedia.org/wiki/Etchplain; lateritic regolith on tropical cratons,
  https://horizon.documentation.ird.fr/exl-doc/pleins_textes/2023-08/010088131.pdf.
- [S46] W. Langbein and S. Schumm, "Yield of sediment in relation to mean annual precipitation", Transactions AGU 39 (1958),
  https://pubs.usgs.gov/publication/70212510; its test with global data, https://esurf.copernicus.org/preprints/esurf-2021-7/esurf-2021-7.pdf.
- [S47] Titan's rivers and canyons: V. Poggiali et al., "Liquid-filled canyons on Titan", GRL (2016), as reported in
  https://www.jpl.nasa.gov/news/cassini-finds-flooded-canyons-on-titan/; Titan's fluvial and lake landscapes, https://arxiv.org/html/2502.02556v1.
- [S48] Mars's lakes and valleys: C. Fassett and J. Head, "Valley network-fed, open-basin lakes on Mars", Icarus 198 (2008); T. Goudge et al. (2015);
  https://en.wikipedia.org/wiki/Lakes_on_Mars; Jezero's outlet, https://knowledge.uchicago.edu/record/15248/files/Sporadic-Fluvial-Regime-of-Pliva-Vallis-the-Outlet-Valley-of-Jezero-Crater-Lake-Mars.pdf.
- [S49] Terrain from uplift and the stream power law, in computer graphics: G. Cordonnier et al., "Large scale terrain generation from tectonic
  uplift and fluvial erosion", Computer Graphics Forum 35 (2016), https://hal.archives-ouvertes.fr/hal-01262376; H. Schott et al., "Large-scale
  terrain authoring through interactive erosion simulation", ACM Transactions on Graphics 42 (2023), https://h-schott.github.io/publications/uplift/publi_uplift.html.
- [S50] R. Barnes, C. Lehman and D. Mulla, "Priority-Flood: an optimal depression-filling and watershed-labeling algorithm for digital elevation
  models", Computers & Geosciences 62 (2014), https://arxiv.org/abs/1511.04463.
- [S51] G. Roe, "Orographic precipitation", Annual Review of Earth and Planetary Sciences 33 (2005),
  https://earthweb.ess.washington.edu/roe/Publications/Roe_OrogPrec_AnnRev05.pdf; rain's height in the tropics and the middle latitudes:
  S. Gnann et al., Reviews of Geophysics (2025), https://orca.cardiff.ac.uk/175231/.
- [S52] The carbonate-silicate thermostat and snowball Earths: P. Hoffman et al., "Snowball Earth climate dynamics and Cryogenian geology-geobiology",
  Science Advances 3 (2017), https://pmc.ncbi.nlm.nih.gov/articles/PMC5677351; J. Walker, P. Hays and J. Kasting, "A negative feedback mechanism for
  the long-term stabilization of Earth's surface temperature", JGR 86 (1981).
- [S53] The Chinese Loess Plateau and its dust: https://cp.copernicus.org/articles/14/271/2018/; https://sites.ualberta.ca/~abush/ppp2003.pdf.
- [S54] D. Montgomery and W. Dietrich, "Where do channels begin?", Nature 336 (1988); "Channel initiation and the problem of landscape scale",
  Science 255 (1992).
- [S55] Continentality from the year's range of warmth and the latitude: W. Gorczyński (1920s), V. Conrad and L. Pollak, Methods in Climatology (1950);
  as discussed in https://www.erdkunde.uni-bonn.de/article/download/2172/2161/2175.
- [S57] I. Held and A. Hou, "Nonlinear axially symmetric circulations in a nearly inviscid atmosphere", Journal of the Atmospheric Sciences 37
  (1980); R. Caballero et al., "Axisymmetric, nearly inviscid circulations in non-condensing radiative-convective atmospheres", QJRMS (2008),
  https://faculty.epss.ucla.edu/~mitch/Publications_files/Caballero%202008%20Axisymmetric%20nearly%20inviscid%20circulations%20in.pdf;
  J. Mitchell and S. Hill, "Constraints from invariant subtropical vertical velocities on the scalings of Hadley cell strength and downdraft width
  with planetary rotation rate", JAS (2021), https://shill.ccny.cuny.edu/papers/mitchell-hill_omega-gov_jas-2021.pdf.
- [S58] R. Chemke and Y. Kaspi, "The latitudinal dependence of atmospheric jet scales and macroturbulent energy cascades", JAS (2015),
  https://www.weizmann.ac.il/EPS/kaspi/sites/EPS.kaspi/files/publications/Chemke-Kaspi-2015b.pdf; I. Held on jets and eddy size,
  https://www.gfdl.noaa.gov/?p=8203; A. Showman et al., https://arxiv.org/pdf/1306.2418.
- [S59] J. Yang, G. Boué, D. Fabrycky and D. Abbot, "Strong dependence of the inner edge of the habitable zone on planetary rotation rate", ApJ
  Letters 787 (2014), https://arxiv.org/abs/1404.4992; super-rotation on Venus and Titan: P. Read and S. Lebonnois, Annual Review of Earth and
  Planetary Sciences 46 (2018), https://web.lmd.jussieu.fr/~sllmd/pub/REF/2018AREPS..46..175R.pdf.
- [S60] U. Mikolajewicz et al., "The climate of a retrograde rotating Earth", Earth System Dynamics 9 (2018), https://doi.org/10.5194/esd-9-1191-2018;
  https://eos.org/articles/reversing-earths-spin-moves-deserts-reshapes-ocean-currents.
- [S61] I. Guendelman and Y. Kaspi, "Atmospheric dynamics on terrestrial planets with eccentric orbits", ApJ (2020), https://arxiv.org/abs/2004.14673.
- [S62] M. Budyko and W. Sellers (1969), the ice-albedo feedback in energy balance models: G. North, "Energy balance climate models" (1981, [S19]);
  K. Bowman (1982), https://people.tamu.edu/~k-bowman/pdf/Bowman_1982.pdf; G. Roe and M. Baker on snowball states,
  https://earthweb.ess.washington.edu/roe/Web/GerardWeb/Publications_files/RoeBaker_snowball.pdf.
- [S63] The day's swing and thermal inertia: N. Cowan et al., "Thermal phases of Earth-like planets", ApJ (2012), https://arxiv.org/pdf/1205.5034.
- [S64] H. Stommel, "The westward intensification of wind-driven ocean currents", Transactions AGU 29 (1948); W. Munk (1950); Britannica,
  "Ocean currents", https://www.britannica.com/print/article/1532838; https://en.wikipedia.org/wiki/Ocean_gyre.
- [S65] Fog deserts over cold upwelling: the Namib's fog and its sea's warmth, Atmospheric Chemistry and Physics 26 (2026),
  https://acp.copernicus.org/articles/26/12565/2026/.
- [S66] R. Seager et al., "Is the Gulf Stream responsible for Europe's mild winters?", QJRMS 128 (2002),
  https://ocp.ldeo.columbia.edu/res/div/ocp/gs/pubs/Seager_etal_QJ_2002.pdf.
- [S67] I. Held and B. Soden, "Robust responses of the hydrological cycle to global warming", Journal of Climate 19 (2006); its numbers as reviewed in
  https://link.springer.com/article/10.1007/s10712-012-9213-z.
- [S68] R. Geen et al., "Monsoons, ITCZs and the concept of the global monsoon", Reviews of Geophysics (2020),
  https://atmos.washington.edu/~david/Geen_etal_2020.pdf.
- [S69] The rain belt's place and the energy crossing the equator: A. Donohoe et al., Journal of Climate (2013),
  https://dspace.mit.edu/bitstream/1721.1/85073/2/Donohoe-2013-The%20relationship%20bet.pdf; https://authors.library.caltech.edu/47513.
- [S70] Rain carried inland and recycled: R. van der Ent and H. Savenije, "Length and time scales of atmospheric moisture recycling", Atmospheric
  Chemistry and Physics 11 (2011), https://acp.copernicus.org/articles/11/1853/2011/acp-11-1853-2011.pdf; A. Makarieva et al. (2009) on rain
  over forests far inland, and its critics.
- [S71] G. Hargreaves and Z. Samani, "Reference crop evapotranspiration from temperature", Applied Engineering in Agriculture 1 (1985);
  https://dspace.uevora.pt/rdpc/bitstream/10174/7203/1/InTech-Hargreaves_and_other_reduced_set_methods_for_calculating_evapotranspiration.pdf.
- [S72] C. Priestley and R. Taylor, "On the assessment of surface heat flux and evaporation using large-scale parameters", Monthly Weather Review 100
  (1972).
- [S73] UNEP, World Atlas of Desertification (1992): the aridity index's classes, https://en.wikipedia.org/wiki/Aridity_index;
  https://cales.arizona.edu/oals/soils/surveys/legend.html.
- [S74] W. Gray, "Global view of the origin of tropical disturbances and storms", Monthly Weather Review 96 (1968); its conditions as taught in
  https://courses.ems.psu.edu/meteo3/book/export/html/2056.
- [S75] W. Köppen's classes as given in Britannica, https://www.britannica.com/science/Koppen-climate-classification; M. Peel, B. Finlayson and
  T. McMahon, "Updated world map of the Köppen-Geiger climate classification", Hydrology and Earth System Sciences 11 (2007) (the classes' shares
  of the land); H. Beck et al., "Present and future Köppen-Geiger climate classification maps at 1-km resolution", Scientific Data 5 (2018).
- [S76] Smithsonian Global Volcanism Program, "How many active volcanoes are there?", https://volcano.si.edu/faq/Active_Volcano_Eruption_Stats.cfm,
  and "How is a volcano defined", https://volcano.si.edu/faq/Volcano_Definition_GVP.cfm; the share of each kind from a secondary count of its list,
  https://volcanoatlas.vercel.app/types-of-volcanoes (to check against the list itself).
- [S77] S.-S. Kim and P. Wessel, "New global seamount census from altimetry-derived gravity data", Geophysical Journal International (2011);
  P. Wessel et al., "The global seamount census", Oceanography 23 (2010), https://tos.org/oceanography/article/the-global-seamount-census;
  https://www.soest.hawaii.edu/soestwp/announce/news/more-than-19000-undersea-volcanoes-discovered/.
- [S78] C. Newhall and S. Self, "The volcanic explosivity index (VEI)", JGR 87 (1982), https://www.osti.gov/biblio/5476675;
  https://en.wikipedia.org/wiki/Volcanic_explosivity_index.
- [S79] E. Syracuse and G. Abers, "Global compilation of variations in slab depth beneath arc volcanoes and implications", Geochemistry,
  Geophysics, Geosystems 7 (2006), https://avo.alaska.edu/explore/reference/4313; P. England, R. Engdahl and W. Thatcher, "Systematic variation in
  the depths of slabs beneath arc volcanoes", Geophysical Journal International 156 (2004), https://pubs.usgs.gov/publication/70027074.
- [S80] N. de Bremond d'Ars, C. Jaupart and R. Sparks, "Distribution of volcanoes in active margins", JGR 100 (1995); U. ten Brink, "Volcano
  spacing and plate rigidity", Geology 19 (1991), https://pubs.usgs.gov/publication/70190668.
- [S81] V. Courtillot et al., "Three distinct types of hotspots in the Earth's mantle", Earth and Planetary Science Letters 205 (2003),
  https://mantleplumes.awh.durham.ac.uk/WebDocuments/Courtillot2003.pdf.
- [S82] USGS Hawaiian Volcano Observatory, "Evolution of Hawaiian volcanoes", https://www.usgs.gov/observatories/hvo/evolution-hawaiian-volcanoes;
  "Volcano Watch: evolution of Hawaiian volcanoes", https://www.usgs.gov/news/volcano-watch-evolution-hawaiian-volcanoes; D. Clague and
  G. B. Dalrymple on the chain's ages, as listed in https://en.wikipedia.org/wiki/List_of_volcanoes_in_the_Hawaiian%E2%80%93Emperor_seamount_chain.
- [S83] Mars's volcanoes: USGS Professional Paper 1534, https://pubs.usgs.gov/pp/1534/report.pdf; the Tharsis quadrangle's map,
  https://www.usgs.gov/data/geologic-map-tharsis-quadrangle-mars; https://volcano.oregonstate.edu/volcanic-cones-mars.
- [S84] Monogenetic fields: USGS, "Distributed volcanic fields: patterns, products, processes and plumbing",
  https://www.usgs.gov/publications/distributed-volcanic-fields-patterns-products-processes-and-plumbing; NPS, https://www.nps.gov/articles/000/monogenetic-volcanic-fields.htm;
  the San Francisco field's vents and alignments, https://discovery.fiu.edu/display/etd-FI14060186; clustering, https://www.geol.umd.edu/undergraduate/paper/croll.pdf.
- [S85] V. Courtillot and P. Renne, "On the ages of flood basalt events", Comptes Rendus Geoscience 335 (2003),
  https://comptes-rendus.academie-sciences.fr/geoscience/articles/10.1016/S1631-0713(03)00006-3/; S. Bryan and R. Ernst, "Revised definition of
  large igneous provinces", Earth-Science Reviews 86 (2008); https://en.wikipedia.org/wiki/Large_igneous_province.
- [S86] J. Radebaugh et al., "Paterae on Io: a new type of volcanic caldera?", JGR 106 (2001), https://pirlwww.lpl.arizona.edu/~jani/radebaugh-pateraeio-jgr01.pdf;
  https://en.wikipedia.org/wiki/Loki_Patera.
- [S87] J. Head and L. Wilson, "Volcanic processes and landforms on Venus: theory, predictions, and observations", JGR 91 (1986).
- [S88] Maars: https://en.wikipedia.org/wiki/Maar; NPS, "Maars and tuff rings", https://home.nps.gov/articles/000/maars-and-tuff-rings.htm;
  a review of their explosions, https://www.frontiersin.org/articles/10.3389/feart.2017.00068/full.
- [S89] Tuyas and subglacial volcanoes: https://en.wikipedia.org/wiki/Tuya; https://www.eoas.ubc.ca/~krussell/subglacial/pages/eruption_sequence.html.
- [S90] USGS Yellowstone Volcano Observatory, "How do geysers work?", https://www.usgs.gov/observatories/yvo/news/how-do-geysers-work-knowledge-gained-two-centuries-scientific-research-and;
  NPS, https://www.nps.gov/features/yell/ofvec/exhibits/treasures/global/index.htm.
- [S91] Mud volcanoes: https://en.wikipedia.org/wiki/Mud_volcanoes_in_Azerbaijan; DLR, https://www.dlr.de/en/images/2020/2/active-mud-volcanoes-on-earth;
  NASA Earth Observatory, https://science.nasa.gov/earth/earth-observatory/a-school-of-mud-volcano-islands-in-azerbaijan/.
- [S92] C. Wood, "Morphometric analysis of cinder cone degradation", Journal of Volcanology and Geothermal Research 8 (1980),
  https://people.wou.edu/~taylors/g407/wood_1980.pdf; the Chaîne des Puys's cones by age, https://meetings.copernicus.org/www.cosis.net/abstracts/EGU2008/05631/EGU2008-A-05631.pdf;
  a review of the methods, https://www.frontiersin.org/articles/10.3389/feart.2025.1667680/full.
- [S93] A. Harris and S. Rowland on lava flows, https://www.soest.hawaii.edu/GG/FACULTY/ROWLAND/pdfs/GPLW_Lavas.pdf; S. Rowland and G. Walker,
  "Pahoehoe and aa in Hawaii: volumetric flow rate controls the lava structure", Bulletin of Volcanology 52 (1990); G. Walker, "Lengths of lava
  flows", Phil. Trans. R. Soc. A 274 (1973).
- [S94] L. Wilson and J. Head, "Mars: review and analysis of volcanic eruption theory and relationships to observed landforms", Reviews of
  Geophysics 32 (1994), https://eprints.lancs.ac.uk/id/eprint/22551.
- [S95] Volcano types, slopes and growth: Britannica, "Stratovolcanoes", https://www.britannica.com/science/volcano/Stratovolcanoes; British
  Geological Survey, https://www.bgs.ac.uk/discovering-geology/earth-hazards/volcanoes/how-volcanoes-form/; S. Nelson, https://www2.tulane.edu/%7Esanelson/Natural_Disasters/volclandforms.pdf.
- [S96] The wear of composite volcanoes: D. O'Hara et al., Earth Surface Dynamics 12 (2024), https://esurf.copernicus.org/articles/12/709/2024/;
  USGS, https://www.usgs.gov/publications/long-term-erosion-dynamics-and-morphological-evolution-composite-volcanoes-insights; the Central Andes'
  rates, https://meetingorganizer.copernicus.org/EGU2009/EGU2009-10547-1.pdf.
- [S97] E. Galin et al., "A review of digital terrain modeling", Computer Graphics Forum 38 (2019), https://diglib.eg.org/bitstreams/ad15163c-8e98-494b-abdd-324517936c25/download;
  S. Rajasekaran et al., "PTRM: perceived terrain realism metric", ACM Transactions on Applied Perception (2022),
  https://www.cs.purdue.edu/cgvlab/www/resources/papers/Rajasekaran-2022-TAP-Perceived_Terrain_Realism_Metric.pdf.
- [S98] O. Argudo et al., "Orometry-based terrain analysis and synthesis", ACM Transactions on Graphics 38 (2019),
  https://people.cs.uct.ac.za/~jgain/wp-content/papercite-data/pdf/argudo2019.pdf.
- [S99] Rock structure and landforms: https://www.columbia.edu/~vjd1/structure_landforms_basic.htm; https://en.wikipedia.org/wiki/Cuesta;
  https://en.wikipedia.org/wiki/Dip_slope; cliff failure by joints, https://link.springer.com/article/10.1007/s11852-022-00907-x.
- [S100] Aerial perspective: Britannica, https://www.britannica.com/art/aerial-perspective; https://en.wikipedia.org/wiki/Aerial_perspective; R. O'Shea
  et al. on contrast and blur as cues of depth (1994, 1997).
- [S101] Alpine glacial landforms: https://geo.libretexts.org/Bookshelves/Geography_(Physical)/The_Physical_Environment_(Ritter)/19%3A_Glacial_Systems/19.04%3A_Landforms_of_Alpine_Glaciation;
  I. Evans and N. Cox's definition of a cirque as given by I. Barr and M. Spagnolo (2015), https://e-space.mmu.ac.uk/619051/1/Barr%20and%20Spagnolo%20%25282015%2529%20(1).pdf;
  https://en.wikipedia.org/wiki/Pyramidal_peak.
- [S102] Rock glaciers and protalus ramparts: https://en.wikipedia.org/wiki/Rock_glacier; https://en.wikipedia.org/wiki/Protalus_rampart;
  P. Shakesby et al. (1987), https://uio.no/studier/emner/matnat/geofag/nedlagte-emner/GEG2130/h09/Reading%20list/TalusrelatedLandformsRondaneShakesbyetal87.pdf.
- [S103] P. Föhn and R. Meister, "Distribution of snow drifts on ridge slopes: measurements and theoretical approximations", Annals of Glaciology 4
  (1983), https://www.cambridge.org/core/journals/annals-of-glaciology/article/distribution-of-snow-drifts-on-ridge-slopes-measurements-and-theoretical-approximations/36FCDF2DA3CEDD8A782ACC7E91B7727D.
- [S104] N. Kumari et al., "The grass is not always greener on the other side: seasonal reversal of vegetation greenness in aspect-driven
  semiarid ecosystems", GRL (2020), https://www.usgs.gov/publications/grass-not-always-greener-other-side-seasonal-reversal-vegetation-greenness-aspect;
  aspect and climate, https://pmc.ncbi.nlm.nih.gov/articles/PMC7536199.
- [S105] Cold-air pools: https://en.wikipedia.org/wiki/Cold-air_pool; H. J. Andrews Forest, https://andrewsforest.oregonstate.edu/node/21275;
  inverted vegetation in frost hollows, https://www.uvm.edu/news/gund/scientists-discover-forests-may-resist-climate-change.
- [S106] H. Schott et al., "Terrain amplification using multi-scale erosion", ACM Transactions on Graphics 43 (2024),
  https://h-schott.github.io/publications/mserosion/publi_mserosion.html; G. Cordonnier et al., glacial erosion in terrain generation,
  https://www.cs.purdue.edu/homes/bbenes/papers/Cordonnier23ToG.pdf.
- [S107] Ecotones: https://en.wikipedia.org/wiki/Ecotone; D. Peters et al., "Integrating patch and boundary dynamics to understand and predict
  biotic transitions at multiple scales", Landscape Ecology 21 (2006), https://www.unm.edu/%7Epockman/pubs/Peters_etal_LandEcol_06.pdf;
  P. Risser, "The status of the science examining ecotones", BioScience 45 (1995).
- [S108] The prairie-forest border's width (Minnesota), https://experts.umn.edu/en/publications/do-vegetation-boundaries-display-smooth-or-abrupt-spatial-transit/;
  sagebrush steppe to forest, https://eco.confex.com/eco/2013/webprogram/Paper41717.html.
- [S109] L. Erdős et al., "The edge of two worlds: a new review and synthesis on Eurasian forest-steppes", Applied Vegetation Science 21 (2018),
  https://ui.adsabs.harvard.edu/abs/2018AppVS..21..345E/abstract; https://en.wikipedia.org/wiki/Forest_steppe.
- [S110] Gallery forests: https://en.wikipedia.org/wiki/Gallery_forest.
- [S111] A. C. Staver, S. Archibald and S. Levin, "The global extent and determinants of savanna and forest as alternative biome states",
  Science 334 (2011), https://researchspace.csir.co.za/bitstream/handle/10204/4802/Staver_2011.pdf; M. Hirota et al., "Global resilience of
  tropical forest and savanna to critical transitions", Science 334 (2011).
- [S112] K. Timoney et al., "The subarctic forest-tundra: the structure of a biome in a changing climate", Arctic 45 (1992),
  https://pubs.aina.ucalgary.ca/arctic/Arctic45-1-1.pdf; S. Payette et al., https://sfu.ca/~ianh/geog315/readings/Payette.pdf;
  https://en.wikipedia.org/wiki/Treeline.
- [S113] M. Sankaran et al., "Determinants of woody cover in African savannas", Nature 438 (2005), https://pubs.usgs.gov/publication/70027711.
- [S114] M. Rietkerk et al., "Self-organized patchiness and catastrophic shifts in ecosystems", Science 305 (2004),
  https://www.math.utah.edu/~golden/resources/sarah/08_2004_rietkerk.pdf; the patterns' sizes, https://sciences.ucf.edu/biology/d4lab/wp-content/uploads/sites/23/2024/08/Rietkerk-etal-2003.pdf.
- [S115] C. Körner, "Alpine treelines" and the treeline's warmth, https://pmc.ncbi.nlm.nih.gov/articles/PMC3535059; C. Körner and J. Paulsen,
  "A world-wide study of high altitude treeline temperatures", Journal of Biogeography 31 (2004); the treeline's forms,
  https://www.utupub.fi/server/api/core/bitstreams/3a9c968a-fb4b-4fb1-a843-f7bd892f5859/content.
- [S116] Altitudinal zonation and the Massenerhebung effect: https://en.wikipedia.org/wiki/Altitudinal_zonation; P. Grubb, Nature 229 (1971),
  https://www.nature.com/articles/229044a0.pdf.
- [S117] Coastal dunes' zones: M. Martínez and N. Psuty (eds.), Coastal Dunes; https://academic.oup.com/book/40639/chapter/348301446;
  JNCC, https://sac.jncc.gov.uk/habitat/H2110.
- [S118] Forest edges: J. Chen, J. Franklin and T. Spies on edge influence in Pacific Northwest forests,
  https://andrewsforest.oregonstate.edu/sites/default/files/lter/pubs/pdf/pub2095.pdf; C. Meeussen et al., "Structural variation of forest edges
  across Europe", Forest Ecology and Management (2020), https://flore.unifi.it/bitstream/2158/1184882/1/Meussen%20et%20al.%20FORECO%202020.pdf.
- [S119] Fire sizes: https://lup.lub.lu.se/record/4410814; https://sites.ualberta.ca/~flanniga/publications/2009Characterization%20of%20wildfire%20regimes%20in%20Canadian%20boreal%20terrestrial%20ecosystems.pdf.
- [S120] J. Gain et al., "EcoBrush: interactive control of visually consistent large-scale ecosystems", Computer Graphics Forum 36 (2017),
  https://people.cs.uct.ac.za/~Jgain/wp-content/papercite-data/pdf/gain2017.pdf; G. Cordonnier et al., "Authoring landscapes by combining
  ecosystem and terrain erosion simulation", ACM Transactions on Graphics 36 (2017), https://hal.archives-ouvertes.fr/hal-01518967/; W. Palubicki,
  M. Makowski et al., "Ecoclimates: climate-response modeling of vegetation", ACM Transactions on Graphics (2022), https://history.siggraph.org/?p=117929.
