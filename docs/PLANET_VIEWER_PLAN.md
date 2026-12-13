# The star system viewer and the 3D planet viewer

The owner's request (2026-12-09): "The star system viewer should just let you see the star system, and when clicking on a planet, besides giving you
some info, should give you the option to open the 3D Planet Viewer (the current planet info tool we have, as a separate tool, which should have
options to edit the variables, much like the 2D version)."

Today one tool, /tools/system (web/system.html, src/tuner/system/), shows a seed's star system as its first step, then the planet step by step as it
is made (its body, plates, continents, history, sea, mountains, warmth, rain, climate, rivers, valleys, shapes, biomes, gate). It becomes two tools,
each on the hub (web/src/hub/tools.ts), admins only, its code in assets/tools, nothing kept in the browser (what is shown is in the address).

## Phase 1: two tools (done 2026-12-09)

- **The star system viewer** (/tools/system, as today): a seed box (and "Another", "The 3D world"), the game's star map (features/StarMap.tsx)
  filling the page, nothing else. Clicking a body gives its card, as in the game (lib/starMapCards.ts); the gate's world's card has a button, "Open in
  the 3D planet viewer" (a new StarMap prop for what a card adds, used by this tool only: the game's map unchanged).
- **The 3D planet viewer** (/tools/planet3d, web/planet3d.html, src/tuner/planet3d/): the steps of today's tool but its star system (the body,
  then the planet as it is made, to the gate), with their maps flat or on a globe, the finer levels zoomed in, what is under the pointer, the
  numbers; ?seed=&step=&view= as today. A link back to its star system. The making moves off the page's thread into the map's worker
  (camera/mapWorker.ts, made.ts `madeOf`): with edits it is made again each time, some 0.5 to 1 s.
- The hub's two lines; CLAUDE.md's notes; test/hub.test.ts and test/systemViewer.test.ts follow.
- **Both tools have their way back** (the owner's request, 2026-12-09: "buttons to go back one menu, including going back to the tool hub"):
  the star system viewer "‹ Tools", the 3D planet viewer "‹ Its star system" and "Tools" (src/tuner/system/Back.tsx).
- **The hub reorganised** with them (the owner's request, 2026-12-09: "more visually coherent ... trim overly long descriptions to not go more
  than 2 lines"): its groups the game, worlds (from the galaxy down to one scene), sky, sea and sun, the gate, characters and sound, measure; every
  tool a card of the same size; each description two lines at most (`ABOUT` characters in hub/tools.ts, test/hub.test.ts).

## Phase 2: its variables, by hand (done 2026-12-09)

The owner's answers (2026-12-09): the gate's world only (the other planets later); its variables "following the 2D viewer's visuals and UI, but
only modifiable the information relevant to our current planet generation system, gas giant etc shouldn't be part of it. Include only the necessary
stuff for 3D planet generation, like tilt, rotation speed etc, so I can test the generation algorithm with manual parameters".

- A panel in the 2D viewer's look (features/world/controls.tsx: `Group`, `Pick`, `Slider`, `SeedRow`; world.css), each control a number the
  3D planet is made from, "as drawn" (its seed's) until moved, the edited ones marked as the planet editor marks them (made into the planet on Apply
  since phase 5):
  - **Its body**: its size (Earth radii: its gravity, how high its ranges stand, its air's scale height), its life (none, microbial, complex:
    whether plants hold its banks and carry its rain), how its crust moves (plates, a lid, ...: geology.ts `regimeOf`'s kinds).
  - **Its spin and orbit**: its day (hours), backwards or not, its axis's tilt, its orbit's eccentricity.
  - **Its warmth and air**: its sunlight (Earth's), its air's pressure, its mean warmth (as they make it, or by hand).
  - **Its water and its age**: its water (an even layer, km: Earth's 2.6), its star's age (its continents' share, its inner heat), its ice
    ages (none, mild, strong), its seas' long phase (high, low).
- Each change remakes the planet from those numbers 0.6 s after the last one (on the page, as before; its finer levels in the worker, which takes
  them too), the step and view shown kept; "Back to its seed's" undoes them all; the numbers are in the address, so a world made by hand can be
  shared. Nothing kept in the browser but which of its panel's groups are open (`sectionsOpen`, as every panel's).
- The generation takes them as overrides of its draws (globeMap.ts and its parts take a `Tuning`; the game and Play in 3D never pass one).
- Each control's "?" says what it does to the 3D planet (the help tips' rule); test/tips.test.ts follows.

## Phase 3: its look, its speed, its finer levels mended (done 2026-12-09)

The owner (2026-12-09): "improve the UX of the planet viewer, optimize it as much as you can, and fix the LOD issues"; then, with a picture of a
coast broken into squares, "fix this grid pattern too".

- **Its finer levels** (camera/lod.ts, the game's Play in 3D too):
  - Every tile that reaches into a level's reach is asked for (`wanted`): it asked for those under 25 ways round its focus, and the tiles between
    them were left out, the coarser level showing through with straight edges.
  - A tile shown at once (`-Infinity`) is asked at its last beat: asked at `-Infinity`, once its slots were all given no tile came again, its
    detail stopping after some turning and zooming.
  - Each way read from the finest level that wholly covers it on (`at`), its face found once: the drawing five times faster.
- **Seamless across the cube's faces**: the map read between its cells across a face's edge as the graphics card's cube map reads it
  (globeMap.ts `cellAround`, in `mapAt`, `oneAt`, made.ts `valueAt`); a tile's cells one more all round the next face's land there, read to
  its face's very edge (lod.ts, globeGlsl.ts mapAt): a biome's border no longer runs straight along a face's edge. Its maps changed a little
  near every edge, so its worlds' gates may stand elsewhere (seed 3000's did).
- **No squares on its low coasts**: its finer levels' heights kept to a tenth of a metre (whole metres put its low land at 0 in patches of
  cells, the sea's); its low land, within 6 m of its sea, rising and falling by a metre or two in swells of 12 km down to 450 m, each where a
  level's cells show it (globeMap.ts `LOW_COAST`); each finer size of its land's noise turned its own way (`turned`): a noise's cubes all square
  to the cube's faces, a flat coast followed them. A river mouth's edges (its delta's arc, its fingers, a tidal delta's islands) never sharper
  than the cells that read them (shapes.ts `soft`): sharper, they came out in their steps; its tidal islands each their own width, never at even
  steps across it.
- **Its drawing** (system/draw.ts `Painter`): made a few rows a beat (8 ms), so the page never waits for it; while it is turned, a small picture
  from its first level alone, at once; again at most every 400 ms as tiles come; at its box's own pixels (to 1,024), the finer levels following
  them. No task over 50 ms while it is zoomed.
- **Its look**: the globe a square whatever the window (it was drawn as an ellipse in a tall stage); the wheel goes nearer towards the pointer;
  − and + by the views; a double click puts a place in the middle; its scale in the corner; how many pieces of its finer levels are still coming.
- **Not yet**: the planet made on the page still holds it some 1.2 s at each change (its steps hold functions: making it in the worker needs
  them apart); the lake districts' lakes still in the cells of a grid (round, with the noise's edges).

## Phase 4: its last step, from space (done 2026-12-09)

The owner (2026-12-09): "add a preview of how it'll look from space in the planet viewer, as a 17 final step"; then "I just want to visualize the
actual texture of the planet that comes out of the biomes, don't bother with light etc".

- Step 17, "From space" (step 18 since the terrain's phase 8 added "Its deep time" before the biomes; system/surface.ts): each way's colour as the 3D world paints its ground (camera/globeGlsl.ts groundAt, by the same rules:
  a change to one is a change to the other), its biomes in their flat tones from its map and its climate, its world's own grass, woods, rock and
  snow (shared palette.ts landCover, its plants by its star's light, in their summer), its sea by its depth and frozen where it is cold, its lakes,
  rivers, salt and gravel; its map read a little aside as the 3D world reads it (globeMap.ts `aside`), its finer levels' land and water where they
  are there (lod.ts `at`'s `water`); its finer patterns only where a pixel shows them (the shader's `lost`). No light, no air, no clouds.
- Opened, it turns to the globe; its key its world's four colours; its rows its plants' star and its sea's share.
- **Not yet**: the first level's lakes and salt flats are rounded blocks of its cells from far off, as in the 3D world.

## Phase 5: its ground baked, and Apply (done 2026-12-09)

The owner (2026-12-09): "Improve the texture render of step 17, it needs to look much better than this, and retain details, and accuracy with the
data of lower LODs. This will be the visual we'll slap onto planets in space, before the actual LOD kicks in with elevation"; then "Don't make the
edits from the right panel live, only when pressing a new Apply button. We can render the planet's highest LOD on initial load, then regenerate it on
Apply. Once we have the best LOD we can extrapolate the smallest ones."

- **Its ground baked once a world** (system/surfaceTexture.ts): a cube of 1,024 texels a face (some 10 km on an Earth), each its ground's colour from
  its map's level 1 everywhere (every one of its 216 tiles: cells of some 26 km on an Earth, two and a half texels each; level 2 everywhere would be
  16 times more, some 2.5 minutes of the processor, and its finest some 58 GB), read aside as the 3D world reads them. Then each smaller copy of it,
  four texels in one in linear light, down to 8 texels a face: what is shown further off, read between its two copies nearest a texel a pixel, the
  pixels towards the globe's edge counted as big as they are there. Made on loading a world and again on Apply.
- **Made apart from the page** (system/surfaceWorker.ts, surfaceBake.ts): its six faces shared among up to six workers, each making its map, then its
  faces' tiles, those along their edges first, sent on through the page to the workers of the faces next to them (its map is read aside, a few cells
  across a face's edge), then its faces' texels. Some 7.5 s for seed 3000 on 16 cores, the page free all along (4.5 s since its tiles are made on the graphics
  card, docs/GPU_TERRAIN_PLAN.md); each face shown as it comes. The same texture as one made all in one place (checked pixel for pixel in the browser).
- **Its workers end with it** (2026-12-12): each held the world's map and its tiles for as long as the page lived, 1.2 GB for the six, and a browser keeps the last
  few pages one has left, for its Back button, with all they hold: at the sixth planet opened in one tab, near 8 GB, the tab died. Ended once the last face is made,
  a page takes some 0.5 GB, not 1.75; twelve planets one after the other, and twenty left after 3 s each, stay under 5 GB. A page left before its ground is made ends
  them too, and starts again if one comes back to it.
- **As the 3D world draws it from space** (system/surface.ts, globeGlsl.ts globeOver, highAt, midAt, groundAt: a change to one is a change to the
  other): its land as high as the 3D world raises it over its map (its rolling uplands, the mean of its hills and ranges), its noises the 3D world's
  where they show from space (in the gate's land's ways: the map's turned by toMap). What it is (`fieldsAt`) apart from its colour (`paint`).
- **Its look**: what lies under a texel mixed by how much its ground rises and falls within it (`RELIEF`), not by the texel's size (which spread
  every snow line over tens of degrees and every coast over a kilometre of height); its edges (its coasts, its lakes' shores, its snow line, its
  bare rock) each a texel wide, by how fast what makes them changes from one texel to the next: crisp, never stairs. Its sea no longer frozen for its
  depth (the map's warmth over water is its surface's: the 3D world froze its deep straits too, mended in groundAt).
- **Nearer** (system/surface.ts `surfaceOf`, lod.ts `finerThan`): where the map's finer levels have more than it, those, worked out at each pixel: finer
  than level 1 while its texels are no bigger than a pixel, any of them once they are. While turned, the texture alone: quick.
- **Apply** (planet3d/Tuning.tsx): the panel's numbers are made into the planet only on Apply, kept in sight at the panel's top, with Undo and how many
  changes wait (`changesOf`); the planet made again then, its ground baked again with it.
- **Not yet**: rivers narrower than a texel do not show (as in the 3D world from that far); its texture on the 3D world's planet from space
  (docs/BACKLOG.md).

## Phase 6: its baked ground drawn by the graphics card (done 2026-12-10)

The owner (2026-12-10): "In the 3d planet viewer, when panning the globe view, the texture becomes blurry until it becomes clearer again".
Turned by hand, From space was drawn by the processor at 320 pixels from its baked ground (some 40 ms a picture, so the turning stuttered too),
then again at the box's own pixels a few rows a beat (some 1 s on a globe 940 pixels across, 2.3 s zoomed in), blurred meanwhile.

- **The card's globe** (system/globeGl.ts `GlobeGl`): its baked faces and their smaller copies uploaded once as a cube map (laid out as the card
  reads one: the map's own faces, globeMap.ts `faceWay`), drawn at the box's own pixels in 1 to 9 ms, flat or a globe, turned or still; its
  bytes read as `Baked.sample` reads them (measured against the processor's picture: under one level of 255 apart on average).
- **The processor's picture only where it adds something**: once still, where the baked texels are bigger than 0.6 of a pixel and a finer
  level is there (`finerThanBaked`, surface.ts's own threshold); the card's stays shown, sharp, until it is ready. On a globe of some 400
  pixels or a flat map the card's is the last.
- **Other steps** keep the processor's small picture while turned: their colours are worked out per step, not baked. Where there is no WebGL2,
  From space does too.

## Phase 7: a slider for its seasons (done 2026-12-12)

The owner (2026-12-12): "I'd like a slider to preview seasons in the planet viewer". Under the map of its warmth, its rain and From space: the year from
the middle of the north's winter to the next, "All year" for the maps as they were (`?season=` in the address, 0 to 1).

- **A place's year** (system/season.ts): its climate's four moments (camera/climate.ts), drawn between them as waves, one a year and one twice a
  year, that go through all four. Its warmth and its rain then, on their maps, in the chart and under the pointer.
- **From space**: snow where it is under −1 °C then (Play in 3D's line), less of it seen through a wood; the sea frozen under −1.8 °C, its
  shallows sooner, the lakes at the snow's line; how much of the planet is white, said beside the slider. Its plants in the colours of Play in 3D's covers
  (cover.ts `tonesNow`), but each place by its own year, not by its half of the planet: leaves turn as it cools, fall in its cold, come back as it
  warms, so the colours run towards the equator and back; kept all year where winters are mild (over 8 °C) or the year hardly changes; savannas green with
  their rains. Play in 3D turns a whole half of the planet at once (docs/BIOMES_PLAN.md, part 02, has its mending).
- **At once**: its ground stays baked once, in its summer's leaves; each texel also keeps how warm its year is and how much of it its changing plants
  cover (surfaceTexture.ts `YearTexels`), and the card lays the season over it (globeGl.ts, season.ts `SEASON_GLSL`) in well under a millisecond, so it
  follows the slider. Against the processor's picture (some 0.6 s): under 1 of 255 apart on average, in every season, on three worlds.
- **A world with one face for ever to its sun** has no seasons (the slider says so, where its orbit is round); its maps show where its sun stands and
  its twilight ring, its chart goes by how high its sun stands (docs/terrain/4-climate.md 4.5).
- **Not yet**: no deeper than what falls, so cold deserts go white too. (Play in 3D's planet seen from space has its season since 2026-12-13, by its own
  rules: docs/terrain/4.9-sea-ice.md, rule 7.)

## Later: the other planets

Its system's other rocky planets and moons opened in the 3D planet viewer, their worlds made from what the map knows of them (their size, their
distance from their star, their air as sky.ts `neighbourLook` has it), each from a seed of its own. Gas giants and stars have no button.
