# Journal

What was done on the rebuild, day by day: the highlights, for the owner to read. Started 2026-12-08 at the owner's request; the first five days
were written from the git history. One entry is added at the end of each day, at the bottom.

A day runs from one morning to the next: work done after midnight belongs to the evening before it.

How to write an entry: what a player or the owner would notice, in plain words, a line each; then problems, decisions and what is still open.
The details are in the plans beside this file and in the commits.

## Thursday 3 December 2026: the rebuild starts, and the planets come alive

- **The whole game rebuilt in one afternoon**: the dialling rules, the database, accounts, the gates run by the server, chat and travel,
  with the live app's gate art, layout and sounds. The old app is kept in `legacy/`.
- **The test site is up**, with a copy of the live site's 235 planets.
- **Real landscapes**: biomes, trees, mountains, day and night, and a planet editor. Gates stand on a platform or sunk in the ground.
- **The first weather**: rain, storms, fog, snow, dust and ash, puddles that fill and dry, snow that settles and melts.
- **The event horizon ripples**, tuned by the owner on its own page, and ripples where it is clicked.
- **In the sky**: gas giants, eclipses and planetshine.
- Also: an Android app, the planet details panel, a search in the address book, the scene viewer.
- **Problem**: a small fix pushed to the live app made the server build it and run out of memory. Questline was down for about 15 minutes.

## Friday 4 December 2026: skies, accounts and speed

- **A believable sun and sky**: the sun and the moons follow real paths, gas giants move and have rings, eclipses dim the day.
- **Alien biomes**, fireflies, and plants that light up at dusk.
- **Accounts**: password recovery by email, admins and a super admin, a full planet editor, one seed of its own for each planet.
- **The legal page**: credits, licences, privacy, terms.
- **Speed**: a frame rate limit, a performance log, a bench to measure every biome, and the night slowdown in Firefox fixed.
- **Into the night**: all the land redone, with new biomes and seasons, drawn by the graphics card.
- Also: the address book redrawn, the site's text in Exo 2, puddles that follow the ground's relief.

## Saturday 5 December 2026: star systems, and the planets are heard

- **Every planet has a real star system**, made from its seed: every kind of star, physically possible orbits, years and seasons.
- **The canon worlds of the series** are in the game, with their own addresses. Very rare gates stand under the sea or in caves.
- **Nearly all the scene is drawn by the graphics card**: sky, ground, weather, gate, and lights that bloom.
- **The planets have their own sound**, all of it made by code: wind, rain, thunder worked out as real thunder is, animals, water, lava, caves,
  the deep sea. The gate is heard through each place's air and echo.
- **Clouds that rise** into towers, lava rivers and lakes, smoke, steam and hot springs.

## Sunday 6 December 2026: weather, the sea, and 21,376 stargates

- **The weather, far deeper**: clouds among the mountains, storms with a strength of their own on each world, lightning in cells, hail, ice and
  floods, plants bending in the wind, skies that light the land at dawn and dusk.
- **The sea**: real waves breaking on the beach, as they are heard to.
- **Hidden worlds**: 21,376 stargates in the Milky Way, found by dialling their address.
- **The star system map**, live, every body clickable; then the **galaxy map** and the **galaxy explorer**.
- **A character to walk about with** (experimental): walking, jumping, climbing, seen by other players, through the gate, with
  footsteps for every ground. The SGC's ramp stands at Earth's gate.
- **The first load no longer freezes**, and the sound costs two to four times less.
- Also: the real Earth and Solar System, the hub with every tool (admins only), the sounds of animals, plants and water all remade.

## Monday 7 December 2026: the DHD, the kawoosh, and light

- **The show's DHD**: as the dialling panel and standing by the gate, its symbols where they are on the prop. Earth dials on the SGC's keyboard.
- **The wormhole opens and closes as in the show**: the flecks, the white, the kawoosh, the closing, timed on the sound and tuned by the owner.
  The kawoosh kills, and leaves only smoking boots.
- **The open event horizon redone** from the show's clips.
- **Our own 3D Stargate**, made by code in one evening, is the game's gate: lit by the suns, the aurora and its own lights, its shadow on the ground. Players
  without the graphics card keep the old drawing.
- **The gate lights what is round it**: the event horizon, the kawoosh and the chevrons, on the land, the ramp and the gate room.
- **The character moves as real people were recorded to**, his feet holding the ground.
- **Violent storms**, with squalls heard coming, and thunder measured on 66 real strikes.
- **The weather forecast and the planet's info** beside the open DHD, which shows only its keys, bigger, in a lower drawer. The planet's name and time are
  small, at the bottom right.
- **Calmer alerts**: a slim strip says what happens at the gate, then moves to the corner. While a gate dials Earth, a red warning light turns in the gate room.
- **Rain, snow and hail cost the graphics card five times less.**
- **Problem**: building the test site froze the server for about 20 minutes, the live site with it. **Solved**: GitHub builds the site now, and the
  server only downloads it.

## Tuesday 8 December 2026: no light from nowhere, and a world to walk in

- **No light comes from nowhere**: nights, caves, the gate and the characters have only what shines there. Moons and a lit gas giant glow through the clouds.
- **A free camera**, as in GTA, on one forest world: walk away from the gate in any direction, in third or first person, or fly. "Play in 3D" on the hub.
- **Its gate dials in 3D**: at its DHD, with its sounds; the wormhole and the kawoosh seen from any side, their light on the grass, the trees and the man; one walks through. The event horizon's tool shows them in 3D too.
- **The man has his own walk, jog and sprint**, from a man's recordings, tuned by the owner; he reacts by himself to slopes, turns and braking, and can't sprint up a steep hill.
- **That world's ground in 3D**: grass in the wind, flowers, ferns, firs, long shadows at sunset, lit as the 2D scene is.
- **"Save as new defaults"** in every editor: no more pasting settings.
- **Planned**: the ground of every world redone in 3D (`docs/GROUND_PLAN.md`).

## Wednesday 9 December 2026: the kawoosh in 3D, after the show

- **The kawoosh matched to the show's clips, from every side**: a steel blue cloud, pale on top, boiling all along. No two alike: each more or less spiky, up to the
  owner's numbers.
- **Deep water behind it**: churning foam, there from the moment the disc is white until it calms, in the 2D game too. The stretched "fabric" is gone.
- **The event horizon is a real surface in 3D**: pulled out into the kawoosh, springing back, its ripples standing on it. Once calm, it is a little see-through from
  behind, and its back kills whoever walks into it.
- **One smooth movement**, out, to a stop and back in, on the owner's new timings.
- **In its tool**: the 3D view, the deep water's moments on the sound's spectrum, five kawooshes side by side to tune the spikes.
- **Kept for later**: the movie's whirlpool out of the back of the gate, made and switched off; a gate open to P3W-451's black hole, in the backlog.
- **Problem**: the owner's graphics card froze during a test of the kawoosh, most likely because of it, and the PC had to be restarted. **Solved**: only the part of
  it that shows is coloured now, and its tool draws nothing while a moment is held.
- **Pushed** to the test site, with the 3D world and its gate.
- **The DHD from its side**, after the owner's photographs of the prop and its bare casting: a curved dish rolling over at the back, the arms standing free of it,
  level with the rim. The front, which the owner calls perfect, barely changed.
- **The 3D game lighter**: the kawoosh up to 30 % cheaper for the graphics card, the same picture.
- **The first planet, whole**: the 3D forest world is now a planet at its real size. One flies from the gate out into space and back without a cut: continents,
  seas, deserts, ice, clouds, its blue limb, night on its far side, its three moons as near as one likes, the light worked out from the 2D sky's own air.
- **Planned**: richer biomes, weather and clouds in 3D, land made as one travels (`docs/GROUND_PLAN.md`), with a graphics budget for keeping 60 frames a second.
- **Two studies in their own sessions**: story ideas from SG-1's transcripts (not in the game yet: still on their own branch), and rules for realistic terrain
  from geology.
- **Terrain from geology**: the terrain rules were merged. Every world now has a crust type (moving plates only where there is water), rocks its crust can
  make, mountains as high as its gravity allows, and a real spin. The 3D planet's land now comes from them: frozen plates with mountain ranges where they
  meet, continents with their own coasts, hot-spot volcanoes, seas filled from the world's water, rain belts and rain shadows. Its biomes (ice, tundra,
  taiga, forest, steppe, savanna, jungle, desert) follow the warmth and the rain. The trial's hand-made land is gone; the gate stands on the planet's own
  ground, placed where it is as warm as its 2D scene and facing what that scene shows.
- **Star system viewer**, a new tool on the hub: any seed's planet, step by step as it is made, from its stars to its gate: its body cut in two, its plates
  and how they move, where they meet, its continents, its relief and volcanoes, its sea, its mountains, its warmth, its rain, its biomes, and what the gate's
  view looks at. Each map flat or as a globe to turn, what is under the pointer, and the numbers that made it.
- **Finer land in 3D**: the planet's map has four finer levels round wherever one is, down to cells of half a km (from 114 km), made tile by tile in the
  background as one flies: coasts with their own bays, rift valleys and island arcs as narrow as they are, uplands with bare tops along their ridges. The whole
  map is now made in the background too, so the page no longer freezes as it opens. The star system viewer zooms into the same levels.
- **The terrain plan**: the terrain session's new research (mountain ranges, deep time, rivers, lakes) is turned into a plan in eight phases
  (docs/TERRAIN_PLAN.md). Phase 1 done: every world now has a history (a warm age, an ice age or frozen for good; its ice ages, stronger without a big
  moon; how far its sea fell; its seas high or low over millions of years) and its tides, shown in the star system viewer.
- **The terrain research's update merged**: the owner's decisions (the planet made first and the gate placed on it as it is, relief real from space
  too, rivers in one good pass). The 3D globe no longer draws slopes steeper from space. Phase 2 done: mountain ranges are wedges, steep towards
  their trench or the plate that dives, gentle behind; where a world had ice ages its glaciers wore its ranges down to near their old snow line;
  more rain falls up a range.
- **Phase 3 done, the planet's water**: every world's rain now runs off its land into rivers, down to the sea or into lakes. Lakes stay where their
  basin keeps them full, and fill with the rock their rivers bring until they are plains; where the air dries them they shrink into salt lakes and
  salt flats; about a fifth of a world's land drains to no sea, as on Earth. Rift valleys hold chains of lakes. Seen in the star system viewer's new
  step, "Its rivers and lakes"; drawn in 3D in a later phase.
- **Phase 4 done, valleys**: rivers now join one another as they run downhill, and each one's bed is laid from its mouth up by how rivers really
  wear their way down; its valley is cut into the finer land along it, with its tributaries at two smaller scales, so ranges are cut into valleys
  and ridges. After an ice age, river mouths drowned by the rising sea become long inlets (rias), and fjords where glaciers carved them, unless the
  river has filled them since. Seen in the star system viewer's new step, "Its valleys".
- **The free camera, free**: in "Play in 3D" the flying camera is no longer tied to the planet: it turns about itself, rolls, looks any way (over
  the top too) and goes straight wherever it looks; its view narrows to a telescope's or widens to a fish-eye's on the controller's cross (+ and −
  on the keyboard), its speed on the triggers; staying over the ground, slowing near it and keeping level with the land can each be turned off.
- **Phase 5 done, water in 3D**: the planet's lakes, rivers, salt lakes and salt flats are drawn in "Play in 3D", far off and from space, the
  rivers as wide as they really are; measured, it costs nothing that shows.
- **Phase 6 done, the gate placed**: the planet is made first, then its gate is drawn among the places it can stand, likelier where people could
  live and by water; its biome, latitude and sky are its place's. In "Play in 3D" it moved from 54.6° S to a forest at 8° S, by water. No more
  rise or clearing round it: its own ground is kept within 3.5°, as the owner asked, and nothing stands in front where the kawoosh comes out.
  A first try evened the ground round the gate out to nothing and sank it into a 12 m pit; the owner saw it, and it was fixed the same day.
- **Phase 7 done, rivers' and lakes' shapes**: rivers meander, braid over gravel, run straight through rock or in several channels, by their
  slope, their water and whether plants hold their banks; big ones end in deltas (the river's, the waves' or the tides') or drowned estuaries;
  fans spread at range fronts; lake districts where the ice sheets lay and on thawing frozen ground. Seen in the star system viewer.
- **The climate map, from the new research**: each planet's warmth and rain are now worked out place by place over its year: its seasons milder
  by the sea and harsher inland, its winds and storm belts from its spin (reversed on a world turning backwards), cold foggy coasts, monsoons,
  rain carried in from the sea and lost over land and behind ranges. Each place gets one of Köppen's climates, and the 3D planet's deserts,
  steppes, forests and jungles follow them; the star system viewer shows them in "Its climate".
- **The rain reworked**: the owner asked whether the rain map was right; measured against Earth's it was not: its dry belt far too dry and the
  same all round the planet, its continents hardly drying inland. Now each ocean has its subtropical high, dry on its east side and wet on its
  west, so deserts lie on west coasts and in the interiors while east coasts are wet; monsoons come in from the sea, west coasts get mild
  winters and dry summers, storms bring rain to any coast, and equatorial forests keep their rain far inland.
- **Two tools where there was one, and a tidier hub**: the star system viewer now shows only the star system, as the game's map has it; the gate's
  world's card opens the new 3D planet viewer, which shows its 3D map step by step and lets every number it is made from be set by hand (its size,
  spin, tilt, orbit, sunlight, air, warmth, water, age, ice ages), in the 2D viewer's look, to test the generation. Both have buttons back. The hub
  was regrouped from the galaxy down to one scene, every tool a card of the same size, each description two lines at most.
- **Sea ice that follows the currents**: the owner found the frozen seas' edge far too straight; the sea's warmth went by latitude alone. Now each
  ocean's gyres warm and chill its sides (open water far north on its east, as off Norway; ice far south on its west, as off Labrador) and its
  currents meander, so the edge wanders over some 15° of latitude.
- **The tests twice as fast**: the whole check, run as one, from some 50 s to under 30, every test kept: sounds made once per file, loops checked
  once at their worst, a password hashed once.
- **Volcanoes from the research**: the new research on volcanoes merged, and the planet's volcanoes redone by it: some 45 hot spots on an Earth,
  each a chain carried off by its plate and worn as it ages, calderas on continents, an Iceland on a ridge; a volcano every some 40 km along the
  arcs, seamounts on the sea floors; giants on a bulge where the crust never moves (Mars), great low shields where it floods over (Venus), flat
  calderas everywhere on a world of lava (Io). They now stand over the land the glaciers and rivers wore, where they had been shaved off.
- **The 3D planet viewer mended and quicker**: its finer levels asked for whole (tiles had been left out between the few ways it asked about, and
  once its slots were full no more came), read seamlessly across the cube's faces, no longer laying low coasts in squares (whole-metre heights
  and a noise square to the cube's faces), river mouths' edges soft to the cells that read them; its map drawn a few rows a frame so the page never
  waits, small while turned; its globe round whatever the window, the wheel zooming towards the pointer, a scale, a double click to centre.
- **The planet from space**: the 3D planet viewer's seventeenth and last step shows the planet's own ground colours, all of it, as the 3D world paints
  them from its biomes (its plants coloured by their star, its sea by its depth, its ice and snow), no light or air, finer as it is zoomed.
- **The planet's ground baked**: the 3D planet viewer's From space is now a texture of the whole planet, 1,024 texels a face, made once a world from
  every one of its level-1 tiles by up to six workers (some 7.5 s, the page free), as the 3D world draws its land from space, its coasts and snow lines
  crisp and a texel wide, with smaller copies of it for further off; nearer, the finer levels over it. Deep straits no longer freeze (in the 3D world
  too). The viewer's numbers now take effect on Apply, which bakes the ground again.
- **The finer levels on the graphics card**: each tile's 4,356 cells are now worked out by a shader, rule for rule as the processor's loop, from
  short lists the processor still makes (which rivers, streams, volcanoes and mouths reach the tile); read back as the same arrays, so nothing
  that uses them changed. 2.5 to 10 ms a tile against 55 to 90; the two agree to millimetres on average (docs/GPU_TERRAIN_PLAN.md).
- **The marks of deep time** (terrain phase 8): what a world's past climates left on it, each only where its conditions meet: terraces up its
  valleys' sides, raised beaches where its ice lay, old shorelines round its salt lakes, loess downwind of its old ice and its deserts, inselbergs on
  its old warm continents, canyons where a river can cut deep through a dry plateau, a dried sea's gorges, megafloods' scablands. Worked out with the
  first level, drawn by the finer ones on the graphics card and the processor by the same rules; the 3D planet viewer's step 15, "Its deep time".
- **The card's tiles in Floorp**: the viewer "became very slow since the gpu migration": Firefox compiled the tiles' program seven times a world
  (7.4 s each) on the thread that draws its canvases. Now one canvas and one program a worker for every planet, the map's worker kept from one world
  to the next, the program never waited for and 3.1 s to compile, the baked ground's workers on the processor where the browser cannot compile aside.
- **Floorp itself run from here**: "still works on the CPU in Floorp?" It did: run in Floorp (its own profile, no window, as the benches do), the
  six bake workers were still compiling the program, and it was compiled a second time at its first draw. Now one card a page there, which the
  baked ground asks for its tiles, and one picture a draw: three worlds in 20 s where they took 58, as in Chrome; every tile the card's once its
  program is there (7 to 9 s after the page opens, the processor's meanwhile).
