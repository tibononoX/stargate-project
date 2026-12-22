# Knowledge, part 03: our game, part by part

Part of [KNOWLEDGE](../KNOWLEDGE.md), the way in to all we gathered: find your row, open that one file, read only the part you need.

## Our game, part by part

What each part is, why it is so, what was tried. Where its files are: [LAYOUT](../LAYOUT.md).

| Part | Where |
|---|---|
| **The gate**: its 3D model; the event horizon and the kawoosh | [GATE_PLAN](../GATE_PLAN.md); [rebuild-plan/04](../rebuild-plan/04-the-open-event-horizon-as-in-the-show-th.md) |
| Dialling, the server's rules, the socket protocol, the database | [rebuild-plan/01](../rebuild-plan/01-1-target-architecture.md), [02](../rebuild-plan/02-3-phases.md) |
| **Travelling to the world dialled**, in Play in 3D: the tunnel, its way from the address, how a world loads behind it, what it sounds like; how the stars move in the 1994 movie's and season 1's trip, measured | [WORMHOLE_PLAN](../WORMHOLE_PLAN.md) |
| The DHD and the SGC's keyboard | [DHD_PLAN](../DHD_PLAN.md) |
| **The character** | [CHARACTER_PLAN](../CHARACTER_PLAN.md) |
| **Sound**: all of it; Play in 3D's | [SOUND_PLAN](../SOUND_PLAN.md); [sound-plan/06](../sound-plan/06-the-spatial-sound-engine.md) |
| **A planet from its seed**: star system, body, who may edit what | [PLANET_PLAN](../PLANET_PLAN.md), [rebuild-plan/05](../rebuild-plan/05-admins-the-super-admin-and-unique-seeds.md) (seeds, admins) |
| Biomes, looks, day and night, light, puddles in the 2D game | [rebuild-plan/03](../rebuild-plan/03-planet-environments-the-owner-s-request.md) (long: search the word) |
| The 2D land behind the gate, lava; the sea, hidden worlds, the hub | [rebuild-plan/05](../rebuild-plan/05-admins-the-super-admin-and-unique-seeds.md); [06](../rebuild-plan/06-the-land-on-the-graphics-card-webgl2-the.md) |
| Weather and clouds: the 2D game's; **the Rust game's**, seeded by place, from the ground to orbit, drawn and heard (a plan, nothing built) | [WEATHER_PLAN](../WEATHER_PLAN.md); [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md) |
| The 2D scene on the graphics card | [GL_PLAN](../GL_PLAN.md) |
| **Play in 3D**: what the 3D world is and is to become | [GROUND_PLAN](../GROUND_PLAN.md) |
| Its planet made from the rules, phase by phase; each rule against the code; its craters, on every world and the small moons | [TERRAIN_PLAN](../TERRAIN_PLAN.md); [terrain/14](../terrain/14-code-status.md); [CRATER_PLAN](../CRATER_PLAN.md) |
| What changes in sight as one comes nearer (rivers, the tree line, cliffs), why, and the plan against it | [DETAIL_PLAN](../DETAIL_PLAN.md) |
| Its land as one surface from orbit to the ground; why places are read in small steps on the card | [PLANET_TERRAIN_PLAN](../PLANET_TERRAIN_PLAN.md); [its part 06](../planet-terrain-plan/06-small-steps-alone.md) |
| Its land up close: mountains, ground, textures, where biomes meet | [LAND_UP_CLOSE_PLAN](../LAND_UP_CLOSE_PLAN.md) |
| Its snow as designed for phase 6: one year worked out a pixel, the wind's share, avalanche paths, cornices, scree, footprints | [land 15](../land-up-close-plan/15-the-snow.md) |
| The ground in relief near: parallax with its own shadows, the berms round the gate and the DHD, the rocks. lips, the contact shade, its materials | [land 16](../land-up-close-plan/16-the-ground-in-relief.md) |
| Displacement against parallax for the ground near: what each costs, what Play in 3D uses each for | [render tricks 03](../render-tricks/03-the-ground-in-relief.md) |
| The sun through the leaves in Play in 3D: its glare held to the share of its disc seen (none through the gate, the land, the leaves), its light through the crowns' gaps and round their edges | [render tricks 04](../render-tricks/04-the-sun-through-the-leaves.md) |
| Far from the page's origin in space: what 32-bit numbers hold, the pilot torn apart 7 AU out, what is near the eye drawn from its place | [render tricks 05](../render-tricks/05-far-from-the-origin.md) |
| **One star system in one page**: why a world was a page, what it cost, the world swapped in place and then one scene for the whole system, phase by phase (the owner, 2026-12-15: "Do 2 and 3") | [ONE_SYSTEM_PLAN](../ONE_SYSTEM_PLAN.md) |
| What grows and lies on it, one place each, near or far: grass; trees; rocks, bushes, flowers | [land 11](../land-up-close-plan/11-the-grass.md); [12](../land-up-close-plan/12-the-trees.md); [13](../land-up-close-plan/13-rocks-bushes-and-flowers.md); the rocks themselves [14](../land-up-close-plan/14-the-rocks.md) |
| Its biomes: what it paints today, those it lacks, how a place gets its own | [BIOMES_PLAN](../BIOMES_PLAN.md) |
| **Which trees stand in each biome**, the mix, how many, how high, what stands under them | [biomes-plan/08](../biomes-plan/08-what-grows-in-each.md) |
| **What each biomes phase did**: what it built, what was checked, what it left | [biomes-plan/09](../biomes-plan/09-what-each-phase-did.md) |
| **How each biome stands**: its woods by the land's shape, gaps, burns, groves, savanna clumps and mounds, its ground's small shapes, hills by climate | [biomes-plan/10](../biomes-plan/10-each-biome-its-structure.md) |
| **Wet ground**: marsh, swamp forest, bog, mangrove, salt marsh, a dry land's green ribbons: how wet a place is told, what stands in its water | [biomes-plan/13](../biomes-plan/13-wet-ground.md) |
| **Fire**: lava flows and their dates, ash, how fast plants come back, molten rock's light, hot springs, steam, geysers; what a volcano costs a frame | [biomes-plan/14](../biomes-plan/14-fire.md) |
| **What grows, the same at every distance**: grass cards per type, trees' impostors and chunks, colours through every level (the owner's rule) | [biomes-plan/11](../biomes-plan/11-the-same-at-every-distance.md) |
| **Lakes, rivers, salt flats and hollows near the player**: how the map keeps them, what they make of the land | [biomes-plan/12](../biomes-plan/12-the-water-near.md) |
| **The trees and plants to model**: one counted list in the order of the biomes' phases, the makers that grow them, what stands in the way, what was made | [flora/04](../flora/04-the-one-list.md), [02](../flora/02-the-makers.md), [22](../flora/22-made.md) |
| **Trees and plants from a seed**: how a tree is grown bud by bud, which traits go together, how other games vary trees; **what oxygen, gravity, air, CO₂ and light do to trees**; **how far apart real trees stand, in what storeys, beside which kind, and how other games place them** (its part 07); leaf colours under other stars, what glows, how species are named; which trees shed their leaves, when, by climate; how evenly our trees stand, and how they should (to research); **what makes leaves large, narrow, toothed or lobed**; **how conifers, palms, tree ferns, bottle trunks and plank roots are grown, and in which climates**; what they may cost; the plan for each world's own species, and how they came into Play in 3D (its part 09) | [SEEDED_TREES_PLAN](../SEEDED_TREES_PLAN.md); [its 01](../seeded-trees-plan/01-the-rules-and-the-sources.md), [02](../seeded-trees-plan/02-what-a-world-does-to-its-trees.md), [03](../seeded-trees-plan/03-colours-glow-and-names.md), [04](../seeded-trees-plan/04-their-seasons.md), [05](../seeded-trees-plan/05-what-they-may-cost.md), [06](../seeded-trees-plan/06-their-leaves.md), [07](../seeded-trees-plan/07-how-they-stand.md), [08](../seeded-trees-plan/08-every-kind-of-tree.md) |
| Its sky, and its clock: the day running by itself as the star map has the planet turn; its finer levels on the graphics card; seeds and their streams | [REAL_SKY_PLAN](../REAL_SKY_PLAN.md); [GPU_TERRAIN_PLAN](../GPU_TERRAIN_PLAN.md); [terrain/8-9](../terrain/8-9-seeds-3d.md) |
| The star system viewer and the 3D planet viewer | [PLANET_VIEWER_PLAN](../PLANET_VIEWER_PLAN.md) |
| **The Ascended Editor** (AE), the owner's own program running the Rust game inside to see and set what it makes: a planet opened like a cell, flying first, F6 on foot; the view as the game draws, lights and hears it, its overlays, layers and a development lamp; a fixed layout, then windows docked and taken out; the Helpbook and "?"; tabs; Saved, a thing at a time; the Tree viewer; the plant families; the frame tiles' contract; the phases; the owner's questions | [ASCENDED_EDITOR_PLAN](../ASCENDED_EDITOR_PLAN.md); the Tree viewer [01](../ascended-editor-plan/01-the-tree-viewer.md), the program [02](../ascended-editor-plan/02-the-program.md), tabs, Saved, tools [03](../ascended-editor-plan/03-tabs.md), the phases [04](../ascended-editor-plan/04-the-phases.md) |
| The Android app, password recovery; the performance log | [rebuild-plan/04](../rebuild-plan/04-the-open-event-horizon-as-in-the-show-th.md); [05](../rebuild-plan/05-admins-the-super-admin-and-unique-seeds.md) |

**To see rather than read**: every tool we made is on the hub, listed in [tools.ts](../../web/src/hub/tools.ts) (the galaxy, a star system, a planet step by step, skies, seas, biomes, models, every sound).
