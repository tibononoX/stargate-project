# The spatial sound engine (the soundscape in 3D)

The owner's request (2026-12-11): "start adapting the soundscape for the 3D version, focus on the gate being localized, the echo regarding
surrounding terrain, and atmosphere density stuff etc", then "make sure you make a proper 3D spatial sound engine that we can build upon, make
your researches if needed". The 2D game hears everything from one place, a few metres in front of the gate. In 3D (Play in 3D, /tools/camera) the
ear goes anywhere: along the land, behind a hill, up into the sky and out into space.

## What it rests on

The usual way outdoor acoustics and game audio reckon with sound (ISO 9613-1 and 9613-2 for sound outdoors; the spatial audio of Steam Audio,
Resonance Audio and Wwise for games), within what the browser's Web Audio does cheaply:

- **Each way a sound takes is reckoned apart** (the image-source idea): the straight way, one bounce off each slope round the ear; a late echo
  only where the land closes round.
- **Along a way**: geometric spreading (1/r, 6 dB for each doubling of the distance); the air's absorption of the highs (ISO 9613-1, already
  `thunder.ts airAbsorption` and `airCutoff`); a hill between as a thin screen's diffraction (Maekawa's chart, as noise barriers are reckoned:
  5 dB as it touches the line, at most 20 outdoors, the highs going first); the delay at the speed of sound, which also gives Doppler's shift for
  nothing as the way's length changes; where it reaches the ear from.
- **The ground** (ISO 9613-2's ground term, `groundOf`): reckoned with the direct sound as energy in octave bands, a broad dip round 500 Hz over
  soft ground the longer the way runs close over it, nothing over rock, salt, ice or water, nor high over it. Never a copy heard apart (see "The
  open air, dried").
- **Round the head**: the direct way through an HRTF panner (heard in front, behind, above); the echoes through cheaper panning (an echo is less
  sharp to the ear). The context's own listener is never moved (browsers differ on it): every way is placed in the ear's frame.
- **The late echo**: none in the open; as the land closes round the ear (a valley, a gorge), as long and as much as it closes, starting once the
  nearest slope has answered; a little more of it against the direct sound the farther a source is (`reverberant`, 2.5 times at most).
- **The air by height**: its pressure falls as e^(-h/H) by the planet's scale height, and with it what it carries, by the 2D game's own rules
  (`world.ts airOf`: as loud as the square root of the pressure, the highs going first; absorption rising as it thins); out of the air, nothing.

## Phase 1 (done 2026-12-11, for the owner to listen to)

- **web/src/lib/spatial/**, pure but for scene.ts:
  - `paths.ts`: the straight way (`direct`), the land between (`blocking`, `screened`), the ground under it (`groundOf`), where a place is from
    the ear (`towards`).
  - `land.ts`: the land that answers (`surroundings`: 24 ways out to 4 km, the first slope over the ear's level facing it, as strong as the view it
    fills and its steepness, weaker the farther), the echoes off it (`echoesOf`, muffled by a ridge across either leg), how much it closes round (`enclosureOf`), the late echo it makes
    (`lateOf`), the land a thunder rolls off, for the 2D mixer (`landHeard`).
  - `air.ts`: the air at a height (`airAt`), and how much of what is on the ground is heard so far over it (`aloft`: half some 30 m up).
  - `scene.ts`: `SpatialScene` and its `Emitter`s on Web Audio. An emitter is a node to play into, placed and moved at will; each has its direct
    way (HRTF, the ground's dip on it), `ECHOES` echoes off the land, and its share of the scene's late echo (made in the worker, crossfaded when
    the place changes). The ear is set a few times a second; the land is looked at again once it has moved `AGAIN` (30 m). Ways longer than
    `LONGEST` (12 s) are not heard.
- **The gate is its first emitter** (audio.ts `hear3d`, `GatePath.attach`): its sounds go through its own place as before (the iris, the place's
  air), then into the scene; its place's own echo (the 2D game's) is off in the open, kept whole under the sea, in a cave or a room, whose walls
  the 3D world has not yet (`diffuseIn3d`).
- **The planet's soundscape** in Play in 3D (tuner/camera/hearing.ts `placeIn3d`): the game's own for its world, under its weather, heard with
  the air where the ear is (none in space), the land round the ear for a thunder to roll off, and what is on the ground fading as one rises over it
  (score.ts `Conditions.aloft`: its life, water, plants and rain; the wind and the sky all the way up). Its panel's "The planet's sound".
- Measured in Play in 3D (2026-12-11): the gate 11 m off at -2 dB, 33 ms late; at 300 m -30 dB, its highs down to 2 kHz; 1.1 km off behind a rise
  -62 dB, 450 Hz; 20 km up the air a quarter as loud and the highs gone; at 150 km nothing. Its work: 0.05 ms each time the ear is placed (ten
  times a second), 1.5 ms each time the land is looked at.
- Not checked: by ear; Firefox's and Safari's HRTF cost.

## The open air, dried (2026-12-11)

The owner, the same day: "There's issues with the reverb, currently the sound in open space sounds absurdly reverberated, it's not natural at
all", "It's only in the 3D version", "started when you added spatialization". Measured live in Play in 3D, a click into the gate's bus and the
page's output recorded, at the gate (11 m, on hard salt):

- **What it was**: the ground's bounce, a copy of the gate's sound 2.4 ms behind it and only 3.7 dB under it, panned apart from it: a comb
  through the whole sound (notches near 200, 600 and 1000 Hz, some 13 dB from peak to notch), heard as a pipe or a small room. The scene's late
  echo was 75 dB under the sound's peak, the slopes' echoes 56 dB under, the gate's 2D echo (kept at 15 %) far under: none of them it. The
  soundscape's own echo is the 2D game's, as faint there (+18 to +40 dB direct to echo at 1 kHz in open places).
- **Why it was wrong**: the two-ray model is a point's; the gate's ring is metres wide, its sound comes from all of it, so the copies off the
  ground blur into one another; and its recordings carry their own floor already. ISO 9613-2 reckons the ground as a loss in octave bands, never
  as a sound heard apart.
- **Now**: no copy off the ground (`groundOf` instead: ISO 9613-2's ground term, a dip round 350 Hz over soft ground, levelling off at some
  6.6 dB past 150 m, 8 a kilometre on, while the way grazes the ground); no late echo in the open, nor by a lone cliff: only where land faces
  land round the ear (`closedOf` over `RINGS`), starting once the nearest slope has answered there and back (a delay before its convolver, its
  impulse holding no silence: the browser's normalizing would make a longer one louder), and gentler with distance (`reverberant`); the gate's
  2D echo off in open 3D worlds (`diffuseIn3d`, set without reconnecting the gate: `GatePath.diffuseTo`); a slope's echo muffled when a ridge
  crosses its way (`echoesOf`: 1 km off behind a rise they had come louder than the gate), its own face never counted in its way; thunder's land
  in 3D the 3D land, never the 2D game's ranges; Play in 3D no longer turns the whole sound down by the distance to the gate on top (the
  dialler's `hear`, which also turned the planet's soundscape down).
- **Its pitch, moving**: each way's delay ramps `GLIDE` s behind its length, each ramp from where the last ends, never cancelled (a ramp
  cancelled half way is dropped whole by the browser: the delay snapped back, then on): the gate heard moving off at 10 m/s at 970.6 Hz for the
  970.8 of Doppler's shift, within 1 Hz (it wobbled by 15 to 36 Hz before); at 40 m/s, 882 for 883, within 4. A way that changes too fast
  for that (`JUMPS`: a slope's echo handed to another, the ear sent elsewhere) fades out, is set, fades back in.
- **Measured after**: at the gate, all that follows a click 51 dB under it (2D game: 31); 111 m off, the slopes' echoes 60 to 150 ms on, 22 to
  29 dB under; 311 m, 30 dB and more under; 1 km behind a rise, 23 to 30 dB under. No late echo anywhere on the land round the gate. Three
  reviewers (the code, the acoustics against ISO 9613-2 and measured forests, what else 3D does) found the cause right and its cure, and the
  flaws mended here.
- **Left as is**: the gate's recordings' own tails (the show's, 8 to 20 dB under their body, 0.6 to 5 s), the same in the 2D game.

## The DHD and the steps placed (2026-12-11)

The owner: "continue implementing audio features, footsteps and DHD".

- **What a recording is heard as** (paths.ts `Heard`): each sound's level is given at a distance, no louder within another: the gate's
  recordings as the 2D game's ear has them, 9 m (`AS_THE_GATE`); what one does and touches (the DHD's keys, one's own steps) as from where a
  third-person camera usually is, 6 m, up to twice as loud nearer (`AS_AT_HAND`, 3 m): the 2D game's mix kept where the player mostly is.
- **The DHD** (audio.ts `dhdBus`): its recordings (dhd/) on a bus of their own, into the gate's in the 2D game as before; in 3D through a path of
  their own through the place (the gate's air, its level, its echo as `diffuseIn3d` has it) into a sound at the DHD's panel (hearing.ts:
  `DHD_AT`, 1.1 m over its foot). Measured: at the start, 6.2 m off on the left at -0.2 dB; a key's press reaches it, none of it the gate's.
- **The steps** (hearing.ts `tellSteps`): Play in 3D's walk (anim/body.ts, the 2D game's) tells what he did as the 2D game does (cues.ts: a
  foot coming down, its ball, a push off, cloth, gear, a breath), on the planet's own ground (surfaces.ts, its biome's look; no weather's water
  or snow under him in 3D yet); the soundscape makes them as ever (foley.ts) but sends them through the air into a sound where he is (engine.ts
  `placeFoley`; foley.ts `whereOf` placed: no side, distance or echo of its own, the world's), half a metre over his feet. What reaches him
  through his own body (`BODY`, without air) stays as it was. Measured: 17 cues in 2.5 s of walking, heard 6.7 m off at -0.9 dB. They are part of
  "The planet's sound": off with it.
- Not checked: by ear; the DHD's routing by key has no test of its own (the manager's `hear3d` needs the browser's audio nodes: measured
  in the browser instead).

## The steps on the ground under them (2026-12-11)

The owner: "do some more work on footsteps, I want them more realistic".

- **What was wrong**: in Play in 3D every step was the world's one ground, the 2D game's for its biome and look: on the world tried, a salt flat's
  "mirror" look (a film of water), every step a splash, on what Play in 3D draws as a meadow.
- **The ground under the foot** (hearing.ts `underFoot`): the land up close's own cover there (cover.ts, by its climate and the choosing field;
  land.ts `woodedAt` reads it as the trees do), and the 2D game's ground for it: each cover is painted after one of its biomes, its season's look
  (`coverGround`; surfaces.ts `groundKind`): grass on meadows, steppe and savanna, sand on deserts, stony ground on bare rock, forest litter in
  the woods and the taiga (snow on the woods' floor in winter), moss on the tundra; bare rock where the slope is too steep for soil; water to the
  ankles under the sea's level; the jungle's litter damp. Walking from one to the other changes the step. Up on a rock lying there, rock (rockSolids.ts `onRockAt`).
- **Legs through tall grass** (foleySounds.ts `brushTake`, foley.ts `BRUSH_LEVEL`, cues.ts `brush`): as a foot leaves the ground its leg swings
  through what grows there: a rush of blades on the trousers swelling and dying with the swing, blades flicking off it; faster and louder the
  harder he goes. In 3D as tall as the grass drawn there (some 0.1 to 0.45 m, turf.ts: `TALL`, by `grassyAt`, little under trees). Measured
  walking in the meadow: on every push-off, some 8 dB under the step itself. The 2D game sets none yet.
- Not checked: by ear.

## A steady wind (2026-12-11)

The owner: "add a wind sound, but not dynamic (we don't have 3d weather engine yet)".

- **The breeze** (spatial/air.ts `breezeAt`, `BREEZE`): 6 m/s at 10 m over open ground, a moderate breeze, the same all day, no gusts; only where
  the ear is changes it: the log law of wind engineering (u ∝ ln(h / z0)), weaker near the ground the rougher it is (its cover's roughness
  length, hearing.ts `ROUGH`: ice 0.001 m, grass 0.03, woods 1), stronger as one climbs, the free air's 2.5 times past a few kilometres; on a
  crest up to 30 % stronger, in a hollow as much weaker (the ground against the land 250 m round), less so the higher one is.
- **Heard in what grows there** (hearing.ts `placeIn3d`): the soundscape's wind and plant beds as ever (score.ts), the wind theirs, steady
  (`change` none), the plants those of the land's cover under the ear (the 2D biome it is painted after, its season's look: `plantsOf`).
- Measured on the meadow by the gate: 4.5 m/s at the ear, steady; the wind at -34 dB, the grass in it at -44.
- The weather picked still rains.

## The planet's sound from the land round the ear (2026-12-11)

The owner, asked whether the rest of the planet's sound should follow the 3D land too: "Yes, do it".

- **What was wrong**: Play in 3D played the 2D world's own soundscape: on the world tried, its salt flat's water lapping on what is drawn as a
  meadow, its life a salt flat's.
- **Now** (lib/spatial/near.ts `worldNear`, hearing.ts `placeIn3d`): the planet's sound world (its air, its land, its sky), with the life,
  plants, ground and what that ground does of the 2D sound world of the biome the cover under the ear is painted after, in its season's look
  (`coverWorld`); the water a 2D scene stands by (a swamp's or bog's pools, a beach's surf) none; what the whole planet does (its aurora, its
  tremors) the planet's. Under the sea, in a cave, in a room: as it was.
- **The sea's surf from its shore** (hearing.ts `shoreNear`: where the land first goes under the sea's level, 16 ways out to 800 m, looked for
  again each 15 m): as far as the shore is, a line of breakers' spreading (score.ts `shoreNear`: the square root of 40 m over the distance, the
  2D game's beach at 40 m), from its side (`Feature` surf `far`, `side`). Not heard: the world tried has no sea within 6 km of its gate (its
  sea 1 km under it); the surf's rules have tests.
- Measured on the meadow by the gate: its wind, its grass, grasshoppers and bees, its birds singing; no water.
- Not yet: lakes and rivers (water.ts: the land up close's own), each sound from where it is (the surf a line along the shore). Each bird in its own
  patch of the land, each biome round the ear from its side: part 08.

## Next, to build on it

- Every other sound of the place in the scene: the SGC's keyboard where it stands, other players' steps where they are, each thunder from where
  its bolt struck, its roll off the slopes that answer; a waterfall, the surf, a geyser where they are; the weather's water and snow under his
  feet in 3D.
- The soundscape's beds from where they are: the wind round the ear, the sea from its side, the woods from theirs (ambisonic beds turned with
  the head, as Resonance Audio's).
- The land's answers to the thunder taken again as the ear moves (now kept from where the place was first heard).
- A cave's and a room's own walls from their geometry, when there is 3D geometry for them. Till then a gate under the sea or in a cave keeps
  its 2D echo whole in 3D, and the land round the ear answers it too.
- A forest's own echo from the trees round the ear (trunks scatter round 1 kHz: Shelley et al., DAFx-13, T30 1.3 to 1.7 s, yet dry), none
  over a plain or high over the canopy; in 3D a forest world has none for now.
- Hard ground's gain far off (ISO 9613-2: some 1.5 to 2.5 dB past 30 times the heights), the slopes' echoes by their face (rock sends back
  more than grass), the air's highs taken once, not again at the ear (the gate's path has its place's air already).
