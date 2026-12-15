## The design

**The mesh** (new pure `camera/quadtree.ts`). A cube-sphere on the map's own faces (globeMap.ts `faceWay`/`wayFace`), 3×3 roots a face, each
node the same grid of 32×32 quads. Depth 2l is the map's level l, one vertex a cell; the finest node, depth 16, has a vertex every 2.4 m at a face's middle on the trial's planet (half that towards its corners). Split
by distance (CDLOD, Strugar 2009): a node is drawn finer within `max(K × its side, Lmin × 2^(16 − depth))` of the eye, both doubling a level, so
neighbours differ by one level at most, across faces too. Over the last 30 % of its range a node morphs into its parent: exact at the edge, no
cracks, no skirts. A patch new or made again fades in over 600 ms. Culled on the processor, in doubles: the view's sides, the horizon, bounds
from a pyramid of the map's cells and what the noise can add.

**Its heights: one rule, two places.** A small program (`terrainGlsl.ts`) writes each patch's heights, and its parent's at the same points, into
one atlas of integers (RG32UI: exact, no float extension), a beat's patches in one draw. The rule: the map at its level (the finest there, never
finer than the node), its rolling land, its own relief, its finest bumps by the gate, each octave faded by the node's spacing, none at the finest,
so the finest node is land.ts `heightAt` itself. The map's textures from RGBA16F to RGBA32F (16F is a metre's steps on heights). The map's tiles,
their worker and their maker are not touched: the stored terrain does not move. lod.ts asked for its tiles by the nodes drawn, not by its focus
and height: the land never changes as one climbs. Where that program will not compile: the processor writes the same, slower.

**Its look.** Today's far land's flat tones (glTrial.ts `farLand`, globeGlsl.ts `groundAt`/`litGround`), its air, its clouds' deck from above,
its sea's glint; normals from the heights round each vertex, the relief finer than the mesh added per pixel (in place of the `u_globe.x` switch).

**Frames** (the owner's question, 2026-12-10: centred on the planet or the star system, as space and ships will come, not everything about the
gate?). Each where it belongs, nested, as Kerbal Space Program and Elite do: the star system's frame (its middle, not turning) for the bodies'
orbits and for what flies between them, in doubles on the processor (to 100 AU, a double is still some millimetres); each planet's frame, its
middle, turning with it, for its land, which never moves in it: the quadtree's (it is the map's already, never the gate's); a ship near a planet
in that planet's frame (its sphere of influence), in the system's past it, one changed for the other by the planet's place and turn at that
moment. What is drawn is always relative to the eye (below): the graphics card never sees a frame's numbers. The gate's flat land round it
(the trial's x, z) goes with phase 6's walking anywhere.

**Precision.** Nothing near the planet's radius on the graphics card: a node is placed relative to the eye, worked out in doubles. Three ranges
of depth always (0.08 to 42 m, 40 m to 3 km, 3 km to the horizon), as today's two; no logarithmic depth. (Nor is anything of its heights read from a place's
way out: 06-small-steps-alone.md.)

**Making and keeping** (Elite's "terrain work"). On the frame clock, at most so many patches a beat, the coarsest first, then the nearest, then
ahead of where one flies; the least used given up first, never a drawn node's parents; the coarser one drawn meanwhile.

**What stays and what goes.** The near pieces keep their ground at first (the terrain sunk under them), their things, the grass, the shadows, the
gate's clear ground. Goes in the end (gone, 2026-12-15): far.ts's ring mesh (its trees stay), the far land's flattening from 30 to 70 km, the sky's flat land
(kept only while the terrain's program compiles), the `u_globe.x` switch; `BARE` only for what stands on the land. glTrial's programs go through
lib/glProgram.ts (Floorp compiles them in waves). Programs: one more at phase 2, as many as today after phase 5.

**Sliders** (Play in 3D, Graphics, detail.ts, saved with the camera's numbers, each its "?"): the LOD distance K (2 to 8, 4), the finest ground
within (100 to 500 m, 200), the terrain work (patches a beat, 4 to 64, 16), the terrain's memory (256, 512 or 1,024 patches), the morph's zone;
presets Low, Medium, High, Ultra. Debug, never saved: the levels tinted, the selection frozen, the grid, counters (nodes, triangles, patches,
memory, missing tiles, ms). The present "Terrain detail, how far" loses its meaning once the nodes ask for the tiles: dropped then.

**Its cost** (estimates; measured on the owner's card in phase 8, 04-phases-5-to-8.md): on the ground 110 to 150 nodes, 225,000 to 310,000 triangles; 150 to 250 from high up; some 0.1 to 0.3 ms
of vertex work on the owner's card (1 to 3 ms on a weak one); 0.2 to 0.5 ms on the processor a beat; some 30 MB on the card.
