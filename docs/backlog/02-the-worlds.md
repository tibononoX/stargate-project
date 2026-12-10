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
- Each world's own biomes' look far from the gate: what grows goes by the climate where one is, but its colours stay the gate's country's (its
  grass, leaves, rock, soil: world.ts COLORS); a biome's palette by where one is (placedEnvironment of that place). Waits on: the owner (its look).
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
