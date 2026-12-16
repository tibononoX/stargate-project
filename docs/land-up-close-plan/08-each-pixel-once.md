# 08. Each land pixel shaded once

Part of [the land up close plan](../LAND_UP_CLOSE_PLAN.md), after part 07. A plan, 2026-12-11. One phase at a time, each with the owner's OK;
`npm run check` before each push.

## Why

Part 07 found where the land's time goes from 10 km up: 23.4 ms a frame at 1920 by 1080 over the river through dry land, its geometry 0.2 ms,
the rest its pixels, each shaded some 2.7 times. The card's four samples a pixel shade a pixel again for each triangle touching it (15.1 ms without
them, `?noaa`), and the card shades in squares of four, the lanes off a thin triangle for nothing (1.90 shadings a land pixel without the samples,
1.0 for one pass over the window). 60 a second needs the land under some 15 ms, the frame steady under 16.7. The owner: "colour each land pixel
once". It is done in two steps, each a value of one Graphics setting, so that each is judged, kept or switched off alone. Both work only above
`BARE` (glTrial.ts, 3,000 m), where nothing but the land, the sky and the gate's disc is drawn and where the cost is. Below it nothing changes.

## The design

**Step 1, one sample a pixel** (web/src/tuner/camera/landOnce.ts `LandOnce`; its GLSL in glLandOnce.ts, so that shaderCost.test reads it).
- Pass A: the far land's program unchanged (`main.far`, or the trial's under `?landtrials`), drawn as `farLand` draws it, each half, into a
  framebuffer of its own at the canvas's size: an RGBA8 texture and a DEPTH24_STENCIL8 texture, 8 bytes a pixel, 16.6 MB at 1080. The pixels
  `?noaa` shades, at the same centres, with the same squares and derivatives: inside the land, the same colours to the bit.
- Pass C, in the canvas, where `farLand` draws now, each half: the pieces again, with `terrainDepth`'s vertex shader (TERRAIN_VS(HEAD)) and a
  shader of a few lines. The card's samples decide coverage and depth per sample as today: the sky (LEQUAL), the disc and all drawn after see
  the same land. Its colour: A's at its own pixel when A's depth there fits its own plane (dFdx and dFdy of its depth, taken before any branch;
  within half its change across a pixel and four steps of 2^-24); else that of the one of the 8 round it, land only, whose depth fits its plane
  best; none: the nearest in depth. texelFetch only, clamped at the window's edge. Its cost, about the plain colour's: 0.2 to 0.3 ms.
- Not chosen: one `gl_FragDepth` a pixel and an edge filter after (FXAA, SMAA): no filter brings back coverage finer than a pixel (far teeth
  would crawl), and WebGL2 has no multisample textures to shade the samples apart.

**Step 2, once a pixel.** A is replaced by four passes; C stays as it is.
- G: the pieces each half, TERRAIN_VS(HEAD, true) and a packing shader, into the 4 layers of one RGBA32UI array (framebufferTextureLayer, 4
  draw buffers) and A's depth-stencil, depth LESS set, stencil 1 where land. Its shader also works out the slopes' normal (finerGlsl's first
  block, its reads of `u_slopes`).
- classify: over the window, in aligned squares of four as the card's own: a square not all land, or whose 1/z (from t and its way) is not on
  a line along a row or a column within its tolerance (a silhouette, a ridge before a valley), sets stencil 2 on its four pixels.
- B: one triangle over the window, stencil equal 1, depth off: the far land's shader once a pixel into A's RGBA8 texture. Every lane a real
  pixel of one surface: no lane wasted, its derivatives across real neighbours.
- E: `main.far` again on stencil 2, depth EQUAL, depth mask off: the edges' squares shaded by the forward shader on its own triangles, exactly
  as in step 1. It needs `invariant gl_Position` in TERRAIN_VS, as the gate's sheet has it (gateWorld.ts). Nothing more to compile.

| Layer | first word | second | third | fourth |
|---|---|---|---|---|
| 0 | t = length(v_rel) (0: no land) | v_q.x | v_q.y | v_q.z |
| 1 | h = v_at.y | L = length(fwidth(v_at.xz)) | the slopes' normal, octahedral, 2 snorm16 | v_north: its angle, 16 bits; its latitude, snorm16 |
| 2 | v_climate.x | v_climate.y | v_k.x | v_k.y |
| 3 | v_k.z | v_depth | v_shape.x and .y, 2 unorm16 | v_shape.z (to 255 m) and the mesh's n.y, 2 x 16 bits |

- 32-bit floats unless said; one table, landOnce.ts `G_LAYOUT`, makes G's packing, B's unpacking and a TypeScript twin for the tests. With A's
  two textures 72 bytes a pixel: 149 MB at 1920 by 1080, 597 MB at 3840 by 2160. Only layer 0 and the depth-stencil are cleared a frame.
- Rebuilt in B, never from the depth: v_rel = t times the pixel's way (made as drawn() makes the sky's `way`); v_way = up + v_q / R (exact: v_q =
  R(d - up), glTerrain.ts); v_at.xz by TERRAIN_VS's own formula (read when bare only by the gate's light, within 100 m of it). Left out:
  v_slots, v_abk, v_along (only the slopes' block and the grid read them), v_color (0).
- B is fs(KIND.far, cover) built a second time: its `in` lines become globals filled from the array; its two footprints (glTrial.ts `px` and
  farLand's) a macro, `FOOT(p)`: length(fwidth(p)) forward, the stored L in B; its `openAt` the bare answer (`u_shaded` is 0 there). B has 13
  samplers of the 16 Direct3D allows a stage (the 3 sun maps and `u_slopes` out, the array in): 3 to spare. G has 1, C 2, classify 1.

**In drawn().** After the uniform loop (the new programs join its list): A, or G, classify, B and E, in their framebuffers; then the canvas
bound again, its viewport, its ranges, C in `farLand`'s place; the sky; the disc. One function gives the ranges (lens, depthRange, `within`)
to the canvas and to A, G and E alike (today inline in drawn() and farLand). Each pass sets its own depth function (the sky leaves LEQUAL,
the first frame has LESS), stencil, draw buffers and viewport, and puts them back. The `land` timer wraps each of them (cardTimer.ts sums them).

**Edges.** The card's four samples still decide what covers what: the skyline, ridges before far valleys, the terrain's end against the sky's
globe. Only the colour of an edge's samples on the far side changes: that of the nearest pixel centre of their own land (a pixel off at most),
where the card worked it out on their own triangle, past its edge. The coast is a colour edge inside the shader, smoothed by px as now.

**px and derivatives.** L is G's own fwidth, on the same triangles, centres and squares as today: both footprints (0.7 L, and L) to the bit, and
with them the clouds', the planet colours' and the tops' fades. tone() and the covers' borders (glTrial.ts `tone`, `s`) take their derivatives
across real neighbours in B: the same on one triangle, second order across two. Every square touching an edge goes through E.

**Precision.** 32 bits wherever a step moves a border: t, v_q (millimetres near the eye, for the look's noises), h (the sea's step, v_at.y
against the sea + 0.5 m), the climate (a 16-bit step, 0.016 °C at 20 °C, moves a cover's border), v_k, L, v_depth; 16 bits where a step moves
nothing (the normal, 3e-5 rad; north; the shape; the mesh's slope). The 24-bit depth only for C's match (0.36 m at 30 km from 10 km up).

**The two halves.** One depth buffer for both, the same depthRange calls: the near half wins the 2 % overlap, as in the canvas. B reads nothing
that differs between them (only the vertex shader's `u_see` does). E's EQUAL passes only the winner.

**Fallbacks.** Forward, as today: under BARE; the setting at 0; `v.plain` (the kawoosh's tool: nothing made); `?terrain=old`; the grid view
(fwidth of v_abk); a buffer incomplete or out of memory, a program that fails to link, MAX_DRAW_BUFFERS under 4: one console line and the step
dropped (2 to 1 to 0), never `broken`. Step 2 with a trial B has no build of: step 1, the trial in A. A pure `landWay()` decides, tested.
`?noaa`: C copies. `?holes`: magenta where no land. `?tint`: from the stored v_depth. Buffers made at the canvas's size rounded up to 64 px
and kept as it shrinks: 149 MB is not made again at each pixel of a window dragged.

**The programs.** A, C, G, classify and B asked for through `requestProgram`, kept out of `pending`: forward until they are ready. Not so in
Firefox and Floorp: the whole scene holds still while a wave compiles (lib/glProgram.ts `compiling`), so B, the far shader's size, is asked
for with the first wave there (E6). With `?landtrials`, B is built for the trials 4 and 6 to 8 too.

**The setting.** Graphics > the terrain, "The land coloured once a pixel" (detail.ts `once`: 0 as before, 1 one sample a pixel, 2 once a
pixel; DETAIL_RANGES [0, 2, 1]; every preset). Its words in the terrain section's "?": what each value does, from how high (BARE, from the
code), the memory it takes at this window's size (from G_LAYOUT's bytes), off as before. 0 by default until the owner OKs each step (E1, E8).
Saved with the camera's numbers; saved() fills it in an older file. Nothing new kept in the browser (/legal unchanged). No animation of its own.

**What it should save**, 1920 by 1080, 10 km up, the river, from part 07's numbers. A lane costs 8.6 ms of the land's pixels with the samples
((23.4 - 0.2) / 2.69), 7.8 without ((15.1 - 0.2) / 1.90): the model's own spread, 10 %. Step 1: the `?noaa` land and C, some 15.4 ms, the frame
16.1: at the limit, not steady alone. Step 2: G 0.5 to 1.0 (64 bytes a pixel written), the clears 0.15, classify 0.1, B (1 - f) times 7.8 to
8.6 and 0.45 of reads, E 0.15 and f times 15 to 20, C 0.2 to 0.3; with f, the land's share in edge squares, 1 to 10 %: 9.4 to 11.9 ms, about
10.5, the frame some 0.7 more. 50 km off at 3,200 m: about 4.8 ms. 1 km up and on the ground: as today.

## What may look different, and how it is shown

- Under 3,000 m: nothing. `invariant gl_Position` may move a vertex by its last bit anywhere; the shots on the ground and 1 km up must stay equal.
- Inside the land, step 1: nothing, but a pixel two of its triangles share takes one colour (its centre's), not their mix: under a level.
- Inside, step 2: tone()'s and the borders' widths from real neighbours where a square crosses a triangle: under a level, more at grazing creases.
- On the land's edges: the smoothing as today; the far side's samples a pixel's colour off, as above. A ridge thinner than a pixel, with no
  centre of its own near, takes its neighbour's tint. Step 2's edges are step 1's.
- At 3,000 m the frame switches way: the same inside, the edges a pixel's colour apart; shot at 2.9 and 3.1 km.
- Faster from 3 km up; 17 MB (step 1) or 149 MB (step 2) more memory at 1080; in Floorp, a longer first load (E6).

How it is shown. `landShot.compare()` (CameraTrial.tsx, on the next beat): the frame drawn with the setting at 0, then 1, then 2, each read back
at once (the canvas is not kept), on the same land and moment: the mean, 99.9th percentile and most, in levels of 255, inside and on edges apart
(the edge mask: where C borrowed, where classify marked; `?once=edges`). landShots.mjs `once`: the views in PNG in each mode; the sheet flips
under the mouse, the difference eight times brighter, crops four times larger at the skyline and at a ridge before a valley, the numbers. The
views: the five kinds 10 km up, 30 km and 400 km up, 50 km off at 3,200 m (E5), 2.9 and 3.1 km; 1 km and the ground, which must not change.
The owner flips the Graphics row in place while flying, 10 seconds each way, in Edge and Floorp: crawling at silhouettes shows there.

## The phases

0. **The swinging numbers settled, a clean 1080 baseline.** Nothing changes the look.
   What the runs already show (bench-results/land/*/profile.json): the first window after each jump is timed with no pieces drawn (quarters 0):
   parts-1080's first change was set against 11.71 ms, noaa's against 6.24, and the bases spread over 15 to 32 ms in four runs. The cold dry
   range's "as it is" fell from 17.5 to 14.9 ms inside one run (parts-10km). The relief off came to 8.18 ms at 1080 (parts-1080) and to 7.71 at the tree line, but
   to 17.15 at 1600 by 900 in another run (finer2-10km): one of them is wrong, and which is not known yet. The morph band (finerGlsl reads at depth 10 from k 0.04,
   10 to 14 km off from 10 km up) stays where it is for a fixed eye: to be seen, not presumed.
   Builds: landProfile.mjs throws away the first window after a jump and any whose frames made pieces or drew none (counts a frame: nodes,
   quarters by depth, made, waiting); records the eye's height over its land, `bare`, the chart's middle; shoots every change timed; times
   with the frame-rate limit off (the card always busy), one window at 60; reads the card's clocks (`nvidia-smi --query-gpu`, every 250 ms)
   and drops a window under the top clock. cardTimer.ts keeps the 95th percentile (tested on made-up times). LAND_TRIALS 10 and 11 paint
   where the relief is read and where the planet's own colours are, their shares counted in the shots. The limits read once. 50 km off at 3,200 m (E5).
   Done when: two launches of the river 10 km up at 1080 agree within 0.5 ms as it is and 1 ms a change; each swing named with its numbers;
   no window kept with pieces made or none drawn; the baseline here: the five kinds 10 km up, the river and the cold dry range 1 km up, 50 km
   off, the ground, with and without `?noaa`, the land and the frame, median and 95th percentile, beats dropped at 60 (frameClock.ts
   `takeClockWork`); MAX_TEXTURE_IMAGE_UNITS at least 16, MAX_DRAW_BUFFERS and MAX_COLOR_ATTACHMENTS at least 4 in Edge (Floorp's by the owner).
   Runs: one view a run, some 2 minutes; about ten, one at a time, some 20 minutes.

1. **Step 1, one sample a pixel.** LandOnce, A's framebuffer, C, the ranges' one function, `landWay()`, the setting's 0 and 1 and their "?",
   `landShot.compare()`, the programs asked for aside.
   Tests: landWay(); C's pick as a TypeScript twin on model rasters (a plane, a grazing plane, a 30° crease, a ridge before a valley along a
   row, a column and a diagonal, two pieces meeting, the skyline, a sliver one pixel wide); the pixel's way through shape() and turn lands on its
   centre within 1e-4 px (levels, rolls, sizes); detail.ts `once` in the defaults, ranges and presets; tips.test lists the terrain section's
   rows (TERRAIN_SWITCHES, `once`) as their "?" was last read; shaderCost: C at most 2 samplers, no derivative in its loop.
   Done when, at 1920 by 1080: the river 10 km up, the land at most 16.0 ms and within 0.6 ms of its `?noaa` land (phase 0's); the four other
   kinds within 0.6 ms of theirs; inside, the mean at most 0.1 level, the 99.9th percentile at most 2; pixels where C borrowed at most 3 % of
   the land's; 1 km up and the ground equal (mean 0); 2.9 and 3.1 km alike; Floorp draws it; the sheet OK'd.
   Runs: landProfile `{ detail: { once: 1 } }`, the five kinds, one a run.

2. **Step 2, once a pixel.** G_LAYOUT, G, classify, B (`FOOT`, the slopes' normal from G), E, `invariant gl_Position`, the setting's 2.
   First a checkpoint: G and B alone over all the land (`?once=B`: B into the canvas at one sample, its edges jagged), B's time at 1080 on the
   slowest view, against B drawing one plain colour. Over 10 ms: stop and report.
   Tests: G_LAYOUT's round trip (32-bit floats and bits exact, 16-bit fields within half a step, the normal within 4e-5 rad over 10,000 ways,
   clamped, never wrapped, 64 bytes); every `in` of fs(KIND.far) unpacked or rebuilt in B's text; B at most 13 samplers, no texture() with an
   implicit level, its derivatives in FOOT, tone and the borders only, none in a loop; TERRAIN_VS has `invariant gl_Position`; classify's rule
   on model rasters of the real quadtree's triangles 3 to 400 km up: no silhouette left inside, its false edges counted.
   Done when, at 1920 by 1080: the river 10 km up, the land at most 12 ms (aim 10.5), the frame's median at most 12.7 and its 95th percentile
   13.5; every view 10 km up at most 12; 30 and 400 km up no slower than step 1; 50 km off (3,200 m) at most 6; edge squares at most 6 % of the
   land 10 km up (read back); E leaves no pixel uncoloured; inside against step 1, the mean at most 0.2, the 99.9th percentile 3, at most 10
   on 0.01 % of pixels; edges within a level of step 1's; at the 60 limit, 10 seconds' flight 10 km up drops no beat; the programs ready in
   Edge at most 25 % later; Floorp draws it; the sheet OK'd.
   Runs: landProfile `{ detail: { once: 2 } }`; B as one plain colour (G, classify, E and C alone); B's trials 6 to 8 under `?landtrials`.

3. **On by default**, once the owner has seen the sheets: `once` 2 in Medium, High and Ultra, 1 in Low (E8); this part's "Done", part 07's
   last section, docs/layout's lines (landOnce.ts, glLandOnce.ts), the journal. Done when: three runs of the slowest view within 0.5 ms of
   each other, as phase 2 found them.

4. **Under 3 km**: done on 2026-12-16, step 2 from 700 m up on a world with water (glTrial.ts `ONCE_FROM`). B needs no sun map there: past some 300 m from the eye the
   land reads none, and what is nearer is marked with the edges and drawn by E (FS_CLASSIFY). Figures: docs/frame-rate-plan/05.

## Risks, and what is unknown until built

- The lane model is a model: B's time is known only at phase 2's checkpoint. Its warps mix triangles and pieces; its branches (the relief's
  fade, the planet's colours) may diverge more.
- f, the share in edge squares, is guessed (1 to 10 %); grazing views over ranges cost E most. classify may mark inner squares (only time) or
  miss a soft silhouette (its widths wrong on a few pixels): the model test bounds both.
- E's EQUAL rests on `invariant gl_Position` through ANGLE, as the gate's sheet does. If it leaves holes: LEQUAL with a small polygon offset.
- The swings may not settle (if the card's clocks are the cause: E7). The first windows were wrong so far: part 07's changes are read again.
- B fits only bare; a new texture or input of the far shader must be counted, packed or rebuilt for it (the tests fail first).
- Memory: 597 MB at 3840 by 2160; out of memory falls back to step 1. Two copies of the far shader: B's link time measured in Edge
  (`?timing`'s readyIn), Floorp's by the owner; Firefox has no timer, there only the pictures are checked.
- The rest of the frame (pieces made while flying, the sky's read back) is outside the land's time: the flight's dropped beats show it.

## The owner's decisions it needs

- E1: two steps, each a value of one Graphics setting, off until its look is OK'd. Recommended: yes.
- E2: an edge's far-side samples coloured from the nearest pixel centre of their own land, coverage the card's. Recommended: yes, on the sheet.
- E3: the edges' squares shaded by the forward shader (E, exact), not B with estimated widths. Recommended: E; estimated only if f is over 8 %.
- E4: `invariant gl_Position` in every land program (E needs it; a last bit anywhere, the shots check). Recommended: yes.
- E5: the bench's "50 km off" at 3,200 m, bare, its shots changing; one row kept at 3,000 m. Recommended: yes.
- E6: in Floorp, B compiled with the first wave (a longer first load, never a pause in flight); in Edge after the first frame. Recommended: yes.
- E7: the bench timing with the frame-rate limit off and the card's clocks read; if they still swing, the owner sets "prefer maximum
  performance" for the bench's browser (their setting, never changed by us). Recommended: yes.
- E8: once OK'd, Medium, High and Ultra at 2, Low at 1 (17 MB, not 149). Recommended: yes.
- E9: under 3 km the land stays as it is, unless phase 0 finds frames there over 16.7 ms at 1080. Recommended: yes.
