# Render tricks, section 12: the sun through the leaves

A part of [RENDER_TRICKS.md](../RENDER_TRICKS.md), its index. What was done (the owner, 2026-12-13, two items of the backlog: the sun's glow drawn over
the gate's stone as if the stone were not there; in the woods with the sun low behind the trees, "the sun's disc and its glare broken by the crowns, the
light through their gaps and round their edges, the sky between them"): Play in 3D's `src/tuner/camera/sunSeen.ts` and `sunShafts.ts`.

What was wrong: the sun's glare in the eye (glSky360.ts `glareAt`, CIE's disability glare for a camera) is added over every pixel by every shader, the land's,
the gate's, the trees', by how far each pixel is from the sun alone. Nothing asked whether the sun itself was seen: behind the ring, a bright halo on its
stone; behind a crown, the same blur over the leaves, never broken. And the disc cannot stand out by itself: its exposed light (some 690,000 times the
sky's unit before the air, world 3000 at 22°) and the sky round it both go white through the tone curve (globeGlsl.ts `asSeen`): what reads as the sun is
its glare.

## 12.1 How much of the disc is seen: occlusion queries

What it is: once all that stands is drawn, 16 points spread over the sun's disc (a sunflower's pattern) are drawn as far as the sky, just before its depth
(0.99998 against the sky's 0.99999), colour off, each inside its own `ANY_SAMPLES_PASSED` query. The card says later whether any sample of each passed
the depth test; the share that did is the share of the disc seen. It is read a frame or two later (WebGL never gives a query's answer in the frame that
asked: up to 3 frames' worth are kept out), eased 0.6 of the way to each new reading. The glare is held to it (`u_glare.a`).

Why so: reading the depth back (`readPixels`) would wait for the card each frame; the frame is drawn straight to the canvas, whose depth WebGL2 cannot read
as a texture. A query costs one tiny draw and nothing to wait for.

Its limits: out of the window its points are clipped, so the share stays as it was last seen; one frame or two late (unseen at 60 fps); 16 points, so a
disc broken by leaves moves in steps of 1/16.

## 12.2 Light through the gaps: light scattering in screen space

What it is: the light that comes through the gaps of what stands before a bright light, scattered by the air toward the eye, drawn as a radial blur of the
light's own picture toward its place on the screen (Mitchell, "Volumetric light scattering as a post-process", GPU Gems 3 ch. 13, 2007). Games mask the
light by the depth (only the sky gives light) or, without it, by brightness (Unity's old Sun Shafts effect had both).

Ours, by brightness, as the depth cannot be read: the canvas's frame copied (its samples resolved at its own size first, into a picture of the same format:
RGBA8, or RGB8 where the card says so, asked once), halved; then at a quarter of the size, from each pixel 32 steps toward the sun (90 % of the way), each
step alike, each giving the brightness of what it falls on (from 0.8 of white to 0.96) the nearer the sun the more (exp(−off / 16°)); the sum as far from
the sun as the pixel is fading (exp(−off / 18°)); laid over the frame as light (screen), in the sun's colour through the air (its brightest colour 1),
as strong as 2.2 times what the clouds and a moon leave of it. Its steps start a little apart from pixel to pixel (interleaved gradient noise): no bands.

What it gives: the crowns' edges toward the sun lit by the bright sky behind them, light through the gaps between trunks and leaves, the glow of a sun
hidden by a crown broken by its shape. A setting, Graphics' "The sun through the leaves" (none on Low).

Its limits: what is as bright as the sky round the sun gives light as the sky does (a sunlit white wall beside the sun: rare); the sun's own glare on the
leaves round it counts when the sun is seen; only what is in the frame gives light, so none while the sun is out of the window by more than 0.6 of it,
and no rays from what is beyond the window's edge. Cost: a resolve the frame's size, a copy at half size, one pass of 32 reads at a quarter; not
measured on the owner's card yet.

## 12.3 What is left

- Leaves lit through from behind (forest.ts and canopy.ts `litLight`'s `through`): as strong as the cube of how straight the sun is behind them, and only
  where its shadow map lets the sun reach them, the crowns' edges mostly. A diffuse light through each leaf, as much as half its light from the front,
  would light the backlit crowns more; not done, as it changes every crown's look against the sun.
- Light in volume (froxels: the air in cells along the view, as in Frostbite, Hillaire 2015): real shafts from any side, in mist; too costly in WebGL2.
- The disc brighter than white (a bloom from half floats, as the 2D game's lib/glBloom.ts): our canvas draws in 8 bits.
