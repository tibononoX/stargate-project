# The ground, 18: the land's own shapes, from 5 to 200 m, in every biome

Part of [the ground](../20-the-ground.md). **Asked for by the owner on 2026-12-25**, by Game - Rust conversion. Its forms are to be seen in pictures first, and go in the game on the owner's word.

## What was asked

With a picture of our own frozen plain in snow, seen from some 40 m up (`F:/Stargate/shows-refs`, "ground shapes at 5 to 100 m, today"): "These kind of grounds shapes/ patterns needs much more improvements, on how they bend/modify the ground, how they are
seen, the patterns themselves etc, all biomes needs improvement on that scale".

So three things, each for every biome: **how they bend the ground**, **how they are seen**, **the patterns themselves**.

## What there is today [read in the code]

At that size the land has, in every biome alike, smooth noise of 130, 47, 13 and 3 m (`relief.wgsl` `fineOf`), the gullies of 60 m and more down its slopes (`gullies.wgsl`), rock's ledges on what is steep (`ledges.wgsl`). Two patterns
only are a climate's own, and they are one rule twice: the frozen ground's cracks (`frostOf`, cells of 18 m) and the wet moor's peat gullies (`peatOf`, cells of 32 m: the picture's). What is wrong with them, from the picture:

1. **A net thrown over the land**: every cell closed, all of one size, up hill and down. Nothing of it knows the slope nor where water goes.
2. **One trench everywhere**: as deep, as wide, the same on both sides, its bottom as flat; no rim, no older or younger one.
3. **Stairs along its sides**: a trench 4 m wide on a mesh of a point every 2.4 m. Its edge steps from one point to the next.
4. **Light alone shows it**: its floor has the colour, the plants, the stones and the snow of what lies beside it.
5. **It goes on for ever**: no field of it that ends, no quiet place between two.

And the other biomes have no shape of their own at all: a savanna, a wood, a desert, a lava plain bend alike.

## The rules for all of them

1. **It follows the land**: each form has the slopes it stands on, and turns into another past them (a frozen plain's polygons draw out into lobes on a hillside; a moor's gullies run down and join). What carries water goes down and joins; it never crosses a rise.
2. **Two sides**: one steep, one gentle, by what made it (a slip face, a lobe's front, an undercut bank); sharp where the ground breaks, round where the soil creeps.
3. **Fields that end**, quiet ground between them; most small, few large; two ages side by side, the old one worn.
4. **Seen four ways at once**: by its height, its light, its colour (damp and dark low, dry and stony high), and what grows and lies on it: the ground's kinds, the grass, the stones and the snow ask one rule how low, how high and how sheltered a place is
   (part 4's "kinds laid by the land's shape", which has waited for such a rule).
5. **No stairs**: a side in the land's heights is at least three of the mesh's points wide; what is narrower is told by the pixel, in light and colour. Its edge never follows the mesh.
6. **Near is as far**: from the air it is a pattern in light and colour till it is smaller than two pixels, then its mean.
7. **No wavy lines along the slopes, no marbling** (the owner's standing no); no form copied from a picture; walked on as it is drawn.

## The forms, biome by biome [sizes from the docs named, else from what is commonly told of them, to be checked as each is built]

| Biome | Forms of 5 to 200 m | How they bend it, how they are seen |
|---|---|---|
| Tundra, polar desert, flat | **Frost polygons** 10 to 30 m across ([3.3](../../terrain/3-surface.md)), of straight cracks, the later ones ending on the older | Young: a low rim 0.3 to 0.5 m on both sides, the middle low and wet; old: the cracks thawed into troughs 1 to 1.5 m deep, the middle a dome. Sedge and dark water low, pale lichen high; snow stays in the troughs |
| The same, on a slope | **Creeping lobes**, 10 to 40 m wide, tongues one over another | A flat tread, a round front 0.5 to 2 m high, stones along it |
| Tussock moor, bog | **Peat gullies** that branch and join down the slope, 1.5 to 2 m deep ([S244]); islands of peat left where many meet | Black undercut sides, a flat floor of gravel and water; the moor on top as it was |
| Taiga, wet and cold | **Peat mounds** 1 to 5 m high, 10 to 50 m wide, in wet flats; kettles | Dry heath and dead trees on them, a ring of water round their foot |
| Woods, rainforests | **Pits and mounds** of fallen trees; old stream beds; hollows where springs begin | Dead leaves deep in the low ones, moss and ferns on their shaded side |
| Meadows, steppe | **Dry valleys**, shallow hollows, low swells; slips on steep banks | Taller, greener grass low; short and straw-yellow high |
| Savanna | **Low wide mounds** 10 to 20 m across, under half a metre ([S237]); dry sandy river beds | Greener or barer than the ground round them; pale sand between low banks |
| Desert, stony | **Washes**: shallow beds that part and join round bars of gravel; old stony terraces a step higher | Pale fine sand in them, dark varnished stones on the terraces, a cut bank 0.5 to 2 m high |
| Sand sea | **Dunes**: crescents where the sand is thin, ridges where it is deep, 3 to 60 m high | A long back of 10 to 15°, a slip face at 32° with a sharp crest; ripples on the back only |
| Badlands | **Rills and sharp ribs**, 3 to 30 m apart, down to flat floors | Bands of clay straight through them, all bare |
| Cold desert, dried sea bed | **Wind-cut ridges** (yardangs) in rows one way, blunt to the wind; pans with wide cracks | Pale layered sides; a salt or clay floor between |
| Bare rock, high ground | **Joints**: rock parted in blocks along two straight ways; smooth humps the ice left, broken on their lee side | Soil and grass in the joints, bare tops |
| Lava plain | **Flows' edges** 2 to 10 m high; swollen ridges cracked along their top; fallen-in tubes | Black clinker on the edges, ropes and moss on the flats |
| Beach | **Berms and cusps**; low dunes behind | Coarser and paler high, wet and dark low |
| Snow, any biome | It **fills** what is low and smooths it; drifts in the lee, wind-cut crusts on the open | A trench under snow is a soft shallow line, never a clean ditch |

## The steps

| Step | What it brings | State |
|---|---|---|
| **F1. The forms drawn** | The frozen plain in snow and in summer, the moor, the stony desert, the sand sea, the badlands, the lava, a savanna: each drawn as a piece of land from the air, outside the game. Not drawn: the woods, a meadow, a beach, bare rock, seen in the game as each is built | **Drawn and shown to the owner on 2026-12-25**: "They're much much better already, but I'm not a fan of the frozen ones still"; to be researched, then drawn again, each kind |
| **F1b. Researched and drawn again** | "Have Doc - Research and plans do some researches to help you out and improve each types of ground shapes again": what each kind really is, how it lies, how it is made; then all eight again, the frozen ones made anew | **In hand**, 2026-12-25: the research by Doc - Research and plans, the drawings by Game - Rust conversion |
| **F2. The rule they share** | How low, how high, how sheltered, how wet a place is by its form; read by the ground's kinds, the grass, the stones, the snow | |
| **F3. Into the game**, a biome at a time, whole each time: the frozen plain and the moor first (the picture's) | The land's heights, its light and colour, what grows and lies on it, near and far; timed | On the owner's word on F1b |

## How they go in the game [read in the code, 2026-12-25; nothing of it built]

- **Where the heights are made**: `world/rules/made/pieces.wgsl` `landAt`, its one line `let cut = frostOf(...) + peatOf(...)` (`made/relief.wgsl`): one rule for the card and for what one walks on. There the new rule stands in the place of both, as `iceOpens_` was
  added (`world/rules/iceOpens.wgsl`: the pattern to follow): it is given the place, its way up, its slope and which way it falls (`slopes_`), its climate, the pixel's width, how far the gate is.
- **Cracks and polygons**: the lattice's cells as today, but told by how far from the nearest crack in metres (the plane between two cells' middles, along the ground), then each cell cut again by one straight crack or two, which end on the older ones. That gives the crack's own age and
  the piece's own height, so a rim, a dome, a wet middle, for the cost of the cells read once more.
- **What water cuts** (peat, badlands, a desert's washes): in the pictures each place looks at 81 points round it and at how high they lie, which the game cannot do for every point. There, the gullies' own rule (`gullies.wgsl`: waves lying across the slope, each size running down the
  sides the larger one left, so that they branch and join) with a flat floor and steep sides in the place of a wave.
- **Lobes, crescents, flows, mounds**: one thing a cell, or none, the highest of those round a place; turned by the slope or by the wind of the place.
- **What tells its low and its high to the paint**: a value beside the height, kept as `scree_` and `cliff_` are for the ledges, and worked out again by the pixel near, where a side is sharper than the mesh.
- **What else must know**: the grass and its kinds, the stones' places, the leaves, the snow (deeper low, thin high), the wet ground. A saved world's land moves: its stored copies made again.
