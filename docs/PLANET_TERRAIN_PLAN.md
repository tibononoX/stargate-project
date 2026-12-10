# Play in 3D's land as one surface, from orbit to the ground

The owner's request, 2026-12-10, after a video coming down from high up: above 3,000 m "the terrain is a flat texture, there's no relief
whatsoever, and this needs work too, as I want to lod and generate it in a similar way as Elite Dangerous does". One terrain, its relief real
geometry at every height, finer as one comes nearer, no switch at any height, no flat painted land.

How it was planned: Elite Dangerous's planets and the techniques that fit WebGL2 researched on the web; Play in 3D's land mapped; three designs
made independently (reusing the most, the closest to Elite, the gentlest on Firefox and the owner's graphics card) and judged; this plan is the
winner (the third) with the best of the other two grafted on. One phase at a time, each with the owner's OK; `npm run check` before each commit.

## What Elite Dangerous does (what is known)

Frontier never gave a full talk on it. What is first-hand: Doc (Kay) Ross's 80.lv article "Generating the Universe in Elite: Dangerous" (2018,
https://80.lv/articles/generating-the-universe-in-elite-dangerous), an MCV/Develop interview (2021,
https://mcvuk.com/business-news/odyssey-will-transform-the-multiplayer-experience-in-elite-taking-the-next-step-for-elite-dangerous/) and the
Odyssey "Planetary Tech" stream with Dr Kay Ross (February 2021), known from recaps.
- A cube whose faces are quadtrees, made into a sphere: each patch splits into four finer ones as one comes nearer, its points evenly spaced.
- Heights made on the graphics card, patch by patch, by "noise graphs" fed with the planet's own data (Stellar Forge: its tectonics, crust,
  gravity, ice, how cratered); bigger, heavier worlds flatter. Odyssey: terrains of many kinds and scales chosen and blended by those data,
  zones and sub-zones following each other, from the planet's whole down to the ground (sampled at 120, 60, 30 km, then 1 km, then what one sees).
- Far patches flat with their relief in generated normal and height textures, real geometry nearer: blended over many levels, never at one height.
- Hiding the pops: a "Terrain LOD blending" setting; nothing published on how. Their numbers (a patch's size, the split rule, the cache) never were.

Ours already has what Elite feeds its noise with: the planet's map, made from its geology (docs/TERRAIN_RULES.md, TERRAIN_PLAN), its finer
levels round where one is (lod.ts, to 0.5 km), and the noise below them (land.ts, globeGlsl.ts). What it lacks is the mesh.

## The jump at 3,000 m: mended (phase 0, done 2026-12-10)

It was a bug, not the design: the depth test was turned on only in the shadows' pass, which is skipped from 3,000 m up (glTrial.ts `BARE`), so
the far land was drawn untested and the sky's flat land (globeGlsl.ts `globeOver`) painted over it. Now it is on every frame; the far mesh starts
under the eye where no near land is (far.ts `spanFor`, `bare`), or a hole showed the flat land; and near the ground one span, always the same
(`GROUND_SPAN`: a new one each beat had the far mesh made again each beat). Checked in Play in 3D at 2,899 and 3,199 m over the ground: relief on
both sides. The far mesh flattening into the sky's planet from 30 to 70 km up (glTrial.ts `level`) is the old ring mesh's alone since phase 4.

## The design

**The mesh** (new pure `camera/quadtree.ts`). A cube-sphere on the map's own faces (globeMap.ts `faceWay`/`wayFace`), 3×3 roots a face, each
node the same grid of 32×32 quads. Depth 2l is the map's level l, one vertex a cell; the finest node, depth 16, has a vertex every 1.8 m. Split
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
of depth always (0.08 to 42 m, 40 m to 3 km, 3 km to the horizon), as today's two; no logarithmic depth.

**Making and keeping** (Elite's "terrain work"). On the frame clock, at most so many patches a beat, the coarsest first, then the nearest, then
ahead of where one flies; the least used given up first, never a drawn node's parents; the coarser one drawn meanwhile.

**What stays and what goes.** The near pieces keep their ground at first (the terrain sunk under them), their things, the grass, the shadows, the
gate's clear ground. Goes in the end: far.ts's ring mesh (its trees stay), the far land's flattening from 30 to 70 km, the sky's flat land
(kept only while the terrain's program compiles), the `u_globe.x` switch; `BARE` only for what stands on the land. glTrial's programs go through
lib/glProgram.ts (Floorp compiles them in waves). Programs: one more at phase 2, as many as today after phase 5.

**Sliders** (Play in 3D, Graphics, detail.ts, saved with the camera's numbers, each its "?"): the LOD distance K (2 to 8, 4), the finest ground
within (100 to 500 m, 200), the terrain work (patches a beat, 4 to 64, 16), the terrain's memory (256, 512 or 1,024 patches), the morph's zone;
presets Low, Medium, High, Ultra. Debug, never saved: the levels tinted, the selection frozen, the grid, counters (nodes, triangles, patches,
memory, missing tiles, ms). The present "Terrain detail, how far" loses its meaning once the nodes ask for the tiles: dropped then.

**Its cost** (estimates, unmeasured): on the ground 110 to 150 nodes, 225,000 to 310,000 triangles; 150 to 250 from high up; some 0.1 to 0.3 ms
of vertex work on the owner's card (1 to 3 ms on a weak one); 0.2 to 0.5 ms on the processor a beat; some 30 MB on the card.

## Phases

0. **The jump mended** (done 2026-12-10, above).
1. **The quadtree alone, pure** (`quadtree.ts`, its bounds; done 2026-12-10). Each node's nearest point to the eye worked out exactly (its edges are
   great circles), which halved what was drawn; a morph begins late enough for the lowest K. Measured, its heights within 50 m of the map's as
   phase 2's nodes will have them, in a view 90 by 60 degrees: from the ground some 565 quarters (512 triangles each: 290,000) at a face's middle,
   1,100 near its edge, 2,050 over a cube's corner (the cube's nodes smaller there; the cost of its faces lining up with the map's), fewer from
   higher up; all round, the map's bounds as loose as they are now, 2,500 to 8,500. In Play in 3D, Graphics, "Show the terrain's nodes" (nodesView.ts,
   ?nodes): their outlines over the land, from the ground to orbit. Tested (web/test/terrainQuadtree.test.ts) over ten eyes from 2 m to
   40,000 km: what is drawn covers what is seen once; neighbours one level apart at most, across faces and corners; shared edges the same at every
   morph; nothing seen culled by the horizon; within its budgets. In the browser: the nodes' outlines over the land.
2. **The new far land.** `terrainGlsl.ts`, `glTerrain.ts` (its grid, atlas, cache, maker, fades); the map's textures in 32F; three depth ranges;
   glTrial on `requestProgram`. Its heights a stack of layers (the owner, 2026-12-10: "make it able to take in change in the future, for more
   details or features"): each its own sizes, from the map's levels to the finest bumps, read in the same order by the processor and the graphics
   card; a layer added (craters, dunes, the ruins to come) is a new entry in it, and the patches kept are made again when it changes (its version in
   each). It replaces the ring mesh (`?terrain=old` to compare). Checked: a patch against `heightAt` from the console (mm at the gate, cm 200 km
   off); no holes over a magenta clear; a flight from the ground to orbit, the levels tinted, no switch; compile time and frame rate in Chrome and
   Floorp; the stored terrain unchanged.
   Under way (2026-12-10): `terrain.ts` (where a patch lies, from its middle on the cube by small numbers alone; its target height, where its
   parent's straight edge crosses its way, so a vertex only moves up and down as it turns into its parent; tested against quadtree.ts), `terrainGlsl.ts`
   (the height maker, its layers in `landAt`; the vertex shader), `glTerrain.ts` (the atlas, 1,024 patches of 35 by 35, RG32UI; at most 16 made a
   beat, the coarsest first, each once its map's tiles are there, so its heights never change; the least used given up), globeGlsl.ts `LAND_GLSL`
   (the land's rules shared by the planet's shader and the maker), `midAt` in full (system/surface.ts too), the map's heights in 32F where the card
   reads them so. A piece two levels too coarse is left out till its patch is made (one level: its parent stands in). Measured in Chrome:
   `compareTerrain()` from the console, the finest patches at the gate within 1.9 cm of heightAt (6 mm on average); no holes over magenta at
   3 km; at the gate 61 fps, some 750,000 triangles, 1.7 ms of processor a beat; from 2.7 km 330,000; from orbit 130,000. The map's finer levels
   now reach as far as the nodes need (`Terrain.reachFor`: some 4 times their own), and "Terrain detail, how far" is hidden with it.
   The owner's spikes (two videos, 2026-12-10): a patch whose footprint reached a tile not there yet read the coarser level at those points
   alone, some hundreds of metres off; a patch now waits for every tile its footprint's box reads, its own level's and its parent's (lod.ts
   `holdsAll`, tested), and none was found again flying where they were. glTrial's programs on `requestProgram` (nothing drawn till all are
   ready, none compiling in a wave). Graphics, "Tint the terrain's levels" (?tint): each piece by its depth, blending as it turns into its
   parent; from 2.4 km, 39 km and 1,600 km up, no sudden change. Left for the owner: Floorp's compile time and frame rate (the pane here was
   hidden, its beats throttled). Left for phase 3: the far pass reaches the horizon instead of three depth ranges. Left for phase 4: nodes past
   the tiles' reach wait, their parent drawn.
3. **Precision and depth checked**: no sparkles, no far ridges fighting, the gate seen from 100 km sitting on its land. Done 2026-12-10:
   the depth in thirds near the ground (0.08 to 42 m, 40 m to 3 km, 3 km to the horizon) and in halves from high up (the first as deep as a
   hundred times its near end), the terrain in each range it reaches (sorted by how near each quarter may come, `draw`'s `upTo`), a metre or
   two of depth at 200 km where it had some 30; the terrain in the nearest range too (far from the gate, with no near land, nothing drew the
   ground at one's feet: the character over the sky). Sparkles: `terrainHoles()` from the console with ?holes, every magenta pixel with land over
   it and under it: 69 from 30 km up, all where a node waited for its map tiles (its parent in its place, its edge meeting finer neighbours
   badly); the waiting nodes now ask for their tiles besides the levels' own (lod.ts `also`, tested; phase 4's first step), and none was found
   from 300 m, 3 km or 30 km. The gate on its land: `gateOnLand()`, the land drawn under it against its ground: 1 cm at 1.2 km, 46 cm at 3 km,
   3.7 m at 10 km, 89 m under the land at 100 km (a coarse piece's triangles over kilometres of hills); now each piece lies at the gate's own
   ground round it, as far as it is coarse (terrainGlsl.ts `GATE_ON`: 1.5 to 3 of its spacings, none at the finest), some 1 degree across
   from wherever it is drawn: 0 at 3, 10 and 100 km. Seen meanwhile: the finest pieces 2.8 km from the gate within 23 cm of heightAt (4 cm on
   average; 1.9 cm at the gate), heightAt reading its tiles by the levels' weights and fades: phase 5's.
   The far land "pumping" (the owner, 2026-12-10: it grew as one came near): the height maker faded each noise by the piece's spacing as a
   pixel fades it, from four and a half spacings (its hills from fourteen), and the far land lost much of its height. Now kept whole down to some
   two spacings, gone by a half (terrainGlsl.ts `GEOMETRY`, globeGlsl.ts `highOf`; the shading as it was). Worst and mean height off the walked
   land, 48 km from the gate: depth 12 from 15 and 4 m to 7 and 1.6; 10 from 84 and 22 to 14 and 3.5; 8 from 284 and 78 to 108 and 18; 6
   from 548 and 99 to 389 and 53 (what is left is what the mesh cannot carry, and the map's own levels: depth 4 reads level 2): some 0.2 to 0.3
   pixel on average where each is drawn, 1 to 1.4 at worst, from 2 to 4. Found on the way: lines of single points hundreds of metres high on
   the owner's card, the noise's cell and its place in it taken from two floors that disagreed all but on a cell's edge, the map read 110 km
   aside (globeGlsl.ts same3, turf.ts same: one floor for both); `terrainProbe()` from the console for one point.
4. **The old switches out** (the owner, 2026-12-10: yes, as more accurate): the sky's flat land, the 30 to 70 km flattening, the `u_globe.x`
   switch (the land's colours by what it is, never by the eye's height), `BARE` only for things, lod.ts driven by the nodes. Checked: frames at
   2.9, 3.1, 25, 35, 75 and 400 km the same in relief and colour from one side of each height to the other.
   Done 2026-12-10: the sky no longer draws the land under it where the terrain does (globeGlsl.ts `u_flatLand`, kept for ?terrain=old); the
   land coloured by where it is (the gate's country as it has it, the planet's seas and climates beyond, `homeAt`), never by how high the eye
   is: the meadows as dark as the woods from afar by a pixel's size, not by height; the slopes finer than the mesh added per pixel, only those
   it lacks (glTrial.ts `FINER_GLSL`: a pixel's less what its piece holds, faded as the height maker fades them), for its light only: rock and
   soil by the mesh's slopes, as before (with them all, the land 2 km up turned to rock and snow from 30 km, blue under the sky's light).
   `BARE` (3 km) now drops only what stands on the land, its shadows and the gate's mesh. The map's finer levels measured from the eye
   itself, over the ground (lod.ts `follow`'s `fromEye`, tested), never let go by height alone: none wanted under an eye too high for
   their reach. Frames at 2.9 and 3.1, 25 and 35, 65 and 75 km alike; 400 km: the coast, the sea and the gate's country, no hole. The first
   frames after the map's worker starts cold take some 20 s here (the pane hidden); 2 s once it is warm.
5. **The ground at one's feet**: `groundAt` the finest nodes' triangles, the near pieces without their own ground, `nearGround` in the
   terrain's shader. Checked: the walking and placing tests (the gate within 1°), a test that `groundAt` is those triangles, the obstacle course.
6. **The relief on the sphere, walking anywhere** (the owner, 2026-12-10: now, not later): the relief's noise read on the planet's sphere, not
   on the gate's flat chart (it moves the land: the gate's place, its 1° and `OWN_AT` found again, their tests); a floating origin, so that one
   lands and walks anywhere, past `MADE`, the near land, its things and grass made wherever one is.
7. **Slopes and the land's shadow** (the owner, 2026-12-10: now): each patch's slopes at twice its resolution, blended with its parent's
   (Elite's normals); the land's shadow over some 50 km, a cascade of its own.
8. **Its sliders, presets and debug**, their "?" texts; frame time on the owner's card and on a weak one.

## Decided (the owner, 2026-12-10)

- Phase 1 started.
- Phase 4: yes, more accurate. The relief on the sphere, walking anywhere, the slopes and the land's shadow: now, in the main phases (6, 7), the
  heights a stack of layers that more can be added to.
- K, the LOD distance: a node splits into four once the eye is nearer than K times its side (higher, finer detail farther, more triangles;
  some pixels a triangle on the screen). 4 by default, tuned live with its slider.
- The rolling land worked out once for the drawing, by the graphics card, in full: its shortcut taken out of the shader (globeGlsl.ts `midAt`),
  so the land drawn and the land walked on are one; the processor never works for the drawing, only for what one stands on and where the gate is
  (the owner: "CPU work should be as light as possible when it comes to rendering"). Done with phase 2's heights.
- The finest node at 1.8 m, the planet's own grid (its first level's cell halved 16 times); the ground walked on and the grass on it with it.

Unknown until built: every cost above, Floorp's compile of the new program, whether the fades hide the finest tiles coming in on a fast dive.
