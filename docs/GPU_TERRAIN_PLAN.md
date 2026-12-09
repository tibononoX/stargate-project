# The finer levels on the graphics card

The owner (2026-12-09), after asking how Elite Dangerous makes its planets: "Port to the graphics card now, it'll be MUCH better going forward."

## What is where

A planet is made in three layers (docs/TERRAIN_PLAN.md):

1. **Its first level**, whole, once (globeMap.ts `build`: plates, climate, water, valleys, shapes): graphs followed from one cell to the next, some
   1.2 s. **Stays on the processor.**
2. **Its finer levels**, tile by tile where they are looked at (`tileOf`): each cell worked out from its own place and the plan. **This is what
   moved.**
3. **Its smallest relief**, in the 3D world's shaders already (globeGlsl.ts highAt, midAt).

A tile was 55 to 90 ms on the processor, nearly all of it its 4,356 cells' own work (noise, the land's shape, each cell measured against its
rivers). What is not per cell is short: which rivers, streams, volcanoes and mouths reach the tile.

## Phase 1: a tile's cells on the card (done 2026-12-09)

- **Its set-up shared** (globeMap.ts `tileSetup`): what `tileOf` made before its loop is now a function both makers call: the volcanoes that
  reach the tile, its mouths and fans laid out, its rivers' pieces by first-level cell, its streams' by finer cell.
- **Its lists packed** (camera/tileLists.ts `tileLists`): for each river level (the first level's rivers, then each of valleys.ts's two levels of
  streams), up to three rectangles of cells (the tile's own face, and the faces a tile at its face's edge wanders onto), each cell an entry (where
  its list begins, how many pieces), the pieces after; then its volcanoes, fans and mouths. Four numbers a texel. Its rivers' trees stay followed
  on the processor (valleys.ts `twigsOf`): the card only measures each cell against the pieces.
- **Its shader** (camera/tileGlsl.ts): `tileOf`'s loop and what it calls, rule for rule: the plates and the land's shape, the glaciers' wear, the
  volcanoes, the hollows filled, the fans, the valleys (`valleyAt`, `rise`), the mouths (shapes.ts `shapeAt`), the low coasts, the warmth, the
  rain, the water (meanders, braids, lake districts). **A change to one is a change to the other.** Its numbers come from the code (`LOW_COAST`,
  `SHELF`, `PLAIN`, `FAN_THICK`, `SWAY`, `DISTRICT_SCALES`, the noise's turns).
- **Its maker** (camera/glTiles.ts `TileMaker`): a canvas of its own (off the page, in the workers), the planet's first level as three float
  textures read cell by cell (never the card's own filtering: the processor's reading across the cube's edges, `cellAround`), one draw of 66 by
  66 into two float pictures, read back as `tileOf`'s own arrays. Whoever asks has the same arrays either way: mapWorker.ts (the viewer's and
  Play in 3D's tiles) and surfaceWorker.ts (the baked ground) ask the card first, the processor where it cannot (no EXT_color_buffer_float, a
  program that does not compile, a lost card) and while its program compiles.
- **32 bits against 64**: an angle is taken from its chord, the card's arc sine made exact by a step of Newton's (its own is some 1e-4 off, some
  300 m of a plate's edge); a lake district's metres a step are worked out where the processor measures them.
- **Measured** (camera/tileCompare.ts, from the console; seeds 1, 7, 42, 1234, 3000, 31337, 99999 and three worlds without plates):
  - Heights differ by 1 to 20 mm on average, warmth, rain and mountains by less than they are rounded to.
  - A cell in ten thousand or fewer differs by more: one that falls the other side of a plate's edge or of a stream's cell, where the rules
    themselves step; and the four cells past a cube's corner, which belong to no face.
  - A tile: 1 ms on the card and 1.5 to 9 ms of lists on the processor (a level 4's 2.5 ms in all, a level 1's some 10), against 55 to 90 ms.
    The baked ground's 216 tiles 0.5 s instead of 3.5 (its bake 4.5 s instead of 7.5 on 16 cores).
  - Its program: some 7 s to compile the first time a browser sees it, kept by the browser after (36 ms).
- **Mended on the way**: a stream's parent's rivers were made again at every look-up though its streams were kept (valleys.ts `twigsOf`): on the
  processor's own path too.

## What stays double

The per-cell rules are written twice: globeMap.ts `tileOf` (the tests', and where there is no card) and tileGlsl.ts. test/tileLists.test.ts checks
the lists and the shader's text; only tileCompare.ts, in a browser, checks the numbers. After a change to a per-cell rule: both, then
`compareTiles`.

## Next (not started)

- **The baked ground's colours on the card**: its tiles are now 0.5 s of its 4.5; its 6 million texels' colours the rest. groundAt is already a
  shader. Then level 2 everywhere (2,048 texels a face) is some 5 s of tiles.
- **Its lists quicker**: a level 1 tile's are some 9 ms (its 361 first-level cells' pieces, each kept nine times over).
- **No reading back in Play in 3D**: its tiles drawn straight into its atlas, read back only where its ground is walked on.
- **Its program quicker to compile**.
