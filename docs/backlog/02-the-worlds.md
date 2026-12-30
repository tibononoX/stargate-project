# Backlog: The worlds

A part of [BACKLOG.md](../BACKLOG.md), its index.

## The worlds

### The other galaxies' canon worlds (LORE_PLANETS, "the other galaxies later")
The game has the Milky Way's 182 canon worlds; Pegasus's (Atlantis) and Destiny's wait. Goes with the other gate types.

### The rest of the terrain on the graphics card (docs/GPU_TERRAIN_PLAN.md, "Next")
The finer levels' tiles are made on the card since 2026-12-09. Still on the processor: the baked ground's colours (2.2 s of its 4.5; then level 2
everywhere, 2,048 texels a face), a tile's lists (1.5 to 9 ms), and the reading back of every tile in Play in 3D (drawn straight into its atlas
instead). Waits on: the owner.

### The baked ground on the 3D world's planet from space (docs/PLANET_VIEWER_PLAN.md phase 5)
The 3D planet viewer's From space texture (system/surfaceTexture.ts, baked in workers once a world) as the far planet's ground in Play in 3D: uploaded as
a cube map with its smaller copies, read by globeGlsl.ts globeOver from space in place of groundAt worked out at each pixel, groundAt's own taking over
where the finer levels have more (lod.ts `finerThan`), lit there as now. Waits on: the owner (phase 8 of the terrain plan first).

### The other planets in the 3D planet viewer (docs/PLANET_VIEWER_PLAN.md, "Later")
Its star system's other rocky planets and moons opened in the 3D planet viewer, their worlds made from what the star map knows of them (their size,
their distance from their star, their air as sky.ts `neighbourLook` has it), each from a seed of its own; gas giants and stars without the button.
Waits on: the owner ("Gate's world only, other planets will come later", 2026-12-09).

### Walking anywhere: what phase 6 left (docs/PLANET_TERRAIN_PLAN.md phase 6, 2026-12-10)
Play in 3D walks and lands anywhere on the planet since phase 6, the chart moving with one (globe.ts recentre). Left for later, each small:
- The gate seen from afar once the chart has moved (past 3 km from it): not drawn there (a few pixels across), nor its light on the land at night;
  drawing it through its place and turn on the moved chart (gateWorld.ts, whose programs the game shares). Waits on: the owner.
- Each world's own biomes' look far from the gate: the land's own colours are now its covers' (docs/LAND_UP_CLOSE_PLAN.md phase 3, 2026-12-11);
  the grass takes its ground's, the trees, bushes and flowers their world's and season's since 2026-12-12 (parts 11 to 13 there); what still is the gate's
  country's: the rock's own grey and the litter (world.ts COLORS). Waits on: the owner (its look).
- Rocks, bushes, ferns and flowers redrawn in the trees' style (things.ts, docs/land-up-close-plan/13): seen to 3 km since 2026-12-12, they are still the first,
  flat-faced models, a rock's moss whole triangles, plain beside the trees. Their pictures are painted from the models, so nothing else changes. Waits on: the owner.
- Swimming: the shore is a wall past 0.4 m of water (CameraTrial.tsx WADES); lakes are only painted on the land, walked across. Waits on: the owner.
- The finest litter (leaves and grit under a quarter of a metre, glTrial.ts strewn) is still laid by the chart: strewn anew each time it moves (every
  1.5 km away from the gate). The grass is keyed by how far the chart has moved (turf.ts unrolled): the same all along one's way, not for whoever
  comes another way, as what stands is (treePlaces.ts, thingPlaces.ts). Both keyed by the planet with the litter in space (look.ts), if it is ever seen. Waits on: the owner.
- Seed 3000's gate moved with the relief on the sphere (from a forest at 11.7°S to a salt flat at 11.9°S); its old spot kept, if the owner wants
  it, by choosing among the equally gentle spots of web/scripts/ownSearch.ts one that keeps it. Waits on: the owner.

### The real sky's next steps (docs/REAL_SKY_PLAN.md, 2026-12-10)
Play in 3D's sky is real for its sun, its moons, its stars and its air, seen as the eye sees it (phases 1 to 4 done). Its phase 5, the land lit by
its star through its own air, with the bodies that light it, started 2026-12-14 (docs/real-sky-plan/05). To come after it, in its plan: the
other planets as points in the sky; far out in space, a camera still among the stars. And the 2D game's own sky (its moons each at a fixed declination, drawn some five times their size) kept as
it is: whether it should follow the real bodies too is the owner's. Waits on: the owner.

### The planet terrain timed on a weak graphics card (docs/PLANET_TERRAIN_PLAN.md phase 8, 2026-12-10)
Phase 8 timed it on the owner's card (an RTX 4060 Ti) only: this computer has no other. Its presets (Graphics, Low to Ultra) are set for a weak one
by estimate; Low's numbers and the patches made a beat (each some three times its maker's work since its slopes, phase 7) checked on one, an
integrated graphics chip or an old card, with the trial's debug figures (Terrain, Frames). Low holds 512 pieces since 2026-12-12 (the owner's
choice; 256 before): on their card the land takes 0.1 ms more at the gate, 0.9 in the mountains (2.7 to 3.6), whose outlines 256 cut short. Too slow on a
weak one, "Pieces held" back to 256 is the first thing to try. Waits on: the owner (a weak card to try it on).

### Play in 3D's land up close: mountains, and where biomes meet (docs/LAND_UP_CLOSE_PLAN.md, 2026-12-11)
The terrain rules' sections 3.12 (mountains at the human scale) and 5.4 (where biomes meet, on the ground and from the air) as phased work on Play
in 3D's land: the measures and the shots first; relief that follows its valleys at its material's angle; one ground a spot, its tones in every
season, biomes meeting by suitability and the land's shape; trees that thin, shrink and gather; snow, scree and avalanche paths; ice's forms;
rock's grain. Phases 0 to 5 built in part on 2026-12-11 (what each left: its "Done", parts 04 and 06). Waits on: the owner (phase 6's OK).
Left out of it, for later (its part 05): krummholz, until the trees' style; the dry lands' gaps and labyrinths; waterfalls from hanging valleys
and at knickpoints; morning fog in frost hollows; clouds caught on ranges' windward sides and on wet slopes; volcanoes up close; the terrain
rules' finer looks (heath, rainforest, reg; badlands later still): now docs/BIOMES_PLAN.md. Waits on: the plan's phases, then the owner.

### Clouds in Play in 3D (taken out by the owner, 2026-12-11)
The 2D game's clouds drawn into the 3D sky, the deck seen from above, and their shadows were taken out of Play in 3D (docs/land-up-close-plan/
09-each-pixel-once-built.md): "we don't need them right now". To come back as 3D clouds of their own, drawn with the planet's real sky (docs/
REAL_SKY_PLAN.md), never the 2D game's pictures. In the Rust game they are [the weather's](../RUST_WEATHER_PLAN.md), begun: seen from orbit since 2026-12-27. Nothing waits here any more.

### Each land pixel shaded once under 3 km too (docs/land-up-close-plan/08-each-pixel-once.md phase 4, 2026-12-11)
From 3 km up the land is coloured once a pixel (built, part 09). Under it, where trees, grass and the gate stand on it, the land is drawn as
before: 4 to 5 ms there at 1920 by 1080. Step 1 could go there, what stands on the land drawn into A's depth first; step 2 can't (B would read
the sun's maps: 17 samplers). And part 08's phase 0, the bench that would settle part 07's swinging numbers, skipped by the owner.
Waits on: the owner (only if frames under 3 km are found over 16.7 ms).

### Seen on the way, 2026-12-11 (docs/land-up-close-plan/10-one-ground-at-every-distance.md)
Seen in the driven Dev app (Vulkan) while planning part 10, not that plan's: the sun's disc and glare drawn over a mountain that hides it (the sky's
glare is laid over all, glSky360.ts). To be looked at and reproduced first.
Waits on: the owner.

- **Worlds without a name named as the show's are** (P3X-421; the owner, 2026-12-17: "keep this for later"). Designed and counted in [PLANET_NAMES](../PLANET_NAMES.md): only what is known before going
  through (distance from Earth, region of the galaxy), every world P (2026-12-21). Nothing built.

### An accurate Earth, made by our own rules (the owner, 2026-12-22: not a priority)
"If that can be used to have an accurate Earth (without civilizations, and not a priority) in our game that could be great too." The climate map's Earth
check ([terrain/4.10](../terrain/4.10-the-earth-check.md)) gives the map the Earth's real heights and seas, its orbit, tilt and sun, and scores what our
rules make of them against the real Earth. Once that score is good, the same could make a playable Earth: its land from the Earth's real heights (a
coarse grid like the check's, its finer relief by our own rules, as every world's is), its climate, rivers, biomes and plants all by our rules, no
city, road, field or person. The Earth stays a blueprint for the rules, never copied cover by cover: only its heights are given.
Waits on: the owner; and the Earth check's fixes first.

### Orbits: what the shapes of 2026-12-22 left (docs/planet-plan/03-orbits.md)
- **The gate's sky's card, its giant and its own moons** (seen 2026-12-22, older than the orbits): the card (`GateSky`) tells its sun, its planets and its
  other suns as the scene's sky has them since then, but a giant's moon's giant by its clock (`giant_now`), where the scene's sky turns its meridian to the
  giant; and the gate's sky's moons by the clock's elongations. Nothing in Play in 3D shows the card yet. To read them from the bodies too, when a card
  needs them.

### The plant maker: what is left (docs/PLANT_MAKER_PLAN.md, the Rust game)
Its eight families stand since 2026-12-23. Left out of them:
- **Climbers**: veils on edge trees, stranglers, rattans, dry vines, climbers on palms, cliffs and ruins; lianas from tree to tree (its O19); wind (O11).
- **Bushes**: rings of old hazels and creosotes (its part 16). Bamboo of the mountains, which
  stands on no world (O4).
- **Colours past the pictures**: a meadow in flower or a heath seen from the air is its grass (its part 17).
- **Timed**, 2026-12-23: [plant-maker-plan/22](../plant-maker-plan/22-what-it-costs.md). Not the cacti nor the mushrooms by themselves ("Skip the timings for these").

### Snow with a real depth (the owner, 2026-12-27)
"We'll have a high intensity research to make a dedicated snow plan later on, so we can have actual volumetric snow that can cover and accumulate." To be researched when they say so,
by Doc - High Intensity, then planned: snow that lies on the ground and on things, gathers as it falls and drifts, and that a boot and a jumper go into (the tracks' step T5, put off to it:
[26](../rust-plan/26-tracks.md)). What is known already: [terrain/3.13](../terrain/3.13-snow.md), [render tricks 2](../render-tricks/02-snow.md), the snowfall of [the weather's plan](../rust-weather-plan/08-wind-rain-snow-and-what-lies.md).
One thing to settle there: the owner refused moving the land's mesh, and snow drawn as deeper relief holds 25 cm at the most.
Waits on: the owner.
