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
   each). It replaces the ring mesh (`?terrain=old` to compare, till both went on 2026-12-15). Checked: a patch against `heightAt` from the console (mm at the gate, cm 200 km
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
