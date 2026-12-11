# The spatial sound engine (the soundscape in 3D)

The owner's request (2026-12-11): "start adapting the soundscape for the 3D version, focus on the gate being localized, the echo regarding
surrounding terrain, and atmosphere density stuff etc", then "make sure you make a proper 3D spatial sound engine that we can build upon, make
your researches if needed". The 2D game hears everything from one place, a few metres in front of the gate. In 3D (Play in 3D, /tools/camera) the
ear goes anywhere: along the land, behind a hill, up into the sky and out into space.

## What it rests on

The usual way outdoor acoustics and game audio reckon with sound (ISO 9613-1 and 9613-2 for sound outdoors; the spatial audio of Steam Audio,
Resonance Audio and Wwise for games), within what the browser's Web Audio does cheaply:

- **Each way a sound takes is reckoned apart** (the image-source idea): the straight way, the ground's bounce, one bounce off each slope round the
  ear; a late echo for all the rest.
- **Along a way**: geometric spreading (1/r, 6 dB for each doubling of the distance); the air's absorption of the highs (ISO 9613-1, already
  `thunder.ts airAbsorption` and `airCutoff`); a hill between as a thin screen's diffraction (Maekawa's chart, as noise barriers are reckoned:
  5 dB as it touches the line, at most 20 outdoors, the highs going first); the delay at the speed of sound, which also gives Doppler's shift for
  nothing as the way's length changes; where it reaches the ear from.
- **The ground's bounce** (the two-ray model): a fainter, duller copy just after the direct sound, soft ground (grass, snow) sending back little.
- **Round the head**: the direct way through an HRTF panner (heard in front, behind, above); the echoes through cheaper panning (an echo is less
  sharp to the ear). The context's own listener is never moved (browsers differ on it): every way is placed in the ear's frame.
- **The late echo**: how long it rings and how much of it there is by how much the land closes round the ear; more of it against the direct
  sound the farther a source is (past the critical distance, the echo stays as the direct sound falls).
- **The air by height**: its pressure falls as e^(-h/H) by the planet's scale height, and with it what it carries, by the 2D game's own rules
  (`world.ts airOf`: as loud as the square root of the pressure, the highs going first; absorption rising as it thins); out of the air, nothing.

## Phase 1 (done 2026-12-11, for the owner to listen to)

- **web/src/lib/spatial/**, pure but for scene.ts:
  - `paths.ts`: the ways (`direct`, `bounce`), the land between (`blocking`, `screened`), where a place is from the ear (`towards`).
  - `land.ts`: the land that answers (`surroundings`: 24 ways out to 4 km, the first slope over the ear's level facing it, as strong as the view it
    fills and its steepness, weaker the farther), the echoes off it (`echoesOf`), how much it closes round (`enclosureOf`), the late echo it makes
    (`lateOf`), the land a thunder rolls off, for the 2D mixer (`landHeard`).
  - `air.ts`: the air at a height (`airAt`), and how much of what is on the ground is heard so far over it (`aloft`: half some 30 m up).
  - `scene.ts`: `SpatialScene` and its `Emitter`s on Web Audio. An emitter is a node to play into, placed and moved at will; each has its direct
    way (HRTF), its ground bounce and `ECHOES` echoes off the land, and its share of the scene's late echo (made in the worker, crossfaded when
    the place changes). The ear is set a few times a second; the land is looked at again once it has moved `AGAIN` (30 m). Ways longer than
    `LONGEST` (12 s) are not heard.
- **The gate is its first emitter** (audio.ts `hear3d`, `GatePath.attach`): its sounds go through its own place as before (the iris, the place's
  air), then into the scene, its place's own echo kept at 15 % under the land's.
- **The planet's soundscape** in Play in 3D (tuner/camera/hearing.ts `placeIn3d`): the game's own for its world, under its weather, heard with
  the air where the ear is (none in space), the land round the ear for a thunder to roll off, and what is on the ground fading as one rises over it
  (score.ts `Conditions.aloft`: its life, water, plants and rain; the wind and the sky all the way up). Its panel's "The planet's sound".
- Measured in Play in 3D (2026-12-11): the gate 11 m off at -2 dB, 33 ms late; at 300 m -30 dB, its highs down to 2 kHz; 1.1 km off behind a rise
  -62 dB, 450 Hz; 20 km up the air a quarter as loud and the highs gone; at 150 km nothing. Its work: 0.05 ms each time the ear is placed (ten
  times a second), 1.5 ms each time the land is looked at.
- Not checked: by ear; Firefox's and Safari's HRTF cost.

## Next, to build on it

- Every sound of the place in the scene: the DHD and the keyboard where they stand, the characters' steps where they are (now heard from the
  2D game's ear), each thunder from where its bolt struck, its roll off the slopes that answer; a waterfall, the surf, a geyser where they are.
- The soundscape's beds from where they are: the wind round the ear, the sea from its side, the woods from theirs (ambisonic beds turned with
  the head, as Resonance Audio's).
- The land's answers to the thunder taken again as the ear moves (now kept from where the place was first heard).
- A cave's and a room's own walls from their geometry, when there is 3D geometry for them.
