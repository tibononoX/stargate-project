# The land of every world: rules from geology and climate (the owner's request, 2026-12-09)

**The index.** The rules themselves are in HTML files in [docs/terrain/](terrain/), one per part, so that a session reads only what it needs (the
owner's rule: every .md is an index, CLAUDE.md). Section numbers
are kept: code and other docs cite them ("TERRAIN_RULES 2.3"); the table below says which file holds each.

**Where it stands** (2026-12-10): a study and a set of rules for the 3D world (docs/GROUND_PLAN.md, "What the 3D world is to become"), from the
planet as a whole down to the ground under a boot. Section 10's fixes are done in the code (shared `geology.ts`); everything else is not started.
The order of work and the test worlds are in [10-13-progress.html](terrain/10-13-progress.html).

## The owner's decisions (in full in section 13)

1. The planet is made from its seed first, then the gate is placed on it as it is: nothing bent for the gate; worlds may change (section 0).
2. The real spin is part of the generation from the start (4.2). 3. Relief is real from space too, never drawn higher (section 9).
4. Biome kinds and names now, their art later (section 6). 5. The 3D world only; the 2D scene put aside. 6. Change whatever accuracy needs.
7. Earth only as the SGC. 8. Craters by each world's conditions (2.9). 9. The map's size: open, its options kept (section 13).
10. Rivers carved in one good pass, never simulated (3.10). 11. History's rare marks wherever conditions make them (3.9).

## Conventions

Each rule says what it says, its numbers (with units), from what data, its source ([S1] and so on, in [sources.html](terrain/sources.html)) and how it
is seeded. Figures are approximate where science is: a rule gives the range real worlds show, the seed picks within it. Earth is the yardstick: g in
Earth's gravity, R in Earth's radius, ages in billions of years (Gyr). The art stays the owner's: flat, crisp, never photographic, never marbled.
The model runs top-down, as the planetary model does (docs/PLANET_PLAN.md, "the pyramid"): facts, geology, the surface, climate, biomes, the ground.

## Where each section is

| Sections | File | What it holds | Lines |
|---|---|---|---|
| 0, 1 | [0-1-gate-and-inputs.html](terrain/0-1-gate-and-inputs.html) | The planet made first and the gate placed on it; what a world already has (inputs and results) | 53 |
| 2.1 to 2.11 | [2-geology.html](terrain/2-geology.html) | Age, inner heat, the crust's regime, water, continents, plates, heights by gravity, volcanoes in short, craters, bedrock, regolith | 189 |
| 2.12 | [2.12-volcanoes.html](terrain/2.12-volcanoes.html) | Volcanoes in depth: Earth's counts, where each kind stands and how many, shapes by kind and gravity, ages and wear, placing them | 130 |
| 3.1 to 3.7 | [3-surface.html](terrain/3-surface.html) | Water, ice, frozen ground, wind and dunes, karst, caves, slopes and hillsides | 68 |
| 3.8 | [3.8-ranges.html](terrain/3.8-ranges.html) | Mountain ranges as wedges: their steep side, valleys' spacing, threshold slopes, the snow line's cap, kinds, wear | 51 |
| 3.9 | [3.9-deep-time.html](terrain/3.9-deep-time.html) | Ice ages, sea level's swings, drowned coasts, dried seas and canyons, megafloods, old shorelines, loess, weathering | 78 |
| 3.10, 3.11 | [3.10-3.11-rivers-lakes.html](terrain/3.10-3.11-rivers-lakes.html) | Rivers (networks, profiles, sizes, patterns, mouths, the map's five passes); lakes (kinds, sizes, open or closed) | 94 |
| 3.12 | [3.12-mountains-up-close.html](terrain/3.12-mountains-up-close.html) | Mountains at the human scale: why generated ones look false, a range as one comes closer, snow, aspect, frost pockets, scale | 112 |
| 4.1 to 4.6 | [4-climate.html](terrain/4-climate.html) | Sunlight by latitude, the real spin, the air's belts, mountains and coasts, locked worlds, a giant's moon | 65 |
| 4.7, 4.8 | [4.7-4.8-climate-map.html](terrain/4.7-4.8-climate-map.html) | The climate map in eight passes (sunlight, albedo, warmth, winds, currents, rain, evaporation, storms); Köppen's classes into biomes | 184 |
| 5.1 to 5.3 | [5-biomes.html](terrain/5-biomes.html) | Each biome's climate and place, Earth's shares, alien worlds | 50 |
| 5.4 | [5.4-transitions.html](terrain/5.4-transitions.html) | Where biomes meet: gradual and sharp edges, widths, mosaics, on the ground and from the air, how to make them | 89 |
| 6, 7 | [6-7-looks-colours.html](terrain/6-7-looks-colours.html) | The biomes and looks a whole planet still lacks; colours of rock, weathering and air | 57 |
| 8, 9 | [8-9-seeds-3d.html](terrain/8-9-seeds-3d.html) | The seed streams and places' hashes; the four levels of the 3D world, determinism, relief, cost | 69 |
| 10 to 13 | [10-13-progress.html](terrain/10-13-progress.html) | The owner's requests; what was fixed in the code; the order of work; test worlds; the owner's decisions | 131 |
| S1 to S120 | [sources.html](terrain/sources.html) | Every source cited | 271 |
