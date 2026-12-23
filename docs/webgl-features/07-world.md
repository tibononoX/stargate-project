# Play in 3D's features, 7: everything else the player meets

What the WebGL game does as of 2026-12-21, as a player sees and uses it. Breadth, not depth: a few lines a feature.

Read from: web/src/tuner/camera/ (CameraTrial.tsx, dayClock.ts, planet.ts, world.ts, heavens.ts, galaxySky.ts, aurora.ts, cover.ts, forest.ts, turf.ts,
things.ts, water.ts, nearWater.ts, wetGround.ts, volcanoes.ts, fire.ts, steam.ts, craters.ts, gateWorld.ts, useDialling.ts, voyage.ts, hearing.ts,
torch.ts, Compass.tsx, systemWorlds.ts), web/src/lib/character/, web/src/lib/ambience/, packages/shared/src/weather.ts.

## The world

- **A whole planet**: one walks away from the gate in any direction, endlessly, round the planet. Its land is made from the world's seed, the same for
  every player. Seed 3000 at first; the gate's address leads to others.
- **The land's shape**: continents and seas from its plates, mountains, uplands and hills, valleys; coasts that drop deep at once or stay shallow for
  kilometres. Rocks lie sunk in the ground, a low lip of soil round each.
- **What covers it**: chosen by the climate at each place (warmth and rain through the year, Köppen's classes): forest, jungle, taiga, tundra, plains,
  savanna, heath, desert, beach, polar, and more; the borders ragged; a tree line where the summers are too cold.
- **Water**: seas, lakes and rivers where the rain runs, rivers winding, some braided; salt flats where lakes dry. Wet ground by the water: marsh,
  swamp forest, bog, mangrove, salt marsh, a green ribbon along rivers of dry lands. Wetter ground darker, with a glint.
- **Fire**: live volcanoes with dated lava flows down their flanks, ash round their vents and downwind, lakes of lava in craters, hot springs at their
  foot; steam over the springs, geysers on their own clock, smoke over an erupting crater. Molten rock lights what stands near it.
- **Craters** on every world that keeps them (more on airless ones, fewer where wear removes them), simple bowls to complex ones.
- **Caves**: none found in the 3D land (the sound engine knows caves; the land does not make any). Not sure.
- **What is not seen is not drawn**: things behind hills and thick woods, or out of view, are left out; it is not something a player notices, but it
  sets how far one sees.

## Trees, plants and grass

- **Trees**: many species, each standing where its woods are, drawn every one out to some 10 km, in full near and as simpler pictures farther off.
  Their crowns lit as one mass; the land painted as woods farther off takes their colour.
- **Their year**: leaves open, turn and fall by the warmth and the water where they grow, in each species' own colours; the planet's south half a year
  from its north.
- **Grass**: blades near the eye that bend in the wind and under whoever walks there; farther, painted tufts; everything the colour of its ground.
- **Plants and small things**: bushes, ferns, flowers, berry shrubs, lichen, cushion plants, mushrooms, stumps and dead wood, stones; a rock, a bush or a
  stump at most in each tree's place. Kept off the jumper's parking place.

## Day, night and seasons

- **The clock**: live by default, at 1 times real life: every player sees the same moment, and Earth's sky is the real one now. A day on another world
  lasts in proportion to Earth's.
- **The sky follows from that moment**: the planet turning on its leaning axis and going round its sun in its year, its moons on their own orbits; the
  sun, moons and stars rise and set as they would where one stands. A world locked to its sun keeps the sun where it stands.
- **Paces**: held, 1, 10, 60 or 300 times real life, picked in Options, Debug, World. A day never passes in under 4 s, so light and dark never strobe.
  An hour slider and a day slider (days from today, through its year) set another moment; it goes on from there. Not kept.
- **Seasons**: the sun's path through them, the moons' phases and eclipses, the land in its season's colours, snow lying wherever it is cold enough at
  that moment. A world hardly tilted has no seasons.
- **Through the gate** the moment goes on: the world arrived at shows its own hour.

## Sky and weather

- **The sky's colour** from the world's own air: blue under an Earth's, reddish by day under a Mars-like one, its own twilight, black with no air. The far
  land fades into the sky's colour at the horizon.
- **The sun**: always the scene's light, its shadows; its light broken by tree crowns when it is low behind them (shafts through the gaps).
- **Moons**: lit by the sun, with their phases, at their real size and distance; eclipses. Small moons are lumpy rocks rather than balls.
- **Other planets** of the system: each a world of its own, seen as a dot, a disc, then a ball with its own land and air as one nears it; a giant if
  the gate's world goes round one.
- **Stars**: the galaxy's own, as bright as they are from where the gate's address puts the system, the canon worlds' suns among them; the Milky Way's
  band; the nearer galaxies.
- **Aurora**: round each magnetic pole, brightest on the night side, pushed toward the equator in a storm, by its star's space weather.
- **Clouds and weather**: picked in Options, Debug, World among five (a few clouds, scattered, cloudy, clear, storm with its clouds only); scattered
  clouds at first; `?weather=` asks for any of the game's twelve kinds. Fog and blown dust lie in the air near the ground: in a thick fog the land is
  lost within some 200 m, in a severe dust storm within some 500 m, the sun dimmed through them.
- Not sure: whether rain or snow is drawn falling. Nothing in the 3D view's code was found that draws it; the sound has rain.

## The gate and the DHD

- **The gate** stands on its world with the DHD before it, drawn as the game's own, under that world's sun and air. Each gate has its own point of
  origin, on the ring and on the DHD.
- **Dialling by hand**: the DHD used as part 6 says (F tapped: over its dial; in first person, the symbol in the middle of the view). Its symbols light
  as pressed, the chevrons lock, the red button opens the gate. The address book lists the canon gates. In Options, Debug, World: "Dial the gate" (or
  "Close the gate") dials it by itself, "Back to the gate" puts him back by it.
- **The kawoosh** comes out of the opening gate; standing in it kills him: "The kawoosh caught you. Only your boots would be left.", and he starts again
  before the gate.
- **The event horizon**: rippled where something touches it; its light, with its waves, thrown on the land and on him. Nobody goes in before it is calm.
- **Going through**: walked into, the wormhole's tunnel fills the view while the next world is made behind it, with no loading screen; he walks out of
  the other gate as far aside of its middle as he went in, the gate open behind him some 6 s.
- **The wrong way**: into a wormhole that came from elsewhere, or into the event horizon from behind, is the end of him, said in words.
- Dialling is worked out on the page: nobody else sees it yet.

## Other players

- **None, for now.** Play in 3D runs on its own: the dialling stays on the page, and no other players' characters, names or chat were found in its
  code. (The 2D game shows other players; Play in 3D does not use that part.)

## The character

- **A man by default**, a woman with `?who=woman`: real 3D models with a skeleton, lit as the game lights its characters.
- **Animations** from people's recorded steps: standing, walking, jogging, sprinting, landing, crouching, getting up onto things; his feet placed on the
  ground as it lies. Seated, his pose for a cockpit seat (hands over the desks) or a bench (hands on his lap), set down into it in a moment.
- **His flashlight** on his vest's right shoulder strap (part 6).
- Not sure: the dust, snow puffs and boot prints of the 2D game's character; none are drawn in the 3D view as far as the code shows.

## Sound as the player meets it

- **Through the place**: every sound goes through the world's air (thinner air quieter and duller, none without air but one's own through one's body),
  the sea muffling, the gate room's or a cave's echo; heard from where the camera is, from the way each comes.
- **The planet's sound**: wind, louder through trees; its creatures, choruses (crickets, frogs, an alien world's clicking) and singers (birds, far
  animals), only where its life is complex; water lapping, rivers, the far surf; rain, thunder after its flash, severe storms; vents and lava heard near
  them. Every player on a world hears the same thunder at the same moment.
- **The gate**: its own sounds (dialling, chevrons, the kawoosh, the wormhole) through the place; the wildlife hushed from its first chevron and back a
  minute or two after it is idle, a flurry of wings and alarm calls, the kawoosh's gust.
- **His own**: footsteps by the ground under him (and how wet or cold it is), landings, breath; the flashlight's click.
- **The jumper**: its drive, its lamps coming on stage by stage, its ramp running and its clunk.
- **Options, Sound**: the overall volume, the gate's sounds on or off, the planet's sound on or off and its own volume.

## On the screen besides

- **The compass**: on foot, a band across the top of the view with the cardinal points and degrees, sliding as one turns; a place picked on the map
  shown on it with how far it is.
- **Words in the middle** for what happens: the world's name on arrival, "Land first.", "Step out of the doorway first.", the kawoosh's and the
  wormhole's endings, Supercruise in and out.
- **Key hints** in the bottom right corner, for what can be done here (the DHD, a seat, Supercruise), in the keys of the device last used.
- **A loading bar** while the view is first prepared; nothing is taken from the player until then.
- **Options, Game**: head bob, camera inertia in flight (part 6). **Graphics**: Low, High and Ultra presets, the resolution drawn at, the view's
  width (35 to 95 degrees) and first person's extra width, how far each kind of detail is drawn.
- **Options, Debug** holds the tuners that show inside the game: debug figures in the corner (place, speed, camera, sound, frame rate and its split),
  the world's biomes near one with a click to go to the nearest, the terrain's debug views, and sections for the character, its animations, the camera,
  the controls and the world (seed, time, day, weather), with "Save as new defaults", "Settings as they were" and "Copy my settings". Not sure who
  sees this tab: the code shows it to everyone who opens the game.

## Options in the page's address

Added to the game's address (`?a&b=1`). Most are for tests and pictures.

| Option | What it does |
|---|---|
| `seed=` | another world, by its seed (3000 at first) |
| `body=`, `land=` | start on another planet of the system (its place in the system) or a moon, at a latitude and longitude |
| `at=lat,lon`, `x=`, `z=`, `turn=` | start at that place on the planet, or so far from the gate, facing so |
| `view=` | `near`, `middle`, `far` or `eyes` at the start |
| `who=woman` | play the woman |
| `weather=` | the weather at the start |
| `hour=`, `day=`, `now=`, `moment=` | hold the clock at that hour, day from today, date, or exact moment; `pace=` lets it run from there (1, 10, 60, 300) |
| `jumper` | start behind the puddle jumper's ramp; with `pilot` in its pilot's seat; `aloft=` so many km up, with `orbit=`, `pitch=`, `aim=`, `near=`, `still` |
| `fly=`, `tilt=`, `fov=`, `eyesfov=` | start in the free camera so high, looking so far down, with that view's width |
| `moon=`, `planet=`, `away=`, `phase=`, `back` | start in space by a moon or another planet, for a picture |
| `roam` | the free camera may fly out to other worlds (a tool; in play, they are reached by ship) |
| `dial` | the gate dials by itself as the page opens |
| `still` | the sky's and plants' movement held (also with the system's "reduce motion") |
| `quiet` | the planet's sound off at first |
| `nodebug`, `bare` | no debug figures; no Back button by the DHD |
| `shot`, `timing`, `holes`, `landtrials`, `noaa`, `show=albedo`, `nolandshadow`, `nodes`, `tint`, `grid`, `eye=` | test and debug views (pictures, timings, the terrain's pieces) |

Not settled from the code: whether other worlds than the gate's have the jumper (it is parked by every gate, and none stands on a planet with no gate);
whether rain, snow and the 2D character's traces are drawn; whether caves exist in the 3D land; who may open the Debug tab.
