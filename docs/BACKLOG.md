# Backlog

Work planned but not started, or put off by the owner: each item with what it is, where it was planned, why it
waits, and what is already there. Gathered from the plans on 2026-12-06 (CLAUDE.md, docs/*.md); an item leaves this
list when its work starts (its plan then says how it went).

## Before the cutover

### Safety (REBUILD_PLAN phase 0, partly done)
Rotate the admin password (its old hash and the owner's email were public in the old `database.sql`); change the old
app's MySQL root password and its JWT secret (both were shared in a chat; a new JWT secret logs everyone out); tag
the old code `legacy-v1`; take a fresh dump at cutover. Waits on: the owner (the live app's secrets are his).

### The parity pass's last checks (REBUILD_PLAN phase 8, under way)
On the staging app (`stargate-app-rebuild.dev.tibuntu.fr`): logging in and starting where one last was, signing up,
the iris (they need a real account); the sounds on a phone and in Safari; a weather other than clear, the planet
editor, a real phone. The parity checklist's boxes are still unticked. Waits on: the owner's accounts and devices.

### The cutover (REBUILD_PLAN phase 9)
A short maintenance window, the final import into the volume, the new image under the live domain; rollback by
pointing the domain back at the old app (untouched, with its database); MySQL removed once the new one has run
cleanly a while. Waits on: the parity pass. Never pushed to `main` unasked: a push there deploys production.

### The Android app's release (REBUILD_PLAN, "Android app")
A Play Store release needs a signing key the owner makes and keeps (never in the repo), its fingerprint in
`ANDROID_CERT_SHA256` with `ANDROID_PACKAGE` set in CapRover (until then Chrome shows a thin address bar over the
app), and `mobile/site.json` pointed at the live domain after the cutover. Debug builds work today.

## The game

### Other gate types (REBUILD_PLAN, "Out of scope until parity ships")
Atlantis's and Destiny's gates (the old app has their fonts; the rebuild ships only the SG-1 glyphs,
`sg1-glyphs.ttf`). The engine and the glyph and planet data were meant to leave room for them without a rewrite.
Waits on: the parity shipping. Goes with the other galaxies' canon worlds (below).

### Dangerous stars, for space gameplay (the owner and a friend, 2026-12-07)
Once there are ships: nobody flies up to a magnetar (shared `stars.ts`, kind `magnetar`) and survives, not even the Asgard; its magnetic
field makes it the deadliest kind of star. The planet's description and the star map's card already say so. Waits on: space
gameplay, which has no plan yet.

### A gate open to a black hole: P3W-451 (the owner, 2026-12-09, with a clip of the episode)
As in "A Matter of Time": a wormhole to the world at the edge of a black hole, whose pull comes through the gate. In the clip the event horizon
is drawn out through the back of the gate, for as long as it is open, in a deep indigo funnel: a smooth wide cone, then a long neck lost in a pale
mist, fine wisps of water turning round it, its blue-violet light thrown on the walls; in the room, people hang from ropes, pulled towards it.
- **What is there**: the canon world (shared `lore.ts`: "time runs slow there"; its sky has the black hole, `LORE_SKIES`), and the funnel itself in
  the 3D world, which the kawoosh's whirlpool is made of (`tuner/camera/gateWorld.ts` `whirled`, "Whirlpool: water" at 1; vortex.ts `whirlAt`): here it
  would stay open and grow instead of going back in.
- **To settle with the owner**: what it does to the players (pulled in, the gate that won't close, time slowed near it), what ends it (in the episode, a
  blast makes the wormhole jump to another gate), what those on the 2D page see of it, and whether anyone may dial it.
Waits on: the owner's word; the funnel needs the 3D world.

### The iris red-hot (the owner, 2026-12-07: "take it into account for later")
As in an episode where it heated up: its metal glows dull red, most low down and round the star, hardly at its rim, the gaps between the star's points
brightest, its patches and seams still showing; smoke drifts off the clamps. Goes with our own gate's iris (docs/GATE_PLAN.md,
`lib/gate3d/`). Waits on: something in the game that heats it, for the owner to say.

### A point of origin of its own for each stargate (the owner, 2026-12-06)
A symbol generated for each planet, drawn from its seed, as in the show, where each gate has its own. Today a player's planet
has one of the 38 glyphs every address is made of (shared `address.ts` `seededAddress`, `planets.poo_glyph_id`); only Earth
and Abydos have theirs (`glyphs.ts`: `exclusive`, both on the ring's slot 0).
- **What it changes**: a gate refuses a glyph twice, so an address with your point of origin in it can't be dialled: 6 in 38
  (16 %) of them, from any one planet; two planets can call each other both ways 71 % of the time. With a symbol of its own,
  every gate reaches every other, and `routeKind`'s `unreachable` and `oneWay` go. It makes no room for more planets: the six
  glyphs alone name a destination (1,987,690,320 of them; the draw from the seeds gives 1,758,624,744).
- **What it takes**: a generator of symbols in the glyphs' own style (strokes and dots in one weight, read at the DHD's size, no two
  alike, none like the 40), as a path from the seed; shown on the ring's slot 0 (the art's, and the graphics card's pictures
  of it), the DHD (ready for it since 2026-12-07: a key of its own at the front, `lib/dhd/symbols.ts` `symbolOf` takes a path;
  docs/DHD_PLAN.md), the SGC's keyboard (its Q key is kept for it), the address book, the dialled address, the planet's info, sign-up. The addresses stay as they are; a
  planet's point of origin changes, so the planets already there keep theirs or all change at once. The canon worlds whose
  symbol was shown (Earth, Abydos, others) keep the show's.
- To settle with the owner: those already there, and whether the ring shows the 38 glyphs and the planet's own everywhere.
Waits on: its turn.

### The hidden worlds' clues: how their addresses are found (the owner, 2026-12-06: "don't bother ... just now")
The 21,376 gates answer (REBUILD_PLAN, "Hidden worlds"), but nothing in the game gives their addresses yet: a random one has 1 chance
in some 93,000. To come: carvings, cartouches and ruins in the landscape (the civilisation layer's), perhaps a first simple step
before it, such as an address held by each canon world. Each server has its own list (its database's `hidden_gates`), so clues are
made from it by the server, never written in the code. If a player ever knows thousands of them, the planet list sent at each load
(0.9 kB a planet) should keep to names and addresses. A draft to think over
together: docs/GATE_SYSTEM.md (what an address means, where the gates are, a galaxy map, clues by roads and by sheets, twin
gates). Waits on: the owner's word.

### Chat kept in the database (REBUILD_PLAN, "Out of scope until parity ships")
Today the last 1,500 messages live in the server's memory, lost at a restart. Keeping them changes what the site
keeps about players: /legal's privacy section in the same change (the owner's rule). Waits on: the parity shipping.

### An admin page (REBUILD_PLAN, "Out of scope until parity ships")
Moderation and the like. What exists: the super admin's Settings > Accounts (making admins), the admins' full
planet editor. Waits on: the parity shipping, and what the owner wants in it.

### The gate art made lighter: SVGO (REBUILD_PLAN phase 7)
The old gate ships as JSX (470 kB of JavaScript, 38 kB gzipped), only to players whose graphics card doesn't draw the scene since
2026-12-08 (docs/GATE_PLAN.md); SVGO would shrink it. A new dependency: needs the owner's OK. Pointless once the SVG goes (GL_PLAN phase 4).

### The character's hand on the DHD's keys (docs/DHD_PLAN.md, "Later")
He opens the DHD with E and the player presses its keys with the mouse: his own hand doesn't move yet. Every press is in the gate's
state, so the others could see it too. Waits on: the owner's word.

## The scene

### The SVG removed (GL_PLAN phase 4)
The landscape drawn only by the graphics card: the setting "the graphics card draws the landscape" goes (Settings >
Display, `lib/settings.ts`, its line on /legal, the performance log's field), with PlanetScene's `gl` prop, its SVG
and CSS branches and what only they use (`Shapes`, `BoxedSvg`, `lib/svgImage.ts`, the SVG sides of GasGiant,
LimbGlow and BlackHole, the scene's CSS layers), and `src/tuner/glCompare.ts`. Without WebGL2: a still backdrop in
CSS and a short notice; the gate, the DHD and the chat working as ever. Waits on: the owner's OK for the phase.

### The first load's rest (the load investigation, 2026-12-06)
Its first three fixes are done (lib/glProgram.ts: the programs compiled aside, shared, the clouds' at first need;
in Firefox in waves behind a fence, the scene holding still meanwhile; the gate's first, the browser's gate shown
until the card's has drawn), and a fourth, the shaders cheaper to compile (lib/glProgram.ts `ZERO_GLSL`, the smoke's
and the springs' at first need: Chulak's whole scene drawn at 3.1 s in Floorp, from 4.6 s). What is left:
- Floorp: the scene's frames still pause while a wave compiles (the page answers meanwhile): about 0.5 s for the
  clouds' program, 0.3 s each for the heaped clouds' and the aurora's. Their other loops compile no faster kept loops.
- Floorp: once in four loads the page held 0.9 s while the clouds compiled, with no GL call over 2 ms in it: maybe
  the gate's pictures uploaded during a wave (useGlGate's `add`, outside the scene's frame), not held.
- Floorp: each WebGL2 context takes some 0.22 s to make; two are made at every load, one only to ask whether WebGL2
  works (useGlCanvas.ts `webgl2Available`): the compositor's own could answer that.
- The renderers not yet on the helper (glGiant, glHorizon, glBeam, glBloom, glCompositor: small programs, each asked
  about at once; in Firefox a wave on its way makes them wait).
- The pages not shown at the gate in chunks of their own (signup, login, legal, recovery, the planet editor,
  settings, the star map and the planet details: some 125 kB of the 1.67 MB main chunk), the lore texts loaded with
  the details; the ambience's kit built over several beats (the first click holds the page 0.35-0.43 s in Edge).
  The gate art (26 % of the chunk) is the SVGO item above.
Waits on: the owner's OK (fixes 1 to 3 of the six proposed were the ones chosen).

### The ground, redone in 3D (docs/GROUND_PLAN.md; the owner, 2026-12-08: "add it to the plan but don't start any work yet")
One ground in metres worked out from the planet's own data (bedrock, warmth, rain, wind, life), read by the picture, the
sound, the feet and the weather alike; its stones, litter and plants as 3D assets made by code, lit and shadowed for real;
the lava lighting what is round it. First a sample, a forest clearing, for the owner to judge. Waits on: the owner's go.
After it, the rest of the 3D world (the owner, 2026-12-09): far richer biomes, the weather in 3D, clouds as volumes, a planet of several biomes streamed
as one travels ("What the 3D world is to become" there, with the room for each).

### The terrain plan's phases 8 and 9 (docs/TERRAIN_PLAN.md; the owner, 2026-12-09: "create plans in phases to follow")
The marks of deep time,
water at one's feet: from TERRAIN_RULES 3.8 to 3.11. Waits on: the owner's OK, phase by phase (phase 1, the planet's history and tides, done, phase 2, mountain ranges' look, phase 3, water's way, phase 4, valleys carved, phase 5, water in 3D, phase 6, the gate placed, phase 7, rivers' and lakes' shapes, and phase 7b, the climate map, done
2026-12-09). The game's own worlds made the same way (TERRAIN_RULES section 0, its step 7): when the owner says.

### Render tricks for the 3D world (the owner, 2026-12-10: "keep a markdown for potential optimizations")
What big games do to draw a frame, and what Play in 3D could take from it: docs/RENDER_TRICKS.md. First for the forest:
the trees' levels of detail (octahedral impostors far off), their leaves' cut-out in the shadow maps, alpha to coverage, baked ambient occlusion, a
render scale for weak cards. The trees' levels and impostors are done and stand in Play in 3D's forest (claude/forest-trees); the
rest waits.

### The civilisation layer (the owner, 2026-12-04: "civilization/ruins", later)
Buildings and ruins as a layer of their own (the land has none, by the owner's rule). Canon's are listed, not drawn:
`LORE_BUILT` in `packages/shared/src/loreWorlds.ts` (16 cities and towns, 19 villages, 30 bases, fortresses, mines
and outposts, 5 temples and palaces, 23 ruins; docs/LORE_PLANETS.md). Waits on: a plan of its own.

### The gate as a lightning rod (the owner, 2026-12-05: not now)
A 6.7 m ring of metal drawing the ground strikes that would land within some 30 m of it: now and then a strike on
the gate, seen and heard.

## The weather (WEATHER_PLAN)

### Its cost, measured (phase 6; put off by the owner, 2026-12-06: "we'll do it later")
Phases 4 and 5 (clouds among the mountains, rain drop by drop, the ground's water, snow and hail, plants in the wind, the
towers) have not been measured on the day/night bench. It is ready; both runs open a browser window of their own, which
should stay in front, the computer otherwise idle:
- part by part, in a storm, about 3 minutes a browser: `scripts/bench/daynight.ps1 -Maximize -Tag W-ff-parts -TimeoutMinutes 8
  -Query 'gl&biomes=none&seeds=328099,95&ablate=15&weather=storm&hold=5&only=among,weather,falling,water,lying,plants,clouds,again'`;
- every biome's year, about 10 minutes a browser: `-Tag W-ff-year -TimeoutMinutes 20 -Query
  'gl&year&biomes=all&seconds=20&step=1.7'`.
Floorp by default, Edge with `-Browser`. Then the figures go in WEATHER_PLAN's phase 6, and a part that costs too much is
trimmed (the plants: `SWAY_PX` in `web/src/lib/glLand.ts`). Waits on: the owner's word.

## The sound (SOUND_PLAN)

### The owner's listening pass
Phases 2 to 6 and the rework since (animals, plants, waters, the deep sea) were tuned by measurement; the levels of the
wings, the calls and the kawoosh's gust against the gate's own sounds are first guesses. Its cost is measured (phase 6).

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
