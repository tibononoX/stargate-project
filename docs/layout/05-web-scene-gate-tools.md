# The rebuild's layout: web/: the scene, the editors, the gate, the tools, the character, the DHD and the keyboard

A part of [LAYOUT.md](../LAYOUT.md), its index. Moved out of CLAUDE.md (the owner's request, 2026-12-10).

```
web/ (continued)
                      features/PlanetScene.tsx (the landscape: sky, sun/moons/stars, gas giant (GasGiant.tsx), clouds, hills, details, light,
                      weather; lib/limbAir.ts + features/LimbGlow.tsx: the air round a body's limb, scattering, on the
                      giant and the near planets, the giant's from its own air (`giantAir`: as thick as its scale
                      height, its haze's colour, its methane's cyan; on the graphics card its lit edge veiled,
                      `limbVeil`, a floating haze layer, `layerProfile`, its light per pixel, `rimLight`, its
                      brightest part blooming; with the sun behind it, its air in its shadow (`shadowShare`) but for
                      an arc by the sun (a full ring only round a small one), by the sun as drawn near it,
                      `drawnLit`); features/BlackHole.tsx: a black hole sun, light only, edge on or face
                      on, its shape and seeded streaks and arms in lib/blackHole.ts; features/AirShimmer.tsx: the air's
                      turbulence over every body beyond it, its figures in lib/airShimmer.ts; with the graphics card
                      the sky's layers are features/GlSky.tsx's, the SVG and CSS ones until docs/GL_PLAN.md phase 4),
                      features/world (one editor, the owner's request: WorldPanel.tsx the world panel, the
                      pyramid: Star system (seed, map, facts, the stars by hand: layout, kinds, temperatures, a black
                      hole's disc, separation, light; the gas giant) › Planet (body, air, day and year, landscape),
                      `full` the controls, else the facts; the viewer's panel too; what the viewer has the editor has, of the same
                      parts (the owner's request, 2026-12-07): StageView.tsx the stage of the viewer, the editor, sign-up and the
                      biome explorer (a screen scaled to fit, or filling its box; the map, the time bar, and where asked the
                      volume and soundscape, the character), useMoment.ts its time, TimeBar.tsx + play.ts, Stage.tsx,
                      LookControls.tsx what it is looked at under (weather, aurora, puddles, gate; lib/look.ts, never saved),
                      WeatherEditor.tsx, find.ts the panels' search; WorldEditor.tsx the panel + seed by rights, for signup and
                      features/PlanetEditor.tsx, the editor: Save, Undo and the search kept in sight, what isn't saved in blue
                      (lib/look.ts `editedControls`); the settings' "Your planet" tab (the render on top, the game's own sound) and
                      pages/PlanetEditorPage.tsx at /planet; controls.tsx, facts.tsx, world.css), features/SettingsPanel.tsx
                      (the settings window: Display (frame rate limit, the browser running the animations, the graphics card drawing the landscape (on by default), fps counter, performance log and overlay), Sound (the master volume, every sound under it; the chat's bell, the planets' ambient sound and its volume under the master), Your planet (the super admin picks any planet),
                      Accounts (super admin only: features/AccountsPanel.tsx)); lib/rights.ts: what the editor offers, and
                      `seenAs`: an admin seeing the game as a player (the eye at the top of the menu's right column,
                      the store's `asPlayer`, kept nowhere; store.ts `useMe()` the account as the page treats it)
                      src/assets/sounds: the 40 sounds the live app plays, as mp3 (features/useSounds.ts plays them)
                      src/assets/fonts: sg1-glyphs.ttf (the glyphs of addresses, DHD) and Exo 2 (the site's text, the
                      owner's choice: Fontsource's Latin 400 and 600 woff2, SIL OFL 1.1, Exo2-OFL.txt beside them,
                      credited on /legal; served by the site, as the CSP's font-src 'self' requires)
                      src/features/gate/art: the live gate art copied unchanged from origin/dev; GateArt.tsx drives it (only without the graphics card, and in the tool that compares the gates):
                      the browser's SVG, or with a compositor above it the graphics card's gate (GL plan phase 3; the
                      browser's SVG until the card's has drawn once, in the same tree so it is not drawn again):
                      gate/gateRaster.tsx (the art rendered once hidden, measured, written out part by part, each part
                      drawn by the browser into a picture at the screen's resolution in the pose it rests in),
                      gate/useGlGate.ts (the pictures in turn), gate/useGateMoves.ts (what the gate shows, its motions on the beat), lib/glGate.ts (the parts laid
                      in the art's order, the iris, stone and lights groups filtered by lib/gateLight.ts gateTint, a
                      part on its way turned or slid), lib/gateMotion.ts (the art's CSS transitions: cubic-bezier
                      timing, turned back as CSS does), the art's clickable shapes kept unseen; src/tuner/gateCompare.tsx
                      compares it with the browser's drawing (sweepGate, from the console)
                      lib/eventHorizon.ts + features/gate/EventHorizon.tsx + lib/glHorizon.ts: the rippling event horizon
                      (a WebGL2 fragment shader over the art's wormhole disc, between it and the iris: a layer of the
                      scene's canvas or a canvas of its own; no WebGL2: the gradient);
                      lib/vortex.ts (the wormhole opening and closing, pure: `WHEN`, `SHUTS` its moments, the show's, found in
                      the owner's clips by the sounds; `discAt` the disc's foam, `ownOf(at)` each one's own look from the
                      server's moment it began, `placePuffs` the bubbles, `caught`, `clearOf` an iris in its way) + lib/glVortex.ts,
                      features/gate/GateVortex.tsx (the vortex, a layer in front of the gate, among the characters by depth; WebGL
                      only; its programs, and the event horizon's, made ready one by one from 8 s after the scene, at once as the gate stirs (glProgram.ts `Ahead`), and drawn with once unseen, `warmUp`), FOAM_SHADER in lib/eventHorizon.ts (the disc's),
                      features/gate/useWormhole.ts; with reduced motion none of it;
                      its look is HORIZON_DEFAULTS (grouped in HORIZON_SLIDERS), tuned live on the dev page web/horizon.html
                      (src/tuner, on the hub); web/skies.html (src/tuner/skies.ts, on the hub): dozens of real skies at once, the clouds alone
                      (?from, &count, &kinds, &hour, &towering, &crop); web/seas.html (src/tuner/Seas.tsx, on the hub): real beaches
                      at their own hours and weather, one filling the window, or a sheet of them (?sheet, ?seeds, &ats, &hour, &wind, &sun, &film, &gate, &view, &stage); web/land.html (src/tuner/Land.tsx, on the hub):
                      the biome explorer (BiomeExplorer.tsx, /tools/biomes: every biome and look on real worlds, one or all at once),
                      or many planets' land at once (?biomes, &seeds or &variants, &hour, &gate, &crop, &gl, &compare)
                      /galaxyexplorer (src/galaxy, its own lazy chunk, on the hub, admins only, noindex, no game session; docs/GATE_SYSTEM.md, a draft): the galaxy explorer, how an address names a place
                      (system.ts), where the gates could be (net.ts), measured (measure.ts); the canon worlds in their place by
                      their game addresses (atlas.ts), who holds what, era by era (powers.ts; shared loreFactions.ts,
                      docs/LORE_FACTIONS.md); simulated, never the game's hidden gates
                      web/daynight.html (src/bench/DayNight.tsx, on the hub; web/vite.bench.config.ts builds it into
                      dist-bench): the day/night bench, each biome at its fullest or a planet as it is, its whole day in a
                      minute, the game page with ?ui, a weather x time matrix with ?matrix, a planet's whole year with ?year
                      (&seconds=20&step=1.7), worlds by seed with ?seeds, layers off one by one with
                      ?ablate (&only=stars,giant: those parts), with the processor's load too; scripts/bench/daynight.ps1 runs it in a throwaway browser profile (-Uncapped: no vsync, no limit; ?fps=0), reads the graphics card's
                      load from Windows and writes a summary (scripts/bench/summarize.mjs)
                      /viewer (src/viewer, its own lazy chunk, on the hub, admins only, noindex, no game session): the scene
                      viewer, any planet or seed under conditions picked by hand (biome and its look or season, hour,
                      day, weather (its kind, and Weather by hand, features/world/WeatherEditor.tsx + lib/weatherTweaks.ts:
                      every number of the weather and its clouds, the weather's parts and cloud layers, then each
                      deck, the heaped clouds (cloud base, how many, spacing, height, tropopause, anvils), the
                      lenses, set over what the weather makes; in presets and share links; its soundscape hears
                      them too, ambience/engine.ts planetPlace's `tweaks`), the aurora (the planet's own, none, quiet, a storm), puddles (the puddle tool: how full, flood, rain on them), air, star, moons, gas
                      giant (kind, size, place, tilt, colour, storm, rings: the full editor's parts, via planetGiant),
                      gate, screen size, drawn by the graphics card or the browser (default: the player's setting); a time bar over
                      the render's foot: live or not, the day, the hour, the panel's own settings; the game's master volume
                      over its top, centred, as on the gate page: features/VolumeControl.tsx, with a mute, settings `muted`, `heardVolume`;
                      features/world/play.ts + TimeBar.tsx: its time live, held, or played on at 1, 10, 60 or
                      300 times the real pace, lightning and sound keeping the real time, a day never under 4 s; `roll` and `back`, a
                      new seed at once; features/world/find.ts + lib/find.ts its panel's search; features/SearchSelect.tsx for lists over 12
                      choices; `Group` and `Pick` `tip` a "?"; test/tips.test.ts)
                      lib/character/ + features/CharacterLayer.tsx (the experimental character, docs/CHARACTER_PLAN.md, the owner's
                      request, 2026-12-06; Settings > Experimental, off by default; a man or a woman, settings `figure`): ground.ts (the
                      ground in front of the gate in metres, the ring the ruler, seen as lib/mount.ts VIEW sees it: `eyeOf`,
                      `seen`; what he stands on, `solids`, bumps into, `blocks`, and what hides him, `cover`; `groundFor` someone of
                      another size; 4 m behind the gate, `farAt`, `isBehind`, up to it by steps not drawn, `stepsBehind`), moves.ts (pure: walk, run, sprint, jump, crouch; the ring,
                      `atRing`: round it, or through it while empty; its numbers `MOVES`, tuned live on the dev page
                      web/character.html, src/tuner/CharacterTuner.tsx, on the hub, its first world the test planet: an obstacle
                      course, src/tuner/character/, anything new he does gets something there, test/characterCourse.test.ts), controls.ts (keys by their place, `standard` gamepads
                      only, never while typing), surfaces.ts (what is under a boot or a hand), cues.ts (`sayCue`, `onCue`: every step, landing, grab and
                      breath told to whoever plays or draws it), acts.ts (mantle, over a rail, vault, holding on: the rules),
                      models.ts (assets/characters/man.pack, woman.pack: glTF files on a standard humanoid skeleton, packed (pack.ts: differences,
                      then gzip; a plain .glb is read too), made by our own code: scripts/people.ts, src/tuner/people/; never edited by hand; kept light, the owner's request), rig/ (math, skeleton.ts `BONES`, glb.ts, model.ts:
                      any humanoid .glb, its bones by name; pose.ts `Hold`, `Grip`, `FootAt`: how one is held, by joints or by what the
                      hands and feet are on), anim/ (feet.ts the gait, feet that stay put, each step made in the world, `putDown`; holds.ts; gestures.ts; acts.ts the climbs' keys,
                      `inReach`; motion.ts + recorded.ts walking and running as recorded (assets/characters/motion.pack, made by scripts/motion.ts from
                      CMU's free recordings): the moment nearest his legs and his way picked live, `Ease` from one way of moving to another;
                      footing.ts feet that never slide: down, the part of the sole on the ground still, or in the air (the owner's rule: his feet move
                      him, `driven`); reader.ts the models and recordings unpacked and read in a worker;
                      springs.ts the pack and the hair; body.ts `walked`: all of it, each beat,
                      nothing starting or stopping at once: `FOLLOWS`, `chase`), effects.ts + glEffects.ts +
                      features/CharacterTraces.tsx (boot prints, dust, snow, splashes, breath), glPerson.ts (a layer of the scene's canvas
                      each, in flat tones, in order of depth: Surface `order`; behind the gate, under it), light.ts (their
                      light), glShadow.ts (their shadows under the sun, from a depth map each), crossing.ts (into the open
                      event horizon and out of the next gate at the same place, mirrored, `comingOut`, by the server's `gate:enter`
                      rules: one-way, else he is lost, as into an open one's back, `intoItsBack`, or caught in the vortex; everyone hears the same whoosh and sees the ripple: `gate:touch`,
                      CueMessage `at`, `by`), the near weather drawn over them (PlanetScene `peopled`),
                      boots.ts + features/BootsLeft.tsx (all the vortex leaves of one it catches: their boots, cut out of the model,
                      smoking where they stood, 3 minutes, BOOTS_STAY; the server keeps them in memory and tells whoever is there),
                      others.ts + features/OtherCharacters.tsx (the other players' on the planet, for those who have theirs on,
                      names over their heads: each page tells the server `character:move` when what its own does changes, the
                      others go on from there by the same rules; server realtime/server.ts `characters`, kept in memory only)
                      lib/sgcRamp.ts + sgcMesh.ts + glRamp.ts, features/SgcRamp.tsx (the SGC's ramp and the gate's clamps on
                      Earth, for everyone when the graphics card draws: its perspective is the owner's picture's; drawn once a
                      window size); gl3d.ts (what the two share: the eye, four samples a pixel)
                      lib/dhd/ + features/DhdFace.tsx (the show's DHD as the dialling panel, the owner's request, 2026-12-07;
                      docs/DHD_PLAN.md; features/Dhd.tsx shows it where `dialMode` is 'dhd', the SGC's keyboard where it is 'earth', the live app's grid
                      only where the card doesn't draw):
                      layout.ts (its measures, read off the owner's photograph: `HEAD`, `OVAL`; `dhdKeys`: two rings of 19 as on the
                      prop, `PROP`: each symbol's place and turn; a planet's own symbol in the point of origin's place), mesh.ts (dish, rim and arms `rimAt`, keys, collar,
                      dome, the legs under it, `LEAN`, `STANDS`), view.ts (`panelOf`: the panel shows its dial alone, keys and dome, filling the drawer, the owner's request, 2026-12-08: mesh.ts
                      `dial`; seen standing at it, from above on a phone; `LOWER`: the drawer low enough to see the gate over it; `sideIn` the planet's panel; the buttons' shapes), symbols.ts
                      (`KeySymbol`: a letter or a path; the font's outlines made solid), look.ts (what is lit, its light),
                      glDhd.ts (a layer of the scene's canvas, drawn only as something of it changes); test/dhd.test.ts;
                      place.ts + features/DhdStands.tsx (the one standing in front of the gate, on every world that dials with one: its
                      place `SPOT`, `dhdClear` what keeps clear of it, lib/mount.ts `Clear`: nothing else of the land changes; what the
                      characters bump into; E uses it), link.ts (its light, the panel's too: opened, the panel
                      slides up from the window's foot, the address book part of its drawer, on its left: view.ts `BOOK`), rise.ts (the slide, both
                      panels')
                      lib/gate3d/ + features/gate/GateModel.tsx (our own gate, the owner's request, 2026-12-07; docs/GATE_PLAN.md; the game's
                      since 2026-12-08: features/gate/Gate.tsx picks it, or the SVG's GateArt, a chunk of its own, without the graphics card; web/gate.html, src/tuner/GateTool.tsx, /tools/gate on the hub, shows the two, the SVG's through SceneStage's `art`):
                      layout.ts (its measures, solved from the owner's pictures of the show and of a replica, never from anyone's 3D model, the owner's rule: SGN's
                      screenshots only show angles; in radii of its outer edge; what repeats on it, counted on them; `INSIDE`: the opening's inner side, a thin patterned
                      band; never a dark ring between the rim and the water, the owner's rule; the ring hardly sunk in the frame, 2.7 cm under its lip, theirs too), signs.ts (the 40 signs: the DHD's,
                      redrawn as slim bars with small feet, all as broad and as big as one another; `TURN`: how each lies on the ring), carving.ts (the maze's flat plates beside
                      each chevron, traced on the replica's photographs; the long straight cuts: the owner's rules, no line of it ends in the middle of the stone, never many at the same place:
                      test/openEnds.ts), mesh.ts (a ninth of the frame, drawn nine times; the ring), texture.ts (its stone: the owner's numbers, the warm grey of their photograph; no coloured patches), look.ts (its light, which alone sets how dark its shadows are),
                      glGate3d.ts (`u_own`: its own light on its stone), shade.ts + glCast.ts, features/gate/GateShadow.tsx (its shadow and its platform's on the ground; others' no darker in it); it stands `RAISED` higher than the SVG's (GateBox `raised`);
                      PlanetScene's `onGateSky` tells it where the sun is, or a close pair's two; test/gate3d.test.ts; it moves by the same motions as the game's gate:
                      features/gate/useGateMoves.ts, which both read; its iris is `BLADES`; the tool dials both by the game's own rules (src/tuner/dialler.ts)
                      src/tuner/camera/ ("Play in 3D", next to Play on the hub, /tools/camera, web/camera.html, the owner's request, 2026-12-08; admins only; docs/GROUND_PLAN.md): one world walked all round under a
                      free camera (flight.ts, the owner's request, 2026-12-09: free in space, not tied to the planet: it turns about its own axes, rolls, looks any way, goes straight; staying over the ground, slowing near it and keeping level with the land are boxes to untick; the controller's cross up and down its view's width, 2° to 140°, across its roll; the triggers its speed); world.ts its sky and colours, glTrial.ts its renderer, docs/PLANET_TERRAIN_PLAN.md its land as one surface from orbit to the ground (phases 0 and 1 done: quadtree.ts the cube-sphere quadtree in the map's frame, nodesView.ts its outlines, ?nodes; phases 2, 3 and 4 done: terrain.ts where a patch lies and its heights, terrainGlsl.ts its maker and vertex shader, A CHANGE TO ONE IS A CHANGE TO THE OTHER, glTerrain.ts the atlas and the drawing, `compareTerrain()`, `terrainHoles()`, `gateOnLand()` from the console, ?terrain=old the ring mesh, ?holes in magenta, ?tint its levels; the depth in thirds; nothing of the land switched by the eye's height, the sky drawing none of it, the map's finer levels round the eye itself; globeGlsl.ts LAND_GLSL the land's rules both share; the rest to come), detail.ts how far its land is drawn in detail (its panel's Graphics: near land, grass, the map's finer levels; the panel in closed categories, Character, Camera, Controls, Graphics, World, the owner's request, 2026-12-10; its frame rate the 2D scene's, features/FpsCounter.tsx, with its debug info, on unless ?nodebug), the whole planet at its real size, flown over and out into space (2026-12-09: globe.ts its sphere and the flight; globeMap.ts its land from its geology (docs/TERRAIN_RULES.md: frozen plates, continents, ranges, its sea, its climates, the gate placed on it (place.ts, phase 6: drawn on stream 2030 among the places it can stand, its biome and latitude its place's, planet.ts `ENV`; its own ground flat within 1°, judged on its finest level as one stands on it (place.ts `finestOf`), its own hills where their pattern is gentle (land.ts `OWN_AT`) and its rolling land read where it is level under it (place.ts `midShift`), land.ts `APRON`, `FLAT`, and nothing in front where the kawoosh comes out, `KAWOOSH`: the owner's request, 2026-12-09; trees and grass by its climate, `u_here`; its woods one pattern from space to the gate, groves blurring into how much they cover (turf.ts `woodsAt`, land.ts `wood`: the same)); its ranges' look, docs/TERRAIN_PLAN.md phase 2: `wedge` steep towards their trench or the plate that dives, `iceCap` and `worn` its glaciers' buzzsaw by its history, `rainUp` more rain up a range; its water, phase 3: water.ts `waterOf`, runoff, rivers, lakes fresh and salt, salt flats, hollows filled into plains by their rivers' rock, the land draining to no sea, kept in the map as `GlobeMap.water`, `WATER` a cell; the viewer's "Its rivers and lakes"; its valleys, phase 4: valleys.ts, beds by the stream-power law from the mouths up, mouths drowned after an ice age, valleys and two levels of tributaries cut in the finer levels, ridges between, every level's mean the same; the viewer's "Its valleys"; its water drawn, phase 5: `GlobeMap.wet` and `tileOf`'s `water`, `WET` a cell, a cube and an atlas of their own on units 12 and 13, read with the land in globeGlsl.ts mapAt, lakes, rivers and salt in groundAt; their shapes, phase 7: shapes.ts, each river's pattern (meandering by valleys.ts `phase`, braided over bare gravel, `WET`'s fourth channel), deltas, estuaries, fans, lake districts, drawn in tileOf; the viewer's "Its rivers' shapes"; its climate, phase 7b: climate.ts, TERRAIN_RULES 4.7 and 4.8, its seasons, winds, currents, rain carried from its windward sea, evaporation and Köppen's classes at four moments of its year, the map's warmth and rain from it, `GlobeMap.climate` a cube on unit 14, the quick biomes by Köppen's thresholds (biomes.ts biomeAt, globeGlsl.ts groundAt), the viewer's "Its climate"; its volcanoes, phase 7c: volcanoes.ts, TERRAIN_RULES 2.12, its big ones with the first level, `bigVolcanoes`: hot spots carried off in chains along their plate's motion, a continent's calderas, a ridge's great island, a still lid's giants on their bulge, Venus's great shields, Io's paterae; its small ones each tile's, `smallVolcanoes`, lattices each place by hash, as many a km² all over: its arcs' strato-volcanoes a band along them, its rifts', seamounts, Venus's small shields; each shaped by its kind, `riseOf`, its volume kept on any level, and standing over its worn, carved land: added after its glaciers and its valleys); its marks of deep time, phase 8: marks.ts, TERRAIN_RULES 3.9, each where its conditions meet: terraces, raised beaches, old shorelines, loess (in its first level's heights too, its ground pale: the water's salt under 0), inselbergs, canyons (only where their river's fall cuts deep: valleys.ts `canyon`), a dried sea's gorges, megafloods; kept in the plan (`MapPlan.marks`, `benches`, `mantle`), drawn by its finer levels on the processor and the card alike, the viewer's "Its deep time", and its finer levels round where one is (2026-12-09, the owner's request: lod.ts, four more, each cell a quarter of the last's, down to some 0.5 km, tile by tile, the same land with finer noise: `tileOf`, every tile that reaches into its reach (`wanted`), read seamlessly across the cube's faces as the graphics card reads its cube map (`cellAround`, a tile's border cells the next face's), its heights to a tenth of a metre, its low coasts rising and falling a metre or two (`LOW_COAST`), each finer size of its noise turned its own way (`turned`), a river mouth's edges never sharper than the cells reading them (shapes.ts `soft`); made with its first level in a worker, mapWorker.ts and mapClient.ts, the trial waiting for it; its tiles made on the graphics card where it can (the owner's request, 2026-12-09; docs/GPU_TERRAIN_PLAN.md: tileSetup the short lists the processor makes once a tile, tileLists.ts those packed, tileGlsl.ts tileOf's loop as a shader, rule for rule: A CHANGE TO ONE IS A CHANGE TO THE OTHER, glTiles.ts `TileMaker` its maker, the same arrays read back; tileCompare.ts `compareTiles`, from the console, how far apart the two are: after any change to a per-cell rule), the processor's where it cannot and while its program compiles; for Firefox, which compiles on the thread that draws its canvases and keeps nothing between loads (the owner's Floorp, 2026-12-09): one canvas and one program a worker for every planet (glTiles.ts `Card`), the map's worker kept from one world to the next (mapClient.ts `spare`), its program never waited for and asked for as the page opens (`prepareMap`, `prepareCard`), and its shader kept cheap to compile (each big routine called from one place, loops to `+ u_zero`, one picture a draw, its land then its water, `u_pass`: two at once were compiled again at the first draw; test/tileLists.test.ts counts them); there the map's worker's card is the page's only one (measured in Floorp itself, 2026-12-09, the bench scripts' way: six more programs held a world 15 s): the baked ground asks it for its tiles (mapClient.ts `bake`), its own workers making theirs on the processor meanwhile, the first to come kept, and never asking for a canvas (`cardsAside`); where the browser compiles aside they have a card each; the land made piece by piece only once its levels are there, `landReady`; read by the same rule in the shaders, globeGlsl.ts mapAt, from glSky360.ts's tiles; ?levels=0 the first level alone, to compare; mapDigest.ts a world's map in plain figures and sums, test/terrainStored.test.ts its stored copy of seven small worlds, one of every regime and plates twice (TERRAIN_RULES section 9: a change that moves the land says so, and one meant to stores it anew with `vitest run web/test/terrainStored.test.ts -u`); where the code stands against the rules: TERRAIN_RULES section 14, kept true); air.ts its air from the 2D sky's optics; globeGlsl.ts the same land and air in the shaders, the far land's and the sky's), glsl.ts what its shaders share, forest.ts its forest (the trees of src/tuner/trees/), gateWorld.ts its gate, DHD, event horizon and kawoosh (the game's own programs seen from anywhere:
                      a change to glGate3d.ts's, glDhd.ts's or glVortex.ts's sources shows there too), Kawoosh.tsx the same in the event horizon's tool ("In 3D", ?3d; "Spikes side by side", ?spikes: five in step, the least spiky to the most), stands.ts what its gate may stand on there
                      src/tuner/system/ (the star system viewer, web/system.html, /tools/system on the hub, the owner's requests, 2026-12-09; docs/PLANET_VIEWER_PLAN.md):
                      a seed's star system alone, the game's StarMap filling the page, the gate's world's card opening it in the 3D planet viewer (StarMap `onCard`);
                      Back.tsx the way back (one menu up, then the hub), both tools'; and what the 3D planet viewer shows of a world: made.ts its steps (what each does in
                      words, the numbers behind it, its map's colours, what is under the pointer; the quick biomes named by globeGlsl.ts groundAt's thresholds, `biomeAt`: a
                      change to one is a change to the other), draw.ts (flat, or a globe turned and zoomed; `Painter`: a few rows a beat, so the page never waits), surface.ts (its last step, From space: its ground's own colours as the 3D world paints them from space, globeGlsl.ts globeOver's, highAt's, midAt's and groundAt's rules, no light, no air, no clouds: a change to one is a change to the other; `fieldsAt` what it is, `paint` its colour, `RELIEF`), surfaceTexture.ts (its ground baked once a world: 1,024 texels a face from level 1 everywhere, its edges a texel wide, its smaller copies; `Baked` read between them), globeGl.ts (the baked ground drawn by the graphics card as a cube map, sharp as the globe is turned, the processor's picture over it only where its finer levels add something, `finerThanBaked`), surfaceWorker.ts + surfaceBake.ts (baked in up to six workers, on loading a world and on Apply, the tiles along each face's edges sent on to the next faces' workers; its tiles the map's worker's graphics card's where they come first, the viewer saying how many), Body.tsx (a cut through the planet), planetDetails.ts for its
                      facts; camera/globeMap.ts `globeSteps` (what the map was made of) and camera/place.ts `placeGate` (where the gate stands, the free camera's too;
                      biomes.ts the quick biomes)
                      src/tuner/planet3d/ (the 3D planet viewer, web/planet3d.html, /tools/planet3d on the hub): a world's 3D map step by step as it is made,
                      ?seed=&step=&view=globe and what is set by hand; Tuning.tsx its panel in the 2D viewer's look (features/world/controls.tsx), each number the map is
                      made from its seed's until set (camera/tuning.ts `Tuning`, `tunedWorld`: its body, spin and orbit, warmth and air, water and age; the shared
                      sea share and history take theirs: geology.ts `seaShare` `water`, history.ts `HistoryFacts`), made in the worker the same
                      (camera/worldMap.ts, MapClient's `tuning`); the game and Play in 3D never set any, made into the planet only on Apply (`changesOf`); its globe square, the wheel towards the pointer, a double click to centre, its scale, small from its first level while turned (docs/PLANET_VIEWER_PLAN.md phase 3)
                      src/tuner/models/ (the 3D model viewer, web/models.html, /tools/models on the hub, the owner's request, 2026-12-07): our gate all round, the DHD, the
                      keyboard, the characters, each by its own renderer; orbit.ts (the eye going round a model; ?eye= a view of one's own), gateBack.ts + backCarving.ts (the gate's
                      edge and back, which only it shows: two chevrons one behind the other, the back one dark, pairs of shoulder blocks, a collar of plates between, as wide as between their rails; a slanted panel of bars for the symbols; of the front's stone),
                      the forest's trees (src/tuner/trees/, the owner's request, 2026-12-10: the spruce, oak, beech and birch they chose, in the Witness's
                      painterly way, each in three shapes (the one chosen and two variants, make.ts `VARIANTS`, the owner's request, 2026-12-10): make.ts each from its seed, its wood one smooth surface simplified, its crown clumps of leaf cards; grown in treeWorker.ts;
                      glTrees.ts its shaders, the bark painted in 3D along the wood; each tree at three levels: in full, its middle level (coarser wood,
                      every limb holding leaves kept, three leaf cards in seven, bigger), and an octahedral impostor baked on the graphics card from the full tree (docs/RENDER_TRICKS.md
                      section 9), lit live, the levels fading into each other by a dither (`levelsAt`); the viewer's "Drawn" shows each, the three side by
                      side, or by distance; Play in 3D's forest, camera/forest.ts: they stand for its firs and leafy trees, thinned for their broad crowns
                      (`plantedOf`, no crown over the gate or in front of it: land.ts `inKawoosh`, the kawoosh's room and 2 m more, `KAWOOSH_MARGIN`), in its light and shadow maps, the far woods' trees impostors too),
                      the puddle jumper (src/tuner/ships/, the owner's request, 2026-12-10, redone from scratch on 2026-12-11; docs/JUMPER_PLAN.md: jumper.ts its mesh, one tube, its section two superellipses, cut aslant at both ends, a tray hanging under it, its shape's numbers `SHAPE` and `TRAY` measured on a print model the owner gave as accurate (outside the repo), its ends' slopes on the show's stills and clip and a blueprint; `face` its nose, its shapes the show's (the face set back to the hull's edge, the windshield, its frame, the pockets under and over it, the slot, the brow (the roof's plates run on, `shellDeep` deep), the cheeks with their green panels; `noseEnd` where the hull ends there), `tailEnd` where it ends at the rear (the ramp's plane, past it the roof and the plates beside it as a hood), `daylight` how much of the sky the brow, the cheeks and the hood leave each place under them, `sideEdge` its edge at either end, following the sides' plates and channels, `belly` the tray and its relief, `sides` its sides' and roof's plates (`SIDE_PLATES`, the show's pattern) on a sunk base and the pods' housings past the rear, `flankOf` its side's corners down to its foot, `hullStrips` where a plate so deep is cut at the hull's ends, `rear` its ramp's face and the hood's ends and inside, `cabin` the cockpit the windshield shows (after the set's still through it); relief.ts plates and grooves laid on a surface (its tube unrolled, its face), outlines cut along a line or into squares, test/relief.test.ts; glShip.ts its light; test/jumper.test.ts; the viewer's "Flying" and "Its lamps lit"); the camera match (src/tuner/match/, web/match.html, /tools/match, the owner's request, 2026-12-11: a picture opened from their computer with the jumper over it, its camera moved by hand: camera.ts the rig's own camera, turned, slid, brought nearer and widened, and its WebGL matrix; glMatch.ts the model see-through, its folds and its outline; CameraMatch.tsx the page, the cameras kept in the browser by picture and saved as a file; in development the owner's reference pictures listed by web/references.ts from a folder of theirs named in web/.env.local, git-ignored; test/cameraMatch.test.ts, test/references.test.ts),
                      Textures.tsx (the texture tool, /tools/textures, its changes kept in the browser; "Copy changes" pasted by the owner become texture.ts's), WorldLight.tsx (a real world's light on the gate)
                      lib/keyboard/ + features/KeyboardFace.tsx (the SGC's keyboard, the owner's request, 2026-12-07; docs/DHD_PLAN.md): layout.ts
                      (`boardOf`: the symbols from Q in the ring's order, as on the owner's; Enter is the red button, the last
                      row's last key the iris's; whole, its main block, or `pad`: rows of eight on a phone), mesh.ts, prints.ts (what is printed
                      on the keys), view.ts (`boardPanel`: which one a window has, the address book, how big the SGC's display is over it),
                      glKeyboard.ts (its desk, its light, what lights: a key's edge and symbol, the lamps), clicks.ts (its keys heard, down and up, made by
                      code; audio.ts `keyStroke`: with the gate's own sounds, through the place); test/keyboard.test.ts
                      app.css: the live SCSS flattened (same class names and values, original radii); the game's one look
                      for sliders (`.ui-range` and the editor's `.vw-slider`: grey track filled orange to the thumb,
                      features/rangeFill.ts) and for every checkbox (grey box, orange with a white check), the owner's
                      request, 2026-12-05
```
