# The planets' soundscapes (OK'd by the owner, 2026-12-05): The layers

A part of [SOUND_PLAN.md](../SOUND_PLAN.md), its index.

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

