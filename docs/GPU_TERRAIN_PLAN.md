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
  - Its program: some 7 s to compile the first time a browser sees it, kept by the browser after (36 ms). (3.1 s since phase 2.)
- **Mended on the way**: a stream's parent's rivers were made again at every look-up though its streams were kept (valleys.ts `twigsOf`): on the
  processor's own path too.

## Phase 2: Firefox (done 2026-12-09)

The owner (2026-12-09): "Planet viewer on floorp became very slow since the gpu migration". Not tried in Floorp then: worked out from how
Firefox differs, each part checked in Chrome with its compile-aside extension hidden (phase 3 ran Floorp itself).

- **Why**: Firefox compiles a program on the thread that draws every canvas of the page, and keeps nothing between two loads (Chrome compiles aside
  and keeps it: 36 ms the second time). Phase 1 made a canvas and a program in every worker: seven a world (the map's, six for the baked ground),
  again at every Apply and every new seed, each 7.4 s to compile, and waited for where the browser has no KHR_parallel_shader_compile.
- **Its program quicker to compile**: 7.4 s to 3.1 s (measured each time with a number changed in its source, so that nothing is kept). Windows'
  compiler pastes every function in wherever it is called: the wander aside (nine noises) alone was some 4.5 s; the land's twelve noises, the fans
  and mouths called from two places. Now each big routine is called from one place, in a loop whose end the compiler cannot count (`+ u_zero`):
  the land's noises in one loop (`NOISES`), the wander and the low coasts each a loop, the fans and mouths two turns of one, a mouth's ragged
  edge one noise chosen by its kind. test/tileLists.test.ts counts the calls.
- **One canvas, one program a worker** (glTiles.ts `Card`): a new planet is new textures on the same card, never a new program.
- **The map's worker kept from one world to the next** (mapClient.ts `spare`): an Apply or a new seed reuses it, and its card; each world its
  own run, what an older one still sends passed over.
- **Never waited for**: without the extension, a fence behind its program, asked whether it is passed (lib/glProgram.ts's way): 4 ms to ask for
  it, 6 ms at most to ask again; the processor makes the tiles meanwhile.
- **The baked ground's six workers** have a card only where the browser compiles aside; elsewhere they make their tiles on the processor, as
  before phase 1 (`TileMaker.for`'s `alone`).
- So in Firefox: one compile a page (some 3 s, once, in the background), not seven a world.
- (Phase 3 found two of these wrong once Floorp itself was run: the six workers still compiled, and the compile is nearer 9 s there.)

## Phase 3: Floorp itself (done 2026-12-09)

The owner (2026-12-09): "The planet viewer still works on the CPU in Floorp? Can you make it work with the GPU like chrome?" This time measured in
Floorp itself: the bench scripts' way (scripts/bench/daynight.ps1: its own profile, no window), a page that makes three worlds one after the
other as the viewer does (its map's worker, forty tiles of the second level, its baked ground) and posts its timings to scripts/bench/collect.mjs.

- **What it showed**: three worlds in 58 s. The baked ground's six workers each still made a canvas and compiled the program before finding they
  should not (phase 2 looked for the extension after asking for the compile), so a world's bake began 15 to 20 s late and the map's worker's own
  card was never ready: every tile on the processor, as the owner saw.
- **One card a page where the browser does not compile aside**: the map's worker's. The baked ground asks it for all its tiles
  (mapClient.ts `bake`, mapWorker.ts: after what is wanted, on the card only), the page sends each on to the workers that need it
  (surfaceBake.ts), and those make theirs on the processor meanwhile from the other end of the same list, the first to come kept
  (surfaceWorker.ts, between two of its own letting in what has come). They never ask for a canvas there: the page tells them whether they may
  (`cardsAside`: only once the map's worker has said the browser compiles aside), since in Firefox even asking waits for the program being
  compiled. Where it does compile aside (Chrome, Edge) they keep a card each: their lists are made side by side, a second quicker a bake.
- **One picture a draw** (tileGlsl.ts `u_pass`, `o_tile`): the program wrote its land and its water at once, and ANGLE on Direct3D compiles a
  pixel shader again at its first draw for any set of pictures but the plainest: 6.3 s more in Floorp, the worker held. Now its land, then its
  water, two draws of one picture: the first draw 0.3 s. test/tileLists.test.ts keeps it to one output.
- **Asked for as the page opens**: the map's worker is made before the first world is (mapClient.ts `prepareMap`), and asks for its program
  before anything else (glTiles.ts `prepareCard`).
- **Measured in Floorp after**: three worlds in 20 s, as Chrome (19.5 s). Its program takes 7 to 9 s to compile there (2.3 s in Chrome), once
  a page, nothing waiting for it: the first world's tiles are the processor's (baked in 6.5 s), then every tile is the card's (2 to 10 ms
  each for the map's, a world baked in some 6 s, all 216 of its tiles the card's when nothing else is asked). The viewer says how many of a
  bake's tiles the card made.

## What stays double

The per-cell rules are written twice: globeMap.ts `tileOf` (the tests', and where there is no card) and tileGlsl.ts. test/tileLists.test.ts checks
the lists and the shader's text; only tileCompare.ts, in a browser, checks the numbers. After a change to a per-cell rule: both, then
`compareTiles`.

## Next (not started)

- **The baked ground's colours on the card**: its tiles are now 0.5 s of its 4.5; its 6 million texels' colours the rest. groundAt is already a
  shader. Then level 2 everywhere (2,048 texels a face) is some 5 s of tiles.
- **Its lists quicker**: a level 1 tile's are some 9 ms (its 361 first-level cells' pieces, each kept nine times over).
- **No reading back in Play in 3D**: its tiles drawn straight into its atlas, read back only where its ground is walked on.
- **Its program quicker still to compile**: 7 to 9 s in Floorp, during which the first world's tiles are the processor's. Its six readings of
  the first level (`plane`) were some 0.7 s of 3.1 in Chrome; one texture and one loop would take them to one. What costs most in Floorp is
  to be found there, part by part (phase 3's way of measuring).
