# The rebuild's layout: web/: the scene, the editors, the gate, the character, the DHD and the keyboard, and the 2D game's tools

A part of [LAYOUT.md](../LAYOUT.md), its index. Moved out of CLAUDE.md (the owner's request, 2026-12-10). Play in 3D and the
viewers, once its second half, are part [06](06-web-play-in-3d-and-viewers.md).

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
                      `seen`; what he stands on, `solids`, bumps into, `blocks` (boxes, or outlines of their own: `poly`, a rock's, its top `surface`; `edgeOf`, `topNear`), and what hides him, `cover`; `groundFor` someone of
                      another size; 4 m behind the gate, `farAt`, `isBehind`, up to it by steps not drawn, `stepsBehind`), moves.ts (pure: walk, run, sprint, jump, crouch; the ring,
                      `atRing`: round it, or through it while empty; its numbers `MOVES`, tuned live on the dev page
                      web/character.html, src/tuner/CharacterTuner.tsx, on the hub, its first world the test planet: an obstacle
                      course, src/tuner/character/, anything new he does gets something there, test/characterCourse.test.ts), controls.ts (keys by their place, `standard` gamepads
                      only, never while typing), useKey.ts (the three keys one picks: the interaction key, F, Play in 3D's address book's, H, and its flashlight's, T; features/useKeyName.ts what a key is called on this keyboard), surfaces.ts (what is under a boot or a hand), cues.ts (`sayCue`, `onCue`: every step, landing, grab and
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
                      prop, `PROP`: each symbol's place and turn; a planet's own symbol anywhere among them, shared ring.ts; features/OwnSign.tsx draws it in the page's text), mesh.ts (dish, rim and arms `rimAt`, keys, collar,
                      dome, the legs under it, `LEAN`, `STANDS`), view.ts (`panelOf`: the panel shows its dial alone, keys and dome, filling the drawer, the owner's request, 2026-12-08: mesh.ts
                      `dial`; seen standing at it, from above on a phone; `LOWER`: the drawer low enough to see the gate over it; `sideIn` the planet's panel; the buttons' shapes), symbols.ts
                      (`KeySymbol`: a letter or a path; the font's outlines made solid), look.ts (what is lit, its light),
                      glDhd.ts (a layer of the scene's canvas, drawn only as something of it changes); test/dhd.test.ts;
                      place.ts + features/DhdStands.tsx (the one standing in front of the gate, on every world that dials with one: its
                      place `SPOT`, `dhdClear` what keeps clear of it, lib/mount.ts `Clear`: nothing else of the land changes; what the
                      characters bump into; F uses it), link.ts (its light, the panel's too: opened, the panel
                      slides up from the window's foot, the address book part of its drawer, on its left: view.ts `BOOK`), rise.ts (the slide, both
                      panels')
                      lib/gate3d/ + features/gate/GateModel.tsx (our own gate, the owner's request, 2026-12-07; docs/GATE_PLAN.md; the game's
                      since 2026-12-08: features/gate/Gate.tsx picks it, or the SVG's GateArt, a chunk of its own, without the graphics card; web/gate.html, src/tuner/GateTool.tsx, /tools/gate on the hub, shows the two, the SVG's through SceneStage's `art`):
                      layout.ts (its measures, solved from the owner's pictures of the show and of a replica, never from anyone's 3D model, the owner's rule: SGN's
                      screenshots only show angles; in radii of its outer edge; what repeats on it, counted on them; `INSIDE`: the opening's inner side, a thin patterned
                      band; never a dark ring between the rim and the water, the owner's rule; the ring hardly sunk in the frame, 2.7 cm under its lip, theirs too), signs.ts (the 40 signs, and `originSign`, a gate's own; `ringSigns` a gate's ring of them; the old art's: features/gate/RingSigns.tsx: the DHD's,
                      redrawn as slim bars with small feet, all as broad and as big as one another; `TURN`: how each lies on the ring), carving.ts (the maze's flat plates beside
                      each chevron, traced on the replica's photographs; the long straight cuts: the owner's rules, no line of it ends in the middle of the stone, never many at the same place:
                      test/openEnds.ts), mesh.ts (a ninth of the frame, drawn nine times; the ring), texture.ts (its stone: the owner's numbers, the warm grey of their photograph; no coloured patches), look.ts (its light, which alone sets how dark its shadows are),
                      glGate3d.ts (`u_own`: its own light on its stone), shade.ts + glCast.ts, features/gate/GateShadow.tsx (its shadow and its platform's on the ground; others' no darker in it); it stands `RAISED` higher than the SVG's (GateBox `raised`);
                      PlanetScene's `onGateSky` tells it where the sun is, or a close pair's two; test/gate3d.test.ts; it moves by the same motions as the game's gate:
                      features/gate/useGateMoves.ts, which both read; its iris is `BLADES`; the tool dials both by the game's own rules (src/tuner/dialler.ts)
                      lib/keyboard/ + features/KeyboardFace.tsx (the SGC's keyboard, the owner's request, 2026-12-07; docs/DHD_PLAN.md): layout.ts
                      (`boardOf`: the symbols from Q in the ring's order, as on the owner's; Enter is the red button, the last
                      row's last key the iris's; whole, its main block, or `pad`: rows of eight on a phone), mesh.ts, prints.ts (what is printed
                      on the keys), view.ts (`boardPanel`: which one a window has, the address book, how big the SGC's display is over it),
                      glKeyboard.ts (its desk, its light, what lights: a key's edge and symbol, the lamps), clicks.ts (its keys heard, down and up, made by
                      code; audio.ts `keyStroke`: with the gate's own sounds, through the place); test/keyboard.test.ts
                      app.css: the live SCSS flattened (same class names and values, original radii); the game's one look
                      for sliders (`.ui-range` and the editor's `.vw-slider`: grey track filled orange to the thumb,
                      features/rangeFill.ts) and for every checkbox (grey box, orange with a white check), the owner's request, 2026-12-05
```
