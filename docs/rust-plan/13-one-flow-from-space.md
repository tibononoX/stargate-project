# 13. One flow of detail from space to the ground: what others do, and a design

Part of [RUST_PLAN](../RUST_PLAN.md). The owner, 2026-12-22, after the shelves that changed shape on the way down (videos 11-45-51 and 13-48-48): "Start research
on how games who did space to ground planets do their LODs transitions etc, look mostly for realistic games ... We need a proper 'flow' of the detail, from
ground to space ... no land shifting around, no coastlines morphing etc, if a detail isn't drawn it should be because it's too small to see. All while making
it efficient. And all while using our planet generation to feed it (that planet generation can change too ... there's no limit set in stone)". He asked
whether baked normal maps or parallax could keep relief right as the sun moves. Researched the same day; nothing here is built. [Part 11](11-planets-from-space.md)'s
rule stands and this is how to keep it: **a thing keeps its place, width, height and mean colour at every distance; coming nearer only adds to it.**

## Why ours shifts (measured, 2026-12-22)

- **Each map level is worked out on its own**, from the coarse planes with more noise octaves (`world/src/tiles`, `finer_for`): the third level is not the
  second refined, so its average is not the second's, and where the land lies near the sea's level an octave more turns land to sea (BUGS: the shelves).
- **The bake and the live land answer different questions.** The bake averages the rules' *results* over 0.6 km; the live land runs the rules once a pixel
  on inputs read at its own size. The rules are not linear (the coast's threshold, the snow line, a shallow sea's colour by depth), so the two disagree:
  over world 3000's shelf at 0.71 N, 41.05 W the live land draws it 80 km wide below some 300 km and the bake a thin rim above (F4's colours, `fromHigh.wgsl`
  `levelsTinted`). Bruneton and Neyret's survey of filtering is about exactly this: shading averaged inputs is not averaging shading
  ([HAL](https://hal.archives-ouvertes.fr/inria-00589940)).
- What is sound already: the pieces' quadtree on the cube, each piece turning into its parent before it goes (CDLOD, Strugar 2009,
  [repo](https://github.com/fstrugar/CDLOD); `world/src/pieces`); the air (part 11, B).

## What the realistic games do

What is first-hand is little: talks and blogs, never their code. Marked **1st** (their own word), **2nd** (a wiki or the press on their talks), **forum** (players).

| | Their data across scales | Hiding the steps | The far land's look | What players see go wrong |
|---|---|---|---|---|
| **Star Citizen** | 4 km tiles of height, normal and colour maps blended over the planet; since 2019 (Planet Tech v4) the ground's material chosen by temperature and humidity layers, "you can see the actual ground texture from outer space", where it had a baked global picture (**2nd**, [CitizenCon 2019](https://theimpound.com/blogs/star-citizen-wiki/planet-tech-v4)); v5 (Genesis) more layers (soil, geology, erosion) and a terrain cache at several scales, the far shader reading what covers the ground so a forest shows from orbit where no tree is drawn (**2nd**, [Genesis](https://starcitizen.tools/Genesis_(Star_Engine))) | detail by triangles a pixel; objects dissolve (**1st**, [Sean Tracy, 2016](https://gamersnexus.net/gg/2636-citizencon-parallax-occlusion-mapping-sean-tracy-interview)) | parallax on near materials, their heights all about 0.5 so they share a ground; cascaded shadows for planets (**2nd**) | tiles and rocks repeating (**forum**) |
| **Elite Dangerous** | a cube of quadtrees, heights made on the card by noise fed with the planet's own data; Odyssey "start big and refine small" (**1st**, [80.lv](https://80.lv/articles/generating-the-universe-in-elite-dangerous/)) | a setting, never explained | far patches flat, with made normal and height textures: "can lead to the surfaces looking flatter than they would be"; shadows each patch works out for itself and its neighbours, "traditional shadowing" near (**1st**, same) | ground swelling as one nears it, colours shifting, uglier from orbit (**forum**, e.g. ["Mighty Morphin' Terrain"](https://forums.frontier.co.uk/threads/mighty-morphin-terrain-ranges-or-can-i-reduce-undulating-ground-generation.617011/)) |
| **Flight Simulator** (Asobo) | a quadtree of tiles, each a level deeper while not "precise enough" for the screen; elevation, photos and a water mask as separate layers (**1st**, GDC 2022, [slides](https://www.asobostudio.com/files/inline-images/Designing_Terrain_System_Fuentes_Lionel.pdf), read in part) | skirts, or a mask per tile ("works but expensive") | the photographs | mountains and coasts "constantly morphing", water creeping up cliffs where the mask and the heights disagree (**forum**, [thread](https://forums.flightsimulator.com/t/bug-logged-mountains-coastlines-constantly-morphing-since-the-usa-uk-nordics-world-updates/339453?page=5)): ours, in another game |
| **Outerra** | the Earth's heights (90 to 150 m), each finer tile its parent made smooth (bicubic) plus fractal noise, its strength by slope, curvature and height; plain smoothing gave "molten ice cream hills" (**1st**, [blog 2009](https://outerra.blogspot.com/2009/02)) | not told | channels of the same fractal for materials; logarithmic depth | blurred data made the refinement worse (**1st**) |
| **Proland** (INRIA, open) | **each tile its parent's, made finer (−1/16, 9/16, 9/16, −1/16), plus a residual**, noise whose strength falls with the level; two samples of border (**1st**, [docs](https://proland.inria.fr/doc/proland-4.0/terrain/html/index.html)); coasts, rivers and roads drawn into every tile from one vector description ([Bruneton & Neyret 2008](https://evasion.inrialpes.fr/Publications/2008/BN08)) | each tile keeps its parent's height and normal at the same points, and its points move from one to the other | normals from the tiles; the ocean as geometry, then normals, then a BRDF ([2010](https://hal.archives-ouvertes.fr/inria-00443630v3)) | ancestors must stay on the card |
| **Kerbal Space Program 2** | the mesh made by compute shaders, never read back (**1st**, [Developer Insights 12](https://www.kerbalspaceprogram.com/news/dev-diaries-developer-insights-12-planet-tech), in excerpts) | the near mesh and the far one cross-faded by a dither | a cheaper shader far off | |

Seen in all of them: **one hierarchy, the finer made from the coarser** (Proland, Outerra, Elite, clipmaps: Asirvatham and Hoppe, [GPU Gems 2, ch. 2](https://developer.nvidia.com/gpugems/gpugems2/part-i-geometric-complexity/chapter-2-terrain-rendering-using-gpu-based-geometry));
**coasts from one source every level shares**, never found again from each level's heights (Proland's vectors, Cesium's water mask a tile,
[docs](https://cesium.com/learn/cesiumjs/ref-doc/QuantizedMeshTerrainData.html)); and **the far look the near one's, averaged**, never a picture of its own
(Star Citizen dropped its baked global picture for that). Where these were broken, players saw exactly our faults.

## The techniques, and what each guarantees

- **A level made from its parent** (Proland; clipmaps): the finer passes through the coarser at its points, so it is the coarser plus a bounded detail.
  It does not keep the coarser's *average* by itself; taking each residual's mean out over its parent's cell would (ours, to try).
- **The detail near the sea's level held small** (Proland lets the residual's strength follow slope and curvature): if each level may move the coast by
  less than one of its own cells, and a level is drawn only where its cells are about a pixel, the coast only gains wiggles smaller than a pixel. An island
  appears only where it first is a pixel wide. (Ours: an inference from the sources, not anyone's published rule.)
- **Thresholds at the finest data only, results averaged upwards** (the filtering survey above): what a page keeps is the share of land, the colour with the
  shallow sea's already applied, the share of snow; never the rules run again on coarse inputs. A coarse distance to the coast keeps a magnified edge sharp
  (Green, Valve 2007, [PDF](https://cdn.akamai.steamstatic.com/apps/valve/2007/SIGGRAPH2007_AlphaTestedMagnification.pdf)).
- **Noise faded by the pixel's size** (Quilez, [band-limiting](https://iquilezles.org/articles/bandlimiting/); Lagae and others' survey of procedural noise,
  [PDF](https://scribblethink.org/Work/LLCDDELPZ10SPNF.pdf)): no shimmer, and no change of the mean, **only while the noise goes in linearly**; through a
  threshold (the coast) fading it moves the threshold, which is today's fault.
- **Pages to the ground: a virtual texture.** id Tech 5's pages of 128 points, 120 of them its own and a border of 4, a pass at low size telling which are
  seen ([van Waveren 2010](https://www.quaddicted.com/webarchive/mrelusive.com_20170131/publications/presentations/2010_gtc/GTC_2010_Virtual_Textures.pdf));
  Battlefield 3 painting its terrain's materials once into one (2.5 to 3 ms a frame where painting them each frame took 10 to 20,
  [Widmark 2012](https://media.contentapi.ea.com/content/dam/eacom/frostbite/files/gdc12-terrain-in-battlefield3.pdf)); **Far Cry 4's reaches 10 points a cm**
  by the player, pages of 256, each square's pages one size finer at a time, made over frames, the coarse first (Ka Chen, GDC 2015,
  [GDC Vault](https://gdcvault.com/play/1021761/Adaptive-Virtual-Texture-Rendering-in)). So **baked all the way down** is what shipped games do; the near
  ground's finest (stones, a hand wide) stays drawn live, on top, as a detail whose mean is nought.
- **Relief as the sun moves: normals as their moments.** A plain normal map averaged far off loses the spread of its slopes and the land goes flat and bright.
  LEAN mapping keeps the mean slopes and their squares (two textures, averaged as any texture is), so highlights and shading hold as relief goes under a
  pixel ([Olano and Baker 2010](https://userpages.cs.umbc.edu/olano/papers/lean/); a patent on it, US 9,684,975, to be read before use); LEADR adds how much of
  that hidden relief is in its own shade at a low sun ([Dupuy and others 2013](https://perso.liris.cnrs.fr/victor.ostromoukhov/publications/pdf/SAsia2013-LEADR.pdf)).
  Normals do not depend on the sun: made once with a page, right at any hour.
- **Shadows thrown far, for any sun: horizon maps.** For each point, how high the land rises round it in each direction, made once (Max 1988; Sloan and
  Cohen 2000): the sun's height against it says lit or not, at any hour. **Fourier-compressed horizon maps at a planet's scale**, made for land in levels:
  0.55 ms on an RTX 4090, 2.9 on an RTX 2050 at 1080p (Fritsch and others, DLR, HPG 2025, [PDF](https://elib.dlr.de/216096/1/hpg20251171.pdf)), Mars in
  CosmoScout VR. Near, shadow maps take over (Elite, Star Citizen). Part 11's B3 asked for one already.
- **Parallax** is for the near metres (stones, ripples), as ours does (render-tricks 11.2): from high up relief is either real geometry or under a pixel,
  where the normals' moments and the horizons hold it. It does not help from altitude.
- **The sea, geometry to normals to BRDF** (Bruneton, Neyret and Holzschuch 2010, [EG](https://diglib.eg.org/items/fb727c69-2be2-4edd-833e-f7a9baea9b63)):
  waves too small for the mesh go into the normal, too small for the pixel into the roughness of the glint; from orbit the sea is a BRDF with the true glint.
  The coast from the pages' share of land, never from heights thresholded again.

## A design for ours

The planet's generation is ours to change (the owner: "there's no limit set in stone"); every world's land may move (CLAUDE.md).

1. **One hierarchy of the map.** The 96-cell planes the root; each level its parent made finer plus a residual (the octaves it adds today), its mean over
   each parent cell taken out, made from a seed by level and place so it is the same each time it is made. Near the sea's level, the snow line and a
   shelf's edge, the residual no larger than the slope times the level's cell. The finest level (435 m) today; more levels finer if the ground needs them.
2. **What is decided is decided once, at the finest data**: sea or land, the shallow sea's colour, snow, the covers. Coarser levels keep shares and averaged
   colours, and a distance to the coast.
3. **Pages for all the land's look at every distance**, a virtual texture from the planet's whole down to a few metres a point by the eye: colour (what it
   reflects), the shares (water, snow, woods), the normals' moments, the horizons. Each page the mean of the finer's results, made over frames the coarse
   first, the coarser always there to stand in. The live rules go: what is drawn live is only the near ground's finest detail, on top, its mean nought, faded
   by the pixel. (The bake of 9b y is the start of it: its pages are these pages' coarse end.)
4. **The pieces' mesh as now** (CDLOD), each piece morphing to its parent's own surface, which a hierarchy gives exactly.
5. **Light**: the normals' moments lit by the sun of the hour; the horizons for shade thrown far; the sun's maps near. The sea by part 11's glint, its waves'
   share moving from mesh to normal to glint with the pixel.
6. **The test**: at fixed places, a view drawn with a level and with the next one averaged down to its size must agree (colour, land's share, light) within a
   margin; at every level's border and where pages hand over to the near detail. The pop flight and F4's colours for the eye.

**Cost, to be measured**: the pages seen at once some 15 to 30 million points (one or two a pixel, mips, a margin), some 16 bytes each with the moments
and horizons: some 250 to 500 MB on the card (the owner's: 2.8 of 15.7 GB used); the making spread over frames as the bake's is (2.7 ms a beat now);
horizons some 0.5 to 1 ms a frame. Fast descents ask the most: the coarse pages first, the finer as they come, nothing waiting.

**Risks**: the hierarchy changes every world's land (allowed); the near land's paint, grass and trees read the land's numbers and must read the same
hierarchy; the patent on LEAN (read it, or keep the slopes' spread another way, Toksvig's: [NVIDIA](https://developer.download.nvidia.com/whitepapers/2006/Mipmapping_Normal_Maps.pdf)).

**Not found**: how Star Citizen and Elite keep coasts (Elite's landable worlds have no seas); Asobo's water masks in detail (their slides, over 10 MB, read in
part); the numbers of anyone's morphing. The two research reports in full: kept by the session, not in the repository.

## Steps, if the owner agrees

| | Step | Ends when |
|---|---|---|
| 1 | The hierarchy: each level its parent's plus a mean-free residual, held near the thresholds; the shelves step (`tiles/shelves.rs`) goes | a level averaged equals its parent within a margin, everywhere; the coast moves by less than a cell a level |
| 2 | Pages keep results (shares, colours), the live far rules gone where pages are | F4 shows pages from space to the near ground; the shelf the same width all the way |
| 3 | Pages down to the near ground, the near detail mean-free on top | the pop flight finds nothing from 3,000 km to standing |
| 4 | Normals' moments, then horizons | relief from orbit at a low sun with its shade; no flat bright land |
| 5 | The sea's waves to normals to glint | the glint the same size and strength from the shore to orbit |
