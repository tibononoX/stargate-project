# Knowledge: where everything we gathered is

The way in to all our information: the science, the show, how others do it, what we built and decided, what is planned. Asked for by the owner on
2026-12-12. It holds no facts of its own, only where each is: **find your row, open that one file, read only the part you need.**

1. **Look here before researching anything.** Much is already read, sourced and turned into rules.
2. **Not here? Search the docs** for the word (`docs/`, then `docs/terrain/sources.md` for a paper), then research it.
3. **Keep what you find**, in the same change: where it goes is in [Adding to it](#adding-to-it).

When two disagree: the owner's rules (CLAUDE.md, [LOOK_RULES](LOOK_RULES.md)) first, then what the code does, then the doc changed last. A plan says what was meant; its "Done" says what was made.

| You need | Section |
|---|---|
| A world of the show, an address, a power, how its stories work, ideas for missions | [The show](#the-show) |
| Why land, air, seas, climate, plants or stars are as they are, with figures | [The science](#the-science) |
| How other games and papers do it: terrain, rendering, sound, motion | [How others do it](#how-others-do-it) |
| How anything drawn must look | [LOOK_RULES](LOOK_RULES.md), the owner's rules |
| **How an interface must look**: the gate room's computer, its colours, letters, parts, the gate drawn, the red alert, a page as example | [UI_STYLE](UI_STYLE.md), [its example](ui-style/terminal.html) |
| How a part of our game works, and why it is so | [Our game, part by part](#our-game-part-by-part) |
| What is to do, what waits, what the owner decided | [Plans and decisions](#plans-and-decisions) |
| Where a file is, how to measure, the old app, the data | [Code, measures, history](#code-measures-history) |
| A page to read again, or one that can't be | [Sources outside](#sources-outside) |

## The show

| What | Where |
|---|---|
| **Canon planets**: 236 worlds with a gate; counts, sources, glyph names, addresses that clash | [lore-planets/01](lore-planets/01-in-short.md) |
| The Milky Way's 183, world by world (address, land, sky, air) | [lore-planets/02](lore-planets/02-milky-way-183.md) |
| Pegasus, Ida, Destiny's galaxies; other canon addresses; what was left out; what the game uses | [lore-planets/03](lore-planets/03-pegasus-47.md) |
| [LORE_PLANETS](LORE_PLANETS.md), as data | [lore.ts](../packages/shared/src/lore.ts), [loreWorlds.ts](../packages/shared/src/loreWorlds.ts) |
| **Who ruled what**: the powers, their worlds, seven eras (as data: [loreFactions.ts](../packages/shared/src/loreFactions.ts)) | [LORE_FACTIONS](LORE_FACTIONS.md) |
| **Naming the planets** in the show's way (P3X-421): what the show does, how many names there are, the owner's code, its letters (a proposal, not built) | [PLANET_NAMES](PLANET_NAMES.md) |
| **How an address gives a place**, drift, two gates at one address, where the Ancients put the gates: the show's and ours | [GATE_SYSTEM](GATE_SYSTEM.md) (a draft) |
| [SCENARIOS](SCENARIOS.md): **patterns of the side stories**, the strongest ideas, the soonest to make | [scenarios/01](scenarios/01-the-patterns.md) |
| Every SG-1 episode with a scenario idea: seasons 1 to 3, 4 to 6, 7 to 10 | [scenarios/02](scenarios/02-seasons-1-to-3.md), [03](scenarios/03-seasons-4-to-6.md), [04](scenarios/04-seasons-7-to-10.md) |
| [STORY_STUDY](STORY_STUDY.md): **how such a story is written**: its engine, shape, openings, clues, wrong explanations, blame | [story-study/01](story-study/01-the-engine-clues-and-blame.md) |
| The team, clocks, endings, what fails; **fifteen rules and a blank for our missions** | [story-study/02](story-study/02-the-team-endings-and-the-game.md) |
| The 68 standalone episodes, a note on each | [story-study/03](story-study/03-the-68-one-by-one.md) |
| **Pictures of the show the owner tagged** by subject (the DHD, a set, a light), to see how a thing looks: frames (their episode, time), pictures of elsewhere; **to ask the owner for pictures of something, add a tag** to its `tags.json` | `D:\Stargate\ShowRefs`, out of the repository (it is public), or the folder the owner chose in the tool (`resources` in `%APPDATA%\Stargate\frame-tiles.json`): its README.md; made with the frame tiles, [rust/docs/systems/frame-tiles.md](../rust/docs/systems/frame-tiles.md) |
| **How its things look**: the gate's proportions and details; the DHD and the SGC's keyboard; the puddle jumper, its ramp, its inside, walking into it and flying it in Play in 3D, and Play in 3D's key bindings and controllers (jumper-plan/10-flying.md; what was done of it, jumper-plan/11-flown.md; flying it from planet to planet, jumper-plan/12-between-planets.md; its HUD made anew, the research on HUDs, the owner's pick and its second round, jumper-plan/14-hud.md) | [GATE_PLAN](GATE_PLAN.md), [DHD_PLAN](DHD_PLAN.md), [JUMPER_PLAN](JUMPER_PLAN.md) |
| The open event horizon, the kawoosh, the closing, the gate's light, as in the clips | [LOOK_RULES](LOOK_RULES.md) (what holds now), [rebuild-plan/04](rebuild-plan/04-the-open-event-horizon-as-in-the-show-th.md) (how it was made) |

## The science

The terrain rules ([TERRAIN_RULES](TERRAIN_RULES.md), their index) are written to be used: a rule, its figures, what it depends on, its source `[S…]`. Section numbers never change: the code cites them.

| Subject | Where |
|---|---|
| What a world's facts are, and the first rule: the planet is made, then the gate is placed on it | [terrain/0-1](terrain/0-1-gate-and-inputs.md) |
| **The planet's body**: its age, inner heat, plates or not, water, continents, heights by gravity, craters, bedrock, regolith | [terrain/2](terrain/2-geology.md) |
| Volcanoes: where, how many, shapes, ages | [terrain/2.12](terrain/2.12-volcanoes.md) |
| How high the land stands over its sea, and why | [terrain/2.13](terrain/2.13-land-over-the-sea.md) |
| Each coast from what its plates do there: deep at once or shallow for 100 km, shelves, the ocean's floor, reefs, beaches, the sea's colour by its depth | [terrain/2.14](terrain/2.14-coasts.md) |
| Mountain ranges from afar: their shape, valleys, height limits, wear | [terrain/3.8](terrain/3.8-ranges.md) |
| Mountains as a person sees them; why generated ones look false | [terrain/3.12](terrain/3.12-mountains-up-close.md) |
| **Snow**: rain or snow, how deep, how long it lies, the snow line along and across a range, the wind on ridges, cornices; on trees, rocks and boots, its sound; avalanches, scree; on other worlds | [terrain/3.13](terrain/3.13-snow.md), [3.14](terrain/3.14-snow-on-things-avalanches-scree.md) |
| Rivers and lakes | [terrain/3.10-3.11](terrain/3.10-3.11-rivers-lakes.md) |
| Coasts, glaciers, frozen ground, dunes, karst, caves, hillsides | [terrain/3](terrain/3-surface.md) |
| What past climates left: ice ages, sea levels, dried seas, megafloods, loess | [terrain/3.9](terrain/3.9-deep-time.md) |
| **Climate**: sunlight, spin, the air's belts, coasts, locked worlds, a giant's moon | [terrain/4](terrain/4-climate.md) |
| The climate map in eight passes (winds, currents, rain, evaporation, storms); Köppen's classes into biomes | [terrain/4.7-4.8](terrain/4.7-4.8-climate-map.md) |
| Wet and dry seasons: what the Earth's land gets month by month, measured, and the rule | [terrain/4.7, dry season](terrain/4.7-dry-season.md) |
| The sea's year and its ice, measured on the Earth's sea; warm worlds' poles; the rule | [terrain/4.9](terrain/4.9-sea-ice.md) |
| **The climate map against the real Earth**: its score (Köppen, warmth and rain by latitude and continent, sea ice, snow), which passes cause the errors, the plan of fixes; the test and its data | [terrain/4.10](terrain/4.10-the-earth-check.md) |
| **Biomes**: where each lies, Earth's shares, alien worlds | [terrain/5](terrain/5-biomes.md) |
| Each biome a climate, water, salt or fire makes, its ground, plants and year; the list checked against the Earth and the show | [biomes-plan/03](biomes-plan/03-the-climates-biomes.md), [04](biomes-plan/04-places-worlds-and-alien-life.md), [07](biomes-plan/07-the-list-checked.md) |
| **Plants**: what grows in each biome, layer by layer, and how much; each plant's size, outline, build, year, how the wind moves it; why plants look as they do, by climate and gravity | [FLORA](FLORA.md), its index; [flora/03](flora/03-why-plants-look-so.md) |
| Where two biomes meet: widths, mosaics, from the ground and from the air | [terrain/5.4](terrain/5.4-transitions.md) |
| Looks a whole planet still lacks; colours of rock, weathering and air | [terrain/6-7](terrain/6-7-looks-colours.md) |
| How rock breaks by its kind (the axes of fallen blocks), how weather rounds it, where moss and lichens grow on it | [land 14](land-up-close-plan/14-the-rocks.md) |
| **Stars, orbits, the planet's air, gravity, magnetic field, auroras, habitability** | [planet-plan/01](planet-plan/01-what-there-was.md) (the model), [02](planet-plan/02-phases.md) (stars of every kind, several suns, odd skies), [03](planet-plan/03-orbits.md) (how oval and tilted real orbits are, by how many planets, and our rule); Play in 3D's aurora, where, how bright, its colours: [real-sky-plan/06](real-sky-plan/06-the-aurora.md) |
| What can kill at a gate, and what shields from it | `limits.ts` in [layout/01](layout/01-root-and-shared.md) |
| **The sky's optics**: scattering, ozone, twilight, refraction, eclipses, airglow, the eye at night; every body of the system in the sky, and what the night sky (its stars, the Milky Way, other galaxies) lacks | [REAL_SKY_PLAN](REAL_SKY_PLAN.md); [real-sky-plan/12](real-sky-plan/12-every-body-in-the-sky.md) |
| **The planet's light**: its star through its own air, the sky's light on the land, moons and giants, one eye for land and sky (the plan, 2026-12-14) | [real-sky-plan/05](real-sky-plan/05-the-light-from-the-star.md); its aurora, [06](real-sky-plan/06-the-aurora.md); where it began, [07](real-sky-plan/07-the-light-where-it-began.md); one light for everything drawn, the gate's own light as lamps, [09](real-sky-plan/09-one-light-for-everything.md) |
| **The system's other planets** in Play in 3D: each a world of our own generation (its air, biome, body), what each reflects against the planets measured, in the sky where it is, its ground baked on its disc and its ball in the system map, its own air on its disc, their light on the land and the planet's on them, the eye out in the system and Supercruise (space.ts), a near one finer with its moons, and going down to one by ship through space, its page made ahead unseen and the ship handed over (phase 8, 2026-12-14) | [real-sky-plan/08](real-sky-plan/08-the-other-planets.md); going there, Supercruise, [10](real-sky-plan/10-going-to-the-other-planets.md) |
| **The moons** in Play in 3D: each a world of our own generation, drawn as the ball it is with its ground, turning as it does, one's ground matched by the jumper; the small ones as asteroids (Phobos, Deimos), landed and walked on in their tiny pull; the big ones worlds of their own pages (the plan, 2026-12-14) | [real-sky-plan/11](real-sky-plan/11-the-moons.md) |
| **Weather**: calendar, seasons, fronts, storms, the kinds of clouds and how they are lit; **on any world**, by its spin, air and star: circulation, storm tracks, cyclones, breezes, fog, what falls and how often, lightning, wind, extremes; **how the Rust game's stands on the climate map and is checked against the Earth's records** | [weather-plan/01](weather-plan/01-what-there-is-now-and-what-it-lacks.md) (the model), [02](weather-plan/02-0-the-boxed-cloud-of-the-screenshot.md) (each phase); [rust-weather-plan/02](rust-weather-plan/02-real-weather-the-planet.md) (the planet), [03](rust-weather-plan/03-real-weather-the-place.md) (the place); the Rust game's weather the same for all, as a pure function, [04](rust-weather-plan/04-the-model.md), its map and the ground's memory, [05](rust-weather-plan/05-the-map-and-the-ground.md); on the climate map, [15](rust-weather-plan/15-the-weather-on-the-climate-map.md); against the Earth's records, [16](rust-weather-plan/16-the-weather-against-the-earth.md) |
| **Sound outdoors**: distance, the air's absorption, hills, the ground, echoes, thin air | [sound-plan/06](sound-plan/06-the-spatial-sound-engine.md) ("What it rests on") |
| Thunder as it is made; wind, rain, sea; animals | [sound-plan/03](sound-plan/03-1-the-engine-and-the-open-air.md) (long: search the word) |
| Bubbles and drops, birds and insects, wind in fifteen plants, caves, under the sea, footsteps | [sound-plan/04](sound-plan/04-after-phase-6-the-sound-tester.md) |
| **The wormhole's tunnel**: five clips of the films and the show measured | [WORMHOLE_PLAN](WORMHOLE_PLAN.md) (section 11) |
| **The 1994 film's wormhole heard closely**, moment by moment: its effect told from its music (the show's first episode reuses the effect, 4.3 % faster); its far voices measured; how loud a trip is against the world | [sound-plan/07](sound-plan/07-the-wormhole-in-the-film.md) |
| Violent storms, squalls, real strikes measured | [sound-plan/05](sound-plan/05-the-violent-worlds-storms.md) |
| **The biomes heard in 3D, each from where it is**: its day and night by the 3D clock, each bird in its own patch, a ring of sounds round the ear (as ambisonics decoded to speakers) | [sound-plan/08](sound-plan/08-the-biomes-heard-in-3d.md) |
| **Grounds**: the twenty under a boot, what wet and cold make of them, which biome has which | [GROUNDS](GROUNDS.md) |

**The papers**, all in [terrain/sources.md](terrain/sources.md), S1 to S257 with their links; search it for `[S41]`, or by subject:
plates, heat, heights S1 to S11 · craters, regolith S12 to S15 · rivers, ice, sand, the basics S16 to S18 · climate S19 to S22, S55 to S75 · biomes S23, S24 ·
ranges and erosion S25 to S31 · ice ages, seas, floods S32 to S37 · rivers S38 to S42, S46 to S48, S54 · lakes S43, S44 · old land, loess S45, S52, S53 · making terrain by computer S49, S50, S97, S98, S106, S120 ·
volcanoes S76 to S96 · mountains up close S99 to S105 · where biomes meet S107 to S119 · the rarer biomes S121 to S131, S142 to S148 · seasons and the rain belt S132, S133, S151 ·
the Earth's climate and ecoregions, place by place S149 · worlds locked to their sun S134 to S141 · worlds without water S150 · how high continents stand S152, S153 · coasts, shelves, what rivers carry, the ocean's floor S154 to S157 · snow, its wind, avalanches and scree S158 to S220 · the sea's ice through its year, its past S221 to S226 · how each biome stands: gaps, burns, giants, savanna clumps and mounds, the ground's small shapes, hills by climate S227 to S247 · ice wedges by the year's cold S248 · albedos S249 · the real Earth's snow, classes, heights and mean S250 to S253 · the Sun's light, the Earth's albedo, the planets' facts S254 to S256 · Mars's heights S257. Those on plants are F1 to F147, in [flora/21](flora/21-sources.md).

## How others do it

| What | Where |
|---|---|
| How Elite Dangerous makes its planets | [planet-terrain-plan/01](planet-terrain-plan/01-elite-and-the-jump.md) |
| **What big 3D games do to draw a frame** (GTA VI): shadows, anti-aliasing, reflections, bounced light, upscaling, far trees as impostors; what suits WebGL2 | [RENDER_TRICKS](RENDER_TRICKS.md), its index; [render-tricks/01](render-tricks/01-a-frame-as-gta-vi-draws-it.md) |
| **How games and papers draw snow**: footprints round the player (Arkham Origins' and its cost), snow's edge without contour lines, its shade and still glints, crowns as one mass, what fits WebGL2; **weather in games**: shared and seeded weathers, clouds marched (Horizon, Red Dead, Unreal) and their measured costs, rain, wet ground, fog, wind on plants, lightning, weather heard | [render-tricks/02](render-tricks/02-snow.md); [rust-weather-plan/06](rust-weather-plan/06-how-others-do-it.md) to [10](rust-weather-plan/10-sound.md) |
| Terrain in papers: erosion, rivers, realism, plants spread over it | S49, S50, S97, S98, S106, S120 in [sources.md](terrain/sources.md) |
| Walks and runs recorded on real people, and how ours are made from them | [character-plan/02](character-plan/02-phase-4-better-people-done-2026-12-07-fo.md) |
| Spatial sound in games (Steam Audio, Resonance Audio, Wwise) | [sound-plan/06](sound-plan/06-the-spatial-sound-engine.md) |
| Rocks in games: cut from a solid by planes, edges chipped (The Witness), noise read from small 3D blocks | [land 14](land-up-close-plan/14-the-rocks.md) |

## Our game, part by part

What each part is, why it is so, what was tried. Where its files are: [LAYOUT](LAYOUT.md).

| Part | Where |
|---|---|
| **The gate**: its 3D model; the event horizon and the kawoosh | [GATE_PLAN](GATE_PLAN.md); [rebuild-plan/04](rebuild-plan/04-the-open-event-horizon-as-in-the-show-th.md) |
| Dialling, the server's rules, the socket protocol, the database | [rebuild-plan/01](rebuild-plan/01-1-target-architecture.md), [02](rebuild-plan/02-3-phases.md) |
| **Travelling to the world dialled**, in Play in 3D: the tunnel, its way from the address, how a world loads behind it, what it sounds like; how the stars move in the 1994 movie's and season 1's trip, measured | [WORMHOLE_PLAN](WORMHOLE_PLAN.md) |
| The DHD and the SGC's keyboard | [DHD_PLAN](DHD_PLAN.md) |
| **The character** | [CHARACTER_PLAN](CHARACTER_PLAN.md) |
| **Sound**: all of it; Play in 3D's | [SOUND_PLAN](SOUND_PLAN.md); [sound-plan/06](sound-plan/06-the-spatial-sound-engine.md) |
| **A planet from its seed**: star system, body, who may edit what | [PLANET_PLAN](PLANET_PLAN.md), [rebuild-plan/05](rebuild-plan/05-admins-the-super-admin-and-unique-seeds.md) (seeds, admins) |
| Biomes, looks, day and night, light, puddles in the 2D game | [rebuild-plan/03](rebuild-plan/03-planet-environments-the-owner-s-request.md) (long: search the word) |
| The 2D land behind the gate, lava; the sea, hidden worlds, the hub | [rebuild-plan/05](rebuild-plan/05-admins-the-super-admin-and-unique-seeds.md); [06](rebuild-plan/06-the-land-on-the-graphics-card-webgl2-the.md) |
| Weather and clouds: the 2D game's; **the Rust game's**, seeded by place, from the ground to orbit, drawn and heard (a plan, nothing built) | [WEATHER_PLAN](WEATHER_PLAN.md); [RUST_WEATHER_PLAN](RUST_WEATHER_PLAN.md) |
| The 2D scene on the graphics card | [GL_PLAN](GL_PLAN.md) |
| **Play in 3D**: what the 3D world is and is to become | [GROUND_PLAN](GROUND_PLAN.md) |
| Its planet made from the rules, phase by phase; each rule against the code; its craters, on every world and the small moons | [TERRAIN_PLAN](TERRAIN_PLAN.md); [terrain/14](terrain/14-code-status.md); [CRATER_PLAN](CRATER_PLAN.md) |
| What changes in sight as one comes nearer (rivers, the tree line, cliffs), why, and the plan against it | [DETAIL_PLAN](DETAIL_PLAN.md) |
| Its land as one surface from orbit to the ground; why places are read in small steps on the card | [PLANET_TERRAIN_PLAN](PLANET_TERRAIN_PLAN.md); [its part 06](planet-terrain-plan/06-small-steps-alone.md) |
| Its land up close: mountains, ground, textures, where biomes meet | [LAND_UP_CLOSE_PLAN](LAND_UP_CLOSE_PLAN.md) |
| Its snow as designed for phase 6: one year worked out a pixel, the wind's share, avalanche paths, cornices, scree, footprints | [land 15](land-up-close-plan/15-the-snow.md) |
| The ground in relief near: parallax with its own shadows, the berms round the gate and the DHD, the rocks. lips, the contact shade, its materials | [land 16](land-up-close-plan/16-the-ground-in-relief.md) |
| Displacement against parallax for the ground near: what each costs, what Play in 3D uses each for | [render tricks 03](render-tricks/03-the-ground-in-relief.md) |
| The sun through the leaves in Play in 3D: its glare held to the share of its disc seen (none through the gate, the land, the leaves), its light through the crowns' gaps and round their edges | [render tricks 04](render-tricks/04-the-sun-through-the-leaves.md) |
| Far from the page's origin in space: what 32-bit numbers hold, the pilot torn apart 7 AU out, what is near the eye drawn from its place | [render tricks 05](render-tricks/05-far-from-the-origin.md) |
| **One star system in one page**: why a world was a page, what it cost, the world swapped in place and then one scene for the whole system, phase by phase (the owner, 2026-12-15: "Do 2 and 3") | [ONE_SYSTEM_PLAN](ONE_SYSTEM_PLAN.md) |
| What grows and lies on it, one place each, near or far: grass; trees; rocks, bushes, flowers | [land 11](land-up-close-plan/11-the-grass.md); [12](land-up-close-plan/12-the-trees.md); [13](land-up-close-plan/13-rocks-bushes-and-flowers.md); the rocks themselves [14](land-up-close-plan/14-the-rocks.md) |
| Its biomes: what it paints today, those it lacks, how a place gets its own | [BIOMES_PLAN](BIOMES_PLAN.md) |
| **Which trees stand in each biome**, the mix, how many, how high, what stands under them | [biomes-plan/08](biomes-plan/08-what-grows-in-each.md) |
| **What each biomes phase did**: what it built, what was checked, what it left | [biomes-plan/09](biomes-plan/09-what-each-phase-did.md) |
| **How each biome stands**: its woods by the land's shape, gaps, burns, groves, savanna clumps and mounds, its ground's small shapes, hills by climate | [biomes-plan/10](biomes-plan/10-each-biome-its-structure.md) |
| **Wet ground**: marsh, swamp forest, bog, mangrove, salt marsh, a dry land's green ribbons: how wet a place is told, what stands in its water | [biomes-plan/13](biomes-plan/13-wet-ground.md) |
| **Fire**: lava flows and their dates, ash, how fast plants come back, molten rock's light, hot springs, steam, geysers; what a volcano costs a frame | [biomes-plan/14](biomes-plan/14-fire.md) |
| **What grows, the same at every distance**: grass cards per type, trees' impostors and chunks, colours through every level (the owner's rule) | [biomes-plan/11](biomes-plan/11-the-same-at-every-distance.md) |
| **Lakes, rivers, salt flats and hollows near the player**: how the map keeps them, what they make of the land | [biomes-plan/12](biomes-plan/12-the-water-near.md) |
| **The trees and plants to model**: one counted list in the order of the biomes' phases, the makers that grow them, what stands in the way, what was made | [flora/04](flora/04-the-one-list.md), [02](flora/02-the-makers.md), [22](flora/22-made.md) |
| **Trees and plants from a seed**: how a tree is grown bud by bud, which traits go together, how other games vary trees; **what oxygen, gravity, air, CO₂ and light do to trees**; **how far apart real trees stand, in what storeys, beside which kind, and how other games place them** (its part 07); leaf colours under other stars, what glows, how species are named; which trees shed their leaves, when, by climate; how evenly our trees stand, and how they should (to research); **what makes leaves large, narrow, toothed or lobed**; **how conifers, palms, tree ferns, bottle trunks and plank roots are grown, and in which climates**; what they may cost; the plan for each world's own species, and how they came into Play in 3D (its part 09) | [SEEDED_TREES_PLAN](SEEDED_TREES_PLAN.md); [its 01](seeded-trees-plan/01-the-rules-and-the-sources.md), [02](seeded-trees-plan/02-what-a-world-does-to-its-trees.md), [03](seeded-trees-plan/03-colours-glow-and-names.md), [04](seeded-trees-plan/04-their-seasons.md), [05](seeded-trees-plan/05-what-they-may-cost.md), [06](seeded-trees-plan/06-their-leaves.md), [07](seeded-trees-plan/07-how-they-stand.md), [08](seeded-trees-plan/08-every-kind-of-tree.md) |
| Its sky, and its clock: the day running by itself as the star map has the planet turn; its finer levels on the graphics card; seeds and their streams | [REAL_SKY_PLAN](REAL_SKY_PLAN.md); [GPU_TERRAIN_PLAN](GPU_TERRAIN_PLAN.md); [terrain/8-9](terrain/8-9-seeds-3d.md) |
| The star system viewer and the 3D planet viewer | [PLANET_VIEWER_PLAN](PLANET_VIEWER_PLAN.md) |
| **The Ascended Editor** (AE), the owner's own program running the Rust game inside to see and set what it makes: a planet opened like a cell, flying first, F6 on foot; the view as the game draws, lights and hears it, its overlays, layers and a development lamp; a fixed layout, then windows docked and taken out; the Helpbook and "?"; tabs; Saved, a thing at a time; the Tree viewer; the plant families; the frame tiles' contract; the phases; the owner's questions | [ASCENDED_EDITOR_PLAN](ASCENDED_EDITOR_PLAN.md); the Tree viewer [01](ascended-editor-plan/01-the-tree-viewer.md), the program [02](ascended-editor-plan/02-the-program.md), tabs, Saved, tools [03](ascended-editor-plan/03-tabs.md), the phases [04](ascended-editor-plan/04-the-phases.md) |
| The Android app, password recovery; the performance log | [rebuild-plan/04](rebuild-plan/04-the-open-event-horizon-as-in-the-show-th.md); [05](rebuild-plan/05-admins-the-super-admin-and-unique-seeds.md) |

**To see rather than read**: every tool we made is on the hub, listed in [tools.ts](../web/src/hub/tools.ts) (the galaxy, a star system, a planet step by step, skies, seas, biomes, models, every sound).

## Plans and decisions

| What | Where |
|---|---|
| **What is wrong in the game**, mended or not | [BUGS](BUGS.md) |
| **What waits**, not started or put off, and why | [BACKLOG](BACKLOG.md): [before the cutover](backlog/01-before-the-cutover.md), [the worlds](backlog/02-the-worlds.md), [the 3D game](backlog/03-the-3d-game.md) |
| The rebuild's phases, what must match the old app | [rebuild-plan/02](rebuild-plan/02-3-phases.md) |
| Where a plan stands | its own index (`docs/NAME_PLAN.md`), then its phases' "Done" |
| **The owner's standing rules** | CLAUDE.md (how to work, what must hold), [LOOK_RULES](LOOK_RULES.md) (how it must look) |
| Their decisions, by subject: terrain | [terrain/10-13](terrain/10-13-progress.md) (section 13) |
| planets and seeds · weather · sound | [planet-plan/01](planet-plan/01-what-there-was.md) · [weather-plan/03](weather-plan/03-the-clouds-as-the-time-is-moved-by-hand.md), the Rust game's [rust-weather-plan/13](rust-weather-plan/13-questions.md) · [sound-plan/05](sound-plan/05-the-violent-worlds-storms.md) |
| the land up close (D, E and G) | [05](land-up-close-plan/05-decisions-and-risks.md), [08](land-up-close-plan/08-each-pixel-once.md), [10](land-up-close-plan/10-one-ground-at-every-distance.md) |
| the biomes (B) | [biomes-plan/06](biomes-plan/06-decisions-and-risks.md) |
| the plants: how high, how thick, how they differ from world to world (B10 to B13) | [biomes-plan/06](biomes-plan/06-decisions-and-risks.md) |
| the land from orbit · frame rate (F) | [planet-terrain-plan/04](planet-terrain-plan/04-phases-5-to-8.md) · [frame-rate-plan/04](frame-rate-plan/04-decisions-and-rules.md) |
| the gate · the DHD · the character ("What was chosen") | [GATE_PLAN](GATE_PLAN.md) · [DHD_PLAN](DHD_PLAN.md) · [character-plan/01](character-plan/01-what-was-chosen.md) |

**Written, but on branches not merged yet**: nothing now (2026-12-13). A line a branch here (read with `git show <branch>:<file>`); once merged, its row goes in the tables above and its line here goes.

## Code, measures, history

| What | Where |
|---|---|
| **Where a file is and what it does** | [LAYOUT](LAYOUT.md): [root and shared](layout/01-root-and-shared.md), [server, mobile, desktop, CI](layout/02-server-mobile-ci.md), [web core and sound](layout/03-web-core-and-sound.md), [maps, land, sky, graphics](layout/04-web-maps-land-sky-gl.md), [scene, gate, character, DHD](layout/05-web-scene-gate-tools.md), [Play in 3D, the viewers](layout/06-web-play-in-3d-and-viewers.md) |
| Running the project, its API and realtime | [README](../README.md) |
| **Where a frame's time goes** in Play in 3D, and how to measure it | [FRAME_RATE_PLAN](FRAME_RATE_PLAN.md); from high up, [land 07](land-up-close-plan/07-the-cost-from-high-up.md) and [09](land-up-close-plan/09-each-pixel-once-built.md); on foot, and where the first load's time goes, [frame rate 05](frame-rate-plan/05-on-the-ground-and-the-load.md); what the Rust game's weather would cost a frame, [rust-weather-plan/11](rust-weather-plan/11-cost.md) |
| **WebGPU and Rust** for Play in 3D: what there is to convert, the architecture and textures it asks for, what it gives, phases; **the trial in Rust**, done: the land's pictures, times and compiling against WebGL's, what was learnt | [WEBGPU_PLAN](WEBGPU_PLAN.md) (section 9) |
| **Play in 3D in Rust**: how today's code is built and what holds it back, the architecture to follow, the renderer, play, sound, budgets, tests, phases (a plan; the trial and phases 1 to 3 done); better land, edges smoothed over frames and crash reports, the sound's groundwork, planets from space, the jumper's HUD (its parts 08 to 12); **what is there now**, a page a system; **its weather**, a plan of its own | [RUST_PLAN](RUST_PLAN.md); ../rust/docs/MAP.md; [RUST_WEATHER_PLAN](RUST_WEATHER_PLAN.md) |
| What slowed the 2D game, browser by browser | [rebuild-plan/05](rebuild-plan/05-admins-the-super-admin-and-unique-seeds.md) ("What the first logs found"), [GL_PLAN](GL_PLAN.md) |
| Firefox and Floorp on the graphics card (Play in 3D dropped them, 2026-12-14: Chromium only, [GROUND_PLAN](GROUND_PLAN.md) "What must hold") | [GPU_TERRAIN_PLAN](GPU_TERRAIN_PLAN.md) |
| The old database: what its data looks like (counts only) | [rebuild-plan/01](rebuild-plan/01-1-target-architecture.md) (section 2) |
| The old app | [LEGACY](LEGACY.md); how the live one looks: `git show origin/dev:frontend/...` |
| **What was done each day** | [JOURNAL](JOURNAL.md), then `git log` |

## Sources outside

| Source | Good for | To know |
|---|---|---|
| [Stargate Wiki](https://stargate.fandom.com), its [SG-1 transcripts](https://stargate.fandom.com/wiki/Category:SG-1_episode_transcripts) | What is said in an episode; addresses by glyph | Copyrighted: our own words only, never a passage. The 68 side stories are read in full; the arc and Earth episodes only in extracts |
| [GateWorld's Omnipedia](https://www.gateworld.net/wiki/Category:Planets) | Planets, races, who held what | No addresses. It refuses the web-fetch agent: open it in the app's browser |
| [RD Anderson's glyphs](https://www.rdanderson.com/stargate/glyphs/index.htm), [the French wiki's addresses](https://stargate.fandom.com/fr/wiki/Adresse) | Addresses read off the screen | They disagree here and there: the flags in [lore-planets/01](lore-planets/01-in-short.md) |
| The papers on planets | The science | [terrain/sources.md](terrain/sources.md), with links |
| [Carnegie Mellon's motion capture](http://mocap.cs.cmu.edu) | Real walks, runs, jumps | Free for all uses; credited on /legal, with the Open Motion Project's |

**Kept out of this repository, which is public**: pictures and clips of the show (those the owner tagged: `D:\Stargate\ShowRefs`, above), other people's models, the transcripts, the old database's dump, the hidden gates' addresses. The sessions started from the owner's main
one share a notes folder (its path is in their first instructions) with the reference pictures of the gate, its signs and the jumper (`gate-refs`, `gate-signs`, `jumper-refs`), the
scripts and raw tables behind the canon planets (`lore-build`) and the biomes' counts (`biomes-plan`), and hand-over notes (`loading-time-findings.md`, `star-map.md`, `sound-ambience-handover.md`...).

## Adding to it

A new doc or part gets its row here in the same change, and one renamed or removed has its row mended. One row a subject, saying what one would look for, not how the doc is built. Keep this page under 200 lines.

| You found | It goes in |
|---|---|
| Science of land, climate or biomes | the right file of [terrain/](TERRAIN_RULES.md), as a rule with its figures; its source in [sources.md](terrain/sources.md) under the next `[S…]` |
| A plant, or a figure about one | the right file of [flora/](FLORA.md); its source in [flora/21](flora/21-sources.md) under the next `[F…]` |
| Science of sky, sound, weather, motion | the plan of that part, its source named beside it |
| A technique seen in a game or a paper | [RENDER_TRICKS](RENDER_TRICKS.md), or the plan it serves |
| A fact of the show | the lore docs and their data, saying what is the show's and what is ours |
| A bug seen, or mended | [BUGS](BUGS.md), one line, its box; its cause in the backlog |
| Work to do later | [BACKLOG](BACKLOG.md), in its part |
| What the owner chose | the plan it concerns, dated; a rule on how things look, [LOOK_RULES](LOOK_RULES.md); a rule every session needs, CLAUDE.md |
| A subject with no place | a new doc, and its row here |

**How a long doc is cut** (the owner's rule, 2026-12-10, to spare context). A doc over some 200 lines becomes a short index, `docs/NAME.md` (its title, a short opening, a table of its
parts: what each holds and its length), and parts, `docs/name/NN-part.md`, some 100 to 200 lines each, so that one reads the index and then only the part one needs. A shorter doc stays
one file: cutting it costs more than it saves. Change a part in place, and its row if what it holds changed; a new section or new research is a new part and a new row. Section
numbers are kept when a doc is cut: the code cites them. In markdown, never HTML (tried: 10 to 45 % more to read). The journal's days are never cut, however long (the owner,
2026-12-13).
