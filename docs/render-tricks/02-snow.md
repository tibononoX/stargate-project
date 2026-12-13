# Render tricks: snow (section 10)

Part of [the render tricks](../RENDER_TRICKS.md). Researched 2026-12-13 for Play in 3D's phase 6: what games and papers do to draw snow, what it
costs, and what fits the plan's 0.2 ms at 1080p in WebGL2. The science (where snow lies and why) is in the terrain rules,
[3.13](../terrain/3.13-snow.md) and [3.14](../terrain/3.14-snow-on-things-avalanches-scree.md); the design built from both is
[land 15](../land-up-close-plan/15-the-snow.md). The costs marked as guesses are this study's, unmeasured.

## 10. Snow

### What shipped games did

None of the games found places snow by the wind; the only published cost is Batman's; every one bounds its cost by updating little.

| Game | What | Size, cost | Source |
|---|---|---|---|
| Batman: Arkham Origins (2013) | Footprints, bodies dragged: what touches the snow drawn from under the surface through an "ankle-high" orthographic view into a height texture, blurred by 4 taps, added to what was there; a little taken off each update so the snow fills in again "since it's snowing"; read by relief mapping on consoles, tessellation on PC; the diffuse tinted to the sky's colour where the snow thins, to fake light inside it; normals blended by reoriented normal mapping | At most 512² (min(512, a quarter of the surface's size)); **under 1.0 ms** on PS3/360, 2 MB (2–4 on PC, FP16 or FP32); two surfaces updated a frame, by distance and the one stood on | [Barré-Brisebois, GDC 2014](https://www.slideshare.net/colinbb/gdc2014-deformable-snow-rendering-in-batman-arkham-origins) |
| God of War (2018) | The player's path painted into a target, turned into a deformation map by compute, drawn by screen-space parallax; the parallax's faults could not be hidden, the snow not deep enough | 384², then 1024² | [frame analysis](https://mamoniem.com/behind-the-pretty-frames-god-of-war/) |
| God of War Ragnarök (2022) | Tessellated displacement, carved by capsules | | [80.lv](https://80.lv/articles/santa-monica-s-senior-programmer-on-how-god-of-war-ragnar-k-s-snow-system-was-made) |
| Death Stranding (2019) | A top view's depth every frame, even where there is no snow; the deformation kept a frame to the next | 1024² R16 depth, 1024² R8 deformation | [frame analysis](https://mamoniem.com/behind-the-pretty-frames-death-stranding/) |
| Red Dead Redemption 2 (2018) | Mud and footprints in one map, read by parallax occlusion mapping | 2048² R16 | [graphics study](https://imgeself.github.io/posts/2020-06-19-graphics-study-rdr2) |
| Forza Horizon 4 (2018) | Tessellated deformable snow; sparkle from "a stochastic lighting model"; each material its look per season, the season switched "a hard cut", once a real week | | [Digital Foundry, an unofficial copy](https://implacableness.netlify.app/forza-horizon-4-s-stunning-tech-upgrades-and-how-xbox-one-x-shines-as-lead-platform); [Fandom](https://www.fandom.com/articles/forza-horizon-4-weather-seasons) |
| Microsoft Flight Simulator | Live snow: lakes frozen because ice followed the snow's depth, after an error that gave some ten times too much snow, as its forum tells it | | [forum](https://forums.flightsimulator.com/t/lake-ice-should-not-be-linked-to-snow-depth-in-north-america/701213) |
| Ghost of Yōtei (2025) | The one game found with snow on trees: knocked off as particles; sparkle by "stable screen-space noise" | | [PlayStation Blog](https://blog.playstation.com/?p=411201) |
| Journey (2012) | Sand: each grain a tiny mirror with a random normal, a hard threshold keeping glints "rare, and very bright"; steady over time the main difficulty; the diffuse's contrast raised, its normal mipmaps sharpened to keep grain far off | | [Zucconi's reconstruction](https://www.alanzucconi.com/2019/10/08/journey-sand-shader-5/); [talk summary](https://worldweavertagdb.blogspot.com/2013/11/seas-of-sand.html) |
| Genshin Impact (Dragonspine) | Its snow modelled on clouds rather than real snow | | [ComicBook](https://comicbook.com/gaming/news/genshin-impact-making-of-dragonspine-video) |

### The papers: rules that carry over, solvers that don't

- Offline accumulation takes minutes to hours a scene: some 3 hours in MATLAB for wind-driven drifts ([Feldman & O'Brien 2002](https://escholarship.org/uc/item/5v34k082)),
  1.5–4 hours for level sets ([Hinks & Museth 2009](https://www.museth.org/Ken/Publications_files/Hinks-Museth_EG09.pdf)), some 7 minutes for snow by
  ambient occlusion on 500,000 triangles, meant for far views ([Foldes & Benes 2007](https://diglib.eg.org/items/3f6399a3-eb01-417c-a068-0eed4bdd3c4b)).
- What carries over is their rules: exposure to the sky decides where snow lands, a stability test moves it off steep ground in small avalanches,
  the wind fills sheltered places and scours exposed ones ([Fearing 2000](https://history.siggraph.org/?p=118252)).
- Real time cuts it to a slope term times an exposure term: (cos θ + 0 to 0.4 of noise) times an exposure read from a depth map drawn from the sky,
  five samples in a circle for soft edges, with plateaus the noise hides; thin twigs come out overloaded, since it ignores how big a surface is
  ([Ohlsson & Seipel 2004](https://ep.liu.se/ecp/013/007/ecp01307.pdf)).
- Alpine terrain was already snowed by a degree-day model, a radiation index from slope, aspect and shadow, and albedo ageing
  ([Premože et al. 1999](https://users.cs.utah.edu/~thompson/publications/Premoze:1999:GRA.pdf)); a layered snow height field over 10 × 10 km with
  avalanches runs interactively on a graphics card ([Cordonnier et al. 2018](https://hal.archives-ouvertes.fr/hal-01736971)).

### Coverage without contour lines

- **The coarse normal decides where, the fine one only the edge.** Coverage from the land's big forms (here the 70 m mesh's slope, never the drawn
  normal), so snow lies in large masses that read as one colour; the detail's normal and height only inside a narrow band at its edge, and for
  the light. Driven by the detail's normal, every small bump flips between snow and rock: speckles, or wavy lines.
- **Height blending**: each material carries its height; ma = max(h₁ + a₁, h₂ + a₂) − 0.2, bᵢ = max(hᵢ + aᵢ − ma, 0), colour = Σ cᵢbᵢ / Σ bᵢ: sand
  (here snow) settles between the stones while their tops stay clean ([Mishkinis 2013](https://www.gamedeveloper.com/programming/advanced-terrain-texture-splatting)).
  The band widened with the pixel's size (its mip level, or fwidth) so it is never thinner than a pixel and never shimmers. Snow fills cracks
  first; rock ribs and knuckles show through.
- **Why thresholded noise draws contour lines**: a smoothstep of fractal noise with a narrow edge draws its own level lines, nested and wavy;
  domain warping (f(p + h(p))) is Perlin's marble ([Quilez](https://iquilezles.org/articles/warp/)), the very look the owner forbids. Raggedness comes
  instead from the land (gullies hold snow down, ribs and crests shed it: 3.13's multipliers), from the material's own height, and at most from a
  low-frequency bias of a few tens of metres on the line. Today's perennial line (glTrial.ts `linesAt`) moves the height by noise of 260 and
  120 m: it goes.
- **Steep faces**: above the holding slope only ledge snow, from the rock's own three-axis (triplanar) height, so faces turned up in the rock's
  texture catch it while the wall stays bare.
- **Repetition**: hex-tiling breaks it with three reads and a blend that keeps the variance ([Mikkelsen 2022](https://jcgt.org/published/0011/03/05/paper.pdf)),
  if the snow's own texture repeats.
- For scale: Maya's snow node holds snow to 45° by default ([Autodesk](https://download.autodesk.com/us/maya/2010help/files/Shading_Nodes_Snow.htm)).

### Exposure, baked or derived

- What the papers compute fits four fields a world could bake once: the sky's share seen (horizon angles in 8 to 16 directions, little gained past
  16), the wind's weight (Liston's slope-and-curvature W, or Winstral's Sx), a sun index for melt (Premože's), and how much a slope can hold
  (SnowSlide's). One RGBA8 texture would hold them.
- **Here no sampler is free** (the land's program uses all 16), so they are derived in the shader from what the land already reads: the wind's
  slope term from the 70 m mesh's slope dotted with the storm wind; the curvature from the pixel's height less the 70 m height (a high-pass,
  positive on crests, negative in hollows: Liston's curvature at η some 35–70 m, the scale of the crest's 20–50 m band); the tile's ridge,
  valley and hollow (`v_shape`) at the massif's scale; the sun from the slope and the day's geometry.
- **Sx** (30–90 height reads along the wind a point) is kept in reserve for lee slopes sheltered by a higher ridge upwind, if the shots show them
  missing: TPI did as well against laser scans (3.13, [S184] in [sources](../terrain/sources.md)).
- No depth map from the sky: it solves overhangs and buildings this land lacks; under trees the woods' share already says it.

### The antisymmetric wind weight

- m = 1 − 2a·Ŝ − 2b·Ĉ multiplies snowfall, Ŝ the land's rise along the cold season's storm wind, Ĉ the high-pass curvature, both scaled to ±0.5 as
  Liston scales them (his fit γs 0.58, γc 0.42). a = (r − 1)/(r + 1) sets the lee-to-windward ratio r on mid-slopes; b of 0.5–1 sets crests and
  hollows.
- **Why it keeps the ridge's total by construction**: Ŝ summed over a ridge foot to foot is the net change of height, nothing, however lopsided the
  ridge; Ĉ, a difference from a smoothed land, averages to nothing. The mean of m over the ridge is 1, but where m is held at 0 on scoured crests:
  the plan's ridge test measures that bias. The figures: 3.13, "Worked out for the game".
- Each world's r and loss go in the block every shader reads or in uniforms, never in a shader's text.
- **Never the measured wave**: the lee drawn as three features (the load or cornice at the edge, a thinner band under it on sharp crests over 25°,
  a second load where the slope eases at the foot, which the curvature gives), never a wave repeated every 25 m below every crest, which would draw
  contour lines.

### Shading

- **Albedo capped near 0.8** (linear): fresh dry snow reflects some 92 % of blue light, old melting snow some 82 %
  ([Frontiers in Earth Science 2018](https://www.frontiersin.org/articles/10.3389/feart.2018.00250/full)), ageing as grains grow from 50–100 µm to some
  1 mm, with traces of dirt ([Wiscombe & Warren 1980](https://ui.adsabs.harvard.edu/abs/1980JAtS...37.2712W/abstract)). Painters keep snow under pure
  white and save white for small sun-struck highlights ([Hulsey & Trusty](http://www.artistsnetwork.com/art-subjects/plein-air/painting-the-brightness-of-sunlit-snow)):
  the cap keeps the steps of value, only glints reach white. Fresh to old to wet changes it (3.13's ageing), today's fixed snow colour with it.
- **Blue shade**: cast shadows on faces turned up are cool, lit by the blue sky; faces vertical or turned down in shade are warmed by light from
  sunlit snow ([Gurney 2017](https://gurneyjourney.blogspot.com/2017/02/reflected-light-on-snow.html)); holes in snow look blue because ice takes the
  red ([UAF](https://www.gi.alaska.edu/alaska-science-forum/blue-snow-and-ice)). Here the real sky already lights the shade: kept as drawn, plus a warm
  bounce from the sunlit ground on faces turned down.
- **Light inside the snow, cheaply**: the diffuse tinted to the sky's colour where snow is thin (Arkham Origins), or wrap lighting,
  max(0, (N·L + w)/(1 + w)) with w 0.2, and a coloured band at the terminator
  ([GPU Gems, ch. 16](https://developer.nvidia.com/gpugems/gpugems/part-iii-materials/chapter-16-real-time-approximations-subsurface-scattering)); a
  slight wrap only, inside the light's bands.
- **Glints, sparse and fixed in the world**: the cheap ways are a normal perturbed more for the specular than for the diffuse (0.8 against 0.4,
  Ohlsson & Seipel) or Journey's mirrors with a hard threshold. Ours: a hash of world-space cells (no texture), a hard threshold, gated by the
  sun's shadow, N·L and the pixel's size (gone once a pixel covers several cells), near only. Anchored in the world, they stay still as the eye
  moves, rare and steady: nothing may make the view flicker (LOOK_RULES).
- **Why physically based glints are out**: Zirr and Kaplanyan's multiscale glints cost **2.5–4.0 ms** at 1080p on a snow terrain on a GTX 980 (8
  to 64 cells a pixel, 412 instructions) ([Zirr & Kaplanyan 2016](https://research.nvidia.com/sites/default/files/pubs/2016-02_Real-time-Rendering-of/ZirrKaplanyan_MultiscaleI3D2016.pdf));
  later work is 1.5–5 times faster ([Deliot & Belcour 2023](https://arxiv.org/abs/2306.05051)): still over ten times the whole snow budget.

### Snow on things, and crowns as one mass

- Objects take the ground's up mask (their normal against up, remapped by a smoothstep), with three changes: which normal, how exposed, how thick.
- **Crowns**: the mask from the crown's proxy normal (the one that lights it as one mass in the Witness-like style), times the height within the
  crown and the load of the day (3.14: caught, held, dropped at a thaw or a 9 m/s wind), so snow sits on the crown's top as a mass, never speckled
  on every card that faces up. Impostors compute the same mask from their baked normals, or the switch pops. The painted woods whiten by the same
  load.
- **Bare branches**: a line on the upper side, its width growing with the branch's radius, so twigs never carry heaps (the failure Ohlsson and
  Seipel show); every twig outlined only in wet snow near 0 °C.
- **Rocks and things**: the up mask from their own normal, height-blended with their texture so snow fills cracks first; the depth read from the
  ground at their foot; a soft buried rim. Grass sinks by the depth, only tips that stand out whitened.
- Snow shed in a thaw or a gust can fall as a few particles, as in Ghost of Yōtei.

### Footprints: a texture round the player

- **The pattern** (Arkham Origins, above): something writes how far the snow is pressed into a small top-down texture; the snow reads it.
- **In WebGL2**: one 512² texture over some 32–64 m round the player (6–12 cm a texel): R8 or RG8 (depth as a share of the snow's, and how packed),
  or R16F, renderable since EXT_color_buffer_float, widely available since September 2021
  ([MDN](https://developer.mozilla.org/en-US/docs/Web/API/EXT_color_buffer_float)).
- **Scrolled toroidally**, as geometry clipmaps scroll their windows: read with wraparound addressing so the window moves inside its texture rather
  than being copied, only the strip newly uncovered cleared, drawn as two quads (three or four when it wraps)
  ([GPU Gems 2, ch. 2](https://developer.nvidia.com/gpugems/gpugems2/part-i-geometric-complexity/chapter-2-terrain-rendering-using-gpu-based-geometry)).
- **Kept by blending alone**: stamps of feet and bodies with MAX (the deepest mark kept, no ping-pong), the refill by reverse subtraction at the
  snowfall's rate, scissored clears for the scroll, all on the game clock (`onBeat`), never each frame. Never read by itself, so it could be one
  more layer of the ground's 512² RGBA8 array, read at its first level (to confirm in the code: no texture unit is free).
- **Read near only**: a normal from 4 taps and a tint of packed snow within some 30 m; parallax of at most 8 steps only where pressed and within some
  10 m. No tessellation in WebGL2; no displaced vertices (the finest patches are 2.4 m apart); no full-screen parallax at 8–16 taps. Decals per
  step would avoid the texture but never join into trenches.

### Drifts and sastrugi

- **Behind solid things** (the gate, the DHD, boulders): a drift tail of some 5–12 heights along the wind (a solid barrier's 10–12, shorter since air
  flows round a thing) and a scoured horseshoe upwind, as fluid simulations show them; shrubs filled to their tops, trailing up to some 30 heights.
- **Drift shapes behind edges** (cliff tops, terrace steps, banks): Tabler's profile marched along the wind is a 1D scan, cheap on the processor
  where a tile is made, if the shots want it.
- **Sastrugi**, on windward slopes, crests and plateaus of worlds whose storms reach 20 m/s, on snow over a day or two old: a straight 1D ridge
  profile in the wind's frame, each row offset by a hash and stretched along the wind, its upwind face steep; normal only; no warped noise, so the
  streaks stay straight and their folds short (the owner's rule). Ripples faint, only on fresh drifting snow.
- **Cornices** cannot live in a height field: lip meshes placed on the processor, few a world; or a lip by shading alone (a bright band on the crest,
  a sharp shadow under it, blue shade beneath).

### What fits 0.2 ms

The land's painted textures already cost 0.42 ms at 1584 × 861 (some 0.65 at 1080p), an array indexed at run time once cost 0.2 ms by spilling
registers, and every texture unit is used (land part 10). So no new unit and no full-screen pass. The shares are guesses, to be measured.

| Technique | Choice | Share (guess) |
|---|---|---|
| Coverage and season | The closed form in the land's program; slope and aspect at the fixed 70 m scale | 0.05–0.08 |
| Wind and hollows | From the 70 m slope and height and the tile's shape: no new reads | some 0.01 |
| Edge | Height blend against the snow's own height, the band widened with the pixel | some 0.01 |
| Steep rock | Ledge snow from the rock's triplanar height over 60° | some 0.01 |
| Shading | Albedo cap, the real sky's shade, warm bounce, thin-snow tint, slight wrap | some 0.01 |
| Glints | World-anchored hash cells, near only | 0.01–0.02 |
| Sastrugi, ripples | 1D profile, normal only | some 0.01 |
| Footprints | 512² trail, normal and tint within 30 m, parallax within 10 m | 0.02–0.03 |
| Cornices, paths, scree | Placed on the processor; a tint by the nearest piece | 0.01–0.03 |

Some 0.13–0.2 ms in all: glints and parallax are cut first if the card disagrees. Left out: tessellation, displaced footprints, full-screen
parallax, physical glints, a depth map from the sky, fluid wind, per-pixel Sx.
