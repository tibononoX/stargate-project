## Phases (continued)

5. **The ground at one's feet**: `groundAt` the finest nodes' triangles, the near pieces without their own ground, `nearGround` in the
   terrain's shader. Checked: the walking and placing tests (the gate within 1°), a test that `groundAt` is those triangles, the obstacle course.
   Done 2026-12-10: land.ts `groundAt` is the finest pieces' triangles (each square of their grid cut along its main diagonal, as drawn), their
   corners read as the height maker reads them (the map's finest level read whole, lod.ts `whole`; under the sea, its bed); test
   terrainGround.test.ts. Two things made the card's land not the land walked on, both mended: its map read some half a metre off (a unit way in
   32-bit numbers: the processor now works out the map's place exactly at nine points a patch, the card reads between them, terrain.ts
   `exactRead`, a hundred-thousandth of a cell off at the finest), and the owner's card's own atan, some 1e-4 off (the land 41 km out read 5.5 m
   short of its place: globeGlsl.ts `ANGLE_GLSL`, a series of its own, and sin and cos). The finest pieces against the walked land, worst and
   mean: at the gate 1.6 and 0.6 cm before, 1.2 and 0.56 now; 2.8 km out 24 and 7 cm, 1.2 and 0.69; 45 km out 3.6 m and 1.1 m, 1.7 and 0.45 cm.
   The near pieces make what stands on the land, no ground (its ball from their heights); the terrain is not sunk under them any more; its
   shader has the near ground's look within its reach (nearGround, its light, wash and wooded sky) and, in it, the sun's shadows (glsl.ts
   `openAt`, its maps `u_sunMap` now: the planet's map is `u_map`; `u_shaded`, none from a map not made this beat) and the gate's light; the
   terrain's depth alone hides the gate's lights (`drawWithin`). The grass stands on the same triangles exactly (land.ts `groundPatch`: each
   patch the grid's map over it and its corners round it, 6 by 6). Heights read before the map's finest tile came are read again once it has
   (land.ts `coarse`, the grass's too). ?terrain=old keeps its own ground. Seen in Play in 3D: the gate's path, grass and shadows as the near
   land had them, the forest floor 2.8 km out, the gate's light on the ground; 60 fps at the gate (the limit), the longest frame 17 ms.
6. **The relief on the sphere, walking anywhere** (the owner, 2026-12-10: now, not later): the relief's noise read on the planet's sphere, not
   on the gate's flat chart (it moves the land: the gate's place, its 1° and `OWN_AT` found again, their tests); a floating origin, so that one
   lands and walks anywhere, past `MADE`, the near land, its things and grass made wherever one is.
   Its relief on the sphere done 2026-12-10 (05-phase-6-design.md): relief.ts, its point Q = R (d - UP) + OWN_AT, fourteen lattices each turned
   its own way, spread by 1.16 (a plane through noise in space varies 0.185 against the flat noise's 0.214, its ridges 0.697 against 0.643;
   spread, 0.648); the card's patches from their middle's cells, worked out in doubles (relief.ts cellsOf), the far land's pixels from the eye's.
   OWN_AT found again by web/scripts/ownSearch.ts (a million spots, the best refined): 0.35° on plains, 0.33° on cut land, 1.4° in full massifs
   (the old spot 1.6°); the land steeper the more mountainous, as tested. Drawn against walked at the finest: 1.19 and 0.54 cm at the gate, 1.16
   and 0.67 at 2.8 km, 0.87 and 0.33 at 44 km. Seed 3000's gate moved (worlds may change, TERRAIN_RULES decision 1): from a forest at 11.7°S
   to a salt flat with meadows at 11.9°S, the placement's draw landing elsewhere.
   The chart that moves done 2026-12-10: globe.ts `origin` and `recentre` (the gate's own within 2.5 to 3 km of it, else moved on every
   1.5 km, its axes carried along), wayTo, flatAt and frameAt through it, the terrain's shaders too (u_origin; a point's chart place from the eye
   near it, its way handed on for the map and the gate's country); the walker's own space follows it (CameraTrial `shift`), the gate, its solids,
   light and clearing only where the chart is the gate's; landing anywhere on dry land, `MADE` gone for the planet terrain. Test
   chartMoves.test.ts: a place's way, land and ground the same across moves to a micrometre, to the far side of the planet and back. Seen: 6.3
   and 304 km from the gate, landed there.
   Done 2026-12-10, what is made round one keyed by the planet (05-phase-6-design.md, as built): look.ts (25 noises in space, the card's from the
   eye's cells), cells.ts (the lattice of cubes: pieces of 40 m, tiles of 300 m; gone 2026-12-12: what stands is on the faces' own lattices, docs/land-up-close-plan/ 12 and 13), land.ts pieceIn and climates, far.ts treesIn (now treePlaces.ts), forest.ts's kinds by
   each tree's own draws, turf.ts keyed by the chart's move; the shore a wall; the near country round the chart's middle. Tests chartMoves.test.ts:
   the same things in the same places to the millimetre across moves, each tree its own kind, as many places to the square metre (within 10%) at
   the gate, a quarter of the way round and near the far side. Seen: 6 km, 304 km (landed) and 1,000 km from the gate (its own wet woods).
7. **Slopes and the land's shadow** (the owner, 2026-12-10: now): each patch's slopes at twice its resolution, blended with its parent's
   (Elite's normals); the land's shadow over some 50 km, a cascade of its own.
   Done 2026-12-10. The slopes: each patch's made with it, in two more passes of its maker (terrainGlsl.ts u_pass 1, its heights at twice its
   resolution with the relief faded for half its spacing, the next depth's; u_pass 2, its slopes from them), kept as two half floats in a
   whole-number atlas (any card renders to those, not all to floats; 17 MB), in a frame its parent shares (terrain.ts slopeFrame); the far land
   reads its own and, as it turns into its parent, its parent's (glTrial.ts slopesAt), so the light never jumps; the finer relief added per
   pixel now from what those hold. The rock and soil still by the mesh's slopes. The land's shadow: its own map (2,048 px, 40 km round the
   ground under the eye, some 39 m a texel, glsl.ts LAND_SHADOWS and LAND_REACH), the terrain drawn into it from the sun no finer than depth 12
   (glTerrain.ts shadow), made again once one has gone 1.5 km or the sun 0.15°, or while the land is still coming in; the far land and what
   stands at its vertices (glsl.ts round_: read there as plain depths through a sampler of their own, LAND_SHADOW_VS_GLSL; a shadow sampler in a
   vertex shader does not compile for Direct3D, ANGLE losing the context: what took the pane's WebGL down that day) take it; ?nolandshadow. Tests terrainPatch.test.ts: the
   parent's slopes at the same place, in the same frame; none on land as round as the sphere, a tilt of one in ten at its angle; the same on
   both sides of an edge, across faces too, within a hundredth of a degree; the vertex shader's codes read back. Seen in a headless Edge, drawn
   on the processor and on the owner's card: the hills' shadows lengthening as the sun sets, no seam. Each patch is some three times its maker's
   work (timed in phase 8).
8. **Its sliders, presets and debug**, their "?" texts; frame time on the owner's card and on a weak one.
   Done 2026-12-10. Graphics in Play in 3D, "The terrain" (detail.ts, saved with the camera's numbers, its "?"): how fine far off (K, 2 to 8, 4),
   as fine as can be how far (100 to 500 m, 200), turning into the coarser (the morph, 0.1 to 0.5, 0.3), made a beat (4 to 64, 16), pieces held
   (256 to 1,024: its atlases made again at that size, glTerrain.ts sized; some 27 kB a piece with its slopes), the land's shadow how far (0 to
   60 km, 40), and a switch, the finest relief pixel by pixel (FINER_GLSL: on; the timings showed it most of the cost from high up). Presets
   Low, Medium, High (the code's), Ultra (detail.ts PRESETS). "The terrain, debug", never kept: its nodes, its levels tinted, its grid (its
   pieces' edges red), its pieces frozen; the debug figures with its map tiles waiting and its memory. "Terrain detail, how far" left to
   ?terrain=old, as it was.
   Timed on the owner's card (an RTX 4060 Ti; 1600 by 900, a headless Edge; the card's time a frame by timer queries round the renderer's draw,
   the processor's by the frame clock's own figures; medians): at the gate, walking, 2.7 ms on the card and 4.0 on the processor (385 pieces,
   734,000 triangles); walking in the hills 3.3 and 4.2; over them from 1,500 m with a low sun 3.3 and 3.4, the same without the land's shadow
   (3.3: made only as one goes or the sun turns); from 30 km up 7.0 and 1.6, 3.0 without the finest relief pixel by pixel. Low there 2.2 and 1.3
   (64 pieces, 7 MB), over the hills 3.1 and 2.7; Ultra over the hills 3.7 and 5.8 (495 pieces, 960,000 triangles). While every piece is made
   again (a preset changed) the slowest frames 4.8 to 5.5 ms on the card. No weak card on this computer: docs/BACKLOG.md.
   Mended 2026-12-12, land that never finished loading at some places (world 3000 at −42.533, 57.637 and 39.392, −35.015, both by an edge of the map's
   cube). The cube's cells and nodes are smaller by its edges and corners, up to five where a face's middle has one, so many more are as near; two
   things ran out there. Its map's tiles: at `reachFor`'s reach over a third of the planet wanted more than the 128 slots (to 223; all of it at
   Ultra's K), asked for from the finest level on: the coarsest had none, the nodes, made from the coarsest on, waited for ever, and the worker went
   on making tiles that were thrown away. Now the levels reach as far as their slots hold their tiles, all by the same share (lod.ts `fit`), 24 slots
   kept for the waiting nodes' tiles, which stay till they are made (`also`). Its pieces held: from the ground 790 are needed in a face's middle,
   1,700 by an edge and 2,130 at a corner, of 1,024 (Low's 256: too few near the ground anywhere, 512 since, the owner's choice: what it costs in
   docs/BACKLOG.md); those left out were the finest, no ground within some 300 m. Now, where they have no room, it is drawn in detail to a share of
   its distances (quadtree.ts `shareFor`: 71 % at the second place, 63 % at a corner), told in the debug figures; beside a run with room for them all,
   no difference to be seen. Test terrainLoads.test.ts: the land's pieces chosen, asked for and made beat by beat, with no card, till none waits. Four
   more places told by other sessions the same day load too, Chulak's own gate (seed 1700000203) among them.
   With it, the character sunk in the ground to his thighs: set down before his land was all there, by a page opened there or out of a fast flight (5
   landings of 13), the ground rose under him (by 190 m at 37.23, 103.47) and left his body in it. He now waits for it there, and is stood on it anew each
   time it moves under him while it comes (globe.ts `movedUnder`): 14 landings of 14 on his boots.

## Decided (the owner, 2026-12-10)

- Phase 1 started.
- Phase 4: yes, more accurate. The relief on the sphere, walking anywhere, the slopes and the land's shadow: now, in the main phases (6, 7), the
  heights a stack of layers that more can be added to.
- K, the LOD distance: a node splits into four once the eye is nearer than K times its side (higher, finer detail farther, more triangles;
  some pixels a triangle on the screen). 4 by default, tuned live with its slider.
- The rolling land worked out once for the drawing, by the graphics card, in full: its shortcut taken out of the shader (globeGlsl.ts `midAt`),
  so the land drawn and the land walked on are one; the processor never works for the drawing, only for what one stands on and where the gate is
  (the owner: "CPU work should be as light as possible when it comes to rendering"). Done with phase 2's heights.
- The finest node at 2.4 m (at a face's middle; half that at its corners), the planet's own grid (its first level's cell halved 16 times); the ground walked on and the grass on it with it.

Unknown until built: every cost above (timed in phase 8 on the owner's card, not yet on a weak one), Floorp's compile of the new program, whether
the fades hide the finest tiles coming in on a fast dive.
