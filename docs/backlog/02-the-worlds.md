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
  the grass takes its ground's, the trees, bushes and flowers their world's and season's since 2026-12-12 (parts 11 to 13 there); what still is the gate's
  country's: the rock's own grey and the litter (world.ts COLORS). Waits on: the owner (its look).
- Rocks, bushes, ferns and flowers redrawn in the trees' style (things.ts, docs/land-up-close-plan/13): seen to 3 km since 2026-12-12, they are still the first,
  flat-faced models, a rock's moss whole triangles, plain beside the trees. Their pictures are painted from the models, so nothing else changes. Waits on: the owner.
- From some 300 km up, the planet's own map colours (globeGlsl.ts groundAt) keep summer all year: away from it, a disc of the season's colours shows round one
  (seen 2026-12-12, there since the covers). The planet viewer's From space has its seasons (system/season.ts): the rules to take, with "The planet's missing
  biomes" (part 03). Waits on: the owner.
- Swimming: the shore is a wall past 0.4 m of water (CameraTrial.tsx WADES); lakes are only painted on the land, walked across. Waits on: the owner.
- The finest litter (leaves and grit under a quarter of a metre, glTrial.ts strewn) is still laid by the chart: strewn anew each time it moves (every
  1.5 km away from the gate). The grass is keyed by how far the chart has moved (turf.ts unrolled): the same all along one's way, not for whoever
  comes another way, as what stands is (treePlaces.ts, thingPlaces.ts). Both keyed by the planet with the litter in space (look.ts), if it is ever seen. Waits on: the owner.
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
REAL_SKY_PLAN.md), never the 2D game's pictures. Waits on: the owner.

### Each land pixel shaded once under 3 km too (docs/land-up-close-plan/08-each-pixel-once.md phase 4, 2026-12-11)
From 3 km up the land is coloured once a pixel (built, part 09). Under it, where trees, grass and the gate stand on it, the land is drawn as
before: 4 to 5 ms there at 1920 by 1080. Step 1 could go there, what stands on the land drawn into A's depth first; step 2 can't (B would read
the sun's maps: 17 samplers). And part 08's phase 0, the bench that would settle part 07's swinging numbers, skipped by the owner.
Waits on: the owner (only if frames under 3 km are found over 16.7 ms).

### Seen on the way, 2026-12-11 (docs/land-up-close-plan/10-one-ground-at-every-distance.md)
Seen in the driven Dev app (Vulkan) while planning part 10, not that plan's: the sun's disc and glare drawn over a mountain that hides it (the sky's
glare is laid over all, glSky360.ts). To be looked at and reproduced first.
Waits on: the owner.

### Seen on the way, 2026-12-12 (docs/land-up-close-plan/11-the-grass.md)
- **A border between two covers steps aside by some metres** where it crosses an edge between two of the map's finest cells (600 m): its heights are read in
  straight lines between them, so the land's slope itself jumps there (world 3000 at −23.5789, 166.6174: by 0.02, its bare rock's edge 2.3 m aside). Left
  by docs/planet-terrain-plan/06-small-steps-alone.md (the borders' teeth and the dotted seams, done 2026-12-12). To try: the map read between its cells by
  a smooth curve, not a line, by the processor and the card alike; it moves the land drawn and walked on by a little everywhere.
Waits on: the owner.

### Seen on 48 worlds at once, 2026-12-13
The owner asked what small things of the planets to mend before the next big task: worlds painted from space side by side, 360 counted.
- **The polar caps reach too far**, on nearly every world with a sea. At the Earth's warmth (14 to 16 °C) 10 % of the sea is frozen all year, the Earth's 2.5
  (NASA's means of 1981 to 2010: 6.2 million km² at the Arctic's least, 2.8 at the Antarctic's); at 20 to 25 °C still 5 %. Of 73 worlds whose own history says a
  warm age, no ice at their poles (3.9), 22 have some. Two causes, both in climate.ts: a frozen sea still swings as open water does (its summers -7 °C at 75°, the
  Arctic's 0: "frozen seas answering their sun as land does", terrain/14, not started); and the warmth's fall from the equator to the poles is as steep on a
  warm world as on a cold one, where the Earth's had it gentler in its warm ages (by a third at least in the early Eocene, says one abstract: its paper to be
  read before it is a rule). 54 of the 360 gates stand on ice: fewer, then.
- **The salt flats are far too big**: 6 % of all land, a seventh of the dry land; the middle one is 38,000 km², the Earth's biggest (Uyuni) 10,600. A closed
  hollow is salt up to its rim (globeMap.ts `drawn`); to be its floor alone, some metres over its lake (docs/biomes-plan/04 has the rule, for its phase 4).
- **The sun's glint on the sea is a star and a streak** on the side of the planet away from the gate (world 339 at 5 N, 10 W, from 6,000 km): glTrial.ts hands
  `litGround` the way to the eye as the eye has it, where the sun's is carried to the place's own frame; globeGlsl.ts globeOver carries both.
- **Deserts are full of specks from space**: their sand's two tones (globeGlsl.ts `country`, 26 km) are drawn down to three pixels each.
- **Lakes on a lava world** (41, a third of it): its sea is steam (geology.ts `seaShare`), its hollows still fill. Some five worlds in 1,000.
- And the disc of another season's colours under whoever flies over 300 km up ("Walking anywhere", above): seen again, plain in autumn and winter.
Waits on: the owner.
