# 05. The land on the ground, and the first load (measured 2026-12-15)

The owner, on world 3000's planet 2: "when on the ground, where does the land ms from the GPU go"; then "find out what those 11ms are"; and "why it
takes so long to load initially, preparing the 3d view and the loading making the planet just before"; then "do both", and "optimize, optimize and
optimize". Measured in Stargate 3D Dev (`--drive`), on their RTX 4060 Ti. What was done about it: the last section.

## The land on foot: 13.8 ms of a 16.4 ms frame

2560 by 1440, High, planet 2 (`?seed=3000&body=1&land=0.0316,-69.8047&hour=21.7`), a low sun. The rest of the frame: what lies about 0.7 ms, grass 0.3,
sky 0.2. The land's program cut short after each of its stages, each stage's cost what it adds; and parts left out of it whole:

| Its stages, in order | Adds | Left out of the whole |
|---|---|---|
| Its vertices and triangles (one plain colour) | 0.5 ms | |
| Its climate, its slopes | 1.3 | |
| The relief finer than its mesh | 2.8 | 3.2 slower (below) |
| **Its craters** (a world without water alone) | **4.2** | how fresh they are (relief.ts `craterFresh`): saves **3.5** |
| Its covers | 0.4 | |
| Its light, its ground's colours | 0.9 | |
| **Its ground's textures** | **2.9** | saves 3.5; their depth alone (parallax) 2.0 |
| Shadows, lighting | 0.4 | |
| Lamps, the air, the rest | 0.4 | |

- Craters' freshness and the textures left out together: 7.0 ms, the two savings added.
- Freshness is worked out for every pixel of every frame: four lattices of craters, 27 cells each, though it never changes.
- The relief finer than the mesh is for land meshed coarser than 70 m. Left out, the land took 17.0 ms, in three loads of three: how the card's
  compiler lays the program out, not its arithmetic. Not explained further.
- The card's four samples a pixel (`?noaa`): 1.1 ms here (8.3 from 10 km up, land-up-close-plan/07).
- Not the cause, though suspected: the planet's far colours worked out over the near land's. Painted red where they are, nothing was.

**Keep the card busy when timing a part left out.** With less to draw the card catches up with the page and waits for its commands, and the timer
counts the wait: the same program read 10 to 16 ms from frame to frame, and savings came out as costs. Measured right with the land drawn twice more,
untimed, just before each timed draw; then every round agreed within some 0.5 ms. `landProfile.mjs` does not do this: its smaller differences are not sure.

## The first load: 69.5 s, 12.7 s once its programs are kept

World 3000 by its gate, the dev server. The browser keeps the programs it compiled, until a shader's text changes: then the first load again.

| | First | Again |
|---|---|---|
| "Making the planet…" | 8.0 s | 4.7 s |
| "Preparing the 3D view…" | 61.2 s | 7.8 s |

- **Preparing the 3D view** waits for 62 programs. Compiled alone, one after another: the land's **37 to 40 s**, the land's from 3 km up 28 s, where
  the trees and stones stand (treePlacesGlsl.ts) 18 s, the planet's from above 11 s; the 26 biggest together 132 s. All are asked for at once, so the
  land's, the last ready, shares the processor with the rest: 57 s.
- The old ground's program is never drawn: glTrial.ts's `else this.ground = ...` goes with `terrain && landTrials`, since 2026-12-11, so the page
  compiles it with the new terrain too (`prepare` makes no piece of it then). A small one: 1.6 s at most.
- The land's alone without one part: without any craters 30 s, without the planet's far land 27.5, without its ground's textures 29, without the
  craters' freshness 37.6.
- **Making the planet** is two things: its map in its worker, some 3 s; then the page held some 5 s as the 3D view starts, the old words still up: the
  galaxy's stars 2.1 s (world.ts `galaxySky`), the gate's signs' picture 1.1 s (symbols.ts `symbolAtlas`), the bloom's programs waited for 0.8 s
  (glBloom.ts `compile`, not through lib/glProgram.ts).
- Not looked into: what the 7.8 s of the second load wait for.

## What was done (2026-12-15)

| | Before | After |
|---|---|---|
| The land on foot on planet 2 | 13.4 ms | 6.0, then 5.1 without its grass |
| The land by world 3000's gate | not timed so | 6.1 |
| The first load, world 3000 | 69 s | 49 |
| The first load, planet 2 | not timed | 32 |

- **A dry world's craters made once a piece** (terrain.ts `CRATERS_KEPT_GLSL`, glTerrain.ts `keepsCraters`): how fresh they are, 3.3 ms; how high they lie, which
  parts its high ground from its plains, 2.6. From 3 km up each pixel's own still: the smallest bright ones are finer there than its pieces keep them.
- **The land's program in parts** (landParts.ts), 1.5 ms: its near pieces' (textures, depth, near shadows) and its far ones' (relief finer than the mesh), no piece
  needing both; and what a kind of world has not (water, plants, air) written into the text. The kinds alone gained 0.2 ms of the frame but most of the compiling:
  36 s whole; a barren world's two 6 and 11 or so. Another kind's is asked for as the ship heads there (CameraTrial `madeAhead.land`).
- **Off the first load's way**: the galaxy's stars in a worker from the page's first moment (galaxySky.ts), the gate's haze's programs asked for first, the land's
  for the view from 3 km up only once the first view is shown, the old ground's no more.
- **The old land gone**: its ring mesh and its pieces of 40 m (far.ts, pieces.ts), `?terrain=old`, its slider of levels, its branches in the land's, the grass's and
  the sky's programs: some 500 lines that were only ever compiled.
- **No gain**, kept as they cost nothing: a dry world's covers told at once; no more steps of depth than pixels it moves.
- The same pictures, old against new, at six to eight heights: under 0.1 % of the pixels off by more than 3 of 255, but for the grass in the wind.
- **What is left on foot**, of the 6.0 ms: its depth 1.5, its ground's colours 0.9, its textures 0.8, its shape 0.5, its slopes 0.5, its covers 0.4 at most; and some 0.9 to
  write a picture of many colours at all (a plain one, 0.6, is no floor to count from). No one part stands out any more.
- **What is left of the first load**: the land's near and far parts and where the trees stand, ready 33 to 36 s in; then some 12 s from the first picture drawn to
  the view shown, 3 once all is kept: the card's driver compiling each again at its first use, it seems; not looked into.
- **An airless world's grass, green and mist gone** (the owner, the same day: "remove them from airless planets"): its ground near had a meadow's texture, its blades
  and its green at its patches' edges, whatever its covers; the land on foot on planet 2 5.8 ms to 5.1 with them gone, in three rounds each. Then the
  grass of every world where nothing grows ("remove it from every world where nothing grows"): a Mars's land (`?seed=3001&body=3&land=5,20`) 6.1 ms to 5.5; and of
  a living world's bare places: world 3000's dunes (`?seed=3000&at=11.258,11.482`) 6.2 ms to 5.6.
## Flying low and fast, and the land from high up (2026-12-15, the owner's video)
In the Dev app, 2560 by 1440 for the land's figures, Direct3D, no other copy open.
- **Low and fast** (437 m/s over Moon b): 6 frames a second to 55. The processor: the near grass's ground patches, a whole round of them new each beat, on a moon
  without grass too (turf.ts `PATCHES_MS`); and what the land does to sounds, with no air to carry any (spatial/scene.ts).
- **The land from 5 to 90 km up is its pixels**: one plain colour takes 0.5 ms of its 25 to 30. Its relief pixel by pixel is half of it: read at three places a step
  apart, twice each. Its noises' corners kept between these (relief.ts `RELIEF_KEPT`) and its craters drawn once for the three (`cratersOf6`): World 3000 from 37 km
  30.7 ms to 26.2, the same picture. Still over a 60th of a second: what brought it under is below (2026-12-16).
- **A small moon's land was never all made**: its finest pieces, the same number of halvings as an Earth's, are a few metres wide, and they were asked for within 200 m
  all the same: 156,000 pieces on a moon of 370 km, 15,800 on one of 1,250, 1,024 held. The land was drawn at a third of its detail, hundreds of its pieces always
  waiting, black where none stood in. Now as fine as need be there, points 2.5 m apart (quadtree.ts `fineDepth`), finer only by the distance: 1,330, as an Earth. Seen
  down to Moon c: none waiting all the way, its detail whole.
## The computer while it loads (2026-12-15)
The owner: "on the initial game load, it doesn't freeze up the whole computer by using its maximum amount of cpu". The first load of a build (its programs not yet kept
by the browser) had all 62 compiling at once: the graphics process on 11 of 16 threads, the trees' and the land's workers on the rest, 97 % for some 15 s. Now a quarter
of the threads' worth of programs at once, 3 at least, the longest first (lib/glProgram.ts `fewAtOnce`, asked for by Play in 3D alone), and trees grown by a fifth of them
(trees/grow.ts). The few longest programs decide how long it takes: 57.5 s before and after. The land's once-a-pixel program, not waited for, goes last.
## The land from high up at 60 a second (2026-12-16)
At 37 km over World 3000 (2560 x 1440, Direct3D, an RTX 4060 Ti, noon, 35 degrees down) the land took 31.2 ms of a frame of 32.9, its new water in: 31 frames a second.
Now 12 to 14 ms, 60 a second once warm (the app's first run after it opens shows some 51 to 54). Moon c from 12 km: 15 ms, 57 a second. Three things:
- **The air** between the eye and the land, eight steps a pixel: 31.2 to 21.9 ms. It hangs on how far, which way and how high a point is, so it is worked out once a frame
  for 96 ways, 64 distances and 20 heights, and read between them (airTable.ts; the same steps). Only the program that colours the land once a pixel reads it: the near
  land's has its 16 textures already.
- **The relief finer than its slopes in a pass of its own** (glLandOnce.ts `reliefPass`), before the colours: 21 to 11 ms. In one program with the colours, the seas and
  the light, nothing taken out of it alone made it quicker (the map's read, the relief read once: no gain till it was split). A program of that size is worth cutting.
- With the split, the relief read at one place for both its uses (relief.ts `reliefSlopes`, its slope worked out, not three heights apart) and its map read at the land's
  corners (terrainGlsl.ts TERRAIN_VS `lie`): some 19 to 12 ms against the old way of both and of the air in the same two passes.

Under 3 km the relief's one place alone helped (from 1.5 km over World 3000, 28.4 to 19.4 ms): the next part did the rest.

Told against the old sums put back in the new programs, four views (4, 9 and 37 km, Moon c at 12): under 0.1 of 255 apart on average, 17 at most on single pixels.
Tried, no gain: not working out both the far land's colours and the planet's where only one shows; the edges' squares (under 1 ms).
How to time it: the card's busy share (nvidia-smi) times the frame's length. The passes' own timers wander by some ms from run to run.

## The land from 700 m to 3 km up (2026-12-16)
Coloured once a pixel there too (glTrial.ts `ONCE_FROM`), on a world with water. It was held to 3 km up because B has no near sun map and no ground texture; but past some
300 m from the eye the land reads neither, and what is nearer is marked with the edges and drawn by its own programs (glLandOnce.ts FS_CLASSIFY). The air's picture from
there too. World 3000, 2560 x 1440, 14 degrees down, no other copy open, the land's time and the frames a second:

| From | Before | After |
|---|---|---|
| 0.5 km | 10.0 ms, 60 | 10.6: not used there, the trees hiding most of the land |
| 1 km | 15.5 ms, 50 | 11.7 ms, 60 |
| 1.5 km | 19.4 ms | 10.6 ms |
| 2 km | 22.8 ms, 38 | 12.6 ms, 61 |
| 2.5 km | not timed so | 12.6 ms, 59 |

The 1.5 km figures are the evening's and one taken with the owner's own copy open. The pictures: 0.2 of 255 apart on average at 0.5 km, 0.04 at 1.5, 0.01 at 1; the jumper's cockpit at 1.5 km, 0.04.
Taking a picture of the app through DevTools hangs it at 0.5 km at that size, the old way too: there, from its canvas, at 1280 x 720.
