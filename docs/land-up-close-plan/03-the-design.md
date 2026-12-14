# The land up close: the design

Part of [the land up close plan](../LAND_UP_CLOSE_PLAN.md). Where each of 3.12's and 5.4's rules lives in Play in 3D's land, what is made and
kept for it, and what it costs. Two `groundAt`s: land.ts's is the height walked on, globeGlsl.ts's the colour from far off; each is named so.

## The principles

- **What needs neighbours is made per map or per tile; a patch's height stays a pure function of its place.** Patches' edges, their morph targets
  and the land walked on all rest on it. So no erosion pass in a patch: it reads fixed fields at its place, made by the map or the tiles.
- **A few passes, each rounded, never a simulation** (TERRAIN_RULES section 9): the same land for everyone, at every quality level. What the
  ground chooses reads its slope and aspect at a fixed scale, never from the drawn normal, which changes with the presets.
- **Whether a tree or a rock is there is decided on the processor**, from integer hashes and rounded values; the card's fields only weigh shapes
  and colours, so a gap between the card and the processor can never make or unmake a tree.
- **Heights first, then the ground on them**: the ground's rules are tuned once, on the land they will keep; rock and snow's rules on the new
  slopes, not on today's (where almost any slope 2.5 km up is bare).
- **Shown at every step**: each phase ends on the shots (01-the-targets.md), its figures, and the owner's eye.

## Where each rule lives

| Rule | Lives in | Phase |
|---|---|---|
| 3.12 rule 1: heights from water, noise only within | The rolling land (`midAt`) read into the tiles before their valleys are cut; the relief's noise masked by the tiles' valley field, in the patch | 2, finer in 7 |
| Rule 2: the skeleton, prominence | Measured on the land walked on over real ranges (phase 0, again in 2 and 7); the uplift tuned offline only if it differs | 0, 8 |
| Rule 3: roughness by height, slope, rock | The patch, pointwise (relief.ts ⇔ `RELIEF_GLSL`) | 2, rock in 8 |
| Rule 4: slopes at their material's angle | The patch, pointwise: each octave damped by the slope gathered so far, softly held toward its material's angle (in place of 3.12's erosion passes: D14) | 2 |
| Rule 5: the grain | The map (provinces, strike, dip), then the patch (steps at hard beds, ridges along the strike) | 8 |
| Cirques, arêtes, horns, cols, U and hanging valleys, moraines, rock glaciers, couloirs, scree cones and side fans as heights | Per-tile lists, cut pointwise in the patch | 7 |
| Scree's look and its rocks, cornices, avalanche paths | Placement on the processor; the pixel; `avalanche.ts` ⇔ its GLSL | 6 |
| Snow by wind, sun and season | The pixel; `windsAt` (the eased winds) ⇔ a GLSL twin | 4 (the wind), 6 (the snow) |
| Aspect, wind exposure, frost pockets | The ground's inputs, per vertex and per pixel, and their processor twin | 4 |
| 5.4's steps 1 to 3, 5, 6: suitability, local shifts, the choice, one material, rules not growth | A new pair, cover.ts `coverAt` ⇔ `COVER_GLSL` | 3, 4 |
| 5.4's step 4: plants within | land.ts, far.ts, forest.ts, through `coverAt` | 5 |
| Trees and rocks at their real size at every distance | Placement, impostors, painted tops: one size function | 5 |
| The air's veil, 50 to 150 km | The real sky's next step (REAL_SKY_PLAN item 5), not here | — |

## What is made and kept

1. **The tile's shape** (`SHAPE`, levels 1 to 4): four halves a sample.
   - **valley-ness**: its distance from its stream over the valley's reach there (0 on the stream, 1 at the top of its side, held under 2): a ratio,
     so it reads well between samples; from what `valleyAt` measures and throws away today;
   - **ridge-ness**: 1 − (d2 − d1)/(d2 + d1), d1 and d2 its distances to its stream and to the nearest piece of another (nothing knows a ridge today);
   - **wetness**: the log of its stream's width, less where its bed falls steeply;
   - **hollow**: how deep it would fill, by a priority flood over the tile and its border, made on the processor after the tile whichever made it
     (so both ways agree): closed concave ground, for frost pockets and small hollows' water.
   A third draw of the tile maker (`u_pass` 2), one output, as tileLists.test asks (two outputs at once compile again at the first draw: 6 s more
   in Firefox; its asserted line `o_tile = u_pass == 0 ? land : water;` changes); it runs the whole of `TILE_FS` again: some 1.5 ms a tile instead
   of 1. `tileOf` its twin. Kept beside the tile's water, sent to the card as `u_shapes` (128 × 66² × 8 bytes: 4.5 MB).
2. **The patch atlas's spare half**: pass 0 writes `uvec4(own, target, 0, 0)` today; its two zeros carry each vertex's warmth brought to sea level
   (T0) and rain as halves, and its SHAPE in four bytes (RG32UI to RGBA32UI: +10 MB; a piece held some 37 kB, not 27: glTerrain.ts's figure and
   the Graphics "?" from it). The pixel takes its own warmth as T0 less the lapse at its own height, so the tree line never steps (an 8-bit
   warmth would put it in 77 m steps).
3. **The finer streams' chords** (phase 7): `twigsOf` one level further (level 3, some 1.85 km cells; level 4 only if measured cheap), lists per
   tile on the processor, a texture of pieces per slot (some 4 MB); the patch cuts to the nearest chord among its cell and its 8 neighbours. Not
   level-5 tiles: `tileId` stays as it is.
4. **The world's ice history** (`plan.history`: its ice ages and their reach, the processor's alone today) as a cube texture (phase 7).
5. **Tables**: `ANGLE` by material (soil, loose rock, scree; rock only as cliffs); `TONES`, each biome's and cover's few flat tones in each
   season, from the shared `landCover` (some 3 KB of uniforms). Both in the `camera` editor's saved defaults; their figures the owner's (D10). The
   provinces (phase 8) only fill rows of them: nothing earlier is undone.

The far land's fragment shader reads some 14 samplers already, against 16 a stage on some cards: `u_shapes`, the ice cube and the chords are
counted in before each is added (several fields packed in one texture where needed).

## Heights, kept pointwise

- **The rolling land joins the tiles.** `midAt` (±650 m) is a noise in the gate's frame today, offset so that it is flat under the gate
  (place.ts `midShift`), while the tiles, in the map's frame, are what place the gate: a tile holding it as it is would be circular. So it is read
  in the map's frame, as relief.ts was put on the sphere in the planet terrain's phase 6, its offset fixed per world, `midShift` gone; it is added
  in `tileOf` and `TILE_FS` before their valleys are cut, so they cut through it, in an existing noise loop of `TILE_FS` (it has 10 noise calls,
  tileLists.test's limit); the gate's flatness is judged on the tiles that hold it (`finestOf`). Where a tile is read, the patch, `overAt`, globe.ts
  and system/surface.ts add only what the tile lacks (`(1 − k) · midAt`, k the tile's fade-in); `drawnOf` and cameraPlace's test of the rolling
  land under the gate are written again. Masking it instead would put rivers on ridges wherever it is below zero.
- **The massifs' and the hills' means kept where they are**: in the patch and land.ts's `ownAt`, `h += 2,500 · MEAN · belts + mask · belts ·
  (massif − 2,500 · MEAN)`, MEAN measured, the hills likewise: real heights kept, the tiles untouched (cameraLod compares every tile with the
  first level). The mask is valley-ness (`smoothstep(0.1, 1, v)`); ridge-ness sharpens the crests.
- **Slopes held to their material**: relief.ts's value noise with its own slopes (a closed form), each octave damped by the slope the coarser
  ones made, softly held toward `ANGLE`; rock steeper only where its table allows. `FINER_GLSL`'s normals from the same slopes. This stands in
  for 3.12's amplification passes (thermal erosion's rubble to the feet, deposition): decision D14.
- **Behind `?land=next`** for the late height phases (7, 8): a variant chosen when the page loads, one source compiled, so compile time does not
  grow; one cutover for everyone.

## The ground

- **`coverAt`**, one function on both sides: its inputs the place's climate (T0 and rain from the atlas, its own height), its slope and aspect at a
  fixed scale (the tile's own slope, or the relief's gradient at a fixed size, the same at every preset) and the planet's axis, its SHAPE, its
  water (`w`: the surface near it, rivers, salt), the wind (phase 4), the season (the day).
- **Suitability** of each of `biomeAt`'s land biomes, as a margin: the least of its conditions that must all hold, the most of those of which one
  suffices (savanna's "or"), each in climate units over the plants' tolerance (some 1 °C, 15 % of rain), through a sigmoid: its sign is
  `biomeAt`'s decision, so on each map cell's mean climate the most suitable is `biomeAt`'s, and a transition's width follows the gradient. Then
  5.4's covers no climate class names, from local conditions (phase 4): bog, shrubland, lichen woodland, dune grass, salt marsh, mangrove, reeds.
  Section 6's finer names (heath, cloud forest...) when the terrain rules' step 4 gives them.
- **The choice**: crisp, by a field of thresholds (salt 2093) at two or three scales, laid on the land's shape (phase 4), its edges sharp; within
  the gate's `APRON` the most suitable, never the field. The pairs 5.4 names as held apart by a feedback (savanna and forest by fire, forest and
  bog, grassland and shrubland) by heavy-tailed patches (salt 2091). Where a pixel is wider than the patches, their shares' mean. One material a
  spot. globeGlsl.ts `groundAt` (with its pair biomes.ts and system/surface.ts), `farLand`, `nearGround` and the processor's placement all call it,
  and the trees read the same climate (globe.ts `climateAt`): the colour and the trees never disagree, the quality level changes only how much is drawn.

## The pairs, and how they are checked

| Pair | Checked by |
|---|---|
| `tileOf` ⇔ `TILE_FS` ⇔ tileLists.ts (SHAPE, chords) | `compareTiles`, a new `compareShapes` |
| terrainGlsl `landAt` ⇔ land.ts `heightAt`, `groundAt` ⇔ `RELIEF_GLSL` ⇔ `FINER_GLSL` | `compareTerrain`, terrainGround, chartMoves |
| cover.ts `coverAt` ⇔ `COVER_GLSL` | A new `compareCover`: 10,000 places, the share that disagree; the atlas read back within 1e-3 |
| globeGlsl.ts `groundAt` ⇔ biomes.ts ⇔ system/surface.ts | As today; the margins' signs against `biomeAt` on every map cell |
| `windsAt` ⇔ its GLSL twin; avalanche.ts ⇔ its GLSL | Tests on both sides' figures |

Vitest has no WebGL: scripts/bench/gpucheck.ps1 (headless Edge on the owner's card) runs the card's comparisons at the shots' places and writes
their worst and mean gaps, before each phase's commit; the figures go in its "Done". The constants come from one TypeScript object, written into
the GLSL (`${f(...)}`), as `APRON` is. A test that each of 2090 to 2093 is used by its one rule only (today's code reuses other numbers on purpose).

## What it costs

| Part | Its share of the 1.5 ms | Phase |
|---|---|---|
| The cover in the atlas | 0.1 | 1 |
| The masked relief and its slope limiter | 0.4 | 2 |
| Suitability, mosaic, materials | 0.3 | 3, 4 |
| Trees by suitability (drawing what placement chose) | 0.1 | 5 |
| Snow and scree | 0.2 | 6 |
| Features (chords, ice's forms) | 0.2 | 7 |
| Grain | 0.2 | 8 |

The 1.5 ms is all of the ground plan's room for "biomes: more plants, kinds of ground, relief": that plan's own ground work would share it later.
A phase over its share is cut down before the next one starts. Memory: some 20 MB more on the card. Tiles: some 1.5 ms each on the card instead
of 1. The map's build stays at 1.2 s until phase 8. Firefox's compile times measured at each phase. 30 km up is already 7.0 ms: the per-pixel work
there is watched first.

## What moves worlds

Heights move twice: **phase 2** (the rolling land in the tiles, the gate's flatness judged anew: every world's gate placed again; the masked
relief; the slopes held) and **phase 7** (the finer streams and ice's forms, at one cutover); **phase 8** too if it goes ahead (the provinces).
Each time: terrainStored re-stored with `-u`, a new `OWN_AT` from ownSearch.ts, cameraPlace, cameraLod and terrainValleys passing, the commit naming
the worlds that moved. **Phase 3** moves the tree line (6.4 °C of the growing season, D7), and `biomeAt`'s forest edge with it: some worlds'
gates' named biome changes. Phases 1, 4, 5 and 6 move no height: only looks, and where trees and rocks stand.

## Salts

2090 the mountains' features (cirques, cones, cornices, avalanche paths), 2091 plants' patches, ages and tree islands, 2092 the dry lands'
patterns, 2093 the cover's choosing field: none is used in the code, as a number or as a base and offset (2026-12-11; the lake districts take
2084 to 2088 and 2115 to 2119). 3.12's and 5.4's own 2056 to 2058 are taken by volcanoes.ts. Written into the terrain rules (8-9-seeds-3d.md).
