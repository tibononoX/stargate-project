# 20, part 10: a ground in layers, a base and what lies on it

Part of [the ground](../20-the-ground.md). The owner, 2026-12-24, with fifteen pictures of a game's ground textures: "These are exemples of how textures can be improved, to look more
natural etc, you can see some actuall draws small stones with parallax etc, so maybe you can build a system to ahve to textures be procedurally generated too, and modular so you can
have like "stones texture" that can mix with snow/dirt/sand etc". Asked for by Game - Rust conversion, whose first idea it starts from. **Proposed, 2026-12-24; M1 and most of M2
written the same day for stones, in the editor's viewer alone ([what they showed](#what-the-first-stones-showed)): not timed, nor seen in the viewer itself yet.** Marks: **[C]** read in our code that day; [R] a page read that day; [S] a search's summary of a page, the page itself not opened; [M] from memory,
a guess. Hours and costs are guesses.

## In short

- **A base** (earth, sand, snow, rock...) is painted as today: a square laid in hexagons. **A thing** (stones, sticks, leaves...) is a sheet of sixteen painted pieces, **laid one by one at its
  own place**, not as a square. One sheet of stones serves every base.
- A place has its base (or two where they meet, as today) and **two kinds of things at most**, each from none to plenty.
- **A thing shows where it stands higher than the base there.** Deeper sand or snow buries the small ones first, with no other rule.
- **How it sits belongs to the pair**: the ground's colour washed over its lower part, a dark foot, a tail of sand, a ring of thaw.
- 1.4 MB a thing, no new picture to bind. Where the ground is read from the rings, a frame costs what it does today. What costs more is painting the rings as one moves: **to be timed first**.
- 24 to 37 hours, some 4 to 7 of them saved on T3.

## What makes those pictures look natural

Looked at only: they are somebody else's work, never traced, copied or kept in the repository. One carries a title, "Landscapes Redone", of MonstrrMagic's texture series; four are marked before or after.

| | What one sees | What ours does |
|---|---|---|
| 1 | **A thing has a colour of its own**: gold straw on red earth, grey stone on pale sand, a white stick on green | A stone painted in a square is a paler piece of its soil [C] |
| 2 | **Each is buried by a depth of its own.** On the pale sand most stones hardly stand out: the sand's colour washes over them, some are only a grey stain, a few stand clear with a sharp dark foot | All sunk alike |
| 3 | **They crowd, and leave calm ground between**: straw in one patch, dark crumbs in the next, bare earth beside | The new propositions crowd; today's kinds do not |
| 4 | Three or four kinds of things in a square metre, lying over one another | One kind, or two that meet |
| 5 | Few large, many small, no outline whole or round | Part 9 has it |
| 6 | The base is good by itself: fine grain, a few cracks, soft swells, with nothing on it | Part 9 has it |
| 7 | **Things lie where something put them**: crumbs and litter in the low places, darker soil round a tuft | By chance |

Rows 1, 2, 3 and 7 need layers; the others are painting. **Not taken**: their busyness and near-photographic finish (the owner's rule is painterly, with quiet places); the grass blades
painted flat (the look rules: no grass painted on bare ground, and what is still drawn is not painted too).

## How others do it

| Who | What they do | For us |
|---|---|---|
| Makers of ground materials (Chen; Mu [R]) | Build one square from the bottom up: soil, stones by size, needles or moss, leaves, twigs, roots; sixteen layers in Mu's. Made once, then flattened into one picture | The order, and separate sets by size. Flattened, a stone cannot go on another ground |
| Meere [R] | Stones raised until their tops come through the dirt; each finer size weaker than the one before | Burying is a comparison of heights |
| Mishkinis [S] | Two grounds mixed by height: the higher shows, softened over a band | Ours for two bases since 2026-12-13, by the same rule |
| Far Cry 4 [R, an article on Chen's talk of 2015] | The near ground is put together as one plays and kept; decals such as grass and flowers are baked into it; the work is spread over frames | Our rings are this already |
| Unreal [R, its manual] | Meshes and decals strewn on the land are drawn from above into the kept ground | The same: many small things, paid once |

So: **the art is made in layers by everyone, and games that keep their near ground lay separate things into it.** We have the kept ground; what is missing is the things. What no page gave:
how many layers a game affords, what a tile costs, and how a thing is made to sit in its base. The Witcher 3's own talk on its land is for members only. Those parts below are ours.

## The design

### Why a thing is not a square

| | A square laid in hexagons (the first idea) | **Pieces laid one by one (recommended)** |
|---|---|---|
| A piece where two hexagons meet | Cut, or mixed with its neighbour: unseen in shades of one soil, plain in a grey stone on red earth, worst for a stick | Always whole |
| Repeats | The same stones beside each other in every hexagon | Each its own piece, turn, size and depth, from the world's seed |
| More or fewer of them | The whole square fades, or its lowest stones go first | Fewer pieces |
| A tail of sand, all one way | Wrong once hexagons are turned (part 9) | Right |
| What lies round it | Unknown | Known: its middle and its edge |
| Reads for one thing | 1 to 3 a size | 1 a size |
| Limit | | Not for ground that is **all** stones or leaves: that stays a base |

**Half of it is there**: the game's small stones are laid so [C: `world/rules/littered.wgsl`], one at most to a cell and wholly inside it, so that one cell is read for each size. They are drawn by a
short formula; a painted piece takes its place.

### What a sheet holds

One layer of the ground's array, 512 points a side, cut in 4 by 4: **sixteen pieces of 128 points**. A stone 12 cm wide is 31 points across in the finest ring, a stick of 40 cm a hundred: enough. A piece is
one thing (a stone, a stick) or **a handful** (a wisp of straw, a few leaves), since straw one by one would be thousands. Its four bytes:

| Byte | Holds |
|---|---|
| Tone | As a base's: read through the thing's own short scale of colours (part 9), dark in its hollows, paler on top |
| Height, **told from its outline** | Over a half: how high it stands. Under a half: how far outside its edge one is. One read gives the piece and all that lies round it |
| Two slopes | Turned back by the piece's own turn |

**Its colour comes from the world, never from the sheet**: stones the world's stone, leaves its woods' floor, straw its dried grass, sticks its dead wood.

### How it is laid

1. **Two grids for each thing**, one of large cells and one of small, askew of each other so that pieces overlap. A cell has one piece or none, its middle anywhere in it (wholly inside it at first: they stood in rows, [part 13](13-small-stones.md)).
2. **Each cell's own numbers**: which of the sixteen, its turn, its size (few large, many small), how deep it is sunk, a shade of its own, one in ten or so of another tint.
3. **How many**: the thing's amount there, times a crowding by patches of some 2 to 3 m, so that calm ground is left. A piece comes or goes whole, never half faded.
4. **Which shows**: the piece's foot is set at the base's mean level less its sink, and the higher of the two is seen, over a soft band as where two bases meet. **The base's level can be raised**:
   by drifted sand from the place, later by snow from the weather. That alone is "deeper snow buries them".
5. **None on a steep side** (2026-12-24): pieces are laid from above, so on a side of 60° each would be drawn twice as long as wide, as today's small stones are (the ticket "drawn long down a steep side"). Fewer from 30°,
   none past 40°, where they would roll off.
6. **No deeper than today**: pieces stand 3.5 cm at the most, because the relief is cut down from the surface that feet and the gate stand on; higher, and those would float [C]. So up to
   some 20 cm wide; a stone of 30 cm and more is a thing of the land, as now.

### How it sits, by pair

Worked out from the outline's distance, with no further read. **The wash is for every pair, and matters most**: the base's own colour over the piece's lower part, gone some 1 to 2 cm up.

| Base | A stone | Leaves, sticks, straw |
|---|---|---|
| **Earth** | Dark thin foot; soil risen a little against it | Flat on it, half sunk where damp |
| **Mud** | Sunk deep, a wet dark ring | Pressed in, their colour half gone |
| **Sand** | A low tail downwind, a slight hollow upwind. Its length hangs more on the wind than on the stone [S: Hesp and Smyth]; two or three widths to begin with [M] | Half buried, their tails tiny |
| **Snow** | A thaw ring round dark ones in sun; fresh snow lies on their tops, so they show as bumps | On top after wind, else under it |
| **Ice** | Small ones sunk in a melted hole, large flat ones raised a little: thin cover speeds the melt, thicker slows it, the change at 1 to a few cm [S] | Sunk in their own shape |
| **Rock** | Lying loose, sharp shadow, no wash; small ones in its cracks | In its hollows and cracks only |
| **Humus, grass's ground** | Mossy, half hidden | Overlapping, the lower ones darker, going to soil |
| **Crust** | Set in it, the plate cracked round | Caught under curled edges |

## The bases and the things

**Bases, ten**: earth, sand, snow, rock, humus, mud, crust, grass's ground, ice, clinker. **Grounds made wholly of things, three, painted as bases**: scree, gravel, litter. These are the thirteen
kinds the plan has already: **none is added and none goes**. The bases are painted without loose things on them, which makes them simpler.

**Things, six to begin with**: broken stones, rounded stones, sticks, broad leaves, needles, straw. **Later, if wished**: shells and drift on beaches, cones and pods, bits of bone. **Not things**: roots (too
long for a piece: they stay humus's second face); moss (it grows over what is there, stones too, by the rule we have); grass.

| Cover | Base | First thing | Second thing |
|---|---|---|---|
| Woods, evergreen forest | Humus, earth, litter | Broad leaves | Sticks |
| Taiga | Humus, litter | Needles | Sticks |
| Temperate rainforest | Humus | Sticks, mossy | Leaves |
| Jungle | Red earth, humus | Leaves, few | Sticks |
| Meadows, green ribbon | Grass's ground, earth | Straw, little | Rounded stones by the river |
| Steppe | Earth, gravel | Straw | Broken stones, on rises |
| Savanna | Earth, crust | Straw | Broken stones |
| Mediterranean | Pale earth, gravel | Broken stones | Leaves under shrubs |
| Heath and moor, tussock moor | Humus | Straw | Broken stones where torn |
| Bog, marsh, swamp forest, salt marsh, mangrove | Mud, humus | Straw, or leaves under trees | Sticks |
| Desert | Crust, sand, gravel | Broken stones | |
| Sand sea | Sand | None, or few stones between dunes | |
| Cold desert, polar desert | Crust, gravel | Broken stones | |
| Badlands, dried sea bed | Crust, earth | Broken stones, few | |
| Beach | Sand | Rounded stones | |
| Tundra | Humus, earth | Broken stones, in frost's rings | Straw |
| High ground, frost-broken stone | Gravel, earth | Broken stones | Straw, on high ground |
| Bare rock | Rock, scree | Broken stones | |
| Ice | Ice, snow | Broken stones, few | |
| Fresh lava, lava plain | Clinker | None on fresh lava, broken stones on the plain | |
| Old lava | Clinker, earth | Broken stones | Leaves in the hollows |

**Two rules over the table.** Where nothing grows (an airless world, a dead one) only stones are laid. Leaves, needles and sticks lie where trees stand, by how much of a wood is over the place.
By the land's shape (G5): stones on rises and steep ground, leaves and straw in hollows and lees. Amounts for the eye to set, at first none over a third of the ground.

## What it costs

| | Today | With this | |
|---|---|---|---|
| **Memory** | 31 MB of layers | 1.4 MB a thing: 8.4 for six | Beside 320 MB of rings. A stone on ten bases as ten more kinds would be 28 |
| **When a world is made** | One layer a beat | Six more beats, each under a base's 1 to 4 ms [a guess] | |
| **A frame, ground read from the rings** | One read of the kept ground | **The same** | To 130 m |
| **A frame while one moves: a tile painted** | Some 2.5 ms [C: four took 10 ms over a moor, 2026-12-23] | Four reads more, beside some ten to thirty: 0.1 to 0.4 ms a tile [a guess] | A walk paints some four tiles a metre [worked out from the rings' sizes] |
| **A frame, ground still worked out anew** (very steep, round the rocks' lips, not painted yet) | Small stones: up to 1.2 ms, on steep scree [G1's table] | More, unless held back | There, one grid a thing and only the large cells in the depth's steps |
| **Past the rings** | The covers' colours | A few sums: under 0.05 ms [a guess] | The mean must hold, below |

**The first risk is the mean.** Today a kind's paint only darkens or lightens its cover's colour, so near and far agree by themselves. A grey stone on red earth changes the mean colour. So each sheet says
how much of its cell its pieces cover, and once they are too small to see, near or far, that share of their colour is laid flat in their place. The test is the one we have: each ring the mean of
the finer one, and the ground past 130 m the mean of the last.

**The second is busyness**: two things on a good base is plenty. If it looks busy at 10 m, the amounts go down before anything else is tried.

**The third is one rule in two places**: the rings' paint and the ground worked out anew must lay the same pieces, or a line shows round each rock. Both already call the same small-stones rule; the new one
takes its place under the same names.

**If a tile proves too dear**, dropped in this order: the second thing's small cells, the tails and rings, the second thing.

## The steps

| Step | What it brings | What the owner sees | Done when | Hours |
|---|---|---|---|---|
| **M1. The laying** (**begun, 2026-12-24**) | A sheet of broken stones; the rule that lays it, in the editor's viewer alone; an amount, and a depth for the base | **Stones on earth, sand and snow, from few to many**: one sheet, three grounds | The owner has seen the pictures; no piece cut; a tile's paint timed with and without | 5 to 8 |
| **M2. How it sits** (**begun, 2026-12-24**, with M1: wash, foot, sand's tail, snow's thaw, snow deepening; left, crust, mud and ice) | The wash, the foot, sand's tail, snow's ring, stones on ice and rock | The same three grounds, before and after; snow deepening over stones in five pictures | The owner is happy with one stone on each base, seen at a boot | 4 to 6 |
| **M3. The other things** (**begun, 2026-12-24**, [fallen leaves](12-fallen-leaves.md) first: the owner's word) | Rounded stones, sticks, leaves, needles, straw, with their pairs | A wood's floor, a steppe, a beach | Each chosen, as in T3 | 6 to 9 |
| **M4. Into the game** | In the place of today's small stones, both where the rings are painted and where the ground is worked out anew; the mean past them. **With T4** | Before and after, at a boot, 10 m and 100 m | The test of means; timed walking, on steep scree and in the browser | 6 to 9 |
| **M5. What lies where** | The table above, by cover, slope, hollow and wood. **With G5** | The land from 10 to 50 m | Each cover pictured; no things of life on a dead world | 3 to 5 |

**24 to 37 hours.** T3 gives some 4 to 7 back: its bases are painted without stones, twigs and leaves, and its gravel, scree and litter use the same pieces. **So 17 to 33 more than the plan had.**
M1 comes before T3, since it settles what a base must leave out.

## What the first stones showed

2026-12-24, by Game - Rust conversion ([how it is made](../../../rust/docs/systems/the-texture-viewer.md)). A sheet of sixteen broken stones and one of sixteen worn ones for the small.

- **One sheet does for earth, sand, snow and rock**: every stone whole, no two beside each other alike. Ground 1 to 2 cm deeper over them hides the small ones first, with no rule for it.
- **Three grids, not two**: cells of 36, 17 and 7 cm. With two there is a hole in the sizes, and one sees it.
- **The foot is told from where a stone leaves the ground**, not from its outline as the design had it: a stone half sunk has its outline far under the ground. And a low stone has little of it: the soil washed
  over it left a dark ring drawn round nothing.
- **Only snow lets what is under it through**: a stone just under sand made a stain.
- **A third of the ground's own hue goes in the stone's colour**, or they look brought from elsewhere; none in snow.
- **How far a kind's relief reaches matters**: sand is 1.5 cm deep, so a bank of 7 mm hid nearly all of them; 2.5 mm now.
- **Not done**: none on steep sides (the viewer's ground is flat but for its slope); past where they can be seen their mean colour is not laid, so stones go out with the distance: M4.

## What it changes in the plan's other parts

| Part or step | What changes |
|---|---|
| **Part 9, the nine** | None is lost. Earth C (stony) and sand C (pebbly) can become a calm base with stones, **only if the owner finds the pictures as good**; until then they stay as painted. Rock, earth A and B, sand A and B are bases already. For the session that holds that part |
| **T3, the ten kinds** | Bases without loose things. "Bits of leaf", "roots across it" and "stones on fine soil" leave humus's and crust's lines, but for roots. Scree, gravel and litter are filled with the things' own pieces, so a stone in the scree and one on the sand are kin |
| **The choice by place** (part 9; part 4, sections 2 and 3) | A place asks four questions: which base, which of its faces, which things, how many |
| **"The stars laid by the place"** (part 9) | This is it, for all but cracks |
| **G3, a kind's card** | Three numbers more for a base: how far it washes up a thing, how deep things sink in it, whether it makes tails. A short card for each thing: its cells, its sizes, how it lies |
| **G4, two faces** | "Smaller stones", "coarser" and "pebbles" as second faces give way to amounts of things; dry, cracked, mossy, rippled and packed stay |
| **G5, where each kind lies** | It gives the things' amounts too (M5). Frost's rings may be stones laid in rings on earth, in place of a border between two kinds |
| **G7, ice and clinker** | Grit on ice is stones on ice; ice is then painted clean |
| **G8, G9, the weather** | Snow and wind-blown sand raise the base's level. Each thing takes wet by a card of its own: stones darken and shine, straw hardly |
| **G11, prints** | A print presses the base, and stones stay |
| **G14, one rule for every thing** | It is for what stands on the ground. The foot takes the colour of the base, not of a stone that happens to lie under it: read from the coarser rings, where the mean is |
| **G15, sides and causes** | "Sand, snow and litter gathered at a lee foot" is then a base's level raised and an amount of leaves: 1 to 2 hours less |
| **Part 5, "more kinds?"** | Its answer holds: two new kinds, ice and clinker. A thing is not a kind |
| **Part 8, puffs at a step** | Unchanged. The steps' sound can tell dry leaves and straw from earth by their amounts, later |
| **The Texture Viewer** ([its page](../../ascended-editor-plan/09-the-texture-viewer.md)) | A base, one or two things, an amount for each, the base's depth |

## For the owner, once there are pictures

1. **Stones on three grounds** (M1): is this the manner? Everything after hangs on it.
2. **Small sticks painted in the ground?** The rule since 2026-12-13 is "not individual branches", said of branches as things strewn on the ground. These would be painted in its relief, a finger thick
   and a forearm long. The pictures sent show some. Recommended: try them in M3, and leave them out if the answer is still no.

## Sources

Read 2026-12-24: on 80.lv, Chen on a forest ground, Meere on a rocky ground, Mu on a forest floor (2026); Epic's manual, "Runtime Virtual Texturing"; Game Watch (in Japanese) on Ka Chen's
"Adaptive Virtual Texture Rendering in Far Cry 4" (GDC 2015). By a search's summary alone: Mishkinis, "Advanced Terrain Texture Splatting" (gamedev.net refused); Hesp and Smyth on shadow dunes
(2017); glacier debris and melt (Østrem's curve; two pages, one saying 1 to 2 cm, the other a few). Not to be had: Gollent, "Landscape Creation and Rendering in REDengine 3" (GDC 2014);
"Ghost Recon Wildlands: Terrain Tools and Technology" (GDC 2017).
