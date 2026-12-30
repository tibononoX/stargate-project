# The ground, redone (asked for by the owner, 2026-12-08)

"A whole redo of the ground, to put it up to date with the graphics, sounds etc. We'll need new assets, more detail and coherence, generation driven
procedurally by real data and a believable ground in our art style."

**Not started.** The owner, 2026-12-08: "Go 3D, add it to the plan but don't start any work yet". Every phase waits for their OK, the first one too.

**Tried in the free camera's trial** (the owner's request, 2026-12-08: "improve the ground a lot now, and the lighting, to make it on par with the 2d version"; `web/src/tuner/camera/`, one forest world in its summer, nothing of it
in the game): `turf.ts` (what the ground is at each place, one answer for its pixels and its blades; grass bending in the wind and underfoot), `things.ts` (firs, trees, ferns, flowers, mushrooms, stones, logs, made by code, rougher
far off), `light.ts` (the 2D land's light shared between the sun or a moon and the sky; stone and people shaded by the game's own rules, the sky's blue as low as the 2D shows it, the sun's glare in the air), shadows near and far, the clouds' drifting over the land. Phase 0 can start from it.
**Its cost** (the owner's request, 2026-12-08: "optimize ... without sacrificing visual quality"; an RTX 4060 Ti, 1920 x 1080, a frame): 8 to 12 ms down to 1.5 to 2.6, the same picture. Only what the eye sees is drawn (`cull.ts`), each kind by a
program of its own, the air and the clouds' shadows worked out at the corners; the near and far shadows kept until one has gone some way, whoever walks in a map of their own; the sky's clouds a strip a beat (`lib/glDecks.ts` `strips`), only the half one sees.

## What was chosen (the owner, 2026-12-08)

- **3D assets, made by our own code**, as the gate, the DHD and the characters are: lit and shadowed for real, walked round. Not flat drawings done again.
- Driven by real data, in the game's look as it is now (LOOK_RULES.md), never photographic.

The rest of this plan is a proposal until they say so.

## What is wrong today (looked at on twelve real worlds, clear weather, 2026-12-08)

- One flat colour with bits scattered on it: its patches are the same small dashes on every world, whatever they are meant to be.
- It is flat: `lib/puddles.ts` gives it hollows, but only the water knows. No sun on its slopes, nothing lies in them.
- What stands on it doesn't belong to it: trees and boulders cast no shadow, beside a gate and a DHD that do.
- A hard line where the near ground meets the land behind (tundra and volcanic worlds the worst).
- A list by biome (`lib/mount.ts` `groundDetails`), not a consequence of the world; and the picture, the steps, the rain's sound, the puddles and the
  prints each have their own idea of what is there (docs/GROUNDS.md, "What else the code knows of the ground").

## The idea: one ground, in metres

Pure and from the seed, the same for every player. Anything asks one question, "what is the ground at this point?", and gets one answer: its height and
slope, what it is made of, how wet it is, what lies and grows there. The scene, the sound, the feet, the prints and the weather all read it.

What a ground says of itself is docs/GROUNDS.md's last proposal: hardness, loose or whole, water, traces, grip, how it sounds, how it looks, where it belongs.

### From what the world already is

Nothing new is invented about a planet. Its bedrock, warmth, year, rain, wind, gravity, air, age and life are simulated already; the ground follows from them, by
real soil science and geology. Each figure's source is written down in the code or here when its phase is done.

| What | Follows from |
|---|---|
| Soil: its kind, depth, colour | bedrock, warmth, rain, age, life (iron red where it is hot and wet, pale where it is leached, dark where things rot slowly) |
| Slopes | how steep loose sand, scree or earth can lie; frost, water and wind wearing them |
| Stones | size and shape by rock and what broke them: slabs of slate, rounded granite, basalt columns, river pebbles, frost-shattered blocks |
| Water's way | rain and relief: where it gathers, and so mud, moss, reeds, salt left behind |
| Patterns | cracked mud, frost polygons, dune ripples across the wind, desert pavement, roots and litter under trees |
| What grows, and where | light, water and soil at each spot; only where life is possible (the owner's rule) |

## The phases

0. **The sample: a forest clearing**, whole (relief, materials, 3D assets, light, shadows), on a page of its own on the hub, beside today's. The owner judges the
   style there. No world changes before that.
1. **The model**: relief, materials, water's way, what lies and grows where; a map view to check it on many worlds at once. Tests: the same for everyone, believable
   limits (no slope steeper than its material holds, no moss on a dry world).
2. **The surface**: the ground as a mesh in the scene's own perspective (`lib/character/ground.ts`), each material in a few flat tones with its own pattern; its relief lit by
   the suns, the moons, the aurora, the gate and **the lava** (which lights nothing round it today); joined to the land behind without a line.
3. **The assets**: stones by rock, logs, stumps, roots, litter, grasses, ferns, shrubs, the alien worlds' own; each grown or broken from a seed, so that no two are the same;
   nearer ones in more detail; their shadows under every sun and moon. Then the trees round the gate.
4. **The weather on it**: puddles, floods, snow, ice, hail, wet and dust on the same relief, snow gathering on and behind things; plants bending in the wind as now.
5. **The sound and the feet**: steps, rain, hail and wind by what is really there, patch by patch, through the place as every sound is; feet on the slopes, prints as deep as the ground is
   soft; the missing grounds made (GROUNDS.md: needles, peat, lava crust, sinter, shells, wood).
6. **Every biome**, a few at a time, each in all its looks and seasons, shown to the owner first; then the caves and the sea's floor.

## Never a downgrade (the owner, 2026-12-08)

"We'll need to make sure it won't be a downgrade, current weather features should work or be reworked to match the new ground." A biome only gets the new ground once
everything below works on it, as well as today or better, compared side by side on the same worlds at the same moments (a page of the hub). Until then it keeps today's.

- **Rain**: drops, splashes, spray, the wet ground darker and glossy, drying by the sun, the wind and the air.
- **Standing water**: puddles filling from the lowest hollows, their rings under the rain, a mirror in a dead calm, ruffled by the wind, blown away by a hurricane, soaking away by what the ground is; floods.
- **Cold**: puddles freezing from their shores in, snow settling, piling on things and melting by the heat it gets, hail lying, a spring thaw's last patches.
- **Wind**: gusts crossing the view as fronts, every plant bending by its own build, dust, sand, ash and debris blown past, heard where they are seen.
- **Light**: the low sun's colours, the clouds' shadows, lightning, aurorae, eclipses, the gate's light and its waves, lit chevrons, fireflies and plants that glow.
- **The land's own**: hot springs, geysers, smoke, lava channels and lakes, the beach and its waves, caves, the sea's floor, seasons turning one into the next.
- **The rest**: the character's prints, dust and splashes, what it bumps into, the gate's shadow, the sounds of each ground, the weather by hand in the viewer.

## The gate in the free camera's world (2026-12-08 and 09)

Dialled by hand at its DHD (F, or X; since 2026-12-12, docs/DHD_PLAN.md, "Used by hand in Play in 3D"), by the game's rules (`web/src/tuner/dialler.ts`) with its sounds, quieter from afar. `web/src/tuner/camera/gateWorld.ts` draws it with the game's own programs for the gate, the DHD, the
event horizon and the kawoosh (their `...Sources(elsewhere)`), under this world's sun, shadows and air; the kawoosh in a picture of its own, its outline blurred as the game's; their light is `lib/glSpill.ts`'s at each place
(`glsl.ts`), and whoever walks hides some of it. Nothing of it is worked out while the gate is dark. One goes in from the front once it is calm, and travels to the world dialled (since 2026-12-12, docs/WORMHOLE_PLAN.md); the kawoosh
puts one back at the start. `Kawoosh.tsx`: the same in the event horizon's tool ("In 3D"), with its sliders: one set of numbers for the 2D game and the 3D.

Since 2026-12-09, after the owner's clips of the show: the event horizon is a real sheet there (`SHEET`), drawn out to the kawoosh, springing back, its ripples standing on it; open and calm, it is a little
see-through from behind, and going in that way kills. The kawoosh looks the same from every side, its foot the event horizon's own water drawn out; it is drawn in two passes (the owner's graphics card froze:
never again all its layers in colour). The whirlpool out of the back of the gate is made and switched off. At 1600 x 900, a frame: 1.4 ms walking, some 2 with the gate open and calm, 3 to 4.5 with the kawoosh out (it was 3.3 to 6.4; the owner's request: the same picture for less):
its bubbles drawn the nearest first, the calm surface not worked out under the deep water, only what is near enough to hide the gate's lights drawn again for them.

## What must hold

- A world keeps its biome, its seed, its gate, its platform and its DHD's place; its stones and plants move.
- The owner's rules: believable, varied by seed; in the game's look as it is now, never photographic, never marbled; no flat ovals, no repeated balls, no ruled flat bottoms, nothing standing on something else;
  no buildings or ruins (the civilisation layer's); no light that comes from nowhere; a biome shown in one season is shown in all of them.
- The way from the gate and to the DHD stays clear, and what the character bumps into is what one sees.
- **In Chromium browsers only, for now** (the owner, 2026-12-14: "We're dropping firefox support for now"): Firefox and its forks (Floorp, LibreWolf) get a page saying so and
  naming Chrome, Edge, Brave, Opera, Vivaldi, before anything is made (tuner/camera/firefox.tsx, test/firefox.test.ts). Its Firefox workarounds stay in the code; none are needed of new work.
- WebGL only, no new dependency, our own models (never copied or measured from anyone's). Players without the graphics card keep today's ground, as they keep the old gate.
- **Its cost is measured at every phase** on the bench, against today's ground, on the owner's machine and a small screen; the limit is set with the owner at the sample. Built in a worker, so that
  arriving on a world never freezes the page.

## The first planet, whole (the owner, 2026-12-09: "build me the 1st planet then, I want to be able to take the freecam out in space, and see realistic light, like we do on the 2d sky so far")

The free camera's world is now its planet, 7,589 km in radius as its seed has it, flown over and out into space without a cut (G, then up; ?fly=400000&tilt=60, ?moon=1).
- **One land**: the trial's flat land laid on the sphere, as far from the gate and the same way round (`globe.ts` `wayTo`, `flatAt`); the gate's country as it was out to some 200 km (trees,
  grass), then the planet's own: continents and seas, the other side of the world under water, mountains where it is mountainous, climates by latitude, warmth and rain (forest, meadows, desert,
  tundra, ice, sea ice). The same in the far land's mesh and in the sky's shader beyond it (`globeGlsl.ts`): seen from the ground or from orbit, the same mountains.
- **Its air**: the 2D sky's own optics (lib/atmosphere.ts `optics`) spread over its height by its scale height (7.4 km), the light that crosses it worked out step by step, the sun's left at each height
  in a table; its blue limb, its sunsets from above, the planet's shadow at night; the light on the ground by the sun's height as the 2D scene has it near the ground, as it is out in space.
- **Its sky**: elsewhere on the planet it is another hour, the sky and the light worked out again as one flies; the sun and the moons as big as the 2D sky has them near the ground, shrinking to their
  real size as one rises; its three moons where they are, lit by the sun, cratered, as near as one likes.
- **Its cost** on the owner's card at 1920 x 1080: on the ground as before; 2.2 ms at 3 km, 4.3 at 40 km, 3.4 at 600 km, 1.2 from far out (each pixel stops being worked out once its finer
  sizes can no longer change it).
- **Not yet**: land made piece by piece far from the gate (one flies over its shape and colours only, not under 400 m), its clouds in 3D (seen from below they are still the 2D sky's, from above a
  layer of their own), cities, rivers, the neighbour planets and the other stars of its system, the gas giant some worlds have. The mountains near the gate were made broader from above (a massif
  under their crests).

## Its land from its geology (the owner, 2026-12-09: "realistic terrain formations, and realistic biome repartition, deduced from real parameters ... keep the planet static"; then "just drop the original test map and let the new planet map generate the terrain"; "you can move the gate anywhere, your focus is realistic terrain")

The planet's land is worked out from its own data (docs/TERRAIN_RULES.md, shared `geology.ts`), once, in `globeMap.ts`: a map of six faces, 96 cells square (some 120 km a cell on the
trial's world), half a second in a worker as the page opens (`mapWorker.ts`). Nothing moves: its plates are frozen where they are.
- **Plates** (TERRAIN_RULES 2.5 to 2.7): as many as its size makes, each a region of the sphere round a seeded point, its edges never straight, each turning round its own pole. Where two push
  together, a cordillera on a continent's coast, the highest range and its plateau where two continents meet, a trench and an arc of volcanic islands between two oceans; where they part, a ridge
  in the ocean, a rift valley in a continent; old worn ranges across the continents' insides. Continents on some of the plates, as much crust as its age has grown (`continentShare`), their coasts
  their own (bays, peninsulas, islands of old crust out at sea), never cut to a plate's edge. Ocean floors deepen away from the ridges where they were made. A world without plates has one crust,
  broad swells and basins.
- **Heights by its gravity** (`peakHeight`: 1 over g), its hot spots' volcanoes as high as `shieldHeight` lets them, with the older, worn ones its plate carried off; its **sea** fills the lowest
  of its land until it covers its share (`seaShare`).
- **Its climate**: the warmth by latitude and the tilt (`gateTemperature`), cooler with height by its own lapse rate; its rain in belts by its spin and size (the tropics' cell, its desert belt,
  the storms of the middle latitudes, dry poles), less inland, more on the slopes the wind climbs, little behind them. Snow, sea ice and the tree line by the summer's warmth (the further from
  the equator, the more the seasons swing).
- **Its biomes, quickly**: a few flat tones by warmth and rain: ice, tundra, taiga, woods and meadows, steppe, savanna, jungle, desert; bare rock and snow up its mountains.
- **Its ground everywhere** (`land.ts` `farHeight`, `globeGlsl.ts` `highAt` and `overAt`: the same): the map's height, its rolling uplands and lowlands over tens of km (`midAt`; less of
  them and of its hills towards its sea's level since 2026-12-12: its coasts are its map's, TERRAIN_RULES 2.14), uplands cut into hills and valleys here and there and the higher they stand (`ruggedAt`), its ranges' crests where its map has ranges, its hills; the gate on
  its land as it is, its own ground flat within 1° (TERRAIN_PLAN phase 6; 3.5° until 2026-12-10). The trial's own land (its valley and massifs) is gone: the trees and the grass stand on the planet's ground,
  none under its sea, as its gate's climate grows them.
- **The woods, one pattern from space to the gate** (the owner, 2026-12-10, a video coming down from high up: "improving the LOD transitions"). The near
  land's groves (38 and 15 m), the far land's woods (420 and 150 m, from 1.5 to 2.6 km off) and the planet's were three patterns, one swapped for the
  next as one came down. Now one (turf.ts `woodsAt`, land.ts `wood`, the trees too): wooded country over hundreds of metres, groves and glades in it,
  each lost as it grows too small to see into how much of the land it covers (`WOODS_COVER`, measured), so the woods seen from 3 km are those one
  comes down into; the same share of the land wooded as before (0.72). Still seen in that video, not yet mended: the near woods' brown floor under
  their trees against the far woods' green tops, from the air (waits for the trees' own style: docs/BACKLOG.md). The whole view greying for 0.7 s on
  the way down was the land's relief going at 3,000 m: a bug, its depth test on only with its shadows, mended (docs/PLANET_TERRAIN_PLAN.md phase 0);
  the land as one surface from orbit to the ground is that plan's.
- **How far the land is detailed, by hand** (the owner, 2026-12-10: sliders for its levels of detail; detail.ts, Play in 3D's panel, Graphics):
  its near land's reach (200 m to 2 km; its fine ground's fade, the far trees' handover, the far mesh left out and sunk under it all following:
  `nearOf`), its grass's (30 m to 1 km: past 56 m in rings each twice as far out, of cells twice as big, a few
  tufts each where they stand, their blades wider: as many cells to a ring, turf.ts `ringOf`), its terrain detail, its map's finer levels' (half to twice their own 40 cells; from as high as their own, `SEEN` by their
  cells). Their tiles' slots 128 (were 48: 45 wanted at a cube's corner already); and a tile still wanted is never given up for one wanted less
  (lod.ts `add`: before, one coming later took its slot, and the near land there waited till one had moved on). Saved with the camera's numbers.
- **Finer levels round where one is** (the owner, 2026-12-09: "can we get higher resolutions, aka LOD levels? The current one would be one of the low LODs"; `lod.ts`):
  four more, each cell a quarter of the last's side (some 30, 7, 1.9 and 0.5 km), each reaching 40 of its cells round the eye, all of it within half of that, fading out
  past it, and gone from high up once its cells are smaller than a pixel. Tile by tile (64 cells a side), made in the worker as they are needed, some 20 ms each:
  each cell worked out from the whole planet's plan as the first level's are (its plates and their edges, its continents, its ranges, its volcanoes, its warmth by
  latitude and height), its noises finer as its cells are; its rain the first level's, but for its own height on the slopes the wind climbs. A tile's numbers are the
  same whichever tiles are there: the land under one's feet never changes once made, and nothing is made there (a piece of ground, its trees) until its levels are
  all there. The shaders read them by the same rule as the land's own heights (`globeGlsl.ts` mapAt). The 96 cells are kept for the whole planet, its first level.
  Its cost: about a quarter of a millisecond at 40 km up, nearly one at 3 km, none on the ground.
- **Each step seen** (the owner, 2026-12-09: "a star system viewer ... so I can visualize each things that made the planet"): the star system viewer (/tools/system, src/tuner/system/) shows any
  seed's planet as it is made, its star system, its body, its plates, where they meet, its continents, its relief and volcanoes, its sea, its mountains, its warmth, its rain, its biomes, its
  gate and what its view looks at; flat or as a globe, what is under the pointer, the numbers behind each step (`globeMap.ts` `globeSteps`: what the map was made of).
- **The gate placed** (TERRAIN_RULES section 0; place.ts `placeGate`, TERRAIN_PLAN phase 6): drawn among the places it can stand, its biome and latitude its place's, its view any way
  round; its sky turned with it (world.ts `faceTo`).
- **Its cost** on the owner's card at 1920 x 1080: on the ground as before (1.7 ms); 2.5 ms at 3 km, 5.6 at 40 km (was 2.2 and 4.3): the map read a little aside, its uplands; 144 frames a second
  from 600 km.
- **Not yet**: ranges along their belts (their crests are the same every way), rivers, lakes in hollows, dunes, craters, volcanoes drawn as cones, locked worlds' rings, the 2D scene reading
  the map; another world than the trial's.

## What the 3D world is to become (the owner, 2026-12-09: "we'll come to that"; nothing started)

- **Biomes far richer** than today's, in 3D.
- **The weather in 3D**, changing as the game's does.
- **Clouds in 3D**, perhaps volumetric: the ones the game has, with their effects, drawn as volumes.
- **The land streamed** round whoever travels, over a whole planet of several biomes, made from its seed.

**The room for it**, proposed: 60 frames a second, always, at 10 ms of the owner's card a frame at most (an RTX 4060 Ti, 1600 x 900), the rest kept for the browser and for peaks. Counted with the
kawoosh out, close up, the dearest moment:

| Part | ms a frame |
|---|---|
| What is there today, without its clouds | 4 |
| Clouds in 3D, in place of today's 0.5 | 1.5 |
| Biomes: more plants, kinds of ground, relief | 1.5 |
| Weather: rain, snow, fog, wet ground | 1 |
| Finer light and contact shadows | 1 |
| Kept free | 1 |

Streaming costs the card next to nothing: its risk is a frame held up while land is made. The trial already makes its land piece by piece (40 m, up to 270 m off), but on the page's own thread,
2 ms a beat: to be made in a worker. Proposed first, before any of it: quality levels, so that weaker machines keep up, and a try on an ordinary laptop.

## Not settled

- **Leaving the gate, one day** (the owner's plans, 2026-12-08, undecided: walking further, planets of several biomes at real latitudes and longitudes). Proposed, whatever is chosen: the ground is worked out from a
  place on the globe (latitude, longitude, then metres east and north), the gate being one such place, never from the screen.
- How far the new ground goes: proposed, from the viewer to where the first range begins (some 60 m), the land behind kept as it is.
- The trees round the gate: in phase 3, or a step of their own.
- What an older phone gets: fewer things, or today's ground.
