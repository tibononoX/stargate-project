# The rebuild's layout: web/: the maps, the land, the weather, the sky and the graphics card

A part of [LAYOUT.md](../LAYOUT.md), its index. Moved out of CLAUDE.md (the owner's request, 2026-12-10).

```
web/ (continued)
                      features/StarMap.tsx (the star system map, the owner's request, 2026-12-06: every star, planet and moon where it
                      is at the server's time, on the gate's sky's own clocks (shared bodies.ts), each clickable, its card in plain
                      words (lib/starMapCards.ts); a clock, readable or true scale, the whole window; in the game's star system
                      panel (features/StarSystemPanel.tsx: the left column's third button, layout key `starSystemOpen`), over the
                      viewer's stage, in the editor's and sign-up's preview; features/StarMapStill.tsx at a glance in the world panel, a flat diagram),
                      lib/mapRenderers.ts (the maps' renderers, kept for the visit; one made ready in the background, `prepareMap`),
                      features/SceneStage.tsx (the scene and its gate in the viewer, the editor and sign-up, kept loaded, hidden and
                      asleep behind the map: `away`, glCompositor.ts `sleep`),
                      lib/starMap.ts (layout, camera, names), starMapLooks.ts (each body's look), starMapScene.ts, glMap.ts (drawn
                      on the beat, only when something moved), earthMap.ts (Earth's coasts); nothing of it kept in the browser; planetDetails.ts + features/PlanetDetails.tsx (the planet info
                      panel: About first (a canon world's description, then planetStory.ts: the planet in plain words,
                      its land, air, sun and sky, days and seasons, size, aurorae, life, what is unusual), then the
                      overview, the world, the air, the star system, the gate; `worldOf`: Earth's from solar.ts; on the open DHD's right, `PlanetSide`, the picked address's world a tab beside it; in the menu where there is no room,
                      the store's `planetDocked`; over it the weather now and to come, the owner's request, 2026-12-08: forecast.ts (pure: spells from the
                      server's time, so it comes true; short ones told together, never a storm), features/Forecast.tsx, WeatherIcon.tsx); sections.ts + features/Section.tsx (the settings' sections, nested, open or closed as last left in
                      this browser: key `sectionsOpen`, on /legal); features/SessionLogPanel.tsx (Settings > Display: on/off, mark, save/delete each kept session),
                      features/PerfOverlay.tsx (the log's figures and a minute's graph in the counter's corner);
                      scripts/bench/sessionlog.mjs reads a saved log; svgImage.ts (shapes drawn once as a data:
                      image: the star field's layers, turned whole; Firefox redrew an inline SVG at every step);
                      realms.ts (under the sea and underground: the water column's or the cave's look from the sky's,
                      no weather there, `caveCloseness`, `shaftBeam` and `beamOutline`; test/realms.test.ts),
                      glBeam.ts + features/GlBeam.tsx (a cave's shaft of daylight: one shader, the opening's ellipse
                      swept to the sunlit patch on the floor, streaks, dust; its SVG fallback PlanetScene's CaveBeam),
                      puddles.ts (the near ground's relief,
                      filled from its lowest hollows: puddle shapes, floods, rain rings), groundCover.ts + glCover.ts (what lies on
                      that relief, on the graphics card: ragged patches of soil, water that mirrors what is behind it
                      (glCompositor.ts's mirror), ruffled by the wind (its ripples the sea's strokes, each in the colour it sends back), blown away by a hurricane (`holdNext`), frozen from its shores
                      in, snow, hailstones), sea.ts + glSea.ts (a beach's sea, the owner's request, 2026-12-06; REBUILD_PLAN "The sea":
                      its waves are the soundscape's, ambience/ground.ts `surfWave`, each breaking as it is heard to; their height by
                      the swell, the wind, the gravity; in metres from a low eye, `EYE`; its edge `coast`, terrain.ts `groundEdge` of a
                      beach, laid out for at most `seaHeight`: on a tall window the horizon stays with the gate; nothing stands within
                      `SEA_REACH` of it; the sky as drawn mirrored in it, and the land on its horizon, `islesOf`; lit from overhead,
                      `underLight`; one shader into a picture kept `SEA_EVERY` 40 ms; no backticks in a shader's comments: they end
                      its string), snowCaps.ts (snow piled on what stands there, Shape `cap`; never on the gate), drops.ts
                      (rain, snow, sleet and hail drop by drop, as many, as big and as fast as fall; splashes, spray, `rainVeil`) + glDrops.ts (each
                      a small quad of its own, never worked out at each pixel: that was most of a storm's cost),
                      debris.ts + glDebris.ts (what a violent world's squalls throw past),
                      gusts.ts (each gust crossing them as a front, from the side the wind blows from, as it is heard to),
                      among.ts (what hangs among the ranges, each at its distance, drawn between the land's layers: cloud along the
                      slopes, caps, an overcast on the summits, valley fog, far showers, the clouds' shadows; by the air's damp,
                      `humidityAt`, `liftingLevel`), glide.ts (numbers that follow others gently: the clouds' between two weathers),
                      gateLight.ts (the gate's stone darkened by the hour, `stoneLit` by its own lights at night; without the graphics card, the light cast on the ground),
                      cloudLamps.ts (the moons, a lit gas giant, a far companion star behind the clouds, the owner's request, 2026-12-08: their light through a cloud's thin parts, a rim on a
                      heaped one, a glow in a veil; at night only; drawn by glDecks.ts: in the decks, and over the finished picture),
                      gateLighting.ts (how strongly each of the gate's lights shows on the world and on the gate itself: the owner's numbers, tuned live with the viewer's "Gate light" sliders, src/viewer/GateLightControls.tsx),
                      gateSpill.ts + glSpill.ts (the gate's light on all that is round it, in metres: `discOn`, vortex.ts `plumeLamp`, the waves' picture `Waves`; added to what is
                      already drawn, its own colour found from the light it is in, nothing drawn twice: LandRenderer `spill`, SceneItem `spill`, the `spill` pass; things by where their foot is, FS_LAND u_pass 3),
                      glRoom.ts + features/GateRoom.tsx (the same on Earth's plain wall, which dims a little), glRamp.ts `drawShine` (on the ramp),
                      horizonGlow.ts (the event horizon's light measured from its surface: colour and flicker; none past a shut
                      iris, `irisOver`), gateShine.ts (the gate's lights as lamps in metres, on the characters and Earth's ramp),
                      sunShimmer.ts (the low sun flattened by refraction, its edges rippling and pinched by the air
                      just above the horizon, a small sun shaken whole and fast, a big one at its sides and slowly;
                      PlanetScene's SunDisc moves it on the beat; its figures SHIMMER_DEFAULTS, tuned live on the dev
                      page web/sun.html, src/tuner/SunTuner.tsx, on the hub),
                      weather.ts (fog, rain, snow, dust, ash layers and their tiles; a lightning flash as the thunder
                      has it, `flashLook`: dimmer far off, a bolt only for a ground strike, as tall as its distance
                      makes it)
                      plumes.ts (smoke and steam, the owner's request, 2026-12-05: terrain.ts `PlumeSource`s (a live
                      volcano's crater, hot springs and geysers on the ranges, scene.ts's on the near ground, mount.ts's
                      vents round the gate) made into plumes by the weather: as high as their strength (a spring some
                      metres, a volcano's degassing a kilometre or two, an eruption many), bent downwind by the wind
                      against their rise, widening, an umbrella on a strong calm one; steam shows in the cold, ash
                      darker the harder it blows; veiled as their range is (`rangeVeil`); the crater's light on the
                      smoke alone (no glow of its own in the air, the owner's: a shape of light there looked a blob);
                      drawn by glGround.ts's `plume` pass, after their range's shapes, their billows rising on the
                      beat; WebGL only), springs.ts (hot pools, scene.ts's on the near ground and mount.ts's round the gate (MountGeometry
                      `springs`, laid among its shapes before what stands there), as glGround.ts's `spring` pass: an irregular rim,
                      deep blue water with the sky in it, fingers of thermophile mats where life can live (planet
                      habitability), sulphur and iron where none can, a crust of sinter; still)
                      glPath.ts (paths flattened), triangulate.ts (ear clipping), glLand.ts, glParticles.ts +
                      features/GlLand.tsx (+ features/GlScene.tsx, lib/glGround.ts: GL plan phase 2, the ground and the
                      weather as passes between the land's layers in one canvas, LandRenderer.setItems: the near ground,
                      snow, the wet sheen, puddles and rain rings, the sea, fog, rain/snow/dust/ash tiles, lightning, the
                      gate's light on the land as screen, a light's ground and platform as one group, its glows in thick
                      air; the overcast's veil in glDecks.ts): the land on the graphics card (WebGL2: PlanetScene's `gl`, on in the game
                      by the player's setting, SVG in the previews; the bench's ?gl, land.html's &gl or &compare): the
                      same shapes as triangles in a buffer that never changes, a paint table and a palette (a change
                      of light is one upload), two draws a frame (opaque front first, the rest back first), masks and
                      halos made once; particles in the vertex shader; the plants in the wind (lib/sway.ts, every kind by its own
                      build, `BUILDS`: a plant's foot and top marked in its path, `rooted`; `Swaying` moves them, sudden fronts
                      crossing the view, `sweepsAt`; the vertex shader bends them, as often as they visibly move, `SWAY_PX`), the rain
                      and the snow slanted by the gusts and the way the wind blows; GlScene's `wind` (PlanetScene from
                      shared `windAt`), its gusts worked out at each beat;
                      skyDecks.ts (every cloud of the sky, from the weather's layers: three decks, low, mid, high
                      (heights by the air's scale height), their cover, cells, winds, the halo; the clouds that rise
                      from the low deck's height, `Convection`: cumulus, congestus, cumulonimbus by the weather
                      (`risingShares`) and each biome's leaning (`CONVECTIVE`); `Lenses` over the mountains; a smog's
                      amber bands; the owner's request, 2026-12-05: they replaced the first weather's puff sprites,
                      clouds.ts and glClouds.ts, gone; `Air`, `airOf`, `airThrough`: the air between the eye and a
                      cloud, from the sky's own optics (gas and haze by the scale height, dust low) and the weather's
                      fog, rain, snow, dust and ash near the ground, along each cloud's slant path, `FAR_AIR` of it:
                      the far clouds fade into the far air, the owner's request) + glDecks.ts, features/GlDecks.tsx
                      (one shader over the sky:
                      each pixel's line of sight meets each deck, a noise field cut at its cover, in perspective, a
                      few flat tones, the sunset's undersides; in two passes, the clouds that rise between them: behind,
                      the mid and high decks, the lenses (smooth discs within their cells, lib/cloudCells.ts: two that
                      overlapped cut each other off; their surface found between the march's steps, every line of sight going in
                      through the underside, the rim alone fading; a crystal world's iridescent by the angle from the
                      sun on their thin edges, `IRIS`, `iridescence`), the halo; in front, the low
                      deck at their bases and the overcast's veil; a storm's anvil moving off hangs in `pouches` (mammatus); at half
                      resolution, a picture each time they have moved a pixel (`deckSpeed`, `pictureMs`), each fading into the next
                      on the beat, their numbers gliding after the weather's, at once only when something is `picked` by hand; as the time is
                      moved by hand (the viewer's) they go along, on or back, no faster than the eye follows: rush.ts; each
                      pixel of a cloud, deck or heap, lit by the sun only above the planet's shadow where it is (a
                      cloud's top keeps the sun after its base, one towards the sunset after one away from it: `sunOn`,
                      the planet's radius in DeckFrame), and faded into the sky's horizon colour by `through`) +
                      heaps.ts (the clouds that rise as sprites, the owner's choice: endless hashed fields of cells
                      on the low deck's plane, of fixed sizes (`HEAP_CELLS`: a cloud's place never depends on the weather, or it
                      races across the sky), the weather's share of them formed, each growing from a wisp where it is, placed by the
                      sky's projection, as wide as its distance makes it, upright, seen from below overhead, far to near; its
                      proportions by how far the weather builds up (`toweringOf`, `builtOf`: a fair day's lie flat, on every world);
                      made of parts (three levels of detail by its size on the screen, a speck one shape): a fair day's of a few
                      domes on one base (`heapLobes`), a tower of heaps (`towerLobes`), one of seven builds (`TOWERS`), its own
                      width and height (`buildOf`), in groups (`gathered`), younger towers beside it, rain under some; hidden as
                      the low deck closes; glDecks.ts's second program draws each shape from its seed: puffs
                      round its outline melted into a core and each other in a noise-warped frame (no repeated balls, the owner's),
                      ragged edges; lit as one mass, a tower's parts as one tower, a silver lining against the sun, the base uneven,
                      soft and grey); aurora.ts (its colours by the air, its storms by the star's space weather, where it hangs: as far off as the
                      gate is from the planet's own auroral oval, a degree of latitude by the planet's size; none
                      without a field; a giant's moon anywhere; its light on the land, auroraGlow, as moonlight is) +
                      glAurora.ts (light in a volume: each line of sight stepped through the aurora's layer over a curved
                      planet, up to three ribbons winding round the magnetic pole in S-curves, 100 to 530 km up: far
                      off a low band, overhead across the zenith; green lower edge, violet-magenta tops; its loops of
                      variable length (a fixed one was unrolled into a compile of seconds that froze the page) and its
                      shader compiled aside (lib/glProgram.ts), kept on the page through the day; 20 redraws a second, steps
                      far from its ribbons skipped: test/glAurora.test.ts),
                      glGiant.ts (the gas giant's light: one shader draw per sky tick, its
                      soft terminator blurred in a small texture; its dark side on the sky's canvas), glSky.ts +
                      features/GlSky.tsx (the sky and its bodies, docs/GL_PLAN.md phase 1: one canvas behind the
                      giant's light: the sky's gradient, the painted sky's CSS read once, the aureoles, the stars as
                      points turning with the day, the other lights and the near planets' discs with their air (a
                      giant's bands, `skyBands`), a close pair's suns hiding each other's disc (`cover`), the
                      sun's glare and its low rippling disc, a black hole sun drawn once into a texture from
                      lib/blackHole.ts's shape, the giant's dark side, the moons; what is farther hidden behind the
                      giant and the moons, the air's turbulence (lib/airShimmer.ts) undone per pixel; drawn as the
                      sky changes and on the beat only while something moves) + features/GlAurora.tsx,
                      GlGiant.tsx; features/useGlCanvas.ts: where each draws (a layer of the scene's one
                      canvas, or a canvas of its own: the tuners, the benches, the previews) on the beat, set up as it
                      is made (`madeWith`: again on a new canvas after a lost context), and the way
                      back to SVG and CSS (no WebGL2, or a renderer's programs that will not compile: `failed`);
                      lib/glProgram.ts (the shader programs compiled without holding the page, the owner's request,
                      2026-12-06: the first load froze 2.7 s in Edge, 4.5 s in Floorp): `requestProgram` compiles
                      without asking how it went (asking waits for the graphics process), one program per sources per
                      context (the scene's canvases share theirs, 54 compiles down to 27, 25 without smoke or
                      springs), handed out once done: where
                      the browser compiles aside (KHR_parallel_shader_compile: Chrome, Edge), at once and asked with
                      COMPLETION_STATUS_KHR; else (Firefox) in waves, those asked for meanwhile (up to `WAVE_CHARS`)
                      after the frame, a fence behind them, all read once it is passed, the scene holding still
                      meanwhile (`compiling`: lib/glCompositor.ts draws nothing, as in Firefox drawing while programs
                      compile waits for them); each renderer draws once its programs are (the land and its ground's
                      passes, the sky, the aurora, the gate, the clouds' decks from their first draw, the heaped
                      clouds, the smoke and the hot springs only when there are some: glGround.ts `lateProgram`);
                      cheap to compile (the owner's request, 2026-12-06; the picture the same): a noise's octaves
                      loop to `N + u_zero` (`ZERO_GLSL`), a bound Windows' compiler can't know, as it copied them
                      out one by one; the lenses worked out before the decks' loop, their pixel's width used at the
                      top too so its derivative is taken there; test/shaderCost.test.ts; 27 programs from 3.3 s to
                      2.2 s in Floorp; the gate's asked for first, as the scene's canvas is made
                      (glGate.ts `prepareGate`), and the page shows the browser's gate until the card's has drawn
                      (GateArt `glShown`, useGlGate `onShown`); one in error said once in the console;
                      test/glProgram.test.ts); lib/glLimits.ts (MAX_SAMPLES asked once a context, before anything
                      compiles); lib/glSurface.ts (a renderer's Surface: its own canvas or a
                      texture of the shared context), lib/glCompositor.ts (the one canvas, GL plan phase 3: every
                      layer's texture laid in its placeholder's page order, `data-gl-z` as a z-index (the scene 0, the
                      gate 2, in front of it 3), its CSS blend and transform; `anchored` layers where their placeholder
                      is (the gate); `setLayerOff`, `setBloomOff` the bench's switches; the bloom, lib/glBloom.ts: from
                      the lights alone (the owner's choice): a layer's own pixels (`emits`: the event horizon, a cave's
                      shaft and its sky) or its lights' texture (Surface.lights: the lit chevrons, the sun's disc, the
                      land's glowing paints, pass 2 of FS_LAND), each hidden by what lies in front, blurred at four
                      sizes, added as light, stronger in thick air; the halos drawn by hand round lights left out in
                      the one canvas, the sky's glare and the glows in the air kept) + features/GlCompositor.tsx (useCompositor:
                      the canvas, made anew when a lost context comes back); PlanetScene's `onCompositor`: the page
                      draws its gate in the scene's canvas (GatePage, the viewer's and the editor's stage, the day/night bench put
                      GateArt under CompositorContext), and what stands in front of the gate joins it; Earth has the
                      canvas for its gate alone; the old SVG and CSS clouds and aurora are gone (the card's only);
                      src/tuner/glCompare.ts compares the land (sweep)
                      and the giant (compareGiant, in land.html's &compare) with the SVG pixel by pixel
                      pages/RecoveryPages.tsx (/forgot asks for the link, /reset sets the new password; the login page
                      links to /forgot when GET /api/auth/recovery says the server can send emails)
                      pages/LegalPage.tsx (/legal: fan-project notice, credits and licences of the gate SVG
                      (CC BY-SA 3.0) and the CAP sounds (CC BY-NC-SA 4.0), privacy, terms; linked at the foot of every
                      AuthFrame page, never from the gate; no game session started there). Its contact email comes
                      from the server's CONTACT_EMAIL setting (GET /api/contact), set in CapRover, never in the repo
```
