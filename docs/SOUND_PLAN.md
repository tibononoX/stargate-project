# The planets' soundscapes (OK'd by the owner, 2026-12-05)

The owner's request of 2026-12-05: "an ambient soundscape for each biomes, procedurally generated and modular (so
sounds can depend on events etc)". Today a planet is silent except for the gate: the 40 sounds of the live app (DHD,
chevrons, ring, wormhole, iris, alarms). The goal: every world sounds like the place it is, from its own rules: its
biome and look, its air, its life, its day, its season and its weather of the moment, what its ground and water do,
and what the gate does in it.

One phase at a time, each with its OK (the working rules). No new dependency: the Web Audio API is built into the
browser, and everything is synthesised with it.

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

## The layers

### The open air and its weather

| Layer | Its model | Driven by |
| --- | --- | --- |
| Wind | noise through band filters whose centre and level follow its speed and seeded gusts; its timbre from what it blows through: leaves rustle, needles hiss (the sough of conifers), grass swishes, bare branches creak, rock moans and whistles at its edges in strong wind | `wind`, the ground's surfaces, the season's look |
| Rain | a far hiss and near drops, the drops coloured by what they fall on (leaves patter, rock splats, water plinks, sand is soft, snow almost silent) | `rain`, the surfaces; methane: bigger, slower, lower drops |
| Sleet and hail | ticks; hail's hard clicks and bounces | `sleet`, `hail` |
| Thunder | close: a crack, then the rumble; far: only the rumble, low and long. Its delay is its distance (seeded per flash) over the speed of sound | `nextLightning`, `lightningAt`, the air |
| Blown sand and snow | the hiss of grains hopping over the ground (saltation), only above a wind threshold | `dust`, `snow`, `wind` |
| Ash | a very soft, sparse fall | `ash` |
| Snow's hush | lying and falling snow absorb: the ambience duller and quieter, a shorter space | `snow`, `groundWetness().snow` |

Fog has no sound of its own (its drip from the trees comes with the water, below).

### Life (where it is `complex`)

- **Birds**: two to six species per planet by its seed and biome, each with a song made from its seed (a whistle, a
  trill, a warble, a series of chirps, a coo; its pitch, tempo and length) and a call. They sing most at dawn and
  dusk, in spring most of all, little at midday and in the cold, not in the rain, and not at night, except the
  night's own (an owl's hoot, a nightjar's churr).
- **Insects**: crickets at night, their chirp rate from the temperature; cicadas in the day's heat; grasshoppers in
  grass; bees over the flower meadows. Silent below about 10 °C.
- **Frogs**: near water (swamps, the lantern marsh, the jungle, the tundra's lakes in spring, the savanna's rainy
  season), choruses at night and after rain.
- **Big animals far off**: rare, low calls in the savanna, the jungle and the taiga, dulled by distance.
- **Richness**: the jungle densest, the taiga and the tundra sparse; scaled by the planet's `habitability`.
- **Alien voices** (the five alien biomes): made the ways real life makes sound (stridulation, resonating chambers,
  gas bladders, wind through structures), but with pitches, rhythms and intervals of no Earth animal:
  - **fungal**: chitinous clicking choruses rising at night, soft puffs of spores, the hollow columns hooting like
    bottles in the wind (the lichen barrens: a dry rattle);
  - **frond**: slow sweeping swishes of the fronds, waves of soft ticking passing through the forest;
  - **lantern**: an amphibian chorus of glassy trills at odd intervals, the glowing water's lapping, bubbles, drips
    from the pitchers;
  - **floaters**: low hums of the gas bladders, their sighs as they vent, the tethers' creak (drifting: no creak,
    wind tones);
  - **spires**: the wind through the towers' holes as a chord of its own (seeded), swelling with the gusts; the
    builders' clicks and scrapes.

### Water and ground

| Biome | What its ground and water do |
| --- | --- |
| beach | surf: each wave's rise, crash and backwash, its period from the seed and the wind; the cliffs' boom and echo; seabirds and shorebirds |
| swamp, lantern, heath (bog) | lapping, marsh gas bubbling up, drips; mangroves' clicks and drips |
| tundra (lakes), saltflat (mirror) | small lapping; the mirror almost still |
| forest, jungle, taiga | drips from the leaves after rain and in fog (cloud forest: always); snow sliding off branches in winter |
| geothermal | springs bubbling (bubble pitches by size), steam's hiss; geysers erupting at seeded times: the gurgle before, the jet's roar, the fall of the spray |
| volcanic (lava) | the lava's low roar, gas bursting through it, the crust cracking, a hiss of steam where rain falls on it |
| volcanic (ash) | far eruptions' booms and the ground's rumble at seeded times; ash's fall |
| ice | glacier: cracks and groans of the ice, wind over it; frozen sea: booms and creaks, and on cold still nights its "singing" (the ringing of thin ice) |
| crystal | shards ringing faintly in strong wind (inharmonic, sparse); the glass plain ticking as it cools at dusk and warms at dawn |
| saltflat (crust) | the crust's faint crackle as it heats and cools |
| desert, rocky | wind only: over the sand, the rock, between the pillars (their tones), its echo in the canyons |

### Under the sea

Everything heard through water: the gate's world dull and close. A low drone of the water, the surge of the swell,
bubbles rising (Minnaert's pitches).
- **Coral shallows**: the crackle of snapping shrimp, fish grunting and clicking, rain on the surface above heard as
  a hiss, a storm's thunder as a muffled boom (done 2026-12-05: score.ts thunderThrough, see "Before phase 2").
- **Kelp**: the slow surge, the kelp's creak, fewer clicks.
- **The deep**: a low rumble, almost nothing, now and then a far call, low and long, from something large.
No birds, wind or weather (`realmOf`), except the surface heard in the shallows.

### Underground (caves and ice caves)

- **The space**: the cave's echo is its reverb, by its size; a tight chamber (`caveCloseness`) is close and short,
  with strong early reflections, a great cavern long and dark. Every sound in it goes through it. (Done
  2026-12-05, by its look and its size: world.ts CAVE_SPACES; a storm's thunder goes through it already.)
- **Drips**: a few seeded drip points, each with its own rate and pitch, echoing; more in a wet cave.
- **The cave breathing**: where it opens to the sky (a shaft, a moulin), a low moan of air in its mouth, and the
  weather outside muffled through it: rain, wind, thunder. A closed cave hears nothing of the weather but a
  thunder's rumble through the rock (done 2026-12-05, with the thunder through an opening: thunderThrough).
- **By its look**: crystals (a drip now and then rings a crystal), fungi (faint cave crickets: the only cave with
  complex life), magma (a roar, bubbling, hiss), a shaft (the outside's sounds the most), darkness (near silence).
- **Ice caves**: the ice's creaks and groans, a trickle of meltwater; a moulin's roar of falling water; a
  fumarole's hiss; darkness in the ice (silence, a crack now and then).

### A gas giant's moon

The giant itself makes no sound: nothing carries one across space. What it changes:
- **The eclipse**: when the sun goes behind the giant by day, life does what it does in a total eclipse on Earth:
  the birds go quiet as at dusk and roost, the night's insects start, the air cools and the wind changes; it all
  returns with the light.
- **Tidal heat** (`tidalHeat`): on a close orbit, tremors and more eruptions (the lava, geysers and volcanic booms
  above come oftener).
- **Aurorae more often** (below).

### Aurora storms

Under a strong aurora (activity over about 0.6, shown over the gate, on a world with air): now and then a faint
crackle or a soft clap, the auroral sounds people in the far north have reported and researchers have recorded.
Rare and quiet; never in a quiet night.

### The gate in its place

- **Its own sounds through the place**: the gate's 40 sounds go through the place's space as well as straight out:
  an echo in a cave and in the gate room, a slap off a canyon's walls, muffled under the sea, dulled in a thin air,
  silent without air (decision 2, changed 2026-12-06).
- **Dialling**: the first chevron startles the wildlife: a flurry of wings and alarm calls, then silence; the
  insects pause. They come back over a minute or two after the gate is idle again (from the gate's `phase` and
  `since`, so the same for every player).
- **The kawoosh**: a gust from the gate (the leaves, the sand or the snow stirred; under the sea a deep thump and a
  rush of bubbles).
- **The open wormhole**: its hum (the live loop) keeps the wildlife quiet; with the iris closed the hum comes
  muffled through it.
- **Travel**: the old world's sound cut by the wormhole's whoosh, the new world's faded in.
- **Ducking**: the ambience dips a few dB under the alarms and the kawoosh (decision 5).

## Earth

Earth's gate stands deep inside Cheyenne Mountain, in the SGC's gate room (`planet.alarm`; its landscape is never
drawn): no wind, weather, day or life reaches it. Earth gets the gate room:
- the room tone: the air handling's steady low rush, the hum of the mains (60 Hz, the American grid, and its
  harmonics, faint), a light's buzz;
- the room's acoustics: concrete and steel, an echo of a second or more on the gate's sounds and the alarms;
- the base beyond, rare and far: a heavy door closing, a clank. No voices.

## Settings

- **A Sound tab** in Settings (beside Display): the volume (the same as the gate page's slider, which phones never
  show: there it is the only one), the chat's bell (the same as the chat's), and the ambience: on or off, and its
  volume.
- **Two new keys** in the browser: `ambience` (on or off) and `ambienceVolume` (0 to 1). They go in /legal's privacy
  section and in `web/test/legal.test.ts`'s list in the same change, with one line in /legal's credits: the planets'
  sounds are made by the site's own code in the browser.
- **The performance log** records the ambience: on or off, its volume, the beds playing, the voices, the hits a
  minute.

## The browser

- **The unlock**: the ambience starts after the first click or key, fading in over a few seconds, never with a
  jump. Before that nothing is built. Safari suspending the sound (a call, another app) is handled as now: the next
  click resumes it.
- **A hidden tab**: the soundscape keeps playing (decision 4). Chrome and Firefox don't throttle the timers of a
  page that plays sound.
- **The cost**: the browser's own nodes only (no script processing; an `AudioWorklet` only if a voice can't be done
  otherwise, and then from the site's own file, which the CSP allows); one reverb per place; noise and textures from
  shared buffers, made in a worker; a voice, and each part of it, only while it is heard; hits that disconnect themselves; the score once a second (a few
  microseconds). The target: a few percent of one core at the worst moment (a storm over a jungle at dawn, the gate
  open), measured in Chrome and Firefox.
- **What I can check, and what only the owner can**: I can't hear. I check that the graph runs, the voices count,
  the levels (a meter on the ambience bus in the viewer), each voice rendered offline in the browser and its
  loudness and spectrum against its model (the wind's band rising with its speed, the thunder's delay), and the
  cost. Whether it sounds right is the owner's ear, in the viewer.

## The viewer: listening to any planet

`/viewer` gets a Sound group: the ambience on or off, and a mixer that lists the beds playing with their levels, a
solo and a mute for each, and the last hits. With the viewer's own conditions (any biome and look, hour, weather,
aurora, gate open), every soundscape can be heard on demand: that is where each phase is reviewed. Its weather set
by hand (Weather › Weather by hand, lib/weatherTweaks.ts; the owner's request, 2026-12-05) is heard as the scene
shows it: `planetPlace`'s `tweaks` set the rain, the wind, the lightning and its thunder, and the far storms
(`farStormAt`); the ground stays the weather's own, as the scene's does.

## Tests

The score's rules, like `sounds.test.ts` (`web/test/ambience*.test.ts`):
- no life without `complex` life; no Earth birds on alien worlds; nothing without air, quieter and duller in thin air;
- the beds follow the weather (rain, wind, snow's hush), the life follows the sun's height, the season, the
  temperature, the rain;
- the hits are the same for every call with the same planet and window, windows join with no gap or double, the
  thunder follows each flash by its distance over the speed of sound;
- each biome, realm, look and special world gets its layers; Earth only its gate room;
- the hush after dialling and its return, from the gate's state alone;
- the mixer with a fake audio context: voices built only while heard, the cap, everything stopped and disconnected
  on leaving a planet or turning the ambience off;
- the settings' keys read and written; /legal's list (`legal.test.ts`).

## Phases

1. **The engine and the open air**: the buses (the gate's, the ambience's), the score, the voices and the mixer,
   the hook in `GatePage`; the Sound tab, its two keys, /legal and its test; the unlock's fade-in and the teardown;
   the air's say (level, dullness, none without air, the speed of sound); the weather's layers: wind by what it
   blows through, rain, sleet, hail, methane rain, thunder, blown sand and snow, ash, snow's hush; Earth's gate
   room; the viewer's Sound group. Under the sea and the caves stay silent until phase 4. **Done 2026-12-05.**
   - **The files** (`web/src/lib/ambience/`): `world.ts` (what a planet is to the ear: where the gate stands, what
     the rain falls on and the wind blows through by biome and look, the place's echo, the air: `airOf`,
     `speedOfSound`), `score.ts` (the conditions, the beds, `mixOf`, the hits: thunder from each flash the scene
     shows, the base's far sounds on Earth), `textures.ts` (noise, the drops' textures, the echo's impulse),
     `voices.ts` (wind, rain, hail, blown grains, ash, room tone, hum; thunder, clank, door), `engine.ts` (the mixer,
     `planetPlace`). `lib/audio.ts`: the gate's bus and the ambience's under the player's volume.
     `features/useAmbience.ts` (in `GatePage`, and the viewer's), Settings > Sound, the keys `ambience` and
     `ambienceVolume` (on /legal, with a line in its credits), the viewer's Sound group and mixer
     (`features/AmbienceMixer.tsx`), the performance log's two fields and the sound's report.
   - **Tests**: `web/test/ambience.test.ts` (the score, the world, the raw material) and
     `web/test/ambienceEngine.test.ts` (the mixer on a fake audio context).
   - **Checked in the browser**: in the viewer, a storm over a forest plays the wind, the rain and a thunder some
     seconds after each flash (about -7 dB peak on the ambience's bus); on the game page (a local server, a guest on
     Earth), the first click builds the gate room (the hum at 60, 120 and 180 Hz, the light's buzz, the air
     handling, its echo, the limiter); the settings keep their two keys. Each voice rendered offline in the browser
     and measured: the wind brightens as it rises (943 to 5,801 zero crossings a second), methane rain is darker,
     snow on the ground takes the drops' peaks, a thunder 0.83 km off cracks in its first 50 ms, 2.4 s after its
     flash, from its flash's side. Each voice is balanced to about -14 dB RMS at its full level. The mixer's work:
     about 0.05 ms of the main thread a second.
   - **Not checked**: how it sounds (the owner's ear, in the viewer); turning it off in the browser (the tests cover
     it); Firefox and Safari; the audio thread's load (phase 6). The levels are first guesses: each bed's in
     `score.ts`, each voice's balance in `voices.ts`.
   - **Before phase 2** (the owner's requests, 2026-12-05): **done 2026-12-05.**
     - **The sound tuner**, `web/sound.html` (a dev page like `sun.html`, not built; since 2026-12-06 the sound
       tester, "After phase 6" below): any
       seed, biome and look, air, Earth's gate room; the weather the planet's own, one of the weathers, or every
       figure by hand (the wind, rain, showers, sleet, hail, snow falling and lying, the ground's wetness, puddles,
       fog, dust, ash, lightning, a storm far off, the temperature, methane rain); thunder struck on demand at 0.3 to
       15 km (its flash drawn, the thunder after its delay); the gate's chevron, kawoosh, closing and wormhole hum over
       it; the mixer; the readouts (the wind in m/s with its gusts and side, the rain's swing, the speed of sound).
     - **The wind from the weather engine**: shared `windAt` (weather.ts): the weather's wind as a mean speed in m/s
       (`windSpeed`: about 2 m/s in fair weather, 8 under rain, 22 in a storm), easing and freshening over minutes,
       with seeded gusts (`gustFactor`: rising over 1 to 3 s, dying over a few, a fifth to a third of the mean), and
       its way, the low clouds' own. The sound follows it: its loudness and brightness by the speed, the trees upwind
       hearing each gust 1.5 s before the near ones (a gust heard coming from its side), the leaves fluttering and the
       air's rush wandering on the audio clock, and over about 9 m/s the whistle of edges and twigs at their Strouhal
       pitch (0.2 times the speed over their thickness, seeded per planet), rising with the gusts.
     - **More varied rain**: its strength swings (showers in bursts, a steady rain a little: `rainSwingAt`), it is
       driven in sheets by the gusts, falls in three layers (left, right, middle) joining as it pours, each wandering on
       its own, on three surfaces filtered apart (leaves, hard ground, soft ground), rings on the puddles the weather
       has made (shared groundWetness), and leaves drip big drops under it and after it while they are wet (and in a
       cloud forest's fog).
     - **Thunder matching the lightning**: shared `flashDistance` (weather.ts, returned by `lightningAt`): a flash's
       distance by its seed and the storm's strength (a full storm overhead, so close strikes; a weak one 9 km and
       more off). Each flash's thunder follows at that distance (how it sounds: the next bullets). Far thunder too: storms the gate doesn't see
       (the weather's own lightning a few minutes before or after, towering clouds, a storm's hidden flashes) rumble 9
       to 22 km off, from the upwind side.
     - **Thunder as it is made** (the owner's requests, 2026-12-05: "not nearly cracking enough", then "off, not like
       real thunder, too repetitive", with two recordings to match, a close strike and a farther storm): the first
       crack, clipper and noise rumble gave way to a physical model, `thunder.ts`. Each flash's channel from its seed:
       a tortuous walk from where it struck up to the cloud base (steps of 8 to 28 m, turning a few tens of degrees),
       8 to 13 fainter branches, often the lowest reaching toward the listener (the crackle before the blast), then 3
       or 4 runs kilometres long inside the cloud (a flash within the cloud: those alone). Every piece of it sends an
       N-wave, mostly sideways to its own axis, weakening as 1/r^0.8, longer and duller the farther it has come (the
       air takes the highs), spread in time by its small kinks; one to four return strokes down the channel; each ear
       a fraction of a millisecond apart. What is heard is all of them arriving, each after its own distance: the
       nearest piece first, the crash and the peals where the channel lies across the line of hearing, the cloud's
       runs as the long rumble. Rendered once per flash (24 kHz, tens of ms), the same for every player, no two alike.
       Its figures (`THUNDER_TUNING`) were matched to the close recording's parts and bands with the dev helper
       `src/tuner/thunderCompare.ts` (`compare`; at 0.4 km: the crackle before the blast -21 dB, the next 0.6 s -4,
       the roar -10, against the recording's -19, -8 and -12; its blast's bands within a few dB), the far one's
       dullness by `riseKm` and `lengthen`.
     - **The roar going quiet** (the owner: "it seems to go into lower -xx dB, cutting the proper thunder effect"):
       neither the limiter (1 to 2 dB) nor the dip: each thunder was scaled by its sharpest peak, and a close one is
       nearly all peak, so its roar came out 25 dB under its crack, under the rain. Now each thunder is made dense by
       its own look-ahead limiter (its peaks held 12 dB over its blast, `limitThunder`, as the ear and recordings have
       it) and played by its loudness (its loudest 0.3 s, `thunderLoudness`), not its peak. The beds (rain, wind) dip
       under it by its loudness over time (next bullets).
     - **Loudness by distance and by the air** (the owner's baselines: 120 dB at 10 m, spherical spreading, so about
       100 dB at 100 m, 80 at 1 km, 70 at 3, 60 at 10; "take into account sound propagation in different mediums and
       density"): `thunderSpl` (less the air's absorption, half a dB a km on Earth), squeezed into the game's range by
       `gameLevel` (100 dB SPL at full loudness, each 10 dB of the world 5 in the game). The air's say (`thunderAir`,
       from the planet's pressure, gases and speed of sound): a thin air absorbs more (as pressure^-0.7, three times
       more in a thin CO2 air, Mars's 30 times Earth's) and holds the waves lower (as the speed of sound times the
       root of the pressure): on Mars a dull low thud that dies within a few km; on Venus sharp and carrying; on a
       Titan a little lower and later.
     - **Room for the thunder** (the owner, 2026-12-05: "much closer but still a little too shy, against the wind and
       rain it's getting lost a bit, lower the wind and rain to leave thunder space"): the beds dip under every thunder
       loud enough to matter, by its loudness every 0.1 s (engine.ts `dipCurve`: up to 15 dB under a close blast,
       about 9 under a thunder at 1 km, 6 at 3 km, 2 or 3 under a far rumble, nothing under one 36 dB below a close
       blast), falling at once and coming back over 0.7 s, so the roar's swells don't pump them. Thunders that overlap
       dip them as the deepest of them does, not by their sum (`duckUnder`: six dips, each adding only what the others
       don't already take). The game's scale eased from 60 % to 50 % of the real range: the middle and far thunders
       3 to 5 dB louder. Each track's send into the place's echo is muted with it. Measured in the game's own mix
       (`mixCheck`: the mixer rendered offline, the whole, the beds alone and the thunder alone, a heavy rain on a
       forest, the ambience at its default 70 %): the rain -29.5 dB; a strike at 0.3 km -16 over its first second
       (peaks -2.6), the rain under it -40, then -36; at 1 km -22 over the rain's -35; at 3 km its loudest three
       seconds -26 over the rain's -34.5; at 8 km level with the dipped rain overall but 10 dB over it under 150 Hz; at
       15 km 8 dB under the rain overall, 2.5 over it under 150 Hz (a far rumble under a downpour).
     - **A rounder, fuller sound** (the owner, 2026-12-05: "the resolution of the sound still sounds too fake/
       computery, not round enough", "it lacks bass"). Measured against the close recording third octave by third
       octave, with how impulsive and how wide it is (`thunderCompare.ts` `texture`): the roar had 6 to 12 dB too much
       from 630 Hz to 8 kHz (the far pieces' highs, which real air takes), a hollow at 200 to 315 Hz where the
       recording is fullest, and sides set apart in time (on speakers the two sum, and the lag took the lows of one
       against the other's). Now each piece's waves arrive through the air they crossed (`airAbsorption`: ISO
       9613-1 for Earth's air at 15 °C and 70 % humidity, 1.1 dB a km at 250 Hz, 4 at 1 kHz, 27 at 4 kHz; three
       one-pole lowpasses losing 3 dB where the air does, `airCutoff`: about 2 kHz at 300 m, 300 Hz at 3 km, 125 Hz at
       8 km; a planet's air scales it), the waves are shorter (their hump at 160 to 250 Hz, as the recording's), the
       sides differ by loudness alone (6 dB straight to one side; the lows alike in both ears), the lows are cut
       only under 45 Hz, and a 5 dB low shelf under 90 Hz gives it its weight. The figures were set by a search
       against the recording (`fitTexture`, `textureError`: under 80 Hz up to 6 dB more bass than the recording, as the
       owner asked, and no more clicks than it): the third-octave spectra now within ±5 dB (were ±12), the parts at
       0.4 km -19.7, -6 and -12.6 dB against the recording's -19.1, -8.1 and -12.4. The air's filtering doubles a
       thunder's render (about 42 ms, 55 with its limiter, on the page's thread, once a flash, 2.5 s before it
       plays): a frame or two dropped in a storm every 10 to 30 s; phase 6 can move it to a worker.
     - **Rain with its body, hail as rain but more solid** (the owner, 2026-12-05: "hail sound is hella weird and
       wrong", "hail basically sounds like rain but a bit more solid", and two rain recordings to match). Measured
       on their steady stretches (`thunderCompare.ts` `steadyTexture`: 2 s each near the median loudness, so a
       recording's thunder is left out): a rain's energy is about alike in every third octave from 63 Hz to 8 kHz,
       and wide. Ours had 15 to 20 dB too little under 400 Hz (its hiss cut under 500 Hz) and was narrow (one noise
       for both sides). Now the hiss reaches down to 60 Hz, each side its own, and the layers spread wider: within
       about 4 dB of the recordings in every band, its loudness unchanged within 1 dB. Hail was a sine "ping" a
       stone (900 to 2600 Hz) 18 a second, but a stone of ice rings far above hearing: what is heard is what it
       hits. Now `hailstones` (textures.ts): a dense patter as the rain's (90 to 280 stones a second a layer, three
       layers as it thickens, over the rain's hiss), each stone the click of its contact and a short knock of what it
       hits, damped as stone, earth and wood are (a few cycles, never a ping): rock's tick and "tock" and the grit it
       throws, a small rebound now and then; soil's thud and spray; a leaf's slap over a low knock, a second tap as
       it falls through; water's splash, now and then a bubble's plunk. Sizes 5 to 25 mm, the loudness by their
       energy, eased; each its own place left to right; built at 24 kHz for the ground the planet has (7 to 20 ms a
       surface); snow lying muffles it and takes the rock under it. Against the rain on the same ground: about 0.6
       to 0.8 of its centroid (2 to 6 dB more body from 160 Hz to 1.6 kHz, the same highs) and 1.2 to 1.75 times as
       impulsive (forest 5.6 against 4.7, rock 10.2 against 7.4, soil 7 against 4).
     - **Tracks in the mixer** (the owner: "Is thunder on its own separate track?"): thunder (its long echo with it)
       and the base's far sounds in the gate room on their own buses, each with a live level and a mute in the
       viewer's and the tuner's mixer.
     - **Each flash its own, and most stay in the cloud** (the owner, 2026-12-05: "it lacks variations with more bass
       and rumble", "the 0.3km strike sounds more like a 1km strike", "only 10% to 33% of all lightning discharges
       strike the ground", "a lightning hitting right where you are will sound much more intense than a lightning
       just above you in the sky", "ground strikes happen much more often in warm months and in the
       afternoon/evening"). Each flash draws its energy (score.ts thunderOf: log-normal as peak currents are, mostly
       half to twice the usual; a positive ground strike one in ten, three times as strong, one long stroke): it
       sets its loudness (its sound's energy), its waves' length as its root (Few: a strong one booms deep, a weak
       one crackles) and its weight in the deep lows; the cloud's runs vary too (two to five, 1.5 to 10 km, some
       stronger): at 2 km, eight flashes' centroids now 190 to 315 Hz and their lows 6 to 18 % (were 182 to 203 Hz,
       15 to 18 %). A close strike sounds close: its tearing fades over 0.5 km (was 1.2), and its crack stands up to
       6 dB higher over the rest within 1.2 km (voices.ts: the limiter's crest 12 to 18 dB): in its first 0.15 s
       twice a 1 km strike's highs, and what follows 5 to 8 dB under its crack. The weather engine says whether a
       flash strikes the ground (shared `flashGrounds`: a third of a weak storm's flashes, a tenth of the
       strongest's; the far storms' one in four); a flash within the cloud runs 4 to 8 km up with a weaker current
       (four tenths), its thunder timed and as loud as its nearest part up there, no crack: overhead about 16 dB
       under a strike at 0.3 km, heard 17 s after. And storms flash by the heat (shared `lightningDrive`, on each
       planet's own day: most at 17 h, a third in the small hours; a third near freezing): a cold world's storms
       are snowstorms with hardly a flash; hail, from strong lightning, follows. The tuner strikes the ground or
       flashes in the cloud by hand and logs each flash's kind and energy.
     - **Long rolls, a wider strength, quieter rain and wind, and the rip** (the owner, 2026-12-05: "some strikes
       should last much longer and have a wider intensity", "the rain/wind is too loud, and gets damped too much",
       "it's still lacking the ripping sound it sometimes should have, it still feels too gentle"). The cloud's runs
       keep their course (they wandered round a spot a km across), and now and then a flash spreads far through its
       cloud (a spider flash: a ground strike's one in eight, a cloud flash's one in four, its runs 2.5 to 4.5 times as
       long): at 2 km its thunder lasts 9 s typically to -20 dB, 14 s for one in ten, up to 30; a spider flash's up to
       the render's 50 s cap. A flash's energy goes as its peak current squared (log-normal: a ninth to nine times),
       its loudness kept wider outside the game's squeeze (as its energy to the 0.4): flashes at one distance differ by
       about 12 dB (were 5). A cloud flash has no return strokes. The rain, wind, hail, drips and blown grains about
       4 dB down (a storm's beds -29.5 dB of full scale at the default volume, were -25), the dip under thunder 8 dB
       at most (was 15; about 4 at 1 km, 3 at 3 km, hardly any under a far rumble). Each ground strike draws its rip
       (log-normal, a half to twice the usual): a rippy one's near pieces tear with up to 24 small shock fronts each,
       steep (the air taking from them as from a quarter of the way, a strong shock steepening as the air dulls it),
       their energy smeared less so its cracks stay apart; the main waves of the first few hundred metres keep more of
       their highs (`steep`). Measured over the first 0.8 s (`thunderCompare.ts` `ripOf`): at 0.3 km a rippy strike
       has 32 to 43 sharp pulses a second, spikiness 4.7 to 7.7 and 31 to 57 % highs, a booming one 9 to 17, 3.6 to
       4.5 (the owner's recording, a boom: 6, 3.2); some still tear at 0.6 km, little at 1 km, none at 3.
     - **Stronger, longer thunder; rain and wind under it, dipped only by the loud** (the owner, 2026-12-05: "rain
       and wind should be damped only by heavier, louder strikes, not distant ones", "rain and wind is still too
       loud", "thunder strikes need to be longer and more strong on average, smaller ones should be rarer"). The beds
       dip only under thunder within 12 dB of a full-strength close blast (DIP_FLOOR -12): a few dB at a loud close
       strike's blast, nothing under the distant ones. The rain, wind, hail, drips and blown grains another 4 dB
       down (a storm's beds -33.7 dB of full scale at the default volume). The wind under the rain ("heavy rain can
       be quite loud, masking most of the wind"): its curve halved again (a gale 0.12, about 2 dB under the heaviest
       rain), and masked by the rain (score.ts `windUnderRain`: at 45 % under a downpour): in a storm the wind alone
       -44.9 dB, the rain -36.9; under a steady rain the wind 14 dB under it; a dry cloudy day's breeze -53. A flash's energy: median 1.65, the weak
       tail thinner than the strong (a tenth under 0.7, a tenth over 7); its runs through the cloud three to six,
       3 to 12 km, as strong as the channel's (`cloud` 1), a spider flash a ground strike's one in five, a cloud
       flash's one in three. At 2 km a thunder now lasts 13 s typically to -20 dB (was 9), 20 s for one in ten; from
       8 km 24 s; its loudness's median 2 dB up, its softest tenth 4 dB up. In the mix (a usual flash, a storm): 15
       dB over the beds in its first second at 0.3 km, 9 at 1 and 3 km, level with them at 8 km (in the bass). The
       render: 35 ms typically, up to about 100 on the page's thread (phase 6: a worker).
     - **Flashes from the storm's cloud base** (the owner, 2026-12-05: "flash in clouds overhead should depend on the
       cloudbase, lightning can occur just above you without touching the ground, from a few hundreds of meters if
       you're just under the cell"). Each world has its sky's low deck (world.ts `cloudBase`: 1.2 km on Earth by the
       air's scale height, as lib/skyDecks.ts draws it); a storm's base is lower the wetter it is (score.ts
       `stormBase`: about half of it under a downpour, about twice in a dry storm). A ground strike's channel climbs
       to about that base; a flash within the cloud runs from it up through the cell, a third along the base itself
       (under a downpour's cell on Earth, 0.6 to 0.7 km overhead: heard 2 s after, -2 to -10 dB in the game, some
       crackling), the rest up to 6 km above it. A cloud flash rips too (six tenths of a ground strike's, on the
       whole), and a close one's crack stands higher by its nearest part's distance, whatever its kind. A ground
       strike near the gate stays the most violent (0 to -5 dB at 0.5 km). And a distant thunder (its nearest part
       beyond 2.5 km: engine.ts DIP_NEAR) never dips the rain and the wind, however strong.
     - **No tin can** (the owner, 2026-12-05: "roaring/ripping thunder can have a canned effect, the high pitch
       sounds a bit exaggerated", "distant thunder is great, it's really the close, high spike one, sounds too
       reverby and tin can"). Two causes, measured against the close recording: a close strike went most into the
       place's short echo (12 ms on: a room's; its send rose with closeness), and its rip was too bright (its blast
       7 to 15 dB over the recording from 1 to 8 kHz, a bump at 1 to 1.6 kHz: each kink a tiny N-wave, ringing in
       the band its length sets). Now a thunder in the open air goes only into the land's and the cloud base's echo,
       which starts 150 ms on, swells over 0.35 s and is duller (textures.ts impulseResponse's `predelay` and
       `swell`; THUNDER_TUNING echoDelay, echoSwell, echoBrightness 0.2); each kink is a lone shock front dying over
       0.3 to 1.5 ms (thunder.ts `front`: broad, no band), the air taking from it as from six tenths of the way, and
       the near shock fronts' exception halved (`steep` 0.3). At 0.3 km a rippy strike's blast is now 4 to 7 dB over
       the recording at 1 to 1.6 kHz and 2 to 4 above 2.5 kHz (a little nearer than it), 14 to 18 % highs (the
       recording 15 %), and still rips (22 to 44 sharp pulses a second, `tearing` 1.5).
     - **One strike, several ways** (the owner, 2026-12-05: "can you make the sounds even more precise?", "let me
       try the 4 options on the SAME strike"): the tuner's Thunder section plays one flash (a distance, "another
       strike" for a new one) as it is, with crisper hits (micro 0.3), distinct peals (beam 3, along 0.05), sharper
       placement (shadow 14 dB), more detail up top (48 kHz), or all four, at once and without its delay; a thunder
       may carry the tuner's figures and rate (score.ts Thunder `tuning`, `rate`). The owner: "distinct peals and
       crisper hits are good variation": each flash now draws its own (score.ts thunderOf: `micro` 0.3 to 1, `beam` 1
       to 3 with `along` 0.15 to 0.05, distinct peals the rarer), laid over the model's figures and under the
       tuner's (voices.ts `figuresOf`). "Too much reverb?": the tuner's sliders for the land's echo (its send, 0.5)
       and the cloud's roll (its runs' strength, 1) over every way. Measured on a 1 km strike: the land's echo
       hardly lengthens it (none: 0.6 s shorter to -40 dB); the cloud's roll is most of the tail (at 0.3, half as
       long to -20 dB: 6.8 s against 14.8). Waiting on the owner's choice.
     - **The land's echo dying octave by octave** (the owner, 2026-12-05: "the reverb should be different depending
       on the frequency, right now it sounds like it applies evenly"). It was one noise darkened by a single gentle
       filter: at 2.5 s its 1 kHz still 2 dB over its 125 Hz, its 4 kHz only 4 under. Outdoors an echo 3 s late has
       come a km farther, the air taking 1 dB at 250 Hz, 4 at 1 kHz, 27 at 4 kHz, the ground and leaves more of the
       highs. Now each octave of it (textures.ts `outdoorImpulse`, ECHO_BANDS 63 Hz to 8 kHz, each cut by two
       bandpasses in a row so a long-lived low band's skirt does not leak up) dies at its own pace (`echoDecayAt`: 3 s
       at 63 Hz, 1.9 at 500, 1.3 at 1 kHz, half a second at 4 kHz; THUNDER_TUNING echoDecay 3.2, echoKnee 700): 4 kHz
       against 125 Hz -6 dB at 0.5 s, -17 at 1 s, -30 at 2.5 s; 1 kHz +2, -3, -12. Built once a planet (30 ms).
     - **The land's echo from the land the scene draws, live with the wind** (the owner, 2026-12-05: "can the land
       echo be determined by how enclosed the scene is supposed to look? Land echo should be dynamic, and shouldn't
       wind affect the echo too?"). world.ts `landOf` reads the ranges lib/terrain.ts `buildTerrain` draws behind
       the gate (the same seed and look): each within 9 km answers a thunder as a mirror would, as strong as its
       cover sends sound back (bare rock 0.9, snow 0.7, soil 0.5, grass 0.35, forest 0.25, by the share of its face
       each zone covers), as much of the sky as it fills (full from about 11°), as steep as its faces, and as near as
       the extra way (a thunder 3 km off: its image 3 + 2 × the range's distance away); `enclosure`, 0 to 1, those
       echoes together. Over 8 seeds a rocky world closes in 0.6 to 1, a volcanic, crystal or spired one mostly
       0.6 to 1, a plain 0.2 to 0.4, a swamp 0.1 to 0.25, an open shore sometimes 0. In the mixer (engine.ts) a
       thunder's echo send feeds the long roll, as loud and as long as the land closes in (score.ts `landRoll`: an
       open plain 8 dB under a valley among cliffs, 0.75 to 1.25 times as long), and each range's own echo: three
       parts across its breadth (left, middle, right; 0.97, 1, 1.03 of its delay), twice its distance over the
       speed of sound late (a range 3 km off after 18 s), its highs as the planet's air leaves them over that way
       (`airCutoff`, its `absorb`). Each second the wind of the moment works on them (score.ts `landInWind`): its
       turbulence scatters them on the way out and back, weaker (a gale 8 dB), duller (a gale halves their highs)
       and wandering (slow noise into their loudness, up to ±60 % in a gale; the roll 40 % down in a gale); the
       speed of sound by the warmth sets their delay, set at once on arriving and only slowly after (a gliding
       delay bends the pitch). A wind along the way speeds the sound out as much as it slows it back: their timing
       stays the speed of sound's. None under the sea, in caves, in the gate room or without air. The tuner shows
       the planet's enclosure, its echoes and what the wind does to them now. The beds' own short echo (the place's)
       is unchanged.
     - **Thunder under the sea and in caves, and the caves' echo by their look** (the owner, 2026-12-05: "make it
       take into account if you're in a cave or underwater too! Right now clicking a strike button in ocean makes
       you hear the crack"; "the caves should have echo/reverb, depending on their sub biomes (some are wide
       underground area, some are more enclosed)"). world.ts `shelterOf`: what lies between the gate and the sky,
       the open air, the sea (SEA_DEPTH: a reef 8 m, kelp 20 m, the abyss 1500 m), a cave's rock (an opening over
       the gate in a shaft or a moulin, or none; its closeness), the SGC's mountain. score.ts `thunderThrough` takes
       each thunder through it. Under the sea a sound from the air enters only within Snell's window (about 13° of
       straight down: the air's speed of sound over the water's, WATER_SPEED 1480 m/s), so only a strike within a
       few hundred metres or a flash in the cloud overhead comes in whole; the rest a dull rumble 20 dB down;
       never the crack (180 to 500 Hz), the abyss 23 dB under a reef, and narrowed to nearly one place (under water
       the ears can't place a sound). In a cave through its opening 13 dB down to 1.5 kHz, else only the rumble
       through the rock (160 Hz, 26 dB down, louder for a strike within 1.5 km that shakes the ground); a chamber
       less. The voice (voices.ts) drops the close crack's extra crest there, narrows the spread (`narrow`), takes
       the highs with two lowpasses in a row, and sends it into the place's own echo instead of the land's; the
       mixer plays none in the gate room. A storm above is now heard in the game under the sea and in caves
       (conditions' `lightning` and `farStorm` there), their other sounds still for phase 4. Each cave's echo by
       its look (world.ts CAVE_SPACES: a hall of it rings smooth ice 3.8 s and brightest, crystals 3.5, the ice's
       gloom 3.4, bare rock 3.2, magma 2.6 (its shimmering air scatters the highs), a shaft 2.4 and a moulin 2.2
       (open above: part of it goes out), a fumarole 2.2 (steam), fungi 1.8 and dullest (soft growth)) and its
       size (caveCloseness: a wide hall the whole of it, its first reflections 90 ms on from far walls; a chamber
       three quarters to under a third as it closes in, 30 to 8 ms, more of what is heard its echo); the sea's dull,
       1.1 s, 2.2 over the abyss. The tuner shows the cover, the cave's echo and each strike's way in.
     - Not now (the owner, 2026-12-05): the gate as a lightning rod (a 6.7 m ring of metal drawing the ground strikes
       that would land within about 30 m of it: a rare strike on the gate, which the scene would draw too).
     - The scene matched to it (done 2026-12-06, docs/PLANET_PLAN.md phase 3): each flash as the thunder has it
       (web lib/weather.ts `flashLook`: dimmer far off, a far one's light low over where it is, a bolt only for a
       ground strike, as tall as it looks from its distance, lost in the rain beyond ~16 km); the grass and the ferns
       swaying and the rain and the snow slanting with `windAt`'s gusts, the rain the way the wind blows (graphics
       card only). Not the clouds: the gusts are the eddies of the air near the ground, over seconds; the clouds
       drift with the steadier wind aloft (their decks' own winds), as they did.
2. **Life**: the species by seed, the birds, insects, frogs and far animals, the day's chorus by the sun's height,
   the seasons, the temperature, the rain; the five alien biomes' voices. **Done 2026-12-06** (the owner: "go for
   phase 2").
   - **The files** (`web/src/lib/ambience/`): `life.ts` (pure: who lives there, `lifeOf`: none unless the planet's
     life is complex (shared planetBody), none yet under the sea or in a cave (phase 4); the same species every
     season (the look decides only where they can be: a bog's or a thaw's frogs, a meadow's bees, a fungal forest's
     hollow columns or its lichen's rattle, a floater's tether); richer the more habitable. Singers, heard phrase by
     phrase: birds by biome (two to six species, each a kind of song: whistle, trill, warble, chirps, coo, caw; the
     night's hoot and churr; the shore's cry and pipe), far animals (howl, roar, whoop, bugle, bellow, 0.7 to 3 km
     off), each species' pitch, rate, repertoire and individuals (where, how far) from its seed, `songOf` its phrase
     (each version the same notes, each rendition a shade its own). Choruses, heard together: crickets, katydids,
     cicadas, grasshoppers, frogs (peep, croak, trill, bark), `callOf` their calls. The alien worlds' own: a fungal
     forest's clicking chorus, spore puffs, the wind through its hollow columns (its lichen barrens a rattle); a
     frond forest's sweeping swishes and its waves of ticking; a lantern marsh's glassy two-note trills at intervals
     no Earth frog sings; a floater grove's humming bladders, their venting sighs, the tethers' creak in the wind (a
     drifting grove: wind tones); a spire reef's wind chord through the towers' holes, the builders' clicks and
     scrapes. `activity`: the dawn chorus (peaking as the sun clears the horizon), less at dusk, a midday lull, the
     night's own; by the season (birds most in spring, insects in summer, frogs in spring and the rainy season,
     winter almost silent), the warmth (insects not below about 10 °C, frogs 6, birds little in a hard frost), the
     weather (rain, snow, a strong wind hush birds and insects, not frogs, who call more on wet ground); a locked
     world's still sun no dawn. `chorusPace`: crickets by Dolbear's law (110 chirps a minute at 20 °C, 40 at 10,
     180 at 30), frogs 3 % a degree.) `creatures.ts` (pure: a chorus rendered once per planet into two loops of
     lengths that never line up, each individual its own place, distance and shade of pitch, its calls a whole
     number in the loop so it joins; a tone, a ring or a band of noise per pulse; as loud while it calls as every
     voice, `loudestTenths`). `lifeVoices.ts` (the chorus bed, the drones: bees, bladders, the wind through holes,
     fronds; `songHit`: a phrase's pitch and loudness on the audio clock, near or far). `kit.ts` (the kit and the
     graph, out of voices.ts; `Kit.rendered`: a planet's own buffers kept for the last 24). In the score:
     `Conditions` carries the sun's height, whether it is rising and the season; `lifeBeds`, `lifeHits` (each
     individual at most a phrase in each slot of 5 s, seeded by the planet, the species, the individual and the slot:
     every player hears the same bird at the same second; as loud as it is near, its highs as far through the air as
     it is, more of it in the place's echo the farther). The mixer's third track, life's calls (a mute in the viewer
     and the tuner). The tuner: the time of day (the planet's own clock or an hour by hand), the season, and the
     planet's life with each species' activity now.
   - **Tests**: `web/test/ambienceLife.test.ts` (who lives where, never Earth's kinds on an alien world, the species
     by seed, the songs, when they sing, the hits' windows, the choruses' loops), and the mixer's
     (`ambienceEngine.test.ts`: a phrase on the audio clock, a chorus from its loops at its pace, kept in the kit).
   - **Measured in the browser** (offline renders, 2026-12-06): every kind of phrase at level 1 within 1.5 dB of -16
     dB RMS where it sounds (each kind trimmed: life.ts SONG_TRIM), the drones -14.5 to -15.6 dB, the choruses -12
     to -16 dB over their loudest tenths of a second (an alien fungal forest's clicks and a frond forest's ticks are
     mostly peak: -20 and -22, their levels set 6 dB higher). The eight choruses rendered in about 0.3 s together.
   - **Not checked**: how it sounds (the owner's ear, in the tuner); the levels against the weather's beds are
     first guesses (each species' in life.ts); Firefox and Safari.
3. **Water and ground** (the owner sent two lava recordings on 2026-12-05, freesound community loops, kept outside
   the repo: references to measure the lava's voice against, as the rain's and thunder's were, never played):
   surf, lapping, drips, springs, geysers, lava, volcanic booms and tremors, ice, crystal,
   the salt crust. **Done 2026-12-06** (the owner: "Yes, phase 3").
   - **The files** (`web/src/lib/ambience/`): `ground.ts` (pure: `featuresOf`, what each biome's water and ground
     do, by its look and seed, none yet under the sea or in a cave: a beach's surf (a wave each swell's period, 7 to
     14 s by seed; against cliffs a boom); a swamp's, a lantern marsh's, a bog's lapping and marsh gas, a mangrove's
     snapping shrimp; a thaw's lakes and a salt mirror lapping; a salt crust crackling; a hot spring's bubbling and
     steam, a geyser basin's geysers (one to three, each erupting once in its interval of 4 to 15 min: gurgles, the
     jet's roar held, the spray falling); a lava lake bubbling, bursting and cracking, its far volcanoes booming; an
     ash field's eruptions oftener; a glacier's cracks and groans, a frozen sea's booms, creaks and singing on cold
     still nights; a crystal field's shards ringing in a strong wind, a glass plain ticking at dusk and dawn; a rocky
     world's pillars sounding in the wind; a forest's and a taiga's snow sliding off the branches. A moon its giant's
     tides knead (shared tidalHeat) erupts up to three times as often. `textureOf` (a texture's events), the strikes
     (`waveStrike`, `geyserStrike`, `boomStrike`, `iceStrike`, `chimeStrike`, `tickStrike`, `snowStrike`: tones and
     bursts of noise, each its start, attack, hold and decay, gliding), `textureLevel`, `eventsPerMinute`.)
     `groundTextures.ts` (pure: a texture rendered once per planet into two loops, each event to one side, its far
     side a fraction of a millisecond later). `groundVoices.ts` (the texture bed, with a lava lake's roar and the
     hiss where rain falls on it, a hot spring's steam; the surf's wash; `strikeHit`). The pillars reuse life's wind
     through holes (lifeVoices.ts windHoles). In the score `groundBeds`, `groundHits` (seeded slots: every player
     hears the same wave; since the sea was redone, 2026-12-06, `surfWave` gives them, the same as before, to the
     scene too, which draws each breaking as it is heard to; frozen over, the sea is silent, its far wash too), the mixer's fourth track (the water's and the ground's events), a cloud forest's drip
     always (the plan's), the tuner's readout of the planet's water and ground.
   - **The lava against the owner's recordings** (measured in the browser, `thunderCompare.ts` `bursty` and
     `groundTextureCheck`, the recordings copied next to the page and deleted after): their bursts 1.3 to 1.6 a
     second standing 7.4 to 8.7 dB over the rest, mine 1.2 to 1.4 and 7.3 to 7.8; their crackle 4 to 4.7, mine 4
     to 4.7; their sides alike 0.1 to 0.3, mine 0.2 to 0.3; every third octave from 31.5 Hz to 8 kHz within 5 dB of
     theirs (theirs differ by up to 7 from each other). Still short: its centroid 101 to 126 Hz (theirs 85 to 99) and
     its grain, how much its loudness flickers within a tenth of a second, 5.5 to 5.9 dB (theirs 7.2 to 7.5).
   - **Measured**: every event at level 1 trimmed to about -16 dB RMS over its loudest second (ground.ts
     STRIKE_TRIM; a glass tick, a hundredth of a second, left faint); the textures as loud while they sound as
     every voice (a salt crust's and the shrimps' sparse crackle held by their peaks, their levels set higher).
   - **Tests**: `web/test/ambienceGround.test.ts` (each biome's own, eruptions oftener with tides, the textures'
     loops, when they sound, the events as struck, their windows, the beds), the mixer's (`ambienceEngine.test.ts`:
     an event on the audio clock, a lava lake's loops, roar and hiss).
   - **Not checked**: how it sounds (the owner's ear, in the tuner); the levels against the rest are first guesses
     (each feature's in ground.ts and score.ts); the scene draws its geysers' jets steadily (a pulse), the sound
     erupts them now and then: matching them is the scene's (the WebGL work's) to do.
4. **The special worlds**: under the sea (its three looks), caves and ice caves (the space by closeness, drips, the
   breath, each look), a giant's moon (the eclipse, the tidal tremors), the aurora's crackles. **Done 2026-12-06**
   (the owner: "Merge, then phase 4": origin/rebuild merged into this branch first, 7fbba3f).
   - **Under the sea**: heard through the water (world.ts: as loud, dull above 5 kHz, a fiftieth of air's loss over
     distance; its echo the sea's). ground.ts: the water's drone and swell (`sea`: deeper and darker the deeper the
     gate, its surge with the swell's period, little in the deep), the rain on the surface above a hiss in the
     shallows (half in the kelp, none in the deep), bubbles rising (`seaBubbles`), a reef's snapping shrimp, fewer in
     the kelp, the kelp creaking with the swell. life.ts: a reef's fish grunting (a swim bladder drummed: pulse trains
     ringing low) and knocking, one in the kelp, the deep's something large calling now and then from far off, a long
     low moan; `still` (none of the day, the season or the weather reaches them).
   - **Underground**: each cave its own drip points (`drips`: three to six, each its pitch and pace, as steady as a
     drip is, from one place, mostly the cave's echo, more in a wet spell); a crystal cave's crystals ringing as the
     drips fall (twice a minute); a magma cave's lava (its texture, quieter, half echo) and steam; a fungal cave's
     crickets (the only cave with complex life), slow in its cool, night and day alike; a shaft's breath (the air
     moaning in its mouth at two low notes as the wind blows outside, the rain outside muffled through it); a dark
     cave its drips alone. An ice cave: meltwater trickling (more as it warms outside), the ice's creaks and groans at a
     third of a glacier's (its gloom's at a seventh, no trickle), a moulin's falling water and breath, a fumarole's steam.
   - **A giant's moon**: in its eclipse by day (Weather.eclipse) life does what it does in a total eclipse on Earth
     (score.ts lifeMoment: the sun taken 45° lower in a full one): the birds go quiet and roost, the night's insects
     start, all of it back with the light. Where its giant's tides knead it (shared tidalHeat 0.3 and over), tremors
     (ground.ts tremorStrike: the ground's deep shudder over seconds, loose stones rattling), 2 to 12 an hour by the
     heat, under the sea and underground too.
   - **The aurora**: score.ts `auroraAt`, the aurora over the gate as the scene shows it (its space weather's
     strength, its oval by the planet's field and size, a giant's moon's anywhere; near or overhead, at night, under
     a clear sky; the scene's rule for which worlds have one: air, and a field or a giant; the scene drops 15 % of a
     giant's moons' by a roll of its own the sound doesn't make); its crackles (a run of faint clicks) up to 1.2 a
     minute and soft claps up to 0.4, only over about 0.35 and 0.45 of it: never in a quiet night.
   - **Measured** (offline in the browser): the new events and calls trimmed as the others (ground.ts STRIKE_TRIM:
     the tremor 11 dB down; the aurora's sounds, a fraction of a second each, only 10 dB up: faint; life.ts SONG_TRIM:
     the grunt 5 dB down); the sea's bed -14.6 dB, the deep's -16.7, steam, falls and breath -14.6 to -16.4, the
     drips, bubbles and trickle -16 to -17.
   - **Tests**: `web/test/ambienceRealms.test.ts` (the sea's water, beds, life, kelp; the caves' drips, crystals,
     breath, looks; the eclipse; the tremors; the aurora), and the earlier tests updated (the sea and the caves now
     sound).
   - **Not checked**: how it sounds (the owner's ear, in the tuner); the levels against each other are first guesses.
5. **The gate in its place**: its sounds through the place's space, the hush and its return, the kawoosh's gust,
   the iris's muffle, travel's crossfade, the ducking. **Done 2026-12-06** (the owner: "Effect like reverb,
   muffling ect don't apply to the stargate's audio???", then "Yes, phase 5"). The rules in
   `web/src/lib/ambience/gate.ts` (pure), the sound in `lib/audio.ts` (`GatePath`) and the mixer (engine.ts).
   - **The gate's sounds through the place** (`gatePlaceOf`, played by `GatePath`): every sound on the gate's bus
     (the gate, the DHD, the alarms) straight out through the place's air and a share into the place's own echo
     (its length and colour as the soundscape's, world.ts space): the open plains 13 % into a 0.8 s echo, a forest
     26 % into 1.2 s, a canyon 35 % into 2.2 s, the SGC's room 56 % into 1.6 s, a cave 56 % into 3.2 to 3.8 s by its
     look; under the sea dulled above 700 Hz, at 0.8 of its level, half into the water's echo; a thin air dulls
     and quietens them, none silences them (first never under 0.3 of their level; as every sound since 2026-12-06). A new place's echo goes into the idle one of two and is crossfaded in (one
     never swapped under a sound still ringing). The chat's bell is the page's own: not through the place.
   - **The hush** (`stirring`, `hushOf`, Conditions.hush): from the gate's first chevron (or its ring rolling to
     encode, a link coming in; a DHD's first presses don't), and all the while the wormhole is open, the planet's
     life is silent (its choruses and calls scaled by 1 - hush); once the gate is idle again nothing for 20 s, then
     life back over the next 100 s (from the gate's `phase` and `since`: the same for every player).
   - **The startle** (`startleHits`): at the first stir, where there are birds (a planet's dawn singers), three to six
     flurries of wings taking off on all sides (`wings`: quick soft bursts of air, slowing and fading as each climbs
     away) and two to four sharp alarm calls (chirps higher than the bird's song), within a second and a half, seeded
     by the moment; none under the sea, in a cave or from an alien world's life (it only falls silent). A player
     who comes to a gate already stirring (arriving, the page opened) hears only its hush.
   - **The kawoosh** (`kawooshHits`, the gate going to `opening`): its gust on the sound's second boom, 1.26 s into it (lib/vortex.ts), none
     through a shut iris (`gust`: a rush of air, and what
     it stirs round the gate: leaves in a canopy, snow, sand or grit on open ground); in a cave or the SGC's room the
     rush and its echo, faint in the room; under the sea a deep thump (38 to 28 Hz) and a rush of bubbles.
   - **The iris**: the wormhole's hum (the live loop) goes in through the iris, dulled to 350 Hz and to 0.45 of its
     level while it is shut, over half a second's time constant as it closes or opens (`IRIS_MUFFLE`).
   - **The ducking** (decision 5, `DUCK`): the soundscape at 0.6 (about 4 dB down) while the SGC's alarms sound
     (`alarmSounds`, from sounds.ts loopsFor: on Earth), at 0.5 (6 dB) for 2.5 s under the kawoosh, then back; one
     gain after the soundscape's limiter (engine.ts Chain `setDuck`, `dip`), the thunder's own dips unchanged.
   - **Travel**: the old world's soundscape fades out as it did (in 0.6 s), the new one fades in 0.8 s later over
     about 1.2 s' time constant, after the wormhole's whoosh; the ambience turned on starts at once as before.
   - **The tuner**: "The gate over it": the first chevron, the kawoosh, closing and idle again, the wormhole's hum,
     the iris shut, with the wildlife's share back and the gate's sounds' figures in the place.
   - **Measured** (offline in the browser): the wings 6.4 dB up, the gust 4.3 dB down (ground.ts STRIKE_TRIM), to
     the others' -16 dB over their loudest second.
   - **Tests**: `web/test/ambienceGate.test.ts` (the place on the gate, the stir, the hush, the startle, the kawoosh,
     the ducking's rule), `web/test/ambienceEngine.test.ts` (the startle and the kawoosh played once and never for a
     gate found stirring, the night chorus hushed and back, the kawoosh's dip and the alarm's, the arrival's fade,
     `GatePath`'s echo, air and iris).
   - **Not checked**: how it sounds (the owner's ear, in the tuner, and in the game with a real gate); the levels of
     the wings, the calls and the gust against the gate's own sounds are first guesses.
6. **The cost and the docs**: the worst cases measured in Chrome and Firefox, the performance log's figures,
   CLAUDE.md, this plan. **Done 2026-12-06** (the owner: "add an optimization pass to it, to make the sound as cheap
   as possible right now WITHOUT SACRIFICING any of the current FIDELITY").
   - **The bench** (`web/src/tuner/soundBench.ts`, not built): the game's own mixer on an offline audio context, ticked
     as the game ticks it, in twelve scenes (a calm plain to a hailstorm, the sea, caves, the gate room): `costs()`
     (the audio thread's share of one core, the page's work, the memory), `parts()` (what a filter, a gain, an echo
     cost), `compare()` (two versions of the code, one taken from the other). `node scripts/bench/sound.mjs firefox|
     floorp|edge <site>` runs it headless in a throwaway profile (`web/soundbench.html`).
   - **The buffers made in a worker** (`render.ts` the jobs, `renderWorker.ts`, `renderer.ts` who runs them: started
     for work, ended after a minute without; in place where there are no workers). Noise, choruses, textures, echoes
     and each thunder were rendered on the page's thread: 80 to 290 ms on arriving, 60 to 185 ms a thunder, the picture
     frozen meanwhile. In the production build, 25 s of storm and three thunders: no task over 50 ms. A voice stays
     silent until its buffers are there (kit.ts `held`). The worker loads only `@stargate/shared/random` (20 kB).
   - **Thunder**: its render a third faster, sample for sample the same; its long roll worked out with it, once, by
     large Fourier transforms (`convolve.ts`, as a ConvolverNode would play it) instead of a live convolver all through
     a storm; the ranges' echoes its own buffer played again when due (held until then), instead of delay lines of 90 s
     (100 to 300 MB reserved).
   - **Only what is heard** (kit.ts `Part`): the needles' sough where there are needles, the whistles in a gale, the
     rain's second and third layers as it thickens: a branch at zero costs as much as one at full. One gain dips the
     beds under the thunders (six in a row before). Filters that move are worked out every 128 samples (3 ms), as
     Firefox always has; a parameter already where it is sent is not sent again. The limiter only on what can reach it
     (thunder, the ground's events): it sleeps otherwise, the rest at its make-up gain (LIMITER_GAIN). Nothing plays
     at volume 0. What still sounds on leaving a planet is stopped (a thunder's buffer was kept before).
   - **Measured** (% of one core, the audio thread; before -> now, 30 s of each scene):

     | Scene | Firefox | Edge |
     |---|---|---|
     | a calm plain | 3.8 -> 2.3 | 5.4 -> 2.7 |
     | a forest at dawn (its birds) | 2.7 -> 2.1 | 5.7 -> 2.7 |
     | a jungle at night (its choruses) | 3.2 -> 2.6 | 5.4 -> 2.7 |
     | a jungle in a storm | 7.7 -> 2.3 | 9.5 -> 3.1 |
     | a hailstorm | 5.3 -> 3.9 | 9.3 (the desktop app's) -> 4.2 |
     | cliffs in a storm | 4.2 -> 2.8 | 9.3 -> 4.4 |
     | a lava world in the rain | 4.6 -> 3.0 | 11.3 -> 4.2 |
     | floaters in the wind | 2.8 -> 2.4 | 5.6 -> 3.0 |
     | a reef, a cave (their echo is most of it) | 2.0 to 2.4, the same | 2.8 to 4.2, the same |
     | the gate room | 0.65 -> 0.27 | 0.83 -> 0.55 |

     (The dawn and the night measured again on 2026-12-06, on a world that has them: the first figures, 1.6 and 0.7 to
     1.0 %, came from a tidally locked one, its sun still, its choruses silent. Their loudness is what it was.)
     In the heaviest storm (far more lightning than most) the thunders take another 1.2 to 2 % in the worker.
   - **The sound**: every voice by itself is what it was to -70 dB or less (rounding), but the wind's rush and the
     fronds at -43 to -45 dB under themselves (their filters by block); every scene within 0.04 dB in all, 0.23 dB in
     any one second. A thunder's roll is the live one's to -76 dB, and 0.06 dB quieter in Chrome, whose convolver isn't
     quite the spec's. The beds come 6 ms sooner (they no longer pass through the limiter).
   - **Tried and dropped**: the slow wanders as value curves (a tenth of the work in Firefox): some lengths hang its
     sound for good. **Left as it is**: the places' live echoes (0.6 to 3.6 %, most of what is left): baking them
     into the loops would change how they follow the loudness and the pace.
   - **The performance log**: each snapshot says what plays, the mixer's work on the page's thread, the buffers made
     and their time (audio.ts `describe`).
   - **Not checked**: by ear; a phone (its worker has 2.5 s to make each thunder: 0.3 s here); Safari.

**After phase 6: the sound tester** (the owner's requests, 2026-12-06: "make it more complete and user friendly", then "a
way to finetune the mix so I can give you what sounds best"): **done 2026-12-06.** `web/sound.html` remade
(`src/tuner/sound/`):
- Ready-made scenes, one click each, and one's own saved; any planet (by hand, a canon world, any seed) and weather;
  thunder struck by clicking a map; the gate dialled, opened and stepped through; all 139 sounds of the game one by one.
- A mixer always in view (only this, mute, a level each), the one-off sounds just heard (again, or flagged).
- **The mix by hand**: a fader for each family of sounds, far thunder's, how far the rest drops under a close thunder and
  under the gate (down to off), one strike over a steady rain every 12 s, that mix and the game's in turns. "Copy my
  notes" gives every figure moved: what to set in the game. The game's own mix is unchanged until then.
- Open: the owner finds the rain too loud against the thunder, and thinks of dropping the dips altogether: the figures
  to come.

**Storm cells** (the owner, 2026-12-06: "sometimes a lightning can be isolated, but sometimes a whole cell will break out
very close in time and space and will give longer, better rumbles"): **done 2026-12-06.** Each second used to draw its
own flash, anywhere in the storm. Now (shared `lightning.ts`, so the sky shows what is heard):
- A storm has three cells at a time, each in its place for six minutes, drifting with the wind. Its flashes come as one
  alone (a cell's, or anywhere) or, as often in a full storm, a cell breaking out: 3 to 14 flashes about two seconds
  apart, quickening then slowing, within a kilometre or two, striking the ground more towards the end; then a lull (20 s
  now and then, rarely a minute). About ten flashes a minute at full strength (eight before). Far storms the same.
- Never two flashes within 900 ms (each flickers twice: over three flickers a second can harm a photosensitive viewer).
- In an outbreak only the first and the last may be spider flashes (those belong to a storm's wider, quieter part): the
  rumbles run into one without a dozen buffers of 50 s. The thunders are made up to 10 s ahead (six ready at most), so
  several coming at once keep their cracks; 32 one-off sounds at a time (16 before).
- The tester: "A whole cell breaking out", where one clicks on the Thunder map, and over a steady rain in the Mix tab.
- Measured in the mixer: a cell of 13 flashes in 28 s, one unbroken rumble swelling and falling. A storm costs what it
  did. Not checked: by ear, in the scene by eye.

**Rain on water and the leaves' drops remade** (the owner, 2026-12-06: "rework and improve the rain on water sounds and
drops from the leaves sound drastically"): **done 2026-12-06** (`waterDrops.ts`).
- What was wrong: on water, 40 whistles a second ringing 6 to 20 ms (a bubble of that size: 1 to 3 ms), mono, a loop of
  4 s: glass plings, 5 dB over the rest. From the leaves, sines falling in pitch: cartoon "boops".
- On water a drop's splash is all but silent; the air it traps is what is heard (Phillips, Agarwal and Jordan, 2018). Each
  bubble by its size: its pitch (Minnaert), how soon it dies (van den Doel, 2005), its small rise. A drizzle is a fine
  sizzle (650 drops a second); as it pours, big drops' cavities close on lower bubbles, their spray falling back. Over
  open water the far hiss has no thrum. Puddles apart from open water: a thin film's wet slaps, few bubbles.
- A leaf's drip is about 4 mm (broadleaved trees' median; a raindrop about 1): a crisp tap and the leaf giving under it,
  the soil's dull thud with the litter's crackle, or a plunk into a puddle. From drip points, each letting go at its own
  pace on the same spot, and strays. Fewer, not fainter, as the leaves dry; a gust shakes a shower loose; a conifer's
  are finer.
- Loops of 7 to 16 s, stereo. A storm costs what it did (4.6 % in Edge, 3.3 in Firefox, a calm plain 4.6 and 3.7 beside
  it, the machine busy). The tester: "Rain on open water", "After the rain", and each by itself in Every sound.
- **The leaves' drops softer** (the owner, 2026-12-06: "drip still sounds a bit weird, or maybe is it too loud?"): both. After
  the rain each stood 20 dB over the quiet wood, from a few points a couple of metres off, always at the same note, a tenth
  of a second of hiss behind each. Now dull pats (no click, hardly a note, never twice the same), a few faint returns off the
  trunks, scattered all round from 5 m off; about 9 dB quieter, a gust's shower too.
- Not checked: by ear.

**Every water remade** (the owner, 2026-12-06, after the rain's: "Great, please do a pass on all liquid sounds to make them
sound much more realistic too"): **done 2026-12-06** (`liquids.ts`, of waterDrops.ts's parts: bubbles by their size,
splashes, spray). What was wrong everywhere: bubbles ringing 10 to 60 ms and sliding up by half, strewn evenly; waves,
surf, falls and geysers plain filtered noise.
- **Cave drips**: short and dry (the ringing is the cave's), each point into its pool (always about the same bubble), a
  film or on rock. **Marsh gas** in trains from one spot, each bubble breaking with a small spit. **Springs** boiling in
  surges from six vents. **Meltwater** babbling: runs of bubbles of one size, then another. **Undersea bubbles** in fine
  streams, a big one now and then. **Lapping**: small waves, a slosh, sometimes a slap, the water gurgling back.
- **Waves** (made in the worker, five kept, each time at another pace): the heave, the break running along the beach, the
  foam fizzing up the sand, the drain back, 9.5 s; against cliffs a boom, the spray raining back, the water sucked out of
  the rocks. **Far surf**: breakers overlapping over 34 s, not one swell like a machine. **Falls**: a torrent's air and
  splashes over a lower roar. **Geysers**: heaves and slops, a pulsing jet, its water raining back, steam, last gulps.
- **Under the sea**: the rain heard from below is its own drops on the surface; two swells crossing; the kawoosh's air
  coming up in a rush, the biggest bubbles first.
- Left: hail on water (redone 2026-12-07, below), the lava (matched to the owner's recordings).
- Levels within about 3 dB of what they were (the cave drips' average lower: shorter). The cost the same or less (cliffs
  in a storm 4.0 % in Edge, 2.9 in Firefox; a reef in the rain 2.8 and 2.1). Not checked: by ear.

**Sounds left from the last planet** (the owner, 2026-12-06: "sometimes I switch planets and I still hear the sound of the
previous one, like a bug"): **fixed 2026-12-06.** Measured in the browser:
- In development, a file of the sound saved while the page was open left the old sound manager playing its last scene
  under the new one, out of Stop's reach: the new one now closes it and plays on (`AudioManager.replace`).
- In the tester, two scenes of one world (17 of the 56) shared a chain, and Stop only stopped the steady sounds: the
  thunder rolled on, as loud as the storm for over 10 s. Each scene picked is now a place of its own, and Stop silences
  all of it (the gate, the recordings, the library's loops). In the viewer another weather picked starts afresh too.
- In the game: a planet left with the volume at 0, or while the browser had paused the sound, stayed loaded and came back
  for a moment with the sound; and a voice whose buffer came as it faded built sources never taken down (silent, but
  work). A planet left while the sound ran was already cut within a second.

**The gate's sound by the air** (the owner, 2026-12-06: decision 2, changed): **done 2026-12-06.** `gatePlaceOf` takes the
planet's air as the soundscape does (world.ts airOf): no air, no sound at all (the chevrons, the DHD, the kawoosh, the
hum, going through); a Mars 22 dB down, nothing above 720 Hz; a Titan 2 dB up. Three canon worlds are airless and six
under 0.1 bar, about 1.5 and 3 % of the seeds' worlds. The page's own sounds (the chat's bell), the SGC's room (Earth's
air) and the sea (its water) as they were.

**Every animal remade** (the owner, 2026-12-06: "do a pass on all animals sounds so far, and improve them a lot"): **done
2026-12-06** (`vocal.ts`, `creatures.ts`). Each call was one oscillator sliding in straight lines, its notes random.
- **Phrases made whole in the worker** (2 to 18 ms each, 64 kept), as animals make sound: a syrinx's tone (curved glides,
  breath, a little wobble, faint harmonics, two voices); a throat (vocal folds never quite even, breaking, wild in a
  roar, through a mouth that opens); pulses ringing a body; breath. Built as song is: a species' own syllables, repeated
  and strung in its own order, each time a little different (three takes).
- **Birds**: a tit's couplet over and over, small tunes, slurs; one-syllable trills that swell; a thrush's fluty phrases
  and thin twitter; sparrows; a dove's lilt, some purring; hoarse crows; a wood owl's long hoot, wait and quaver, or a
  great owl's rhythm; a nightjar changing gear; a gull's long call; redshanks, curlews bubbling over. **Far animals**:
  wolves joining on notes of their own, a lion's moans, roars and grunts, a hyena's whoop, an elk climbing by steps then
  grunting, a great reptile's bellow. **Under the sea**: a fish's drumming, the deep's slow bending units. **Alien**:
  tethers sticking and slipping, scales rattling, counted knocks on stone, caps popping, floaters' valves fluttering.
- **Choruses**: a file struck tooth by tooth, a tymbal buckling in and out, a vocal sac ringing (bullfrogs now); some near,
  twice as many beyond; in bouts, frogs answering each other. **The warmth** quickens them without raising their pitch (a
  faster loop did: on a hot night crickets were half as high again, on a cold one a third of it).
- **Bees** come, hover, land and leave, bending as they pass; the bladders breathe. **Startled birds** scold or seep, their
  wings beat the air and clap. **The dawn chorus** fuller: each song bird 6 to 12 phrases a minute at its height (3 to
  11 before), two to four of each kind within hearing.
- Checked by their spectrograms against what such animals' look like, and their loudness against the old ones (within a
  few dB). Cheaper: a calm plain 2.0 % of a core in Edge and 1.3 in Firefox (2.8 and 2.4 before), a forest at dawn 2.2 and
  1.3 (2.7 and 2.1). Not checked: by ear.

**The wind, plant by plant** (the owner, 2026-12-06: "more variety, more details depending on biomes and if there's trees
etc, trees can make a lot of noise under the wind, sometimes louder than the wind itself"): **done 2026-12-06**
(`plants.ts`, `plantVoices.ts`). Leaves, needles and grass were filtered noise inside the wind's own voice, as loud as it.
- **Fifteen plants**, each a bed of its own, by what the scene draws there and its season (`world.ts` plantsOf): a summer wood,
  its young spring leaves, dry autumn ones, bare winter branches; hard evergreen leaves; palms; conifers; larches and
  cypresses; green and dry grass, reeds, heather; alien fans (the old `fronds` drone's place), film-thin leaves, streamers.
  Each planet's a little its own.
- **Two ways of sounding**: leaves touching, one by one, in bunches as a branch trembles and eddies sweep the crown (a branch
  here and there in a light air, all of them in a wind); and the sough off needles and twigs, 0.2 times the wind's speed
  over their thickness, so it climbs with each gust.
- **Gusts go by**: the trees upwind first, those here, then those downwind.
- **Wood**: trunks creak (a few trees, each its own voice), branches knock or snap, dead fronds slap, dry leaves scuttle the
  way the wind blows (not when wet or under snow). Soaked leaves are duller; grass under snow is silent.
- **The land**: smooth (a salt flat) a low rush, rough (cinders, boulders) hoarse, hollow (a canyon, sea cliffs, crevasses)
  moaning at its own notes, edges whistling; a gale buffets. All from one loop of turbulent air, wide.
- **How loud** (measured, A-weighted): bare land as before; a summer wood over the wind itself by 10 dB at 5 m/s, 12 at 9, 7
  in a gale, where it is about as loud as the heaviest rain; under that rain, 4 dB less.
- Cost, on a busy machine: a calm plain 1.9 % of a core in Edge and 1.1 in Firefox, a forest at dawn 2.7 and 1.8, a forest in a
  gale 2.9 and 2.0. Loops made in the worker in up to about 0.3 s each, the last eight kept. Not checked: by ear.

**Each cave its own** (the owner, 2026-12-06: "do they always have the dripping sound tho? If so, make it varied, not all
caves should have it. Also if you think you can improve cave sounds, go ahead"): **done 2026-12-06** (`caves.ts`). Every
rock cave dripped.
- **Its water**, by seed and look, none where its world has none: of 80 caves of the game's worlds, 28 dry, 21 damp (one to
  three drip points, a drop every 4 to 17 s), 24 wet (the drips as they were), 7 with a stream in their passages (half of
  those drip too). Fungi always have some, magma little. A dry shaft drips only as the rain falls in.
- **A draught** in closed caves, always in a dry one; pebbles tumbling, grit trickling, the rock settling, about every two
  minutes; a magma cave's hot rock cracking, a drop boiling away on it; bat-like things in half of the fungal ones (the
  only caves with animals). A dry crystal cave's crystals ring only now and then.
- **Ice caves**: most lie far below freezing, yet their meltwater always ran. A fumarole's still does, and about half of the
  others' (fed from under the ice); the rest freeze in the cold. Frost tinkles down under about -3 °C.
- The drips, the echoes and the rest of what was there are unchanged. Not checked: by ear.

**Under the sea, and what is in it** (the owner, 2026-12-06: "redo the 'something large in the deep'"; "redo the underwater
stuff too, bubbles are too clear etc, it partially sounds like underwater"; "don't forget sound travels faster
underwater"): **done 2026-12-06** (`undersea.ts`, `vocal.ts`). Only the highs over 5 kHz were taken off: all of it came
through nearly as clear as in air, the bubbles at 2 to 5 kHz.
- **The water muffles everything**, steeply (24 dB an octave) over 950 Hz on the reef, 720 in the kelp, 480 in the deep.
- **The sea**: a hollow murk, its resonances drifting, pressing in and drawing back with the swell; on the reef the sand drawn
  over the bottom, the waves' weight on the surface overhead. The deep all but still.
- **Bubbles**: columns of great dull ones rumbling up past (200 to 600 Hz), none in the deep. The shrimps' crackle soft pops;
  the rain on the surface a far drumming.
- **At water's speed** (1480 m/s): a strike on the sea is heard 4.3 times sooner (3 km: 2 s, not 9) and as a short thud, its
  channel's sounds that much closer together; echoes come back sooner; a sound reaches both ears all but at once, so hardly
  to either side.
- **Something large**: it was a few hummed notes of two seconds. Now a call of 8 to 14 s from a body whose every part takes
  seconds, one of three kinds by its planet: one sings (a moan climbing, a long fall), one groans (slow knocks running together
  into a note and apart again), one sounds a horn (two notes throbbing, then a far wail); then off the surface a second
  later, off the floor, rolling away into the dark. Louder over a quieter deep.
- Not checked: by ear.

**The characters** (asked for by the character's session for the owner, 2026-12-07: "bring it to a really nice and immersive
level"; and the owner: "make sure the footsteps sounds take into account the ground type etc, and the new sounds should
behave like other: depending on its medium (that's a main rule for this project)"): **done 2026-12-07** (`foley.ts`,
`foleySounds.ts`). They play from the character's cues (`lib/character/cues.ts`): the character says what it does, on what,
how hard; nothing of its files calls the sound.
- **Every ground its own**: twenty surfaces, and what wet or cold makes of them: wet sand and leaves, earth turning to mud, a film
  of water spitting on anything hard, slush in a thaw; snow packs near freezing and creaks from about -5 °C down, the
  colder the more. Heel then ball in a walk, one strike in a run, the toes leaving, a foot turning, a skid, landings; hands
  and knees on what is climbed; cloth, gear, breath (a man's, a woman's; an effort hardly voiced). Seven takes of a step,
  never the same twice running, the same on every page.
- **Its medium**: the planet's air carries them or hardly, and its gas sets a breath's pitch; the sea muffles them, from no side, a
  breath let go there bubbles; a cave and the gate room ring with them and make them louder. Without air the others are
  silent, and one's own are a dull thump through one's boots and body.
- **How loud** (measured, A-weighted, over a stride): a walk on grass as a light wind there (3.8 m/s), on sand 7 dB under the
  desert's, on gravel 5 over the plain's; a run on grass 7 dB more than a walk; on the ramp just under the gate room's air handling.
  The others by how far they are from one's own (12 dB less at 5 m), cloth and breath only close by.
- **Cost**: 24 players running at once, with one's own, 300 cues a second: 7 ms of the page's time a second, 20 sounds at once
  (30 at most, 14 of them the others': the quietest give way). A ground's sounds made in the worker in 0.1 to 0.3 s as it is first
  walked on (a first step may be missed); the last 48 strips kept.
- The tester's Character tab: every ground walked, run, jumped on and climbed, in any scene, dry to soaked, a level each.
- Not checked: by ear, and with the character itself (its cues are being made).

**Hail falling in water** (the owner, 2026-12-07: "sound of hail dropping in water needs rework"): **done 2026-12-07.** It had
long rising plops, up to 70 ms each. Now stone by stone (`waterDrops.ts` `hailPlunge`), 5 to 25 mm, most of them small: a hard
slap, the crown's hiss, then the hollow closing 15 to 60 ms later on a torn bubble, a short dull "tock", the bigger the stone the
later and the lower; the spray falling back. Puddles have their own: too shallow for a hollow, so the stone knocks on the ground
under them. As loud as before. Two loops of 9 and 8 s, made in the worker in about 0.3 s each. The tester: "Hail on water", "Hail in
puddles". Not checked: by ear.

**The SGC's keyboard clicks** (the owner, 2026-12-07: "make the sgc keyboard key click"): **done 2026-12-07.**
`lib/keyboard/clicks.ts`: an old PC's keys, the cap's clack as it goes down, a lighter one as it comes up (when the finger lets go); each key
a pitch of its own, on its side of the board; Enter lower, its wire rattling. Another player's press clicks too, 6 dB fainter, as
its key goes down on one's own board (not a whole address dialled by the computer). Played with the gate's own sounds
(`audio.ts` `keyStroke`), so whether the planets' ambient sound is on or not, through the place as they are, with less of its echo:
at hand (`GatePath.near`); none without air. About 15 dB under a DHD's press (measured), its highs still 9 dB or more over the SGC's
alarm and the ring turning. Nothing recorded. The tester: "The SGC's gate room". Not checked: by ear.

**The violent worlds' storms** (the owner, 2026-12-07, of a ×5 storm: "too gentle and not scary enough, doesn't sound super
dangerous; in normal storms etc tho it's really good"): **done 2026-12-07.** Shared `stormPower` goes up to 5 (a mean wind of 50
m/s, gusts over 100, 270 mm of rain an hour), but every wind sound stopped growing at an ordinary gale's 22 m/s: there it stayed, flat,
half masked by the rain. Ordinary storms are left as they were; what comes on top starts past an ordinary world's worst (`furyOf`:
from a mean of 30 m/s, 80 mm an hour, a power of 1.5), grows with the storm, and is whole at the worst of a ×5 one.
- **The wind** (`tempest.ts`, `tempestVoices.ts`): a deep roar beaten by the eddies; a howl of three voices, two so close that they beat,
  climbing with each gust (an octave and more from a lull to a 60 m/s gust), a scream over them in the worst; the rain flung past in sheets. It
  follows every gust and lull, over some 15 dB.
- **Blows** (`tempestHits`, the same for every player): each strong gust lands as it rises, as the plants bend under it; trees
  break and come down where there are tall ones; stones and broken wood fly past the way the wind blows, some of it into the gate.
- **The sky** growls without a stop; the thunder is deeper and up to 7 dB louder; its hail
  denser, faster and higher, ice clattering on ice (first made deeper and slower, as bigger stones; the owner: "heavy hail storm sounds much higher pitched
  and fast paced"), big stones shattering close by (`shatter`; "still not as strong as I'd expect"): some 10 dB over an ordinary hailstorm, its peaks rounded off one by
  one (kit.ts `rounded`) so the limiter leaves its waves alone.
- **The rain** a deluge, its water coming down in masses; steady, its waves only adding to it (`rainInFury`; the owner: "I can't hear it enough in violent
  storms, it should be constant but amplify in waves like you did"): its highs some 10 dB over the rest between the gusts, as in an ordinary storm; it covers the howl
  in the lulls (the owner: "that's okay as long as it's realistic"). Trees, blown sand and snow, the surf and a cave's mouth louder with it.
- Measured (the mixer rendered offline, a jungle): an ordinary storm at about -29 dB; a ×2 one 3 dB over it; a ×5 one about 10 over it, 8 in its
  lulls, 16 in its worst gusts. All of it through the limiter then. The audio thread's load in the desktop app: 8.9 % against 6.3.
- The tester: the scenes "Violent storms (×5)", a slider in the weather by hand ("How strong its weather is"), each sound in "Every sound".
- Not checked: by ear; a phone; Firefox's load.

**The wind's change** (the owner, 2026-12-07: "hail during heavy wind storms sounds like it's coming in waves because the wind keeps
changing, actually a change of windspeed should influence rain and hail sound too, not just the speed itself but the CHANGE of it"):
**done 2026-12-07.** The front of a gust catches up with what falls ahead of it and gathers it; behind it the air spreads and thins it. So as
the wind rises the rain and the hail land in a sheet, louder, thicker and harder, and thin out as it drops (`sheetOf`, from `Conditions.change`),
the sheet coming from upwind and crossing to the other side. In every storm: next to nothing in a breeze, 4.5 dB up and 3 down in an
ordinary gale, 7 and 6 in a violent one. It follows the same gusts as the plants and the scene's rain. The tester: "Hail in a violent wind". Not checked: by ear.
The picture shows it too (the owner, the same day; docs/WEATHER_PLAN.md, "The gusts seen in what falls").

**Squalls, and a violent storm to be afraid of** (the owner, 2026-12-07, with a recording of a ×5 storm on a beach: "it's still not enough, not scary, not impressive
enough, and the gusts need to be more obvious, both in sound and visuals"; "on a beach front like this, crashing waves should be very loud"; and a clip of Star Citizen's
thunderstorms: "this is the kind of result we want for thunderstorms etc"): **done 2026-12-07, for the owner to listen to.** Their recording sat between -28 and -36 dB, one gust
fading. The clip (measured as it played, nothing of it kept): never under -22 dB; its thunder rolls on at -14 dB for 5 to 8 s, a fresh boom every half second, its peaks at full
scale; nearly all of it between 60 and 500 Hz, the thunder heard up to 1 or 2 kHz, the steady rain alike in every octave up to 3 kHz and falling off above. What changed, on violent worlds only but for the surf:
- **Squalls** (shared `squallsBetween`): past any ordinary gale the wind no longer swells and eases, it strikes: up in half a second to about twice its mean, held
  one to three seconds, then down to two thirds of it until the next, some seven a minute. The plants, the rain and the sound have the same ones.
- Each is heard coming for two seconds from upwind, a deep roar closing in, then lands in uneven blows (`slam`); the biggest wring the gate's own metal (`strain`). The wind's
  roar and howl go from -32 dB in a lull to -15 in a squall (`blowing`), followed every quarter of a second. Full from a mean of 40 m/s, no longer 52.
- **The rain** has weight, not hiss: its body back, less over 5 kHz, constant as before.
- **The thunder** held (`heavier`, below), less of it lost on the way; its cells within
  2.2 km and three flashes in ten to the ground (shared `stormFlashes`; never two within 900 ms).
- **The sea** (`seasOf`): by the mean wind, not each gust. On every world a gale's waves are 5 dB louder; a hurricane's 18, deeper, longer, a second one breaking between two.
- Measured (the mixer rendered offline, the same beach storm): -17 to -22 dB in the lulls, -10 to -13 in the squalls and under the thunder, peaks at full scale through the limiter; under a
  hundredth of a percent of the samples over it at full volume. The sound's work: 3.3 s for 40 s of it, rendered offline.
- Not checked: by ear; a phone; Firefox's load. (What follows raised it all again.)

**The baseline: an ordinary thunderstorm sounds as the clip does** (the owner, 2026-12-07: "the Star Citizen clip IS ordinary thunderstorms [...] violent storms should be much more scary than the SC
video, SC video is the baseline"): **done 2026-12-07, for the owner to listen to.** The clip had been taken for what a violent storm should be.
- **Any thunderstorm** (`thunderstorm`: lightning and what falls with it; a plain rain, a dry storm, a gale stay as they were): its rain 8.5 dB up, heavier, less hissy; its wind 10; the sky
  growling; its thunder held and up to 8 dB louder. Measured (a jungle, power 1): -20 to -23 dB between strikes, -14 to -15 under the near ones; its octaves within 3 dB of the clip's steady ones from 60 Hz to 8 kHz.
- **A violent one** past it by what loudness alone can't give: a **great squall** about once a minute (`Squall.great`, `onslaught`): heard coming for four and a half seconds, then five seconds of blow upon
  blow, the wind near three times its mean, everything coming loose, the gate straining. Between squalls the wind all but goes and **moans**, three low notes that don't belong together (`MOAN`).
  Its strikes are nearer (within 1.7 km, more than a third to the ground), as loud as there is room for, and let go sooner, or their rolls would fill the lulls. -14 to -17 dB in the lulls, -10 to -12 in a squall or a strike, -9 for a great
  one; peaks eased under full scale (`CEILING_CURVE`), nothing clips.
- **The gate** would be drowned (its sounds at some -24 dB): the storm gives way while it dials, locks, opens or closes (`underStorm`: 7 dB, 11 a violent one), not while a wormhole only stands open.
- The ambient sound's own slider is at 70 % unless moved: 3 dB less of all this. Not checked: by ear; a phone.

**Thunder held, as real strikes are** (the owner, 2026-12-07, with twelve minutes of close strikes filmed by many people: "you can use it to get closer to real thunder"): **done 2026-12-07, on every
world, for the owner to listen to.** 66 strikes found in it and measured (none of it kept): against its loudest 0.3 s, a strike is 5 dB down after one to two seconds and 7 after two to four; ours, 300 m
off, was 12 and 10, 14 and 17 at 100 m. Its weight is from 120 to 700 Hz, 25 dB down at 3 kHz from the first tenth of a second; ours began 4 to 7 dB brighter, then lost its middle.
`heavier` (thunder.ts, after the model) brings a thunder's later peals up towards its blast and drives its blows into a growl kept under 2 kHz. An ordinary one part of the way, as microphones level what they
hear: 8 to 10 dB down after one to four seconds, its crack as the owner liked it; a violent world's all of it, its crack less sharp. Its loudest moment is as loud as before. Not checked: by ear.

Constraints throughout:
- Nothing recorded, nothing new to install.
- Everything a planet plays the same for every player at the same moment.
- No `requestAnimationFrame`; the scene's files untouched.
- Every rule tested; `npm run check` passing.
- /legal true to what the site keeps.

## The owner's decisions (2026-12-05)

The proposed picks, all OK'd with the plan:

1. **The default**: the ambience on for every player, at 70 % of their volume.
2. **Thin air and the gate's sounds**: the ambience follows the air (quieter and dull in a thin one, none without
   one); the gate's own sounds stay as the live app's everywhere, only coloured by the place in phase 5, never
   silenced. (Changed by the owner, 2026-12-05: "the gate's sounds are too loud, halve their volume at least": the
   gate, the DHD and the alarms play at 0.4 of their recorded level, lib/audio.ts GATE_LEVEL; and on 2026-12-06,
   "lower the base gate sound by half again": 0.2, about 14 dB down; the chat's bell keeps its own. And changed on
   2026-12-06: "the gate shouldn't carry sound in airless conditions either, make its sound physically accurate too":
   the air carries the gate's sounds as it does every other, none without air.)
3. **The gate's sounds through the place** (phase 5: echo in caves and the gate room, muffled under the sea): yes.
4. **A hidden tab**: the soundscape keeps playing.
5. **Ducking**: the ambience dips a few dB under the alarms and the kawoosh.
6. **The order**: phases 1 to 6 in turn, each with its OK.
