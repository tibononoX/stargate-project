# The land of every world: rules from geology and climate (the owner's request, 2026-12-09)

**The index.** The rules themselves are in [docs/terrain/](terrain/), one file per part, so that a session reads only what it needs. Section numbers
are kept: code and other docs cite them ("TERRAIN_RULES 2.3"); the table below says which file holds each.

**Where it stands** (2026-12-10): a study and a set of rules for the 3D world (docs/GROUND_PLAN.md, "What the 3D world is to become"), from the
planet as a whole down to the ground under a boot. Section 10's fixes are done in the code (shared `geology.ts`); since then the 3D world has carried out much of the rest (docs/TERRAIN_PLAN.md's
phases); **section 14 says where its code stands against each rule** (2026-12-10), section 11 which steps are done.
The order of work and the test worlds are in [10-13-progress.md](terrain/10-13-progress.md).

## The owner's decisions (in full in section 13)

1. The planet is made from its seed first, then the gate is placed on it as it is: nothing bent for the gate; worlds may change (section 0).
2. The real spin is part of the generation from the start (4.2). 3. Relief is real from space too, never drawn higher (section 9).
4. Biome kinds and names now, their art later (section 6). 5. The 3D world only; the 2D scene put aside. 6. Change whatever accuracy needs.
7. Earth only as the SGC. 8. Craters by each world's conditions (2.9). 9. The map's size: open, its options kept (section 13).
10. Rivers carved in one good pass, never simulated (3.10). 11. History's rare marks wherever conditions make them (3.9).
12. What grows looks the same at every distance: each grass type its own cards, each tree its own octahedral impostor, both gathered into chunks
farther off; their leaves' colours and accents kept through every level (section 9).

## Conventions

Each rule says what it says, its numbers (with units), from what data, its source ([S1] and so on, in [sources.md](terrain/sources.md)) and how it
is seeded. Figures are approximate where science is: a rule gives the range real worlds show, the seed picks within it. Earth is the yardstick: g in
Earth's gravity, R in Earth's radius, ages in billions of years (Gyr). The art is the game's as it looks now (LOOK_RULES.md), never photographic, never marbled.
The model runs top-down, as the planetary model does (docs/PLANET_PLAN.md, "the pyramid"): facts, geology, the surface, climate, biomes, the ground.

## Where each section is

| Sections | File | What it holds | Lines |
|---|---|---|---|
| 0, 1 | [0-1-gate-and-inputs.md](terrain/0-1-gate-and-inputs.md) | The planet made first and the gate placed on it; what a world already has (inputs and results) | 60 |
| 2.1 to 2.11 | [2-geology.md](terrain/2-geology.md) | Age, inner heat, the crust's regime, water, continents, plates, heights by gravity, volcanoes in short, craters, bedrock, regolith | 195 |
| 2.12 | [2.12-volcanoes.md](terrain/2.12-volcanoes.md) | Volcanoes in depth: Earth's counts, where each kind stands and how many, shapes by kind and gravity, ages and wear, placing them | 134 |
| 2.13 | [2.13-land-over-the-sea.md](terrain/2.13-land-over-the-sea.md) | How high the land stands over its sea: continents worn down towards it as the Earth's are, plateaus and lowlands, ranges kept; its low shores up close; what it gives beside the Earth | 87 |
| 2.14 | [2.14-coasts.md](terrain/2.14-coasts.md) | Coasts, each from what its plates do there: a continent's thinned edge, the shelf its land's mud builds on it, its brink; the sea's floor by its age, its water held; low plains, beaches, the sea's colours | 96 |
| 2.15 | [2.15-where-mountains-stand.md](terrain/2.15-where-mountains-stand.md) | Where mountains stand on a planet: the Earth's relief measured (how much land is mountains, belts' length and width, plateaus, plains, direction, peaks), and the eleven rules it gives for laying ranges out | 96 |
| 2.16 | [2.16-our-mountains-measured.md](terrain/2.16-our-mountains-measured.md) | Our own mountains measured the same way, on seventeen worlds and in windows of ground; which part of the code makes each fault | 149 |
| 2.17 | [2.17-how-others-lay-mountains.md](terrain/2.17-how-others-lay-mountains.md) | How others lay mountains out: noise alone, plates that stand still, plates moved through time, uplift cut by rivers, rivers first; what each gives, lacks and costs; Starship Simulator's planets beside ours; what suits us | 148 |
| 3.1 to 3.7 | [3-surface.md](terrain/3-surface.md) | Water, ice, frozen ground, wind and dunes, karst, caves, slopes and hillsides | 72 |
| 3.8 | [3.8-ranges.md](terrain/3.8-ranges.md) | Mountain ranges as wedges: their steep side, valleys' spacing, threshold slopes, the snow line's cap, kinds, wear | 55 |
| 3.9 | [3.9-deep-time.md](terrain/3.9-deep-time.md) | Ice ages, sea level's swings, drowned coasts, dried seas and canyons, megafloods, old shorelines, loess, weathering | 82 |
| 3.10, 3.11 | [3.10-3.11-rivers-lakes.md](terrain/3.10-3.11-rivers-lakes.md) | Rivers (networks, profiles, sizes, patterns, mouths, the map's five passes); lakes (kinds, sizes, open or closed) | 104 |
| 3.12 | [3.12-mountains-up-close.md](terrain/3.12-mountains-up-close.md) | Mountains at the human scale: why generated ones look false, a range as one comes closer, snow, aspect, frost pockets, scale | 119 |
| 3.13 | [3.13-snow.md](terrain/3.13-snow.md) | Snow: rain or snow, its density, melt and albedo, height and the year, the snow line along and across a range, aspect, the wind on ridges, cornices, the snow's surface, steep rock and fed hollows; how each moves on other worlds | 184 |
| 3.14 | [3.14-snow-on-things-avalanches-scree.md](terrain/3.14-snow-on-things-avalanches-scree.md) | Snow on conifers, bare branches, shrubs, under trees; rime and hoar; footprints and snow's sound; avalanches (release, runout, paths' plants, deposits); scree, fans, rock glaciers, lichens; other worlds | 134 |
| 4.1 to 4.6 | [4-climate.md](terrain/4-climate.md) | Sunlight by latitude, the real spin, the air's belts, mountains and coasts, locked worlds in rings round their sun, a giant's moon | 86 |
| 4.7, 4.8 | [4.7-4.8-climate-map.md](terrain/4.7-4.8-climate-map.md) | The climate map in eight passes (sunlight, albedo, warmth and the year's length, winds, currents, rain, evaporation, storms); Köppen's classes into biomes | 198 |
| 4.7, pass 6 in depth | [4.7-dry-season.md](terrain/4.7-dry-season.md) | Wet and dry seasons: what the Earth's land gets month by month, measured; the rule; what it gives beside the Earth; what is left out | 99 |
| 4.9 | [4.9-sea-ice.md](terrain/4.9-sea-ice.md) | The sea's year and its ice, measured on the Earth's sea; warm worlds' gentle poles; the rule; what it gives beside the Earth | 86 |
| 4.10 | [4.10-the-earth-check.md](terrain/4.10-the-earth-check.md) | The climate map given the Earth's heights, orbit and sun, scored against the real Earth (Köppen, warmth, rain, sea ice, snow); which passes cause the errors; the plan of fixes | 101 |
| 5.1 to 5.3 | [5-biomes.md](terrain/5-biomes.md) | Each biome's climate and place, Earth's shares, alien worlds | 54 |
| 5.4 | [5.4-transitions.md](terrain/5.4-transitions.md) | Where biomes meet: gradual and sharp edges, widths, mosaics, on the ground and from the air, how to make them | 93 |
| 6, 7 | [6-7-looks-colours.md](terrain/6-7-looks-colours.md) | The biomes and looks a whole planet still lacks (the plan for them: BIOMES_PLAN.md); colours of rock, weathering and air | 64 |
| 8, 9 | [8-9-seeds-3d.md](terrain/8-9-seeds-3d.md) | The seed streams and places' hashes; the four levels of the 3D world, determinism, relief, cost | 106 |
| 10 to 13 | [10-13-progress.md](terrain/10-13-progress.md) | The owner's requests; what was fixed in the code; the order of work; test worlds; the owner's decisions | 148 |
| 14 | [14-code-status.md](terrain/14-code-status.md) | Where the 3D world's code stands against each rule: followed, mended, departures, not started | 74 |
| 15 | [15-found-not-used.md](terrain/15-found-not-used.md) | Findings no rule uses yet, with their sources; the figures of ours less sure than they look | 34 |
| S1 to S270 | [sources.md](terrain/sources.md) | Every source cited | 591 |
