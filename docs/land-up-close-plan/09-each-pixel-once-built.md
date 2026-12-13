# 09. Each land pixel shaded once: built (2026-12-11)

Part 08's phases 1 to 3, built the evening they were planned, the owner's words: "Skip the bench just get to the real work, we wasted too
much trying to bench today. Let's put some real optimization in, do phase 1 to 3". Phase 0 (the bench) skipped; phase 4 (under 3 km)
not started (docs/BACKLOG.md).

## What it is

- **Graphics > The terrain**: "The land from 3 km up, coloured" as before, at one sample a pixel, or once a pixel (detail.ts `once`), and
  "Its edges" the card's samples or a smoothing filter (`edges`). Its "?" says what each does, its memory from the code (glLandOnce.ts
  `ONCE_BYTES`). Over 3 km only (glTrial.ts `BARE`): under it the land is drawn as before, whatever it is set to.
- **Step 1** (glLandOnce.ts, glTrial.ts `landOnce`): the land drawn by its own program at one sample a pixel into a picture of its own (A),
  then laid into the view by its pieces again with a program of a few lines (`FS_COPY`): the card's four samples still decide what covers what,
  each taking the colour of the nearest pixel of its own land (its depth on the sample's triangle's plane).
- **Step 2**: the pieces drawn into G (four RGBA32UI layers and 1/w: the point, height, depth, climate, its year, the two normals, the way
  north, where it lies), the squares of four that cross an edge marked (`FS_CLASSIFY`: 1/w jumps along a row or a column), the rest coloured
  once a pixel by the far land's own shader over the window (B: glTrial.ts `fs` with `once`, its inputs from G, its way and place worked out
  as its vertex shader works them out), the marked squares by the far land's own program on their own triangles, a hair nearer than G's depth.
- **The filter** (`edges` 1): the sky drawn into A behind the land, the whole laid in at once with an FXAA-like filter over the land's edges,
  its depth A's (`FS_SMOOTH`); the stars never smoothed (only where land is near).
- Its programs asked for with the rest: in Firefox with the first wave (the owner's choice), elsewhere compiled aside, the land drawn as
  before till they are ready. One that fails drops its step, never the whole. Its buffers rounded up to 64 pixels and kept as the window shrinks.
- On by default (the owner's choice, 2026-12-11): once a pixel in Medium, High and Ultra and by default, one sample a pixel in Low; the
  card's edges. Tests: test/landOnce.test.ts (when each way is drawn, the buffers' size, the normals packed within 8e-5 rad, every input of
  the far shader filled in B, no skipping loop, no colour taken where no land is, the presets).

## Measured (headless Edge, 1920 by 1080, the owner's RTX 4060 Ti; the card's timer, about 40 frames each)

| View | Land as before | Step 1 | Step 2 | Whole frame, before / step 2 |
|---|---|---|---|---|
| River through dry land, 10 km up | 23.0 ms | 15.3 | 9.6 | 23.9 / 10.3 |
| Cold dry range, 10 km up | 21.0 | 15.5 | 11.4 | 21.7 / 12.2 |
| Tree line, 10 km up | 20.6 | | 10.5 | 22.0 / 12.7 |
| Cold dry range, 50 km off (3.2 km up) | 8.9 | 6.9 | 6.0 | 10.1 / 7.5 |
| Tree line, 1 km up (unchanged) | 4.1 | | 4.1 | 4.9 / 5.1 |

The filter costs about the same as the card's samples. The pictures, against as before (levels of 255): the river 10 km up 0.05 on average,
0.06 % of pixels over 4; the range 10 km up 0.11, 0.36 %; 50 km off most of what differs is the sky's clouds, moved between the two shots, the
land only a few pixels along ridge outlines; 1 km up 0.02. Zoomed on a ridge's skyline, as before, step 2 and the filter look alike.

## What went wrong on the way

- The first program laying A into the view hung the card: nested loops with `continue` through Windows' shader compiler. Its neighbours are
  read from fixed lists now, in loops of fixed length (a test keeps it so).
- B first lost the covers' patches: G's program reads no air, and the sky's code gave the map's uniforms only to those that do (its climate's
  year and the way north came out 0). It is given them as the patch maker is (glSky360.ts `setLand`).
- In a fresh browser with no shader cache, the programs took 83 s to be ready; with the new ones compiled aside, the first frame no longer
  waits for them in Edge and Chrome. How long it was before them was not measured.
- Dark dashes a pixel high along the horizon, from 3 km up (seen the same day, put right 2026-12-12): there the land is seen so flat that its depth changes
  a great deal from one pixel to the next, and A's empty depth (1) passed for being on its triangle's plane: where the land covers a corner of a pixel and not
  its middle, `FS_COPY` took A's black. A pixel's own colour is now taken only where A holds land, as its neighbours' were already: 661 such pixels in 28 views
  from 3 to 490 km up, none now, no other pixel changed, the same time within 0.02 ms (step 2 on Direct3D and on Vulkan, step 1 on Direct3D).

## The first load, then (the owner: "In floorps I get a black screen for a looong time")

Firefox and Floorp compile one program after the other and keep none from one visit to the next; Edge keeps them once compiled. Timed from
scratch in Edge, one at a time (each program's sources marked, so that nothing is kept): the land's own program took 75 s, B 37 s. Left out in
turn, the relief finer than the mesh took 50 s of the 59 left once the clouds went, the planet's colours far off 33 s: the relief's noise copied
out a dozen times in each of its three readings. Now each reading reads its lattices in two loops the compiler can't unroll (relief.ts
`readsQ_`, `readsW_`; `u_zero`, lib/glProgram.ts ZERO_GLSL, guarded now so that a shader may take it from several parts), and its three
points in one (glTrial.ts finerGlsl): the land's program 13 to 19 s, B 12, the patch maker 11, the sky 4; every program together some 47 s,
where the land's alone had been 75. The pictures the same to the bit, and the land a little faster (the range 10 km up 11.4 to 9.8 ms).
Till the first frame the page says it is preparing the view, a bar filling as its programs are ready, by their sources' size (glTrial.ts
`loading`, CameraTrial.tsx), never a black screen. Till then nothing is taken from the player: keys, mouse and controllers (hand.ts `locked`; the owner's
request: "I'm able to move and interact before even seeing a thing").

## No clouds in Play in 3D, for now

The owner's request, 2026-12-11: "remove the current 2d clouds completely from the 3D version". Gone: the 2D game's clouds drawn into the
sky (glSky360.ts, the two pictures ahead and behind), the deck seen from above (globeGlsl.ts litClouds, cloudAt), their shadows on the land
and on what stands on it (glsl.ts cloudsAt; and the far land's average shade under them, 0.75 past a pixel of 1.5 km: the far land a little
brighter for it), their shade on the planet from space. The weather's cover still dims the light as before. docs/BACKLOG.md says what waits.

## Its air to the round planet (2026-12-12)

B worked out how far each pixel is from its triangle, flat: from space its points are some 100 km apart, and between them it sags some hundreds of metres
under the sphere, so that the air before it was a little thicker there. A net showed over the sea, and an arc where a coarser depth begins. `fromG` puts it
back on the sphere (`bent`), and at the sea's surface where a coarse piece's points lie under it (TERRAIN_RULES 2.14). Left as it was: the edge pixels drawn on
their own triangles (E), one here and there; the land under 3 km, its points too near one another for it to show; and step 1 (Graphics' Low), where the
net still shows from space: its colours are the land's own program's (glTrial.ts).

## Not done

- Phase 0's bench (the numbers that swung, part 07) and the comparison sheets: skipped (the owner's request).
- Under 3 km (phase 4): only if asked (docs/BACKLOG.md).
- Floorp and Firefox not tried: the owner's to see (its programs in the first wave there).
