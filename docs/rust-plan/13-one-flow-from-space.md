# 13. One flow of detail from space to the ground: what others do, and a design

Part of [RUST_PLAN](../RUST_PLAN.md). The owner, 2026-12-22, after the shelves that changed shape on the way down (videos 11-45-51 and 13-48-48): "Start research
on how games who did space to ground planets do their LODs transitions etc, look mostly for realistic games ... We need a proper 'flow' of the detail, from
ground to space ... no land shifting around, no coastlines morphing etc, if a detail isn't drawn it should be because it's too small to see. All while making
it efficient. And all while using our planet generation to feed it (that planet generation can change too ... there's no limit set in stone)". He asked
whether baked normal maps or parallax could keep relief right as the sun moves. Researched the same day; steps 0 and 1 are built (below). [Part 11](11-planets-from-space.md)'s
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
  appears only where it first is a pixel wide. (Ours: an inference from the sources, not anyone's published rule.) **Not taken**: it makes coasts poorer
  (fewer islets and fjords); the pixel's mean of the finest truth keeps them still without it (the design, 1 and 2).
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

Written again the same day (the owner, 2026-12-22: "is this the best we can do to insure best quality possible, or can we improve upon it?", then "Rewrite
it with the upgrades, and then see if you can improve it even more"). The first version held the detail small by the coast, averaged pages from the map's
levels 1 and 2, lit them by averaged colour and slopes apart, and had nothing to measure against. The planet's generation is ours to change (the owner:
"there's no limit set in stone"); every world's land may move (CLAUDE.md).

**The aim, said as a test**: every pixel, at every height, shows what the finest truth under it would show, averaged over the pixel; the reference (8)
cannot tell them apart. A page that comes late shows as softness that sharpens, never as land that moves: the coarser one standing in is the mean of the
same truth.

1. **The land is one truth, to the metre.** Stored levels where a rule needs its neighbours (the map's planes; later erosion and rivers, which no rule at
   one point alone can make: [part 08](08-better-land.md), 9), each its parent made finer plus a residual whose mean over each parent cell is nought, its
   seed by level and place; below the finest stored level, a rule of the place alone (today's octaves of `reliefAt` and `overAt`). The same rules on the
   card and the processor (`world/build.rs` already makes the card's rules into Rust), so the feet, the collisions and the pages read one land. Finer
   stored levels (some 110 m) when the near ground wants them. Coasts as rich as the rules make them: nothing is held small by the sea.
2. **What a page's point keeps**, each the mean of the finer under it down to the finest truth:
   - **its heights' spread**: the mean, and four heights that cut its area into five equal shares (8 bytes). From them the shader finds, for any sea
     level, snow line or tree line, how much of the pixel lies under it: the shelf's shallows, the coast, the snow by season, the tides one day; live,
     from the same numbers at every distance. A shallow sea's colour from the depths' spread, never from a mean depth.
   - **the colour of what lies there**: the near ground's paint at its own mean (each material's smallest mip: so the near paint is, on average, the page),
     soils, rock, sand; and **of what stands there**: the woods' cover, their crowns' height, colour and shade beneath (a forest seen from orbit before its
     first tree is drawn, Star Citizen v5's lesson; ours from the trees the near game places, [part 11](11-planets-from-space.md) C4).
   - **how it sends back a star's light from each way**: a few numbers of a basis over the half sphere (precomputed radiance transfer: Sloan, Kautz and
     Snyder 2002; a basis for the half sphere: Habel and Wimmer 2010; both from memory, to read). Colour, slopes and their own shade held together: snow on
     the shaded side, rock on the steep one, dark woods in the valleys. Made once, right at every hour; several stars and moons summed, the sky's own light
     with them.
   - **its horizons**, in 8 ways or Fourier-compressed (Fritsch 2025): the sharp shade thrown far at a low star, which the basis blurs.
   - **its slopes' spread** for glints on ice, wet rock and the sea (Toksvig's: the length of the mean normal; LEAN's two moments if its patent allows).
3. **Pages from the planet's whole down to a few metres a point**, a virtual texture: 128 points a side and a border of 4 (filtered along the view from low
   over the ground, anisotropic), on the cube made even (an equal-area mapping: corners' points as wide as the middle's, where today they are half), packed
   on the card as made. Down to some 28 km a point (6 × 384², under 30 MB a world) made once per world on the card, from the finest truth up, in the
   background, and saved; made too when a world is made ahead for the trip to it (the seamless travel rule). Finer ones made as one flies: each point
   first from 16 reads of the truth some four levels finer, then more reads added frame by frame while it is seen, till its mean is exact. Asked for by what
   the screen needs and by where the flight will be in two seconds; the coarser always there.
4. **Near the ground**, the paint, the grass, the stones and the parallax as now, on top of the finest page, their mean nought against it; noise faded by
   the pixel (Quilez) only where it goes in linearly.
5. **The mesh**: the quadtree as now, its heights the truth's means at its level (so it morphs to its parent's own surface, Proland's way), split by its
   error on the screen rather than its distance (part 11 C1), so a range on the horizon keeps its outline.
6. **The sea**: its surface a layer of its own; the shallows' colour by (2); its waves from mesh to normals to glint (Bruneton, Neyret, Holzschuch 2010).
7. **The air** as it is (part 11, B), given the pages' mean heights for its way down to the land.
8. **The reference and the test**: a slow drawing of any view, each pixel the mean of the finest truth read many times over it (on the card, seconds a
   frame). The flight from 3,000 km to standing compared with it at each height: colour within 3 ΔE, the land's share within a hundredth, coasts within a
   pixel; and at every level's border and every hand-over of pages. The pop flight and F4's colours for the eye; the owner's eyes last.

**The ground underfoot** (the owner, 2026-12-22: "Include the finer ground (the one you walk on from up close) in the plan too, how can you make that
one better? Or will it automatically be better with those new changes?"). What is there: six rings round the walker, 4 m each way at 3.9 mm a point to
128 m at 12.5 cm, painted once from above (colour, the bumps' tilt, height and depth, wet, the wood over it; [a world on the card](../../rust/docs/systems/a-world-on-the-card.md)),
read with parallax; past 130 m the near program works each pixel out live, past some 1 km a pixel the bake; the sun's map 40 km round. Below the map's
finest level (435 m) its shapes are 23 lattices of noise, held by the slope of the larger ones ([relief](../../rust/docs/systems/relief.md)).
- **Better by the design alone**: the ground and the far land one truth (no colour, coast or snow line that changes as one climbs off it); the band from
  130 m to a kilometre read from pages rather than worked out each pixel (300 m up the land costs 7.1 ms at 2560 x 1440, 4.05 standing in the rings: likely
  under the second); a mountain's shade on the valley at evening past the sun's 40 km (the horizons); the woods' and the shallows' colour the same up close.
- **Not better by it**: what the ground is. Noise at the metre is rolling and even, not land that water, frost and rock made. That is the generator's, and
  the hierarchy makes room for it:
  - **N1. The rings the finest pages**: one virtual texture from the planet's whole to 3.9 mm, the rings its last levels, painted by the same program; each
    ring's point the mean of the finer.
  - **N2. Shapes water and rock make**, as rules of the place alone, so they hold at any size, on the card and the processor alike: gullies down every
    slope, branching as they go, deeper where more water gathers; ledges where hard layers of rock crop out (the world's geology); scree under cliffs;
    stream beds with banks and bars; fans where a stream leaves its valley. (Erosion by a rule at one point, following the slope, has been shown by shader
    authors: from memory, to research before N2.) The map's own erosion, which needs the whole planet, is part 08's 9, at the map's sizes.
  - **N3. The ground by what made it**: rock where soil cannot hold, sand and silt where water lays them, wet by the water near it and how much flows over it;
    materials met by their heights (sand in the hollows between stones, not mixed half and half), each one's mean the page's.
  - **N4. Its relief lit truly**: parallax as now (displacement stays out: the owner, 2026-12-13); in the crevices the rings' heights' own shade from the sky;
    past the sun's map the horizons, past the rings the light's basis (2).
  - **N5. What lies on it from the same truth**: stones on screes, pebbles in beds, dead wood under trees, grass by wet and soil; their means in the pages.
  - **N6. Wet ground** darker and glossier by the truth's wet; the weather's rain on it later.
  Part 08's 8 to 10 (finer shapes, richer erosion, new kinds of ground; after phase 9 there) are these: moved here if the owner agrees.

**What changes in the making of planets** (the owner, 2026-12-22: "will this plan change the way we generate planets? Will it have finer maps etc?"):
- **The map stays**: 96 cells a face over the whole planet, its plates, climate, rivers and lakes ([a planet's map](../../rust/docs/systems/a-planets-map.md)):
  the planet's big story, which no finer map would tell better (a climate changes over hundreds of km).
- **Its levels change most**: today each of the four ([tiles of the map](../../rust/docs/systems/tiles-of-the-map.md), `world/rules/tile.wgsl`) works the
  plates out again from the map with finer noises; then each is its parent made finer plus those same noises as a residual of mean nought. What a level
  first makes (a stream, a lake, a delta, a bench) is carried down to the finer ones, which only add to it, as Proland draws one river into every level.
  `tiles/shelves.rs` goes; every world's land moves.
- **Finer maps, two kinds**: near the walker, finer stored levels (some 115 m, then 29 m), made as today's tiles are, a tile on a core, for the shapes that
  need their neighbours, if N2's rules at one point fall short; and over the whole planet once a world, its truth averaged for the coarse pages (3), where
  today only what is near the eye is ever worked out finer than the map. Part 08's 9, the map's erosion, could then run on a whole level 1 or 2 (28 or
  7.4 km, some 0.9 or 14 million cells, where the map has 55,000): basins and coasts worn at 7 km everywhere. Its cost not measured: seconds on the card,
  a guess.
- **New for the pages, made from the rest**: the heights' spread, the materials' and the woods' means, the light's basis, the horizons. No new rule of
  the land: sums over it.

**Seen in the Planet Viewer** (the owner, 2026-12-22: "Make sure the planet viewer will be updated to visualize those new changes"): the Ascended Editor's
([its plan](../ascended-editor-plan/05-the-planet-viewer.md), on its own branch till merged). Each step below comes with its steps there, made by this
plan's session once the viewer is in the trunk, or by the editor's on the doors this plan adds: each level of the map and what it adds to its parent (its
residual, by level); the coast's and the shelf's share at each level side by side; the pages (which are made, their sizes, the heights' spread, their
colours, the woods' cover); the light's basis lit by a star turned by hand, and the horizons; the reference and its error by place.

**Not kept by it**: the clouds and the weather (their own plan), the outline of what is smaller than the mesh's error against the sky.

**Cost, estimated**: some 32 bytes a point (heights' spread 10, colours and covers 8, light 8 to 12, horizons 4), packed where it can be; 15 to 30 million
points seen at once: some 300 to 600 MB on the card (the owner's: 2.8 of 15.7 GB used). The making in the bake's beat budget (2.7 ms now). Shading reads a
few pages a pixel, cheaper than the live rules it replaces; horizons some 0.5 to 1 ms a frame (Fritsch's figures). The once-a-world bake some tens of
seconds in the background (a guess, to be measured).

**Risks**: every world's land moves (allowed); the near ground's paint, grass and trees must read the same truth; the light's basis at a very low star
(why the horizons are kept); the patent on LEAN (read it, or keep Toksvig's); memory on smaller cards (fewer fine pages, a setting).

**Not found**: how Star Citizen and Elite keep coasts (Elite's landable worlds have no seas); Asobo's water masks in detail (their slides, over 10 MB, read in
part); the numbers of anyone's morphing. The two research reports in full: kept by the session, not in the repository.

## Steps, if the owner agrees

| | Step | Ends when |
|---|---|---|
| 0 | The reference drawing and its comparison | today's flight has its error at each height, the shelf's among them; seen in the Planet Viewer too |
| 1 | The truth: levels from their parents, residuals of mean nought, one rule on the card and the processor; `tiles/shelves.rs` goes | a level averaged is its parent; the reference's error down |
| 2 | Pages keep the heights' spread and the colours; the far live rules go | the shelf as wide at every height; within the aims from 3,000 km to 3 km |
| 3 | Pages to a few metres, the coarse made once a world, reads added while seen; the near detail of mean nought on top | the pop flight finds nothing from 3,000 km to standing |
| 4 | Light: the basis, the horizons, the slopes' spread | relief from orbit at a low star with its shade, as the reference has it |
| 5 | The woods in the pages; the sea's waves to glint; the mesh by screen error | the reference's aims met at every height over five worlds |
| 6 | The ground underfoot: N1 with step 3, then N2 to N6, a family at a time | the reference's aims held down to standing; the owner walks it |

**Step 0, done 2026-12-22** (the owner: "start the plan"; `desk --reference=...`, [benches and pictures](../../rust/docs/systems/benches-and-pictures.md)): the reference drawn
on the card from the map's finest level everywhere, 4 x 4 as fine, by parts of the window as its squares fit the room. World 3000's shelf, 0.71 N, 41.05 W, straight down,
1280 x 720, ΔE of 144 parts:

| km | 37 | 100 | 250 | 400 | 700 | 1,100 |
|---|---|---|---|---|---|---|
| the parts' means; their points | 0.05; 0.40 | 0.14; 0.49 | 0.67; 1.18 | 0.68; 1.37 | 0.68; 1.32 | 0.66; 1.42 |
| parts over 3; its time | 0; 7 s | 0; 8 s | 13; 34 s | 9; 77 s | 8; 251 s | 13; 716 s (6,659 squares) |

Here, since 947ad670, what is drawn is within the aim on the whole at every height: the shelf keeps its place and width (the owner to fly it again). The worst parts
are the star's glint on the sea and, from 1,100 km, snow. Found with it: the finest level's squares meet along their edges to the bit (`world/tests/edges.rs`); held
alone, the finest leave the mesh's pieces waiting for the coarser levels, and the coarsest pieces stand in with the base map's sea. Not measured: 3,000 km (some
50,000 squares, an hour); a wide view's reference waits for pages that hold the finest truth (step 2).

**Step 1, done 2026-12-22** (the owner: "Start step 1"; `world/src/tiles/levels.rs`, [tiles of the map](../../rust/docs/systems/tiles-of-the-map.md)): a cell of each level is the
mean of its sixteen in the next one, so the planet has one land read at four sizes; `tiles/shelves.rs`, which only pulled the shelves together, is gone. The second
level is the root: its cells its own rule read finer where the land bends; the first is their mean; the third and the finest are held to their parent, what is left
over given to the steep cells first, where it shows least. Every world's land moves (the finest level 17.5 m rms on world 3000, half of it under 0.4 m). Against the
same reference, the same place and size as step 0's:

| km | 37 | 100 | 250 | 400 | 700 | 1,100 |
|---|---|---|---|---|---|---|
| the parts' means; their points, before | 0.05; 0.40 | 0.14; 0.49 | 0.67; 1.18 | 0.68; 1.37 | 0.68; 1.32 | 0.66; 1.42 |
| the same, now | 0.06; 0.38 | 0.08; 0.39 | 0.15; 0.51 | 0.14; 0.55 | 0.47; 1.13 | 0.62; 1.35 |
| parts over 3, before; now | 0; 0 | 0; 0 | 13; 0 | 9; 0 | 8; 5 | 13; 13 |

From 250 to 400 km the error is under a quarter of what it was and no part stands out; the shelf is its reference's at every height. Higher it is less changed, and
what is left is seen elsewhere in the pictures: at 700 km the star's glint on the sea, at 1,100 km a range's snow line and the woods under it, drawn browner than
their truth, and some dry river beds (step 2's to look at, the glint step 5's). Not held: some of the finest level's cells by a river's bed, which stays where its rule puts it (161 parents
of 6,144 on world 3000, 11.8 m off at most; 21 on world 66, 26.8 m). Checked by `world/tests/levels.rs`. In the Planet Viewer: "What a level adds" and "Its coast by
level", any level held over the same view.

**Step 2, done 2026-12-22 but for one thing** (the owner: "Start step 2"; [the land baked for afar](../../rust/docs/systems/the-land-baked-for-afar.md)):
- **The pages keep what lies there and what stands there apart**, each lit as itself: the ground as ground, the woods' crowns as crowns in their own trees' colours
  (12 bytes a point, 134 MB of the card's, 67 before).
- **The far live rules are gone from the land**: the near land's rules draw it from the ground to orbit, a page over them once a pixel is as wide as its points; no border
  at 210 to 400 km from the eye any more, where one set of rules gave way to another. With no page at all the near rules draw the same land from 2,500 km (1.95 ΔE by
  points), so a page that comes late changes nothing one sees. The far rules are left to the bake, the sea and the star map's ball.
- **The heights' spread is not kept**: the pages are baked again as the season turns, so their lines come out as exact means without it.

Against the reference, at noon and at the same place and size, coming down from 700 km (a fairer light than step 1's low sun, which hid part of the error; 700 km's reference
drawn before the far rules went; no trees from 250 km up):

| km | 3 | 10 | 37 | 100 | 250 | 400 | 700 |
|---|---|---|---|---|---|---|---|
| the parts' means; their points | 0.06; 0.45 | 0.03; 0.41 | 0.02; 0.40 | 0.13; 0.47 | 0.54; 0.90 | 0.38; 0.98 | 0.29; 1.00 |
| parts over 3 | 0 | 0 | 0 | 0 | 4 | 2 | 0 |

**What is left**: the shelf's outer edge, some 5 km short of its reference's from about 180 to 700 km up (the four parts at 250 km; step 1's game has them too at noon: its "at every
height" said too much). The map is read there from its second level, cells of 7.4 km, each a mean: a cell half shelf and half deep sea is drawn deep. The third level (1.9 km)
only reaches 280 km from the eye, and the card's list of squares has no room for more (a byte a square). Step 3's pages, baked from the finest truth and read from lower, mend it. The other
part over 3 at 400 km is broad rivers in a corner, told by the finest level alone. The flight down and back finds no pop, before or after. Not measured: 1,100 km with these pages, 3,000 km.

**Step 3, done 2026-12-22** (the owner: "Yes let it finish the space to ground plan"; [the land baked for afar](../../rust/docs/systems/the-land-baked-for-afar.md)):
- **Six levels of pages** where there were four, down to 0.24 km a point, from the map's third and finest levels, in a room of squares of their own.
- **A page is a piece of the land**: each place worked out by the pieces' own rule. Before, by the far rules': its coasts frayed, its rivers and its salt missing.
- **Two faults of the far rules mended with it**: their climate read where the map is not (up to 114 km aside), so covers changed their borders on the way down; and
  no valley, ridge or sunny side in their covers.
- **No finer than 0.24 km**: below, the near rules draw the same land live, within the aim at every height (the table), and the walker's rings paint it from 128 m.
  Pages down to some metres would be for speed alone, some 300 m up; they wait for the speed pass, with its figures (N1).
- **Not made once a world and saved**: the coarse are baked as they are seen, some 6 s of flight for a whole view (386 beats), over a land that is already right without them.

| km | 3 | 10 | 37 | 100 | 250 | 400 | 700 |
|---|---|---|---|---|---|---|---|
| the parts' means; their points | 0.06; 0.45 | 0.07; 0.42 | 0.26; 0.47 | 0.32; 0.54 | 0.47; 1.00 | 0.43; 1.15 | 0.28; 1.14 |
| parts over 3 | 0 | 0 | 0 | 0 | 3 | 5 | 3 |

The shelf's outer edge is now where the finest map has it. The parts still over 3 (4.3 at the worst) are coasts and rivers the reference's own mesh draws from points some
2 km apart (its land is read finely, its mesh is not), which the pages have finer: a river whole where the reference has pieces of it. The pop flight, 3,000 km to standing and
back: nothing over the shelf nor on world 66; by the gate of world 3000 one part by 4 of 255 at 55 km, and under 300 m the clearing's own pops (BUGS.md, before this step).
Not tried: a flight by night (it ran out of time beside the tests).
