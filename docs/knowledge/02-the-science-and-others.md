# Knowledge, part 02: the science, and how others do it

Part of [KNOWLEDGE](../KNOWLEDGE.md), the way in to all we gathered: find your row, open that one file, read only the part you need.

## The science

The terrain rules ([TERRAIN_RULES](../TERRAIN_RULES.md), their index) are written to be used: a rule, its figures, what it depends on, its source `[S…]`. Section numbers never change: the code cites them.

| Subject | Where |
|---|---|
| What a world's facts are, and the first rule: the planet is made, then the gate is placed on it | [terrain/0-1](../terrain/0-1-gate-and-inputs.md) |
| **The planet's body**: its age, inner heat, plates or not, water, continents, heights by gravity, craters, bedrock, regolith | [terrain/2](../terrain/2-geology.md) |
| Volcanoes: where, how many, shapes, ages | [terrain/2.12](../terrain/2.12-volcanoes.md) |
| How high the land stands over its sea, and why | [terrain/2.13](../terrain/2.13-land-over-the-sea.md) |
| Each coast from what its plates do there: deep at once or shallow for 100 km, shelves, the ocean's floor, reefs, beaches, the sea's colour by its depth | [terrain/2.14](../terrain/2.14-coasts.md) |
| Mountain ranges from afar: their shape, valleys, height limits, wear | [terrain/3.8](../terrain/3.8-ranges.md) |
| Mountains as a person sees them; why generated ones look false | [terrain/3.12](../terrain/3.12-mountains-up-close.md) |
| **Where mountains stand on a planet**: the Earth measured (how much land is mountains, its belts, plains, plateaus, peaks) and the rules it gives; **ours measured against it**, and which layer of the code makes each fault | [terrain/2.15](../terrain/2.15-where-mountains-stand.md), [2.16](../terrain/2.16-our-mountains-measured.md) |
| **Snow**: rain or snow, how deep, how long it lies, the snow line along and across a range, the wind on ridges, cornices; on trees, rocks and boots, its sound; avalanches, scree; on other worlds | [terrain/3.13](../terrain/3.13-snow.md), [3.14](../terrain/3.14-snow-on-things-avalanches-scree.md) |
| Rivers and lakes | [terrain/3.10-3.11](../terrain/3.10-3.11-rivers-lakes.md) |
| Coasts, glaciers, frozen ground, dunes, karst, caves, hillsides | [terrain/3](../terrain/3-surface.md) |
| What past climates left: ice ages, sea levels, dried seas, megafloods, loess | [terrain/3.9](../terrain/3.9-deep-time.md) |
| **Climate**: sunlight, spin, the air's belts, coasts, locked worlds, a giant's moon | [terrain/4](../terrain/4-climate.md) |
| The climate map in eight passes (winds, currents, rain, evaporation, storms); Köppen's classes into biomes | [terrain/4.7-4.8](../terrain/4.7-4.8-climate-map.md) |
| Wet and dry seasons: what the Earth's land gets month by month, measured, and the rule | [terrain/4.7, dry season](../terrain/4.7-dry-season.md) |
| The sea's year and its ice, measured on the Earth's sea; warm worlds' poles; the rule | [terrain/4.9](../terrain/4.9-sea-ice.md) |
| **The climate map against the real Earth**: its score (Köppen, warmth and rain by latitude and continent, sea ice, snow), which passes cause the errors, the plan of fixes; the test and its data | [terrain/4.10](../terrain/4.10-the-earth-check.md) |
| **Biomes**: where each lies, Earth's shares, alien worlds | [terrain/5](../terrain/5-biomes.md) |
| Each biome a climate, water, salt or fire makes, its ground, plants and year; the list checked against the Earth and the show | [biomes-plan/03](../biomes-plan/03-the-climates-biomes.md), [04](../biomes-plan/04-places-worlds-and-alien-life.md), [07](../biomes-plan/07-the-list-checked.md) |
| **Plants**: what grows in each biome, layer by layer, and how much; each plant's size, outline, build, year, how the wind moves it; why plants look as they do, by climate and gravity | [FLORA](../FLORA.md), its index; [flora/03](../flora/03-why-plants-look-so.md) |
| Where two biomes meet: widths, mosaics, from the ground and from the air | [terrain/5.4](../terrain/5.4-transitions.md) |
| Looks a whole planet still lacks; colours of rock, weathering and air | [terrain/6-7](../terrain/6-7-looks-colours.md) |
| How rock breaks by its kind (the axes of fallen blocks), how weather rounds it, where moss and lichens grow on it | [land 14](../land-up-close-plan/14-the-rocks.md) |
| **Stars, orbits, the planet's air, gravity, magnetic field, auroras, habitability** | [planet-plan/01](../planet-plan/01-what-there-was.md) (the model), [02](../planet-plan/02-phases.md) (stars of every kind, several suns, odd skies), [03](../planet-plan/03-orbits.md) (how oval and tilted real orbits are, by how many planets, and our rule); Play in 3D's aurora, where, how bright, its colours: [real-sky-plan/06](../real-sky-plan/06-the-aurora.md) |
| What can kill at a gate, and what shields from it | `limits.ts` in [layout/01](../layout/01-root-and-shared.md) |
| **The sky's optics**: scattering, ozone, twilight, refraction, eclipses, airglow, the eye at night; every body of the system in the sky, and what the night sky (its stars, the Milky Way, other galaxies) lacks | [REAL_SKY_PLAN](../REAL_SKY_PLAN.md); [real-sky-plan/12](../real-sky-plan/12-every-body-in-the-sky.md) |
| **The planet's light**: its star through its own air, the sky's light on the land, moons and giants, one eye for land and sky (the plan, 2026-12-14) | [real-sky-plan/05](../real-sky-plan/05-the-light-from-the-star.md); its aurora, [06](../real-sky-plan/06-the-aurora.md); where it began, [07](../real-sky-plan/07-the-light-where-it-began.md); one light for everything drawn, the gate's own light as lamps, [09](../real-sky-plan/09-one-light-for-everything.md) |
| **The system's other planets** in Play in 3D: each a world of our own generation (its air, biome, body), what each reflects against the planets measured, in the sky where it is, its ground baked on its disc and its ball in the system map, its own air on its disc, their light on the land and the planet's on them, the eye out in the system and Supercruise (space.ts), a near one finer with its moons, and going down to one by ship through space, its page made ahead unseen and the ship handed over (phase 8, 2026-12-14) | [real-sky-plan/08](../real-sky-plan/08-the-other-planets.md); going there, Supercruise, [10](../real-sky-plan/10-going-to-the-other-planets.md) |
| **The moons** in Play in 3D: each a world of our own generation, drawn as the ball it is with its ground, turning as it does, one's ground matched by the jumper; the small ones as asteroids (Phobos, Deimos), landed and walked on in their tiny pull; the big ones worlds of their own pages (the plan, 2026-12-14) | [real-sky-plan/11](../real-sky-plan/11-the-moons.md) |
| **Flying as other games do it**: Elite's supercruise as Canonn measured it (the most by the distance to the star) beside ours; its approach, its panels; marks laid on the world tested on pilots by NASA; what makes speed felt; outside cameras | [rust-plan 16, part 1](../rust-plan/16-flying-better/01-what-was-found.md); how games build their HUDs, [14-hud/01](../jumper-plan/14-hud/01-the-show-and-games.md) |
| **Weather**: calendar, seasons, fronts, storms, the kinds of clouds and how they are lit; **on any world**, by its spin, air and star: circulation, storm tracks, cyclones, breezes, fog, what falls and how often, lightning, wind, extremes; **how the Rust game's stands on the climate map and is checked against the Earth's records** | [weather-plan/01](../weather-plan/01-what-there-is-now-and-what-it-lacks.md) (the model), [02](../weather-plan/02-0-the-boxed-cloud-of-the-screenshot.md) (each phase); [rust-weather-plan/02](../rust-weather-plan/02-real-weather-the-planet.md) (the planet), [03](../rust-weather-plan/03-real-weather-the-place.md) (the place); the Rust game's weather the same for all, as a pure function, [04](../rust-weather-plan/04-the-model.md), its map and the ground's memory, [05](../rust-weather-plan/05-the-map-and-the-ground.md); on the climate map, [15](../rust-weather-plan/15-the-weather-on-the-climate-map.md); against the Earth's records, [16](../rust-weather-plan/16-the-weather-against-the-earth.md); the plan checked afresh, with a try of its model (how many lows, their fronts' shape, the cut by the climate), [18](../rust-weather-plan/18-the-check-of-2026-12-23.md) |
| **Sound outdoors**: distance, the air's absorption, hills, the ground, echoes, thin air | [sound-plan/06](../sound-plan/06-the-spatial-sound-engine.md) ("What it rests on") |
| Thunder as it is made; wind, rain, sea; animals | [sound-plan/03](../sound-plan/03-1-the-engine-and-the-open-air.md) (long: search the word) |
| Bubbles and drops, birds and insects, wind in fifteen plants, caves, under the sea, footsteps | [sound-plan/04](../sound-plan/04-after-phase-6-the-sound-tester.md) |
| **The wormhole's tunnel**: five clips of the films and the show measured | [WORMHOLE_PLAN](../WORMHOLE_PLAN.md) (section 11) |
| **The 1994 film's wormhole heard closely**, moment by moment: its effect told from its music (the show's first episode reuses the effect, 4.3 % faster); its far voices measured; how loud a trip is against the world | [sound-plan/07](../sound-plan/07-the-wormhole-in-the-film.md) |
| Violent storms, squalls, real strikes measured | [sound-plan/05](../sound-plan/05-the-violent-worlds-storms.md) |
| **The biomes heard in 3D, each from where it is**: its day and night by the 3D clock, each bird in its own patch, a ring of sounds round the ear (as ambisonics decoded to speakers) | [sound-plan/08](../sound-plan/08-the-biomes-heard-in-3d.md) |
| **Grounds**: the twenty under a boot, what wet and cold make of them, which biome has which | [GROUNDS](../GROUNDS.md) |

**Found and not used yet, and our figures less sure than they look**: [terrain/15](../terrain/15-found-not-used.md).

**The papers**, all in [terrain/sources.md](../terrain/sources.md), S1 to S257 with their links; search it for `[S41]`, or by subject:
plates, heat, heights S1 to S11 · craters, regolith S12 to S15 · rivers, ice, sand, the basics S16 to S18 · climate S19 to S22, S55 to S75 · biomes S23, S24 ·
ranges and erosion S25 to S31 · ice ages, seas, floods S32 to S37 · rivers S38 to S42, S46 to S48, S54 · lakes S43, S44 · old land, loess S45, S52, S53 · making terrain by computer S49, S50, S97, S98, S106, S120 ·
volcanoes S76 to S96 · mountains up close S99 to S105 · where biomes meet S107 to S119 · the rarer biomes S121 to S131, S142 to S148 · seasons and the rain belt S132, S133, S151 ·
the Earth's climate and ecoregions, place by place S149 · worlds locked to their sun S134 to S141 · worlds without water S150 · how high continents stand S152, S153 · coasts, shelves, what rivers carry, the ocean's floor S154 to S157 · snow, its wind, avalanches and scree S158 to S220 · the sea's ice through its year, its past S221 to S226 · how each biome stands: gaps, burns, giants, savanna clumps and mounds, the ground's small shapes, hills by climate S227 to S247 · ice wedges by the year's cold S248 · albedos S249 · the real Earth's snow, classes, heights and mean S250 to S253 · the Sun's light, the Earth's albedo, the planets' facts S254 to S256 · Mars's heights S257. Those on plants are F1 to F227, in [flora/21](../flora/21-sources.md); forty-five real shrubs measured, with sources of their own, in [flora/23](../flora/23-shrubs-dry.md) and [25](../flora/25-shrubs-cool.md).

## How others do it

| What | Where |
|---|---|
| How Elite Dangerous makes its planets | [planet-terrain-plan/01](../planet-terrain-plan/01-elite-and-the-jump.md) |
| **How realistic games and papers go from space to the ground** (Star Citizen, Elite, Flight Simulator, Outerra, Proland, KSP2): one hierarchy of the land, coasts from one source, pages to the ground (virtual textures), normals' moments (LEAN, LEADR), horizon maps for the sun, the sea from mesh to glint; why ours shifts, and a design | [rust-plan/13](../rust-plan/13-one-flow-from-space.md) |
| **What big 3D games do to draw a frame** (GTA VI): shadows, anti-aliasing, reflections, bounced light, upscaling, far trees as impostors; what suits WebGL2 | [RENDER_TRICKS](../RENDER_TRICKS.md), its index; [render-tricks/01](../render-tricks/01-a-frame-as-gta-vi-draws-it.md) |
| **How games and papers draw snow**: footprints round the player (Arkham Origins' and its cost), snow's edge without contour lines, its shade and still glints, crowns as one mass, what fits WebGL2; **weather in games**: shared and seeded weathers, clouds marched (Horizon, Red Dead, Unreal) and their measured costs, rain, wet ground, fog, wind on plants, lightning, weather heard | [render-tricks/02](../render-tricks/02-snow.md); [rust-weather-plan/06](../rust-weather-plan/06-how-others-do-it.md) to [10](../rust-weather-plan/10-sound.md) |
| **Light in true amounts, toned once at the end** (for the Rust game's new light): metering, the published tone curves beside the game's own and what each does to bright colours, mixing in light, smoothing over frames and DLSS's needs, bloom, bands and dither, HDR screens | [render tricks 07](../render-tricks/07-light-in-true-amounts.md) |
| **One light for every material, many lamps, shade in the air**: a painter's answer to a physical light (Gooch, Team Fortress 2), lamps by squares of the screen and depth, light shafts and dark valleys' air at a mountain's scale, what each costs and what to measure | [render tricks 08](../render-tricks/08-one-light-lamps-and-shade-in-the-air.md) |
| **How games and papers make and draw plants and stones**, for the Rust game: cactus ribs and areoles, Infinigen's cacti, mushrooms and boulders, bamboo, Ghost of Tsushima's and AMD's grass, placement by footprint (Horizon), culling and drawing fast, cut-outs at one sample a pixel (hashed alpha or Castaño's mipmaps), wind, variety without twins; for bushes, small plants and climbers, the plant maker's parts 09 to 11 | [render-tricks/06](../render-tricks/06-plants-and-stones-made.md) |
| Terrain in papers: erosion, rivers, realism, plants spread over it | S49, S50, S97, S98, S106, S120 in [sources.md](../terrain/sources.md) |
| **How others lay out mountains**: noise alone, still plates, plates moved through time, uplift cut by rivers (and its exact answer in one pass), rivers first; a learned model; what suits us | [terrain/2.17](../terrain/2.17-how-others-lay-mountains.md) |
| Walks and runs recorded on real people, and how ours are made from them | [character-plan/02](../character-plan/02-phase-4-better-people-done-2026-12-07-fo.md) |
| Spatial sound in games (Steam Audio, Resonance Audio, Wwise) | [sound-plan/06](../sound-plan/06-the-spatial-sound-engine.md) |
| Rocks in games: cut from a solid by planes, edges chipped (The Witness), noise read from small 3D blocks | [land 14](../land-up-close-plan/14-the-rocks.md) |
