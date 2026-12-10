# The planets' soundscapes (OK'd by the owner, 2026-12-05): What there is now

A part of [SOUND_PLAN.md](../SOUND_PLAN.md), its index.

## What there is now

- `web/src/lib/sounds.ts` (pure, tested in `web/test/sounds.test.ts`): which of the 40 mp3 files plays for each of
  the server's cues, the looped wormhole and SGC alarms from the gate's state, the ring roll.
- `web/src/lib/audio.ts`: one `AudioContext`, made on the player's first click or key (browsers allow sound only
  then), each file fetched and decoded once, everything into one gain: the player's volume.
- `web/src/features/useSounds.ts`: plays them from the store (cues, loops, roll, the chat's bell).
- `web/src/lib/settings.ts`: `volume` (its slider on the gate page, on wide screens only) and `chatAudio` (the bell
  in the chat). No other sound setting.


## What stays

- **The gate's sounds**: the 40 files, their cues and timings, `sounds.ts` as it is, their credit on /legal.
- **The player's volume** (`volume`) as the master of everything, and the chat's bell (`chatAudio`).
- **The unlock**: nothing plays before the first click or key.
- **The rule of the world**: what a planet does is a function of its seed, its environment and the server's time.
  The soundscape follows it: every player on a planet hears the same bird at the same second and the same thunder
  after the same flash, as they see the same lightning (`lightningAt`).
- **Nothing on the server**: the soundscape is computed on each player's page from the shared rules, as the scene is.
- **The scene's files**: no change to `PlanetScene.tsx`, `lib/gl*.ts`, `features/Gl*.tsx` or the scene's CSS (the
  WebGL work is under way there). The soundscape derives its state itself, from the same shared functions.


## The principles

- **Synthesised, never recorded**: noise (white, pink, brown), oscillators, filters, envelopes, a reverb whose
  impulse is generated. Dense textures (raindrops, crackling lava crust, snapping shrimp, blown sand) and short
  calls (a bird's phrase) are rendered by code into a few seconds of buffer once per planet, from its seed, then
  played and varied: made by the code each time, not a recording.
- **Plausible** (the owner's rule for the landscape holds for its sound): a sound plays only where its source could
  exist. Each voice is a small model of a real source: wind is noise shaped by what it blows through, a bubble rings
  at the pitch its size gives it (Minnaert), a cricket chirps faster when it is warm (Dolbear's law), thunder comes
  after its flash by the distance over the air's speed of sound.
- **Varied by seed**: each living planet gets its own species (a few birds, insects, frogs, each with a song made
  from its seed), its own wind's voice in its rocks, its own surf. Two forests don't sound alike; a planet always
  sounds like itself.
- **The air carries it**: sound needs air. Under a thin air it is quieter and dull (on a Mars, about 20 dB down and
  its highs gone, more so in carbon dioxide); without air there is no ambience at all, only what comes through the
  ground (a tremor, an eruption felt more than heard). The speed of sound comes from the air's warmth and its gases
  (`meanMolarMass`): 343 m/s on Earth, about 200 on a Titan, so the thunder comes later there.
- **Life only where it lives** (`starSystem(env, seed).planet.life`): animals and plants make sound only where life is
  `complex`. Microbes are silent. The alien biomes get voices of their own (below), never Earth's birds.


## What drives the layers

All of it already exists in the shared rules, and the soundscape reads it as the scene does:

- **The place**: `planetEnvironment`, the season's look (`isSeasonal`, `seasonNow`, `seasonVariant`, as
  `PlanetScene` does), the biome and its variant (`variantOf`), the realm (`realmOf`: under the sea, underground),
  a cave's closeness (`caveCloseness`), the air (`atmosphere.pressure`, its gases), the gas giant (`planetGiant`).
- **The time of day**: the sun's height from `skyClock` (not the hour): the dawn chorus as the sun nears the
  horizon, the midday lull, the dusk, the night's voices. Polar days and nights, and a tidally locked world's still
  sun, follow by themselves.
- **The season**: `seasonNow` (spring's song at its peak, summer's insects, a quiet autumn, an almost silent winter;
  the savanna's dry and rainy seasons) and the temperature of the moment (`Weather.temperature`): nothing chirps in
  the frost.
- **The weather now**: `weatherAt`: `rain`, `snow`, `sleet`, `hail`, the `liquid` (methane rain falls slow, in big
  soft drops), `wind`, `fog`, `dust`, `ash`; lightning from `nextLightning` and `lightningAt` for the thunder; the
  ground from `groundWetness` (drips after the rain, the hush of lying snow).
- **The sky's events**: the aurora's activity (`auroraActivity`, from `spaceWeather`), a gas giant's eclipse
  (`Weather.eclipse`).
- **The gate**: its state in the store (`phase`, `since`, `direction`, `iris`): dialling, the kawoosh, the open
  wormhole, the iris, travel.


## The engine

Three parts, as the gate's sounds are split today: what plays is pure and tested, the playing is a thin layer.

### 1. The score (pure: `web/src/lib/ambience/`)

- `soundWorld(planet, env, seed)`: what a planet is to the ear, built once per planet and season: its realm, biome
  and variant, its ground's surfaces (leaves, needles, grass, rock, sand, snow, ice, water, mud), its water (surf,
  lake, swamp, springs, lava), its space (open, forest, canyon, a cave by its size and closeness, the sea, the gate
  room), its air (a level and a cutoff from the pressure and gases, the speed of sound), its life (none, or its
  richness from the biome and `habitability`, and its species from the seed).
- `conditionsAt(world, env, seed, now, gate)`: the moment: the sun's height, the weather, the season, the
  temperature, the aurora, the eclipse, the wildlife's hush after the gate's events. The scene viewer passes its
  own forced conditions instead (its weather, hour, aurora).
- `beds(world, conditions)`: the continuous layers and their levels: `{ id, voice, level, params }` (wind: its
  speed, gusts, timbre; rain: its strength, the surface it falls on; the night insects: their species, density...).
- `hitsBetween(world, conditions, from, to)`: the one-off sounds in a window of server time: `{ at, voice, params }`
  (a bird's phrase, a frog's call, a drip, a geyser's eruption, a thunderclap). Each voice's time is cut into slots
  and each slot drawn from its own seeded random, as `lightningAt` does, so every player gets the same hits, and
  windows join with no gap and no double.
- Each voice's figures are pure too: a species' song (`songOf`: its notes, slides and rhythm), a thunder's delay and
  rumble from its distance, a surf's wave period.

### 2. The voices (`web/src/lib/ambience/voices/`)

- Each kind is a small synthesiser on the browser's own nodes (oscillators, buffer sources, biquad filters, gains,
  panners, wave shapers): a bed is `create(...) -> { set(params, at), stop(at) }`, a hit is `play(...)` and cleans
  itself up when it ends.
- **On the audio clock**: parameters move by `AudioParam` automation (ramps and targets), so between two updates the
  sound evolves on its own, with no JavaScript running. No `requestAnimationFrame` (the frame rate rule) and no
  `onBeat`: the soundscape draws nothing; its one timer is a plain interval of about a second.
- **A shared kit** per planet: the noise buffers (a few seconds each, looped from a random point), the rendered
  textures and calls (`OfflineAudioContext`), the place's reverb (a `ConvolverNode` with a generated impulse: about
  a second in the open, long and dense in a great cavern, short and close in a tight chamber).

### 3. The mixer (`web/src/lib/ambience/engine.ts`, held by `audio.ts`)

- **Buses**: the player's volume over two buses: the gate's sounds (as today) and the ambience (its own volume and
  on/off). A limiter on the ambience keeps a storm from clipping; the gate's sounds stay on top of it.
- **Each second**: it takes the beds of the moment and the hits of the next couple of seconds, starts a bed's voice
  when its level becomes audible, ramps the levels, and stops and disconnects a voice that has stayed inaudible for
  a few seconds; it schedules the hits at their exact time on the audio clock (server time mapped onto
  `currentTime`). A timer that comes late skips past the hits it missed rather than playing them all at once.
- **A cap**: at most about ten beds and sixteen overlapping hits; the quietest go first.
- **Leaving a planet** (travel, logout, another page): a short fade, then every voice stopped and disconnected, the
  kit and the reverb dropped; the next planet's built anew.
- **Off**: with the ambience off, nothing is built at all.

### The hook

`web/src/features/useAmbience.ts`, called in `GatePage` beside `useSounds()`: it reads the planet, the gate and the
settings from the store (`getState` in its timer: no re-render of the page), builds the world, and hands the
moments to the mixer. One line in `GatePage`; nothing in `PlanetScene`.

