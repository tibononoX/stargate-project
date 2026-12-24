# 20, part 9: making the textures, good to look at and never the same twice

Part of [the ground](../20-the-ground.md). The owner, 2026-12-23: "In the plan, include how to generate good looking textures that aren't repetitive for grounds"; then:
"Texture viewer will be needed in the AE too, so I can check each types properly under decent lighting condition, before even thinking of implementing it in game. Also,
I should get pictures of propositions for each textures before going further in the ground work". Marks: **[C]** read in our shaders that day; [R] a page read that day (named at the
foot); [M] from memory, a guess. Hours and costs are guesses. **T1 was agreed the same day ("Yes, start it") and given to Tool - Ascended Editor, which built it that day ([how to use it](../../../rust/docs/recipes/a-ground-texture-proposed.md)); T2 begun on 2026-12-24: its first pictures were shown that day. The owner: "They're already much better, but please improve them even more", then "And I think we'll need all those anyway, for variety": all nine are kept, and all are being made better ([below](#all-nine-made-better)). Later that day, with pictures of another game's ground: textures that mix, "stones" with snow, dirt or sand ([in layers](#in-layers-things-laid-on-a-ground)). T3 is not begun.**

## The order, which comes before every other step of the ground's look

1. **The Texture Viewer**, in the Ascended Editor ([its page](../../ascended-editor-plan/09-the-texture-viewer.md)): today's eleven kinds first, under good light.
2. **Pictures of propositions, kind by kind**: today's beside two or three others, same light, same place. The first three kinds first (earth, sand, rock), to agree on the manner.
3. **The owner chooses**, a kind at a time: one of them, a mix, or again.
4. **Only then the game**: a kind goes in once its picture is agreed. Until then no proposition is in the game's own rules, and the steps that change how the ground looks (G3 to G9,
   G14 to G17) wait. G1 and G2, in "Speed", change nothing one can see and do not wait.

## Why ours look alike today

What is laid never repeats exactly: hexagons half a repeat wide each read the picture from a place of their own. **What one sees is not a repeat, it is sameness**, and six things
in the painting give it [C: `made/inputs.wgsl`, `painted`; `made/groundPaint.wgsl`]:

| | What the rules do | What it looks like |
|---|---|---|
| 1 | One shape to a cell of a grid, kept off the cell's edges | Stones spaced as beads, none touching, none in a heap |
| 2 | In a layer, shapes of nearly one size: every clod the same, every stone of the scree the same | "Every stone the same size", what [part 2](02-real-ground.md) says gives a false ground away first |
| 3 | Round domes; only the nearest one drawn, so a wide one is cut straight where its neighbour begins | Bubbles, not stones; nothing lies on anything |
| 4 | The same two pictures at three sizes: the first at 1.7 and 31 m, the second at 7.3 m (snow and sand: the second at both the larger) | A clod of 14 cm is there again some 2.6 m wide: a pattern blown up, not land |
| 5 | Each hexagon moved, never turned | A shape one knows always points the same way |
| 6 | One tone times one colour; light and dark patches often from a noise of their own, not from the relief | A stone is a paler piece of soil; the shading does not follow the shapes |

The noise under it all is the plainest kind (random values on a square grid, softened), whose blocks line up with the grid.

## How to make one that looks good

In the order one is made. The makers of ground materials whose pages were read all begin with the relief and go from large shapes to small, and draw the colour from it [R: Habibi, Chen, Benainous].

1. **Say what it is in one line, and look at real ones.** What lies there, in what sizes, what put it there, what one notices first. Pictures looked at, never copied nor stored.
2. **The relief first.** Everything else is worked out from it: light, colour, where water stands, where dust lies.
3. **Things laid, not noise.** Stones, clods and leaves are laid one by one: large ones first, middle ones between them, small ones in the gaps left. **Many small, few large** (the
   game's small stones already do this: a random number cubed). Several may fall in one cell, looked for in the cells around, and the higher one shows: they overlap, lean and heap.
   Each has its own size, length, turn, lean and broken outline. Fewer in some places, more in others: a ground has bare spots.
4. **Things rest in the ground.** Each sunk by a part of its height, the soil risen a little against it, a dark thin line under its edge. This alone parts a stone from a bubble.
5. **Noise only for what is truly shapeless**, of a better kind (slopes at the grid's points, not values), its coordinates bent a little by another noise so that no line of the grid
   shows. **Bent a little only**: bent strongly it folds and swirls [R: Quilez], which is the marbling the owner refused; the bend stays under a fifth of the shape's size.
6. **Colour from the relief**, by a short scale for each kind: the hollow (dark, warm), the body, the worn top (paler, drier) and **the odd one out**, one stone in ten or so of another
   tint. The world's own soil, stone and litter still give the colours: the scale only says which goes where. Each piece a little off its neighbour in tone.
7. **Quiet places.** The Witness's first aim in art was to put the least noise in the player's mind [R: Antonio's talk], and a maker of rocky ground found that too much made it noisy to
   read [R: Habibi]. So: a few clear shapes over a calm body, few tones with soft edges, the finest grain faint. If it looks busy at 10 m, take away, do not add.
8. **Each size its own picture.** Near (1.7 m): grains, chips, crumbs. Middle (7.3 m): stones, clods, leaves. Broad (31 m): no thing at all, only what a patch is: smoother here,
   stonier there, a shallow runnel, a trodden look. Today's blown-up clods go.

## How to keep it from repeating

In order of what each is worth for its price. None adds a read of a picture in a frame.

| | What | Price |
|---|---|---|
| 1 | **No star in a picture**: nothing one could pick out and know again. The rule we have, kept | None |
| 2 | **The stars laid by the place**: the larger stone, the run of cracks, the heap of leaves, the mat of roots, drawn from the world's own seed at that place while the near ground is painted, as its small stones are now. Never the same twice in a whole world | None in a frame: in the rings' paint. Past them (128 m) they are under a pixel or fade to their mean |
| 3 | **Each hexagon turned** its own way, its slopes turned back with it. Mikkelsen's paper shows just this fault, the same pebble pointing the same way everywhere, and this mend [R]. Not for ripples, which follow the wind | A few sums a read |
| 4 | **The broad size its own picture** (rule 8): one more layer a kind, or four shared by all (patches, runnels, stony, cracked): the pictures say which | 1.4 MB a layer: 18 MB for thirteen, 6 for four |
| 5 | **Two faces by place** (G4), and kinds laid by the land's shape (G5) | None |
| 6 | Tone and warmth drifting over 2.6, 11 and 29 m | Ours already |

**Not taken**: laying nine turned copies a pixel (nine reads [R: Quilez]); pictures of more points (the finest ring has a point each 3.9 mm, the picture 3.3: more would not be seen);
photographs (every world paints its own); tiles with matching edges, which the hexagons make needless.

## All nine, made better

The owner, 2026-12-24, of the first nine: "They're already much better, but please improve them even more" and "I think we'll need all those anyway, for variety". So nothing is thrown away: **a kind has three
looks, laid by the place**, and the other ten kinds' propositions (T3) are made to be kept too. What still looked wrong in the pictures, and its mend:

| What one saw | Why | Its mend |
|---|---|---|
| Stones and clods as flat discs with a line round them | Their height was cut off at the same level for all, so only their rims had a slope | Each keeps its own round shape, lower if it is wide; its sides are painted a little darker, its top paler |
| One grey from end to end | A tone only darkens or lightens one colour | A scale of colours, read by the tone: hollows darker and warmer, worn tops paler and drier, a stone the colour of the world's own stone |
| Rock's cracks like loose scratches, their edges soft | Each lay alone, as long as the hexagons that cut it | Joints that meet and part the rock in blocks, shorter than a hexagon, with chipped edges |
| Rock in layers with beads along its edges, and dear to paint (20 ms) | Five beds each worked out whole | One pavement whose blocks each lie on a bed of their own |
| Smooth sand with nothing to look at; pebbles laid on sand as on a table | Nothing says that wind made it | Ripples with a sharp crest that fork and die out. The pebbles' tails looked like nails: smooth sand has no pebble now, they are laid on it |
| The same busyness everywhere | Shapes spread evenly | Quiet places between the crowded ones |
| Rock's net of cracks, like dried mud | Blocks cut from one pavement all have the same corners | **Rock A is blocks of three sizes locked against one another**, flat faces that meet at sharp edges, dark between them; rock B's cracks are few, long, and thin out to nothing; rock C has fewer, broader, ragged steps |
| A crack as wide as a ditch, metres long | A kind's first face is laid 1.7 m wide and 31 m wide too | No crack in earth's first face: they are in its second |
| Grey patches on brown soil | The colours' scale made a stone of all that was pale | Dry soil keeps its own hue; only what is much paler than any soil is a stone |
| Small dents like worms | A noise cut off at a height | Each dent is one of its own, at a place and of a size of its own |

**All nine painted again, 2026-12-24**, and a first calm snow (of T3's), for the stones to lie on. In the Texture Viewer alone; seen so far only in a small painter of the session's own, not yet in the viewer.

### A third time

The owner, 2026-12-24, of those: "They're much, much better! But there is still room for improvements". **Begun the same day.** Held against the owner's 15 pictures, what mine still lack is not more detail:

| What one sees | Its mend |
|---|---|
| **One hue a ground**, paler or darker | Soft patches some 1 to 3 m wide where its own hue is stronger, or greyer and near its world's stone, and damp darker ones. Only the world's own hue, more or less of it: a grey airless world stays grey. As light as before on the whole, and gone where a patch is too small to see |
| **Flat under its detail** | Broader swells under the clods, the stones and the sand |
| **Cracks and steps like drawn lines**, one width all along | A crack narrows, fades and stops on its way, the thin ones paler; a step of rock is sharp here, worn to a slope there |
| **Stones like buttons** in stony earth and pebbly sand; the look rules have "no flat ovals on the ground" | Fewer, with corners and broken faces, sunk to their own depth |
| **Teeth along the ripples' shade** by a low sun | The grains stay in the colour, hardly in the height |

**Where each would lie** (T4 lays them, with G4): earth crumbly under trees and in the damp, packed on open flats, stony on slopes and thin soils; sand rippled in the wind, smooth in the lee and by the water,
pebbly where the wind has carried the fine away; rock broken on young steep ranges, worn on old and low ones, in layers by the region. A look costs 2.8 MB and its painting once, nothing in a frame; a world paints only those it has.

## In layers: things laid on a ground

The owner, 2026-12-24, with fifteen pictures of a game's ground: "These are exemples of how textures can be improved, to look more natural etc, you can see some actuall draws small stones with parallax etc, so maybe you can build
a system to ahve to textures be procedurally generated too, and modular so you can have like "stones texture" that can mix with snow/dirt/sand etc". **The design and its steps are [part 10](10-in-layers.md)**, by Doc -
Research and plans, that same day: a base, and things laid on it one by one from a sheet of sixteen painted pieces. Its first step (M1) is in hand with the nine, in the Texture Viewer alone.

**What those pictures have that ours have not** (looked at, never copied): stones with flat faces and an edge between them, one side bright and one dark; one large stone among many small ones, the gaps nearly black; stones half
covered, their colour showing faintly through where the sand over them is thin; the ground's own dust on what lies in it; straw, leaves and sticks of colours of their own over a calm soil; patches of fine pits beside smooth ones.

**What it asks of this part**: a ground is painted good by itself, with no loose thing on it, and stones, sticks and leaves come over it. Earth C (stony) and sand C (pebbly) stay as painted until the owner has seen a calm ground with
stones laid on it and finds it as good. The ten other kinds (T3) no longer wait: the owner, the same day, "don't limit to those I listed, all ground types will need to be done, including grass etc".

## The grass again

The owner, 2026-12-24, of its first two (threads of one green; mossy cushions): "I don't like the grass, it lacks the brown soil under it kinda, not varied enough and the grass looks odd", with a picture of a game's wood floor.
**What it has that ours had not** (looked at, never copied): blades as wide as a finger's nail lying flat, straight or hardly bent, over one another, each with its own green and a crease; brown soil and dead needles wherever they leave a gap; straw
among them; and within two steps the ground going from nearly all green to nearly all brown.

**So**: the grass's ground has three colours, not one: its soil's in the gaps, its grass's, its straw's; a paint's tone says which. Patches a step or two wide, and others a hand wide, say how much of it is alive.

**Both kept, for variety** (the owner, the same day, of the first drafts: "Better, but can do better still, keep both for variety too"). Made better: blades from thin to as wide as a finger's nail, their edges soft; each layer in the
shade of those over it; five deep of dead needles on the soil. And the tone in **three bands** (soil, grass, straw), a place's light being where in its band it is: before, a blade in the shade was read as soil and soil in the light as
grass. So the grass's second face changes its heights alone, and what is lighter, yellower or dead is said by the world's place, which never repeats.

**Not beans, and its seed's colour** (the owner, the same day: "The grass kinda looks like beans, which is a problem, but it got much better with these last iterations. Also, make sure it can be colored by the seed like the actual
grass does"). What made beans of them: short for their width (7 to 1), one width to a blunt end, an outline and a relief that rounded them, each lying its own way. Now some 25 to 1, drawn out to a point, flat (a layer a hair over the
last one), three out of one root and spreading, neighbours more or less one way. And **no colour of its own**: its green is its cover's plants' tone (`u_tones`, what the standing grass takes), its straw its world's kinds' (`grassKinds_`
row 3, by their shares at this summer: `strawHere_`), its soil the cover's, browned by what rots of that straw (a meadow's soil may be olive: the gaps were seen as green); it is made drier only towards that straw. In the game (T4) a place's straw and tint are those of the kind that stands there (`grassKindOf`).

## Checked by numbers, then by eye

The viewer works these out for a kind, and a test holds the game's to them once it is chosen. The limits are first guesses, to be set on the first three kinds.

- **Even**: the picture cut in 64 squares, no square's mean tone far from the whole's.
- **No repeat**: 60 m of it from above, laid over itself moved: no move makes it look like itself.
- **No grid**: no direction stronger than the others, but for ripples.
- **Sizes**: each picture has shapes of at least three sizes, the small ones many.
- **One ground at every distance**: each half size the mean of the finer one, its colours too. A scale of colours breaks this if it is read on a shrunken tone, so the scale fades to its
  own mean as the points shrink under a pixel. **This is the recipe's one real risk**, and the first thing to try.

What no number says is whether it is good to look at: that is the owner's, in the viewer.

## The propositions

Each is a rule of painting, not a drawing: it holds for every world, with its colours. A picture shows today's and the propositions side by side at a boot, at 10 m and 60 m across from
above, in the same afternoon light, then one with the sun low. What each would try, to be bettered as they are made:

| Kind | A | B | C | Its second face |
|---|---|---|---|---|
| **Earth** (first) | Crumbly: clods of every size, broken | Packed and smooth, stones set in it | Stony: many sizes of pebbles | Dry, cracked |
| **Sand** (first) | Ripples that fork and die out | Nearly smooth, faint wind marks | Coarse grains and small pebbles left on top | Smooth, sheltered |
| **Rock** (first) | Broken faces, few and large | Worn smooth, long cracks | In flat layers, stepped | Lichened |
| Grass's ground ([begun again](#the-grass-again)) | Long flat blades over one another, soil and dead needles between | Thin turf: small tufts on as much soil and dead needles | | Thin, drier |
| Litter | Broad leaves lying over one another | Small leaves, twigs | | Needles |
| Scree | Sharp blocks, many sizes, heaped | Flat plates | | Smaller stones |
| Snow | Soft, nearly plain | Wind-cut, low ridges | | Packed by wind |
| Humus | Dark crumbs and bits of leaf | Roots across it | | Mossy |
| Gravel | Sharp, mixed sizes | Rounded, as a river leaves it | | Coarser |
| Crust | Plates of uneven sizes, edges curled | Stones close-fitted on fine soil | | Smaller plates |
| Mud | Smooth with standing hollows | Lumpy, trodden | | Dried, cracked |
| **Ice** (new) | Blue-grey, a few clean cracks | Clouded, grit in it | | White, air in it |
| **Clinker** (new) | Black sharp rubble | Cracked slabs, broken | | Slabs |

## The steps

| Step | What it brings | What the owner sees | Done when | Hours |
|---|---|---|---|---|
| **T1. The Texture Viewer** | [Its page](../../ascended-editor-plan/09-the-texture-viewer.md). **Moved**: it counts there, as AT1 | Today's eleven kinds, turned under a good light | Each kind in it is the game's own, to a step of 255; the owner has used it | 7 to 11 |
| **T2. The tools, and the first three** (**Done**, 2026-12-24, in the game with T4: nine propositions made and shown, [how they are painted](../../../rust/docs/systems/the-texture-viewer.md); the owner keeps **all nine**, for variety, and wanted them better: [painted again](#all-nine-made-better) that day, "much, much better", and [a third time](#a-third-time); [what each costs to paint](#what-a-layer-costs-to-paint) is timed; the turned hexagons are not done) | The laying of things, the better noise, the scale of colours, the turned hexagons, the numbers above; earth, sand and rock, three propositions each, both faces | **Pictures of nine propositions beside today's three** | The owner is happy with the nine; the colours' mean holds at every distance | 8 to 13 |
| **T3. The others** (**Done**, 2026-12-24, in the game with T4, on the owner's word: "all ground types will need to be done, including grass etc"; each [by its world's stone](11-by-its-stone.md) where it is stone; **eight kinds painted, two each**; ice made apart, [three looks](15-ice.md); clinker, left, is G7's) | Ten kinds, two propositions each, in three batches: what is dry, what grows and rots, what is cold or burnt; without the stones, twigs and leaves that will be laid on them | Pictures, a batch at a time | Every kind chosen | 8 to 13 |
| **T4. Into the game** (**Done**, 2026-12-24, on the owner's "Yes, all of them": [part 16](16-into-the-game.md), then [made again as seen from above](17-seen-from-above.md); merged as `c93c5771`. Left: timed in the browser version) | The chosen rules in the game's paint, the stars laid by the place, the broad size; before and after | The game's ground, before and after | The test of numbers; what it costs to paint when a world is made, timed; nothing more in a frame | 4 to 7 |

**27 to 44 hours**, of which some 6 to 8 were already counted: G4 no longer has its second faces to make over (3 to 5 hours left of 5 to 8), nor G7 its two pictures (2 to 3 left of 6 to 8).

### What a layer costs to paint

Timed on 2026-12-24, alone on the machine (RTX 4060 Ti, the desktop's build): a layer of 512 by 512 points, its first face then its second, ms. It is painted once, one a beat, while the world is made; nothing of it is in a frame after.

| | Today's | A | B | C |
|---|---|---|---|---|
| **Grass** | 0.8; 0.8 | 6.0; 0.4 | 4.0; 0.4 | |
| **Earth** | 1.0; 1.0 | 4.0; 0.7 | 2.8; 0.7 | 1.6; 0.8 |
| **Litter** | 1.0; 1.1 | 1.1; 0.8 | 1.9; 0.8 | |
| **Rock** (granite) | 1.2; 1.2 | 3.2; 0.8 | 2.5; 0.8 | 3.5; 0.8 |
| **Scree** | 0.7; 0.8 | 2.6; 0.8 | 2.5; 0.8 | |
| **Snow** | 0.6; 0.8 | 0.5; 0.5 | 0.8; 0.3 | |
| **Sand** | 0.3; 0.5 | 0.4; 0.4 | 0.6; 0.3 | 1.7; 1.6 |
| **Humus** | 0.8; 0.8 | 2.7; 0.8 | 2.0; 0.8 | |
| **Gravel** | 0.7; 0.7 | 3.0; 0.8 | 2.0; 0.8 | |
| **Crust** | 0.7; 0.7 | 2.9; 0.8 | 2.4; 0.8 | |
| **Mud** | 0.7; 0.7 | 0.6; 0.7 | 3.1; 0.7 | |

- **All can go in as they are**: the dearest, the grass's six, is a third of a frame at 60 a second, once. (Rock C was 19.6 before it was painted again.)
- **Not timed: the browser version.** Its card does the same sums, but its program is made by the browser. To be timed with the kinds chosen, in T4.
- By hand, in a turn with `--timing`: `cargo test --profile live -p ascended --test textures -- --ignored --nocapture what_a_layer_costs_to_paint`.

## Sources

Read 2026-12-23: Mikkelsen, "Practical Real-Time Hex-Tiling" (2022, jcgt.org/published/0011/03/05), its figure 6 for the turned hexagons; Quilez, "Texture repetition" and "Domain
warping" (iquilezles.org/articles); on 80.lv, Habibi on a rocky ground and Chen on a forest ground; Benainous on desert rocks (adobe.com/learn/substance-3d-designer); Antonio, "The Art of
the Witness" (GDC 2014, artofluis.com), its slides' words alone: they show no ground texture.
