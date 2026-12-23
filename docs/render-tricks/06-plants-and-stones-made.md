# Render tricks, section 14: plants and stones made from a seed

A part of [RENDER_TRICKS.md](../RENDER_TRICKS.md), its index. Written for the plant maker (2026-12-21, [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md)):
how games and papers make grass, bamboo, cacti, mushrooms and stones and draw them fast, and what the Rust game could take. Sections 1 to 13 are for
WebGL2; this one is for the Rust game: wgpu on Direct3D 12, compute passes, reversed depth, one sample a pixel smoothed over 16 frames
(`draw/src/smooth.rs`), and a frame of 10 ms at 2560 × 1440 on the owner's card that is already 8.75 ms in a hilly view and 12.81 ms by the gate
(b9d73259). A report on these methods was checked the same day against the code and the sources; where they disagreed, the check is written here.
**Read**: the page or paper was opened. **Quoted**: seen only in a search or a summary. No mark: our reckoning; ~ where unsure.
Bushes', small plants' and climbers' methods: the plan's parts [09](../plant-maker-plan/09-bushes.md) to [11](../plant-maker-plan/11-vines-and-lianas.md), "Methods".

## 14.1 What the docs had already

- How trees are grown and how games vary them: [seeded-trees-plan/01](../seeded-trees-plan/01-the-rules-and-the-sources.md). Horizon's density maps
  against a fixed pattern: [seeded-trees-plan/07](../seeded-trees-plan/07-how-they-stand.md).
- Impostors, fades between levels, depth first: sections 1, 3 and 9 ([01](01-a-frame-as-gta-vi-draws-it.md)). Relief by parallax: section 11.
- Grass in rings of blades and cards: [land 11](../land-up-close-plan/11-the-grass.md), rust/docs/systems/grass.md. Rocks cut from solids by planes,
  chipped as in The Witness: [land 14](../land-up-close-plan/14-the-rocks.md), rust/docs/systems/rocks-made.md.
- **A correction**: sections 1 and 3 count on alpha to coverage, which needs several samples a pixel. The Rust game has one; alpha to coverage only
  for the plumes' program, at 4 samples (`draw/src/programs.rs` l.320). Its cut-outs are a pixel there or not: 14.11 says what can do better.

## 14.2 Areoles, tubercles and ribs

- **Vogel's sunflower** (ABOP ch. 4, read: [abop-ch4.pdf](https://www.algorithmicbotany.org/papers/abop/abop-ch4.pdf)): the n-th organ at
  n × 137.5077° and a distance c·√n. At 137.3° or 137.6° the spirals visibly break: the angle is kept exact.
- **On a cylinder**: the n-th at an angle n·α and a height n·h; for a pair of opposed spirals (m, n) packed in hexagons on a girth of 2π, each organ
  is d = 2π/√(m² + mn + n²) wide (ABOP eq. 4.10 to 4.13, read).
- **Fowler, Prusinkiewicz and Battjes 1992** (read: [phyllo.sig92](https://algorithmicbotany.org/papers/phyllo.sig92.html)): organs of any size
  on any surface turned about an axis, cacti among the examples. Each new one goes at the fixed angle; if it touches one before it, it is moved
  toward the tip until it just touches its nearest. The way to set tubercles, areoles and flowers on a dome or a tapering tip with no overlap.
- **Ribs**: at the golden angle areoles stand in spirals and no rib forms; near a fraction p/q of a turn they line up in q ribs (Altesor and Ezcurra
  2003, read, [F169]). Barrels and globes add ribs in Fibonacci steps as they grow, 3, 5, 8, 13 (ibid.; Robberecht and Nobel 1983, 100 barrels,
  quoted). **Columns do not**: a saguaro goes 10, 11, 12, 13, one rib slipped in each time the stem has widened by a set amount, its areoles in
  alternating whorls; a barrel goes from 8 to 13 by five such (Shipman and Newell 2005, read, [F170]). Real saguaros have 12 to 24 ribs by
  their encyclopedia page (read, [F171]), 12 to 30 by the USDA's plant guide (quoted, [F199]): the two are given, unsettled.
- **Taken**: a column's rib count from its girth, any whole number, rising one at a time; Vogel and Fowler for tubercles, pads' areoles, small
  barrels and flower heads only ([part 04](../plant-maker-plan/04-cacti.md)).

## 14.3 Cacti

Infinigen (Raistrick and others, CVPR 2023, BSD-3; appendix read: [2306.09310v2](https://arxiv.org/html/2306.09310v2)) has three cactus makers:

| Its maker | How it is built |
|---|---|
| Globular, after *Ferocactus* | a star-shaped section swept up the axis, turned, moved and scaled as it goes |
| Columnar, after *Cereus* | a two-level skeleton from its tree grower, pulled strongly upward; the star swept along it, thinner at the tips |
| Prickly pear | a pear-like part pushed out of another, stacked at an angle again and again; spikes on both faces |
| Spines | low skeletons a least distance apart, on the star's points and on the top |

What we take, our own code from the description, nothing copied:
- The column and the candelabra in the tree pool: seven ages, and with them its pictures from 12 × 12 ways, dots, groups and shadows. Barrels,
  globes, pads and chollas among the things.
- **Ribs as corners near, as shading from the middle**: at a 60° view 1,440 px high (some 1,250 px a metre at 1 m), a 0.5 m column of 21 ribs has
  crests 7.5 cm apart, 4 px apart at 23 m and 1.5 px at 60 m. Past some 18 m, a smooth tube of 8 to 12 sides whose light is bent by a rib function
  of the angle round it; near, crests and valleys as corners, the flanks lit flat (as the old one), rings by length and bend: a span of r ribs is
  4r triangles, a saguaro of 20 ribs × 11 spans and 8 arms of 12 × 7 some 4,600 with its crests' fringe (the plant maker's part 04).
- **Spines as a fringe**: a 0.5 mm spine is a pixel at 0.6 m; but a saguaro's areoles sit 2.5 cm apart along its crests (2 to 4 on old growth),
  15 to 30 spines each, to 5 to 7 cm (the USDA's guide and the Desert Museum, quoted: [F199], [F171]), and flora/09 wants "stars of
  spines" at 10 m. A sheen alone falls short: a band along the crests covering its share of each pixel, never single spines.

## 14.4 Bamboo

No graphics paper on bamboo was found; SpeedTree has no bamboo maker. Its building block is the grasses' metamer: a node, an internode, a bud.
- Internodes short at the foot, longest at 0.4 to 0.5 of their count in grown culms, then slowly shorter; the longest moves up as the culm grows; a
  modified Brière sigmoid fits their summed lengths best (Tan and others 2024, read, [F160]). Branches in an unequal pair; groove and branch side
  alternate from node to node (NZ Flora, read, [F161]).
- **Taken**: a clump's model of 6 to 8 culms (of a real clump's 20 to 60 ~), each with its own turn, lean, height and arch: an assembly (14.10),
  one model a kind and age, every clump of it turned and sized by its stand; rings by length, nodes painted where each corner's place along its
  culm falls (the plant maker's part 03). A 5 cm culm is a pixel at some 60 m: past there it covers its share of a pixel, as the trees' twigs do
  (`twigCover`, [seeded-trees-plan/06](../seeded-trees-plan/06-their-leaves.md)), or is not drawn by itself.
- Leaves of 10 to 20 × 1 to 2 cm are mostly empty pixels as cut-out cards, none as opaque strips of 2 to 4 triangles. Which costs less on our card
  is measured, not assumed (Epic's advice against masked cards is about Nanite: 14.10).

## 14.5 Mushrooms

- **Desbenoit, Vanderhaghe, Galin and Grosjean 2004** (read: [2004-mushroom.pdf](https://perso.liris.cnrs.fr/egalin/Articles/2004-mushroom.pdf)):
  one outline in three parts (stem, gills, cap) turned about a skeleton; bending and twisting along it, and small free deformations, make most of
  the realism. New ones by **morphing between reference shapes**: outlines, skeletons and textures blended, their points matched so that no curve
  folds ("database amplification").
- **Infinigen** (read): a star-shaped section moved up the axis, its radius by curves: pleats above, gills below; a stem joined at an angle; a skirt.
- **Taken**: a few outlines (bell, convex, flat, funnel, conical, bun) blended by the seed and bent by age; gills, pores, warts, skirt and ruffs
  painted, not modelled, within today's: a dome cap of 4 bands of 10 sides, 80 triangles, its stem 24, so 104 a mushroom, 64 at its middle level
  (`flora/makers.rs` `mushrooms`, `parts.rs` `turned`: a band's side is two triangles); flora/07's "126" counts three plate caps' quads. A 10 cm
  cap is 22 px, the things' size for a model, at some 6 m, and a pixel at some 125 m: specks go by their size, not a reach.

## 14.6 Grass

- **Ghost of Tsushima** (Eric Wohllaib, GDC 2021; only a video summary read:
  [gist.ly](https://gist.ly/youtube-summarizer/procedural-grass-systems-in-ghost-of-tsushima-achieving-art-direction)): clumps from Voronoi cells,
  near blades sharing height and facing; normals tilted outward, a rounded blade with no more corners; the shine's normal blended to the clump's
  with distance, so a far field does not sparkle and is lit as one mass (The Witness's look); far tiles painted; shadows from an impostor of its
  height and from the screen; blades built from their number, no corners kept; one wind field read by processor and card. Blades seen edge-on
  turned toward the eye: from a README citing the talk ([GodotGrass](https://github.com/2Retr0/GodotGrass), quoted). No blade counts or times
  were found; "83,000 blades in 2.5 ms" has no source.
- **AMD's mesh-shader grass** (Faber, Kuth, Meyer and Oberberger, 2024, read:
  [gpuopen](https://gpuopen.com/learn/mesh_shaders/mesh_shaders-procedural_grass_rendering/)): a patch of 32 blades at most, 8 corners and 6
  triangles a blade, each a quadratic Bézier of fixed length. Blades a patch fall with distance, `lerp(32, 2, saturate(d / (end × 1.05))^0.75)`;
  those left are widened by 32 / count, and the last blade's width is × the count's fraction: nothing pops.
- **Jahrmann and Wimmer, I3D 2017** (its page read, no figures: [JAHRMANN-2017-RRTG](https://cg.tuwien.ac.at/research/publications/2017/JAHRMANN-2017-RRTG)):
  blades seen edge-on left out with those out of view and too far; "up to 75 %" is from Jahrmann's 2016 poster (quoted).
- **Taken**, as numbers of a world's own grass kinds, not as a new pass: clumps, the turn to the eye, rounded normals, the
  clump's normal far off, edge-on blades left out, the last fading by its width ([part 02](../plant-maker-plan/02-grasses.md)); cost by blades.

## 14.7 Stones

- **Infinigen's boulders** (read): a convex hull of some 32 points; big faces picked, pushed out and scaled at two levels; bevelled; roughened by
  Voronoi noise as the mesh is made, never moved as it is drawn. Its terrain has **Voronoi Rocks**: cells of noise laid on another element's
  surface (its appendix G.2.1, read).
- Houdini's rock makers: nothing found. Scanned libraries (Megascans) cannot vary by seed or bedrock, and a public repository cannot carry them:
  measured references at most, under the owner's rule of no copying.
- **Taken**: a second way to make a form beside our solids cut by planes, for lumpy kinds ([part 06](../plant-maker-plan/06-stones.md));
  and land 14's open item, a coarser middle level ([part 13](../plant-maker-plan/13-stones-lying-and-drawn.md)).

## 14.8 One builder for all

- **SpeedTree 10** (read: [generator types](https://docs.unity.com/en-us/speedtree-modeler/10/generator-types)): no grass, cactus or bamboo maker.
  All is made of branches (a taper, a number of sides), fronds, leaves, cards, and decorators: a cap closing ends, knots, decals, **fins** ("for
  fungus or moss hanging off a trunk": shelf fungi), shells (a coat of moss). A swept skeleton and its decorators make all our families.
- **Runions and others 2007** (read: [colonization.egwnp2007.pdf](https://algorithmicbotany.org/papers/colonization.egwnp2007.pdf)): 375 to
  12,000 points; fewer points or a larger kill distance, sparser crowns; points packed near the outline, dense outer branching. For the candelabra
  spurge's many rising stems and the chains of pads.

## 14.9 Where they stand

- **Horizon Zero Dawn** (van Muijden, GDC 2017, slides read:
  [GDC2017_VanMuijden](https://www.guerrilla-games.com/media/News/Files/GDC2017_VanMuijden_GPUBasedProceduralPlacementInHorizonZeroDawn.pdf)): all
  its nature placed on the card, 500+ kinds and 100,000+ objects, some 250 µs of the PS4 on the mean; maps of some 4 MB a km²; a footprint a kind
  (lodgepole pine 6 m, greasewood 3, carex 1) and a dither pattern scaled to it, one a group; layers of one footprint kept apart by layered dithering
  (two values in the density map, nothing read back); what is placed is copied to the processor's memory.
- **Far Cry 5** (read: [PlayStation blog](https://blog.playstation.com/2018/03/22/the-procedural-world-generation-of-far-cry-5/)): each kind its
  conditions, several competing for the same ground; forests thicker on north slopes, whose soil keeps its water; grass by the ground's wetness,
  turned by a map of the wind.
- **Unreal's procedural foliage** (read: [its page](https://dev.epicgames.com/documentation/en-us/unreal-engine/procedural-foliage-tool-in-unreal-engine)):
  two radii a kind, collision (a winner by priority) and shade.
- **Taken**: our tiles and their rule already keep things apart. Horizon's **one pattern per footprint, layered**, for small families of one size
  (mushrooms, stones, barrels): they never overlap and nothing is read back.

## 14.10 Drawing fast

- **Culling on the card**. Assassin's Creed Unity (Haar and Aaltonen, SIGGRAPH 2015, read:
  [slides](https://advances.realtimerendering.com/s2015/aaltonenhaar_siggraph2015_combined_final_footer_220dpi.pdf)): clusters of 64 triangles,
  culled by instance, cluster and triangle, one multi-draw; on the PS4 the 300 best occluders' depth in 600 µs, brought to 512 × 256 in 100 µs,
  last frame's added in 50, its pyramid in 50; cluster and triangle culling "only small overall gain: <10%". Ghost of Yōtei (read:
  [PlayStation blog](https://blog.playstation.com/?p=411201)): over a million far trees, rocks and bushes culled by compute to some 60,000 drawn.
- **Ours**: the skyline on the processor leaves out what hills and thick woods hide, for every renderer (`sim/src/skyline.rs`, `desk/src/sight.rs`);
  culling by the card's depth is not used (rust/docs/systems/a-world-flown-over.md l.63: last frame's shows what comes into view a frame late,
  this frame's would need every list made on the card), a choice of the design, not the owner's.
- **wgpu 31.0.1** (read: [Features](https://docs.rs/wgpu/latest/wgpu/struct.Features.html)): `MULTI_DRAW_INDIRECT_COUNT` on D3D12 and Vulkan 1.2
  (without it, a multi-draw is a row of single draws); `INDIRECT_FIRST_INSTANCE`. Mesh shaders are experimental, and naga writes them for Vulkan
  only: on D3D12 they would be HLSL by hand. Not now. A multi-draw with a count is planned where a measure shows a gain (rust-plan/03).
- **Nanite Foliage** (Unreal 5.9 documentation, experimental, read: [nanite-foliage](https://dev.epicgames.com/documentation/en-us/unreal-engine/nanite-foliage)):
  **assemblies**, parts placed inside one asset, up to 65,000 (the Witcher 4 demo's largest tree from 3.5 GB to some 29 MB on disk); voxels far
  off, bricks of 4 × 4 × 4 keeping a spread of normals; wind by bones (850 in a tree; 100,000 bones some 0.1 ms). Its warning on masked cards ("a lot
  of overdraw") is about Nanite, not a rule for us. **Taken**: assemblies for bamboo clumps, cactus arms, pads and mushroom tufts; our pictures and
  dots already do what its voxels do.

## 14.11 Cut-outs at one sample a pixel

Today a pixel of a leaf or a card is drawn where its cover passes a cut (0.45 for the grass's cards). Two ways to keep cut-outs from flickering and
thinning far off; **never both**:
- **Hashed alpha** (Wyman and McGuire, I3D 2017, read: [Wyman2017Hashed.pdf](https://research.nvidia.com/sites/default/files/pubs/2017-02_Hashed-Alpha-Testing/Wyman2017Hashed.pdf)):
  the cut is a hash fixed in the object's own space, at the pixel's scale, so its noise sticks to the surface and the smoothing over frames averages
  it. With smoothing, a scale of 0.3 to 0.5 px, faded in near the eye (its 5.5.1); plain mipmaps, since with a random cut what is seen on the mean is
  the cover (premultiplied alpha advised); 0.1 to 0.3 ms a frame at 1920 × 1080. The smoothing is in: it can be tried now.
- **Castaño's alpha mipmaps** (2010, first written for The Witness; quoted: [ludicon](https://www.ludicon.com/castano/blog/articles/computing-alpha-mipmaps/)):
  each smaller level's cover scaled so that as many texels pass the cut as in the full picture. For a fixed cut; with hashed alpha it would thicken
  far cut-outs.
- The grass cards' smaller levels average cover, then are cut at 0.45 (`forms::grass::smaller`): far rings lose blades. Measured level by level
  in slice 1, one cure kept (the plant maker's plan, O7); the pictures are made anew, no longer today's.

## 14.12 Wind

- Crysis (GPU Gems 3 ch. 16, read: [chapter 16](https://developer.nvidia.com/gpugems/gpugems3/part-iii-rendering/chapter-16-vegetation-procedural-animation-and-shading-crysis)):
  bending by height, the length then kept; detail by stiffness and a phase held in the corners' colours; smoothed triangle waves at frequencies
  1.975, 0.793, 0.375 and 0.193. Pivot Painter 2.0 (Unreal, quoted): each part's pivot, axis and parent in textures.
- Ghost of Tsushima (Bill Rockenbeck, GDC 2021, read: [gamedeveloper](https://gamedeveloper.com/design/using-vorticles-to-simulate-wind-in-i-ghost-of-tsushima-i-)):
  one main direction, its strength by Perlin noise, hundreds of small eddies ("vorticles"); only lift over the land is fluid-like. Horizon (Gilbert
  Sanders, GDC 2018, quoted: [gdcvault 1025530](https://www.gdcvault.com/play/1025530)): trunk by height, branches by stiffness, leaves by a phase.
- **Ours**: the skeletons are already the pivots (`grow::Skeleton`). **What sways must say how it moved**, or the smoothing over frames smears it
  (rust/docs/systems/smooth-edges.md); what casts a shadow stays still, or the sun's maps are drawn again each frame. Not in the plan's slices.

## 14.13 Variety without twins

- **Design Galleries** (Marks and others, SIGGRAPH 97, quoted: [TR97-14](https://merl.com/publications/TR97-14)): parameter sets picked so that
  their *results* are spread apart. A world's forms kept a least distance apart in their measured looks (height to width, cap or crown, ribs, tone),
  as points of a Poisson disc in that space: no two of a world are near twins.
- Morphing between a few anchor shapes (Desbenoit) for mushrooms and barrels; assemblies of shared parts; each one turned, mirrored, stretched
  ± 10 to 20 %, leaning, tinted ([seeded-trees-plan/05](../seeded-trees-plan/05-what-they-may-cost.md)).
- Infinigen: some 258 readable numbers over 30 small-plant makers and 26 over 3 tree makers, each drawn from ranges set by nature.

## 14.14 What we take, in order

1. One builder: a skeleton, a section swept along it, organs set at a fixed turn: ribbed tubes, metamers with skewed internodes, turned outlines.
2. Assemblies of parts, and a world's forms spread apart in their looks.
3. Ghost of Tsushima's grass and AMD's fade, as each grass's numbers.
4. Shading where a thing goes under a pixel: ribs from the middle level, spines as a fringe, culms and twigs by their share of a pixel; hashed alpha
   **or** Castaño, once measured.
5. Horizon's one pattern per footprint for the small families.

Left out: mesh shaders (until naga writes them for D3D12), culling by the card's depth (not used: a-world-flown-over.md l.63), wind (each thing's
motion first), scanned rocks.
