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
