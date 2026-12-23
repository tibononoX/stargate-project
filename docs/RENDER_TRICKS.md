# Render tricks: what big 3D games do, and what we could take from it

Notes kept for later (the owner, 2026-12-10), from a talk on how GTA VI draws a frame (Digital Foundry's analysis of it); then, 2026-12-13, how
games and papers draw snow, for Play in 3D's phase 6. Each technique: what it is in a few words, what it costs, its limit; then where our 3D world
(Play in 3D, `src/tuner/camera/`, the trees of `src/tuner/trees/`, the game's scene in WebGL2) stands, and what we could do. The items worth
doing are in docs/BACKLOG.md ("Render tricks"); the snow's are planned in docs/land-up-close-plan/15-the-snow.md.

Our constraints, which change the answers: **WebGL2 in a browser** (no compute shaders, no hardware ray tracing, no
mesh shaders), any graphics card from a phone to a desktop, the owner's frame rate limit (60 fps by default:
16.7 ms a frame, all of it ours to share with the page), shaders that must compile quickly (docs/GL_PLAN.md,
test/shaderCost.test.ts), and the art's flat, painterly look (never photographic). Sections 14 to 18 are for the Rust game, whose
constraints differ (their openings say them).

**The index.** Its text is in [docs/render-tricks/](render-tricks/), one file per part (the owner's rule, 2026-12-10): read only the part you
need. Section numbers are kept: code and docs cite them ("RENDER_TRICKS section 9").

| Sections | Part | What it holds | Lines |
|---|---|---|---|
| 1 to 9 | [01-a-frame-as-gta-vi-draws-it.md](render-tricks/01-a-frame-as-gta-vi-draws-it.md) | A frame as GTA VI draws it: rasterization, shadow maps, TAA, reflections, bounced light, upscaling, BVHs, octahedral impostors (built for the trees); what to do first for the forest | 183 |
| 10 | [02-snow.md](render-tricks/02-snow.md) | Snow: what shipped games did and what it cost (Arkham Origins' footprints), the papers, coverage without contour lines (height blending), exposure baked or derived, the antisymmetric wind weight, shading (albedo cap, blue shade, still glints; why physical glints are out), snow on things and crowns, a footprint texture scrolled round the player, drifts and sastrugi, what fits 0.2 ms | 169 |
| 11 | [03-the-ground-in-relief.md](render-tricks/03-the-ground-in-relief.md) | The ground in relief near: displacement (finer pieces moved) against parallax (the texture read where the view meets its relief), what each costs, what we use each for | 35 |
| 12 | [04-the-sun-through-the-leaves.md](render-tricks/04-the-sun-through-the-leaves.md) | The sun through the leaves: how much of its disc is seen (occlusion queries), its glare held to it; its light through the gaps of the crowns and round their edges (light scattering in screen space, from the frame's brightness); what is left | 52 |
| 13 | [05-far-from-the-origin.md](render-tricks/05-far-from-the-origin.md) | Far from the origin: what 32-bit numbers hold out in space, floating origins (Kerbal Space Program) against drawing from the eye in 64-bit, what Play in 3D does | 44 |
| 14 | [06-plants-and-stones-made.md](render-tricks/06-plants-and-stones-made.md) | Plants and stones made from a seed, for the Rust game (wgpu, compute, one sample a pixel): areoles and ribs (Vogel, Fowler, Altesor and Ezcurra, Shipman and Newell), Infinigen's cacti, mushrooms and boulders, bamboo's nodes and internodes, mushroom outlines morphed, Ghost of Tsushima's and AMD's grass, one builder for all (SpeedTree, Runions), placement by footprint (Horizon), culling and drawing fast, cut-outs at one sample a pixel (hashed alpha or Castaño's mipmaps), wind, variety without twins; bushes', small plants' and climbers' methods in the plan's parts 09 to 11 | 200 |
| 15 | [07-light-in-true-amounts.md](render-tricks/07-light-in-true-amounts.md) | Light in true amounts, toned once at the end, for the Rust game's new light: how the light is metered (ours, from the light itself), the published curves beside the game's own with what each does to a bright colour (our sums), what moves when a mix leaves the screen's numbers, smoothing over frames in light and what DLSS asks, bloom as the eye's glare, bands and the float pictures, HDR screens | 169 |
| 16 | [08-one-light-lamps-and-shade-in-the-air.md](render-tricks/08-one-light-lamps-and-shade-in-the-air.md) | One light for every material with a painter's answer (Gooch, Team Fortress 2), lamps by squares of the screen and depth (Olsson, Bevy), shade in the air between peaks (five ways, what the game already has to feed them), published costs and the eight things to measure in our game | 112 |
| 17 | [09-what-a-sun-looks-like.md](render-tricks/09-what-a-sun-looks-like.md) | What a sun looks like, kind by kind, for the Rust game's suns: its width and brightness from its warmth alone (a table from 1,300 to 100,000 K), its true colour to an eye (Harre and Heller), its edge, cells, spots, flares (Proxima's, 68 times its light), the corona, dead stars (a neutron star's point, a black hole never seen from its world, its disc), two suns' coloured shadows, pairs that touch; each figure marked read, summary, memory or our own sum | 142 |
| 18 | [10-how-suns-are-drawn.md](render-tricks/10-how-suns-are-drawn.md) | How suns are drawn: Elite, Space Engine, Star Citizen, Outer Wilds, Sunshine, Interstellar (little is published); a black hole in a frame's time by tables (Bruneton); the eye's glare and a lens's; what fits a frame with no room left, and how to draw a face with no marbled pattern | 90 |
