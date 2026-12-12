# Backlog: The worlds

A part of [BACKLOG.md](../BACKLOG.md), its index.

## The worlds

### The other galaxies' canon worlds (LORE_PLANETS, "the other galaxies later")
The game has the Milky Way's 182 canon worlds; Pegasus's (Atlantis) and Destiny's wait. Goes with the other gate types.

### The coolest red dwarfs as they really are (put off by the owner, 2026-12-06)

**What is wrong.** The main sequence's own law in `packages/shared/src/stars.ts` (`mainSequence`: T ∝ M^0.505, L ∝ M^4
above 0.43 Suns, 0.23 M^2.3 below, the radius from L and T) fits the stars from the hottest down to about 3,300 K, but
makes the coolest red dwarfs far too big and bright: a 3,000 K one 0.40 Suns' radius and 0.012 Suns' light (real M5
dwarfs: 0.20 and 0.003), a 2,400 K one 0.37 and 0.004 (real M9 dwarfs: 0.10 and 0.0003, fourteen times dimmer).
Every other kind of star follows its physics since 2026-12-06 (docs/PLANET_PLAN.md, the pyramid).

**The fix.** Below 3,900 K, a red dwarf's mass and radius from the measured main sequence (Pecaut and Mamajek's table:
M0V 3,850 K 0.57 Suns' mass and 0.59 radius, M1V 3,660 K 0.50 and 0.50, M2V 3,560 K 0.44 and 0.45, M3V 3,430 K 0.37 and
0.36, M4V 3,210 K 0.23 and 0.27, M5V 3,060 K 0.16 and 0.20, M6V 2,810 K 0.10 and 0.14, M7V 2,680 K 0.09 and 0.12,
M8V 2,570 K 0.085 and 0.11, M9V 2,380 K 0.079 and 0.10), read between its rows (log mass and log radius against the
temperature), the light from them (Stefan-Boltzmann); blended into the power law above it so nothing jumps at 3,900 K
(the law gives 0.46 Suns there, the table 0.59). A test: `pyramid.test.ts`, every red dwarf within some 10 % of the
table.

**Why it waits.** It changes many players' worlds. A trial on 100,000 seeds (2026-12-06) changed 16,717 worlds'
environments: 3,954 become tidally locked (dimmer red dwarfs bring their worlds nearer, where their tides stop the
spin: the sun stands still over them), and 12,698 change their biome, look or light, mostly close pairs whose red dwarf
companion, dimmer, weighs less in the light's colour. Some 31,000 orbits move. To decide with the owner: whether that
change is worth it, and whether to keep some of what the players have (the light's colour of a close pair, say).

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
  what still is the gate's country's: the grass's blades, the trees' leaves, the rocks and the litter (world.ts COLORS). Waits on: the owner (its look).
- Swimming: the shore is a wall past 0.4 m of water (CameraTrial.tsx WADES); lakes are only painted on the land, walked across. Waits on: the owner.
- The finest litter (leaves and grit under a quarter of a metre, glTrial.ts strewn) is still laid by the chart: strewn anew each time it moves (every
  1.5 km away from the gate). The grass is keyed by how far the chart has moved (turf.ts unrolled): the same all along one's way, not for whoever
  comes another way, as what stands is (cells.ts). Both keyed by the planet with the litter in space (look.ts), if it is ever seen. Waits on: the owner.
- Seed 3000's gate moved with the relief on the sphere (from a forest at 11.7°S to a salt flat at 11.9°S); its old spot kept, if the owner wants
  it, by choosing among the equally gentle spots of web/scripts/ownSearch.ts one that keeps it. Waits on: the owner.

### The real sky's next steps (docs/REAL_SKY_PLAN.md, 2026-12-10)
Play in 3D's sky is real for its sun, its moons, its stars and its air, seen as the eye sees it (phases 1 to 4 done). To come, in its plan: the
land and the clouds lit by the same air along the same paths (today the 2D's look, from the same optics: the cumulus a flat orange at dawn, the land
not adapted with the eye at dusk); the other planets as points, a close pair's second sun, a far companion, a gas giant; far out in space, a camera
still among the stars. And the 2D game's own sky (its moons each at a fixed declination, drawn some five times their size) kept as
it is: whether it should follow the real bodies too is the owner's. Waits on: the owner.

### The planet terrain timed on a weak graphics card (docs/PLANET_TERRAIN_PLAN.md phase 8, 2026-12-10)
Phase 8 timed it on the owner's card (an RTX 4060 Ti) only: this computer has no other. Its presets (Graphics, Low to Ultra) are set for a weak one
by estimate; Low's numbers and the patches made a beat (each some three times its maker's work since its slopes, phase 7) checked on one, an
integrated graphics chip or an old card, with the trial's debug figures (Terrain, Frames). Waits on: the owner (a weak card to try it on).

### Play in 3D's land up close: mountains, and where biomes meet (docs/LAND_UP_CLOSE_PLAN.md, 2026-12-11)
The terrain rules' sections 3.12 (mountains at the human scale) and 5.4 (where biomes meet, on the ground and from the air) as phased work on Play
in 3D's land: the measures and the shots first; relief that follows its valleys at its material's angle; one ground a spot, its tones in every
season, biomes meeting by suitability and the land's shape; trees that thin, shrink and gather; snow, scree and avalanche paths; ice's forms;
rock's grain. Phases 0 to 5 built in part on 2026-12-11 (what each left: its "Done", parts 04 and 06). Waits on: the owner (phase 6's OK).
Left out of it, for later (its part 05): krummholz, until the trees' style; the dry lands' gaps and labyrinths; waterfalls from hanging valleys
and at knickpoints; morning fog in frost hollows; clouds caught on ranges' windward sides and on wet slopes; volcanoes up close; the terrain
rules' finer looks (heath, rainforest, reg, badlands) until their step 4 names them. Waits on: the plan's phases, then the owner.

### Clouds in Play in 3D (taken out by the owner, 2026-12-11)
The 2D game's clouds drawn into the 3D sky, the deck seen from above, and their shadows were taken out of Play in 3D (docs/land-up-close-plan/
09-each-pixel-once-built.md): "we don't need them right now". To come back as 3D clouds of their own, drawn with the planet's real sky (docs/
REAL_SKY_PLAN.md), never the 2D game's pictures. Waits on: the owner.

### Each land pixel shaded once under 3 km too (docs/land-up-close-plan/08-each-pixel-once.md phase 4, 2026-12-11)
From 3 km up the land is coloured once a pixel (built, part 09). Under it, where trees, grass and the gate stand on it, the land is drawn as
before: 4 to 5 ms there at 1920 by 1080. Step 1 could go there, what stands on the land drawn into A's depth first; step 2 can't (B would read
the sun's maps: 17 samplers). And part 08's phase 0, the bench that would settle part 07's swinging numbers, skipped by the owner.
Waits on: the owner (only if frames under 3 km are found over 16.7 ms).

### Seen on the way, 2026-12-11 (docs/land-up-close-plan/10-one-ground-at-every-distance.md)
Seen in the driven Dev app (Vulkan) while planning part 10, not that plan's: comb-like teeth along world 3000's wet range crests from 8 km up
(−7.27, −41.64; the ridges' teeth of phase 2 were fixed nearer); the sun's disc and glare drawn over a mountain that hides it (the sky's
glare is laid over all, glSky360.ts); a row of black dashes along the horizon from 4 km up. Each to be looked at and reproduced first.
Waits on: the owner.

### Mountains like cones (the owner's picture, 2026-12-12: "Are those kind of mountain peaks realistic? It looks quite off")
World 3000 at −22.6, 166.9: smooth cones of 60°, a kilometre high, in rows (real slopes hold at some 30 to 35°: TERRAIN_RULES 3.12). Found: a small
stream's bed is laid out on the land as it stood before the great valley next to it was cut (2,826 m where that valley leaves 2,100); then the rule that
fills a river's own floodplain up to its bed (globeMap.ts tileOf, "its floodplains filled level"; tileGlsl.ts the same) heaps a cone under each stretch of
stream so left in the air. The fix: fill only where no valley has cut (`else`, one line in each), tried offline and in a patched page: no cone left there, land
over 45° from 26 % to 7 %. On world 3000, 2 % of the finest land stands over 100 m too high by it, 0.3 % over 300 m, one piece of the map in four has such a
place; none of six worlds' gates moves (3000, 1, 7, 42, 100, 777). It changes every world's land: its stored copies to make again (terrainStored).
What is left is broad and plain: peaks are the land up close's phases 7 and 8. Waits on: the owner.

### Seen on the way, 2026-12-12 (docs/land-up-close-plan/11-the-grass.md)
- **Land that never loads at some places**: world 3000 at −42.533, 57.637 (the forest-tundra shot) and at 39.392, −35.015: 7 patches and 26 map tiles waiting for
  ever, no error, on Direct3D and Vulkan; the same before the grass (58d54de).
- **The borders between covers in teeth**, one to two metres, underfoot (a desert's edge at 22.4589, 57.4487), and **dotted seams** a pixel wide between the
  land's pieces (on snow, sand, the sea). Likely one cause: the card works a place's way out in 32 bits, some 0.45 m a step on a planet this size, and its rolling
  land (globeGlsl.ts `midAt`) is read from it: a few millimetres' tremble, which the big forms' slope turns into metres at a border. To try: that land
  laid out in a piece's own small steps (its middle's height and slope from the processor), as its map and relief already are. (Not the climate's half floats:
  tried, no difference.)
Waits on: the owner.
