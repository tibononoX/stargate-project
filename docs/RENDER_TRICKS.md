# Render tricks: what big 3D games do, and what we could take from it

Notes kept for later (the owner, 2026-12-10), from a talk on how GTA VI draws a frame (Digital Foundry's analysis of it).
Each technique: what it is in a few words, what it costs, its limit; then where our 3D world (Play in 3D, `src/tuner/camera/`,
the trees of `src/tuner/trees/`, the game's scene in WebGL2) stands, and what we could do. Nothing here is started; the
items worth doing are in docs/BACKLOG.md ("Render tricks").

Our constraints, which change the answers: **WebGL2 in a browser** (no compute shaders, no hardware ray tracing, no
mesh shaders), any graphics card from a phone to a desktop, the owner's frame rate limit (60 fps by default:
16.7 ms a frame, all of it ours to share with the page), shaders that must compile quickly (docs/GL_PLAN.md,
test/shaderCost.test.ts), and the art's flat, painterly look (never photographic).

## 1. Rasterization and the depth buffer

Triangles projected onto the screen, each covered pixel coloured; a depth buffer keeps the nearest. Fast because the
card is built for it; blind to light (a triangle knows nothing of what shades it).

**Us:** the same. What costs us is not the pixels but the **triangle count** and the **overdraw** of the leaf cards
(each card cut out pixel by pixel with `discard`, many cards over one pixel).

**Could do:**
- **Levels of detail for the trees** (the main lesson for the forest): the full tree (5k to 19k triangles) only for
  the nearest few dozen; a middle version of its clumps with fewer, bigger leaf cards (~2k to 3k); far off a few
  crossed cards or one picture turned to the eye (an impostor), tile by tile as `far.ts` already lays its far woods. Fade
  between levels with a dither so nothing pops.
- **Draw the opaque things front to back** (wood, rocks, the gate) and the cut-out leaves after them, so the depth
  test throws away the hidden pixels before their shader runs.
- **A depth-only pre-pass for the leaves** when overdraw shows up in the measures: their cut-out drawn once into
  depth with a cheap shader, then coloured once with `EQUAL` depth. Only if measured to pay.
- **Alpha to coverage** for the leaf cards (with MSAA on): their cut edges smoothed by the samples instead of `discard`'s
  hard step, which crawls as one moves. Nearly free where MSAA is already on.

## 2. Shadow maps (and cascades)

The scene drawn again from the sun, depth only; a pixel is in shadow if the sun's depth says something nearer stopped
the light. Several maps at once (cascades): sharp near, coarse far. Limit: resolution, thin things fall between texels,
blocky edges.

**Us:** Play in 3D has this already: a near map, a far coarser one, and one of its own for whoever walks
(`glTrial.ts` `shadow`, `shadow2`, `shadow3`), kept until something in them changes. The model viewer's trees use a
planar stencil shadow (exact on flat ground only).

**Could do:**
- **Leaves in the shadow maps through their cut-out** (the same `cut()` in the depth pass), or their shadow is the cards'
  rectangles. The trees' shadows are most of a forest's look.
- **A crown's shadow from its clumps** in the far cascade (ellipsoids, a few triangles) instead of every card: far
  shadows can't show single leaves anyway.
- **Stable cascades**: snap each map to its texel size as the eye moves, or its edges shimmer.
- **Soft edges by distance** (a few taps of percentage-closer filtering, wider the further the caster): softer shadows
  far from their caster, as real ones are, without ray tracing.
- **Update the far map less often** (every few frames, or as the sun moves a texel): the sun crawls.

## 3. Temporal anti-aliasing (TAA)

The pixel grid shifted a fraction of a pixel each frame, each frame blended with the last ones (reprojected by motion
vectors): several samples a pixel for about the cost of one. Limit: ghosting, a faint trail behind what moves.

**Us:** none; MSAA (`antialias: true`) on the trial's canvas. Leaf cards' cut edges and thin twigs crawl.

**Could do (later, carefully):**
- A **TAA pass** would calm the leaves, the grass and the far forest more than anything else. It costs a motion vector
  buffer and a history; it fights the rule that nothing smears (the kawoosh, the characters) and the owner's
  "never a flicker" rules for photosensitive players: tried on the forest only, measured, shown before kept.
- A cheaper first step: **alpha to coverage** (above) and leaf cards that **fade before they turn thinner than a pixel**
  (their mip level or their size on screen).

## 4. Screen-space reflections

The finished frame reused as the world to reflect: each shiny pixel walks along its bounce over the depth buffer and
copies the colour where it goes behind something. Cheap; can only show what is on screen.

**Us:** the 2D game's puddles mirror what lies behind them (`glCompositor.ts`'s mirror). Play in 3D's water, lakes and
rivers (TERRAIN_PLAN phase 5) don't reflect yet.

**Could do:** for still water in 3D, **SSR over the trial's frame** (a short march, few steps, at half resolution),
falling back on the sky's colour where the ray leaves the screen (the sky is drawn whole by `glSky360.ts`, so the
fallback is good). Ruffled by the wind as the 2D puddles are. A lake reflecting its far shore and the sky is most of
what water looks like in the Witness's style.

## 5. Ray-traced reflections

Rays from the shiny surface into the whole scene. Needs hardware ray tracing and a denoiser.

**Us:** out of reach in WebGL2. **Planar reflections** are the old way that still wins for a flat mirror (a lake, a
pool): the scene drawn again mirrored under the water's plane, at low resolution, only the big things (land, trees'
low versions, the gate). Worth it for one big lake in view; never for every puddle.

## 6. Global illumination (bounced light)

Light bouncing off one surface onto another (a red canopy tinting a white car). Baked ahead of time (free, but frozen)
or traced each frame (costly, noisy, smoothed over frames).

**Us:** the rule "no light comes from nowhere": what is lit is lit by what shines there. We approximate the bounce
with the sky's own colours (`skyOver`, `litBySky`), the ground's tint, and in the trees the crown's darker, cooler
inside.

**Could do, cheaply, within the rule:**
- **Ground bounce**: the underside of things (crowns, the gate, a character) lit a little by the ground's colour under
  the sun (the grass greens a trunk's foot, snow brightens everything's underside). One term in each shader.
- **Ambient occlusion baked into the meshes** we make: our trees, rocks and the gate are generated, so each corner can
  carry how open it is to the sky (worked out once in the worker: rays from the corner against the tree's own mesh).
  Darker forks, root hollows, inside of the crown, for free at draw time.
- **A forest's own shade**: under a wood's canopy the sky light is smaller (how many crowns over a place: from the
  forest's density map), so the ground and the trunks under trees darken as in a real wood.
- Light probes (a few points storing the light arriving from each direction, blended) only if the world gets rooms or
  caves in 3D.

## 7. Upscaling

Draw fewer pixels, stretch them to the screen (spatially, or with past frames and a trained network). Saves the cost of
each pixel, not of the triangles.

**Us:** the trial draws at the full device pixel ratio.

**Could do:**
- **A render scale**: draw the 3D world at 0.67 to 0.85 of the screen's pixels on a weak card or a high-dpi phone,
  stretched with a sharpening pass (FSR 1's kind: spatial, one pass, works in WebGL2). Offered in Settings > Display
  next to the frame rate limit, automatic if the frame rate falls under the limit.
- **Expensive passes at lower resolution**: the clouds already are (half resolution); the sky, the far land's air,
  and any future water reflection can be too.

## 8. Finding what a ray hits: bounding volume hierarchies

The video ends on how a ray finds its triangle among millions: boxes within boxes (a BVH), a ray testing a box before
what is in it, a few dozen tests instead of millions.

**Us:** the same idea is how we should **cull and choose levels of detail**: trees grouped in tiles (as `far.ts` and
the land's pieces are), a tile tested against the view (`cull.ts` `planesOf`) before its trees, a tile far off drawn as
its low version without looking at each tree. It also serves the characters' collisions with trees and the
baked ambient occlusion above (rays against a tree's own triangles in the worker).

## 9. Octahedral impostors (the owner's question, 2026-12-10)

**Done for the four trees, in the 3D model viewer** (2026-12-10; src/tuner/trees/glTrees.ts): 12 by 12 pictures of 128 px over the
hemisphere, colour and cover in one texture, the surface's way (two numbers, in each picture's own frame), depth and shade in the
other, both with their mipmaps (about 25 MB on the card a species); the three nearest pictures blended, lit live, their depth written
so they sit among the rest; their shadows from the picture nearest the sun. With a middle level (make.ts: coarser wood, three leaf
cards in seven): oak 19,392 / 6,200 / 2 triangles, beech 12,804 / 4,290 / 2, birch 9,224 / 3,398 / 2, spruce 4,850 / 2,118 / 2 (every
limb and bough that holds leaves kept at the middle level, as a tube of fewer sides: none float). The
levels fade into each other by a dither fixed on the screen, the one going and the one coming sharing the pixels (glTrees.ts
`levelsAt`: in full to 27 m, fading to 33; the middle level to 64, fading to 76; then the impostor). In Play in 3D's forest too (camera/forest.ts): its pieces' trees at
the three levels, the far woods' trees as impostors; each tree in three shapes, the twelve impostors one layer each of two texture
arrays, their pictures 96 px there (about 170 MB on the card). Still to do: smaller pictures
for the farthest.

Not from the video. A tree baked once into pictures of itself seen from many directions, then drawn far off as one quad
turned to the eye, its picture the one baked from nearest the eye's direction. **Octahedral**: the directions are laid
on an octahedron folded flat into a square grid of frames (12 by 12, say), so they cover every way evenly, from the
side and from above, and the three frames round any direction are found with a little arithmetic, no table.

What each frame holds, so the impostor is lit as the tree is, live: its **colour and cut-out**, its **normal** (our
crowns' clump normals, smooth volumes: they bake well) and its **depth** (for a little parallax, blending the frames
without ghosting, and for the depth buffer so the impostors sort with each other and the land). Optionally its
crown's ambient occlusion in the colour's spare channel.

**Why it fits us:**
- Two triangles a tree instead of 5k to 19k, and the silhouette right from any side, **from above too**: Play in 3D
  flies up and out into space, where crossed cards or a billboard turned only round its axis fall apart.
- The sun moves and the weather changes: lit per pixel from its normals, the impostor follows the light, the shadow
  side cool and the lit side warm, by the same painterly rule as the full tree (glTrees.ts's lighting, shared).
- Baked in the browser, no files: the trees are generated (make.ts), so the atlas is drawn on the graphics card once a
  species as the world loads, a few milliseconds, and nothing goes in the public repo.
- Each tree turned and tinted its own way for free: the lookup uses the eye's direction in the tree's own frame.
- In the shadow maps too: drawn from the sun, an impostor picks the frame seen from the sun, its cut-out the crown's
  real outline.

**Its limits:**
- **Memory**: frames of 128 to 192 px, 12 by 12, colour and normal-depth: about 6 to 12 MB a species with its mipmaps;
  four species and a few seed variants each, 50 to 100 MB on the card. Fewer, smaller frames for the far ones.
- **Every impostor of a species is one tree**: variety by turning, scale, tint, and two or three baked variants each.
- **The wind**: the whole picture can sway at its top, never each leaf. Far off, that is all the eye sees.
- **Blending three frames** softens the picture a little and can shimmer as the eye goes round; the depth-aware blend
  and a fade over the last part of each frame's range keep it calm. Must stay well within the owner's no-flicker rule.
- **Up close** it shows: kept beyond 40 to 80 m, faded into the mesh with a dither over a few metres.

**Where it goes:** the forest's levels become: full tree (near, a few dozen), a lighter tree of fewer bigger leaf
cards (middle, up to ~60 m), the octahedral impostor (from there out to where `far.ts`'s far woods take over, or
replacing them). (Built: to some 400 m, then one picture of it a tree, a point of the card's, to 10 km: docs/land-up-close-plan/12-the-trees.md.) The work: a bake pass (each frame a small camera on the octahedron's direction, the tree drawn by
glTrees.ts's shader into colour and normal-depth targets), an impostor shader (the octahedral lookup, the three
frames' blend, the shared lighting), instanced quads tile by tile with the existing culling.

## What to do first, for the forest

1. Levels of detail for the trees, with dithered fades (the cost is the triangle count: section 1): the far one an
   octahedral impostor (section 9).
2. Leaves' cut-out in the shadow maps, crowns as clumps in the far shadows (section 2).
3. Alpha to coverage on the leaf cards (section 1, 3).
4. Ambient occlusion baked into the trees' corners, and the ground's bounce (section 6).
5. A render scale for weak cards (section 7).
6. Later, measured: TAA on the forest; reflections on still water (sections 3, 4, 5).
