# The rebuild's layout: web/: its core (lib) and its sound (lib/ambience)

A part of [LAYOUT.md](../LAYOUT.md), its index. Moved out of CLAUDE.md (the owner's request, 2026-12-10).

```
web/                  @stargate/web: React 19 + Vite 8; dev on :5180, forwards /api and /socket.io to the server on :8000
                      playLog.ts (the dev server's: Play in 3D's log written to logs/play3d/ from its own pages alone, src/tuner/camera/
                      debugLog.ts sending it; test/playLog.test.ts)
                      src/lib: state.ts (pure page logic, tested), store.ts (zustand), socket.ts, api.ts, router.ts, landscape.ts,
                      gradient.ts (signup picker), sounds.ts (what plays when, tested), audio.ts (Web Audio manager:
                      the player's master volume over the gate's bus (its sounds at GATE_LEVEL 0.2, the owner's), the
                      page's own (the chat's bell) and the ambience's; the master the settings' `volume`, a gain as the
                      live app kept it; `GatePath`: the gate's bus through the place (its echo, its air) and the
                      wormhole's hum through the iris; `setGatePlace`, `setGate`), volume.ts (the volume sliders' audio taper, the owner's request: a slider's
                      place a level in dB, -20 dB halfway, TAPER_DB end to end, fading to silence over its last tenth;
                      `gainOf`, `positionOf`: what is kept and played stays the gain), spatial/ (the spatial sound engine, docs/SOUND_PLAN.md part 06: paths.ts the ways a sound takes to the ear, land.ts the land that answers,
                      air.ts the air by height and the steady breeze, near.ts the planet's sound world as the land round the ear has it, around.ts what lives and grows round the ear from where it is (part 08: a ring of sounds round it, the biomes round it, their singers in their patches), scene.ts SpatialScene and its Emitters on Web Audio; the gate's its first, audio.ts hear3d), ambience/ (the planets' soundscapes,
                      docs/SOUND_PLAN.md: world.ts what a planet is to the ear (where the gate stands, what the rain falls
                      on and the wind blows through, its echo, its air: airOf, absorbOf, speedOfSound, its sky's low cloud
                      deck: cloudBase; the land round the gate: landOf, each range lib/terrain.ts draws within 9 km its
                      echo, and how much it closes in, `enclosure`; what covers the gate: shelterOf, SEA_DEPTH; a cave's
                      echo by its look and size, CAVE_SPACES; under the sea the water carries it; auroraOf: its aurora's
                      system where it has one),
                      score.ts what plays when
                      (pure: the beds and their levels, the hits at their moments, thunder after each flash, seeded so
                      every player hears the same; thunder's loudness by distance from the owner's baselines, thunderSpl,
                      squeezed by gameLevel, and by the air, thunderAir; the land's roll by its enclosure, landRoll, and
                      the wind on its echoes, landInWind; the aurora over the gate, auroraAt; a giant's eclipse hushing
                      life as at nightfall, lifeMoment; a thunder through the sea or a cave's rock, thunderThrough:
                      Snell's window, an opening, the rumble through the rock; none in the gate room), thunder.ts (thunder as it is made: each
                      flash's channel from its seed, every piece's N-wave arriving after its own distance through the
                      air it crossed (airAbsorption: ISO 9613-1; airCutoff), each flash its energy, its rip near the ground and
                      now and then a spider flash's far runs, rendered per flash; limitThunder,
                      thunderLoudness, thunderEnvelope; THUNDER_TUNING fitted to the owner's recordings),
                      textures.ts (noise, drops, hailstones by what they land on, an echo's impulse, made by code:
                      nothing recorded), waterDrops.ts (rain on open water and in puddles, the leaves' drips, hail in water (`hailPlunge`), drop by drop:
                      a trapped bubble's pitch, damping and rise by its size; loops played at the context's own rate:
                      resampling a dozen doubled a storm's cost in Firefox), liquids.ts (every other water of those same
                      parts: lapping, marsh gas, springs, undersea bubbles, cave drips, meltwater; a torrent, the far surf; and
                      the events made whole in the worker, Strike `made`: a wave, a geyser, the gate's rush of bubbles under the sea), render.ts (phase 6: every buffer made by a job, pure), renderWorker.ts + renderer.ts
                      (who runs them: a worker, off the page's thread, in place where there is none; never render on the
                      page's thread), convolve.ts (a thunder's roll worked out with it by FFT), kit.ts (the kit of shared buffers, a planet's own kept: Kit.rendered; the graph a
                      voice is built of; `Part`: a part of a voice built only while heard; `held`: silent until its buffers
                      come; `byBlock`; no setValueCurveAtTime: some lengths hang Firefox's sound), voices.ts (the synthesisers on Web Audio nodes), life.ts (phase 2, pure: the
                      planet's life, lifeOf: singers (birds, far animals, alien calls; under the sea a reef's fish and the
                      deep's far moan) and choruses (insects, frogs, alien; a fungal cave's crickets) by seed and biome,
                      only where life is complex; songOf, callOf; activity by the sun's height, the
                      season, the warmth, the weather; chorusPace: Dolbear's law), vocal.ts (every creature's
                      phrase rendered whole in the worker, as animals make sound: a syrinx's tones, vocal folds through a mouth,
                      pulses ringing a body, breath; a species' own syllables and motifs, three takes of each song, alarm calls;
                      birds taking off), creatures.ts (a chorus rendered into two loops, near and far, in bouts, at the warmth's
                      pace but hardly higher: `warmedCall`; the bees' and the bladders' loops; loudestTenths), lifeVoices.ts
                      (the chorus bed, the drones, songHit), plants.ts (what the wind blows through, plant by plant, the
                      owner's request, 2026-12-06: `PLANTS` each kind's nature; two loops of leaves touching, `stir` a
                      light air and `rush` a wind; the sough off needles and twigs, its pitch by Strouhal; the air's own
                      loop `airLoop`; wood: trunks creaking, branches, dead fronds, dry leaves scuttling, `woodEvent`;
                      world.ts `plantsOf` what grows round the gate by biome and season, `Relief` what the land does to
                      the wind; score.ts `plantLevel`: a wood is louder than the wind itself from a fresh breeze up),
                      caves.ts (what makes one cave
                      sound unlike another: `caveWater` dry, damp, wet or with a stream, by seed and its world's water: not
                      every cave drips, the owner's; its events: a lone drop, pebbles, hot rock, frost), undersea.ts (the sea with one's head under it, the
                      owner's request, 2026-12-06: `seaLoop` its murk, `blub` its dull bubbles; world.ts `MURK` what the water
                      lets through, steeply, the mixer's filter twice over; at water's speed, `WATER_SPEED`: score.ts
                      `inWater` a strike on the sea, no telling where a sound comes from), plantVoices.ts (a plant live: the gust upwind first, here, then gone by), tempest.ts +
                      tempestVoices.ts (the violent worlds' storms, the owner's request, 2026-12-07: squalls that strike (shared weather.ts `squallsBetween`), heard coming, then landing; an ordinary thunderstorm is as loud and heavy as the
                      owner's clip, the baseline (score.ts `thunderstorm`), a violent one far scarier, docs/SOUND_PLAN.md; only past an ordinary world's worst, score.ts `furyOf`; a shore's storm waves very loud, `seasOf`; a plain
                      rain and a gale stay as the owner likes them), ground.ts (phase 3,
                      pure: the water and the ground, featuresOf: textures (lapping, marsh gas, springs, lava, shrimp, a
                      salt crust) and events (surf, geysers, far eruptions, the ice, shards, the glass plain, snow off
                      branches) by biome, look and seed, tidalHeat erupting oftener; the strikes, textureLevel,
                      eventsPerMinute; phase 4: under the sea (the water's drone and swell, bubbles, shrimp, kelp), the
                      caves' drips by look (crystals ringing, magma, a shaft's or a moulin's breath, an ice cave's ice and
                      meltwater, falls, steam), tidal tremors, the aurora's crackles and claps), groundTextures.ts (a
                      texture's loops; a drip point's drops evenly spaced), groundVoices.ts (the texture bed with a lava
                      lake's roar, the surf's wash, the sea, steam, falls, a cave's breath, strikeHit), engine.ts (the mixer: a voice only while
                      heard, hits on the audio clock, the beds dipped under each thunder by its loudness (dipCurve; duckUnder:
                      overlapping thunders dip them as the deepest does), the limiter only on the loud tracks (LOUD, LIMITER_GAIN),
                      thunder's, the base's, life's calls and the ground's events on their own tracks, each range's echo of a thunder (LAND_PARTS: its buffer again when due,
                      delayed by the speed of sound, dulled by the air, weakened and fluttering in the wind, setLand each
                      second), all taken down on leaving; the gate's (setGate): its hush, the startle and the kawoosh
                      played, the soundscape dipped under the alarms and the kawoosh (Chain setDuck, dip), a new world
                      faded in after the wormhole's whoosh (at once when a page switches: Place `prompt`, the viewer, the
                      tester); another key takes the last place down whole, its thunders with it; audio.ts `replace`: a
                      hot reload's new manager closes the old, which played on under it; planetPlace), gate.ts (phase 5, pure: the gate in its
                      place: gatePlaceOf (its sounds' echo, air, level), IRIS_MUFFLE, stirring, hushOf (the wildlife
                      silent from the first chevron, back over two minutes once idle), gateEvents, startleHits (wings
                      and alarm calls), kawooshHits (its gust), DUCK, alarmSounds);
                      foley.ts (the characters' sounds, the owner's request, 2026-12-07; pure: what each cue of lib/character/cues.ts
                      sounds like: `underfoot` the ground by wet and cold, `whereOf`, WALK_LEVEL under a light wind, BODY without air;
                      engine.ts `cue`, a track of its own, MAX_FOLEY; audio.ts listens), foleySounds.ts (each a strip of takes made in
                      the worker: GROUNDS; a new SurfaceKind needs its sound there; every ground and what it does, for the procedural
                      generation's rework: docs/GROUNDS.md);
                      madeSound.ts (a sound of tones and noise given finely: its noise every sixth of an octave every 25 ms, its tones
                      followed; `synthMade` makes it, the worker's job 'made' in render.ts), craftMade.ts (the jumper's, data, written by
                      scripts/made/ after the Carter Addon Pack's); craft.ts (its drive, pure: its hum and its drive as loops, `driveMix` by
                      its power, its pods, its throttle, hovering and moving; MUFFLE from inside), craftVoice.ts (it playing, two loops);
                      craftShots.ts (its moments: powered on and off, its pods out and in, its ramp's run and clunk; `craftShots`);
                      engine.ts `craft`, `craftPlay` through one bus muffled from inside, not through the place, the owner's wish;
                      audio.ts setCraft, craftPlay;
                      features/useAmbience.ts; the viewer's Sound group, features/AmbienceMixer.tsx (beds and tracks,
                      levels, mutes); the sound tester web/sound.html (src/tuner/sound/, /tools/sound on the hub; the owner's tool, its choices kept in
                      the browser: SoundTester.tsx the page, scenes.ts its ready-made scenes, setup.ts a planet and its weather by hand or
                      by seed as a Place, MixTab.tsx + mix.ts the mix by hand (a fader a family of sounds, far thunder, how far the rest
                      dips under thunder and the gate, one strike over a steady rain, that mix and the game's in turns), copied
                      out as notes to act on (mixLines), Thunder.tsx a map to strike, Gate.tsx the gate dialled over it, Character.tsx + walks.ts the character on every ground, library.ts
                      every sound one by one, Mixer.tsx; the engine's hooks for it, never set by the game: `Place.beds`, `setByHand`
                      (MixByHand); test/soundTester.test.ts: a new sound needs its name, its family and its place in the library);
                      src/tuner/thunderCompare.ts measures
                      the thunder against a recording, compare, texture (third octaves, clicks, width), fitTexture, a steady
                      sound's (rain, hail) steadyTexture, its bursts bursty, a ground texture's groundTextureCheck, a strike's rip ripOf, and in
                      the game's mix, mixCheck, from the console);
                      tests ambience*.test.ts (ambienceLife.test.ts: phase 2, ambienceGround.test.ts: phase 3,
                      ambienceRealms.test.ts: phase 4, ambienceGate.test.ts: phase 5, ambienceRender.test.ts: phase 6), thunder.test.ts); what the sound costs and
                      whether a change of its code changes it: src/tuner/soundBench.ts (web/soundbench.html, on the hub; run
                      in a throwaway browser by scripts/bench/sound.mjs)),
                      atmosphere.ts (sky colours by scattering; the land's light: the sun's, the night's, and at low sun the whole
                      sky's as drawn, `skyOver`, `litBySky`, and its `wash` over the ground, the stone and the gate; a close pair's suns add up, never one or
                      the other, the owner's rule, 2026-12-07: `risen`, `bothSuns`, test/twoSuns.test.ts), scene.ts (biome geometry from the seed), terrain.ts (the
                      land behind the gate: ranges in depth by landform, zones by height from the climate, faces lit
                      by the sun's place (a close pair's two, each by its share and colour: `pairFaceLight`), textures, a lava world's rivers; its colours `landCover` in shared palette.ts),
                      lava.ts (a lava world's channels and lakes, laid out on the ground in metres and seen in
                      perspective: levees, crusted edges, hot core, Voronoi crust plates, lakes' seams and fountains;
                      onLava: where nothing may stand), flora.ts (mangroves, hoodoos, ice ridges, floaters, banded spires, geysers, flowers), alien.ts (the
                      alien worlds' flora: Prototaxites, real-sized mushrooms, fronds, tubes, lantern stalks, pitchers),
                      fireflies.ts (species by seed, only where life could live), shapes.ts (trees, rocks, shrubs,
                      pebbles, grass, species such as acacia or cypress, stones by bedrock as SVG paths), mount.ts (the
                      platform or buried foot under the gate, cut at GROUND_LINE, placed by features/useGateBox.ts),
                      skyProjection.ts (where the sun, moons and giant are drawn: stereographic, a wide-angle camera
                      facing the equator, so daily paths turn about a point below the horizon and what goes behind
                      the view leaves by the side; the star pole below the horizon in front; litToward: which way a
                      moon's or the giant's lit side faces), bounds.ts (path and layer boxes: every SVG layer is only as
                      big as what it holds), pace.ts (steady animations stepped as often as they visibly move, at most
                      the limit), frameClock.ts (the game clock: the frame rate limit, every animation on its beat, moved to the frame's own time; the screen's rate, `screenRate`),
                      fps.ts (the scene's fps counter, its own toggle), sessionLog.ts (the performance log, off by
                      default: frames, page work, clock work by beat name, scene, layers, the game's state (no name,
                      email or chat), page, browser and device each second; events, snapshots; pure, tested),
                      sessionRecorder.ts (its browser side), sessionStore.ts (IndexedDB `stargate-log`: the last 5
                      sessions, 2 h each, a piece every 10 s; a session is kept from its first piece);
```
