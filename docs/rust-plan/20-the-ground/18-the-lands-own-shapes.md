# The ground, 18: the land's own shapes, from 5 to 200 m, in every biome

Part of [the ground](../20-the-ground.md). **Asked for by the owner on 2026-12-25**, by Game - Rust conversion. Its forms were seen in pictures first; **the owner's yes on 2026-12-26** to all but the lava plain, which is drawn again.

## What was asked

With a picture of our own frozen plain in snow, seen from some 40 m up (`F:/Stargate/shows-refs`, "ground shapes at 5 to 100 m, today"): "These kind of grounds shapes/ patterns needs much more improvements, on how they bend/modify the ground, how they are
seen, the patterns themselves etc, all biomes needs improvement on that scale".

So three things, each for every biome: **how they bend the ground**, **how they are seen**, **the patterns themselves**.

And a fourth, on 2026-12-25, as the second drawings were made: "you'll make sure those don't abruptly appear when coming down from space, if possible, it should actually help coloring things from space too and blend seamlessly in the LODs". See "From space down", below.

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
6. **Near is as far, from space down** (the owner, 2026-12-25): each size of a form comes in from its own mean and goes back to it, never to nought, in its height, its light, its colour and its water alike; and its mean colours the world from space.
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
| **F1. The forms drawn** | The frozen plain in snow and in summer, the moor, the stony desert, the sand sea, the badlands, the lava, a savanna: each drawn as a piece of land from the air, outside the game. Not drawn: the woods, a meadow, a beach, bare rock, seen in the game as each is built | **Done**, 2026-12-25: drawn and shown to the owner: "They're much much better already, but I'm not a fan of the frozen ones still"; to be researched, then drawn again, each kind |
| **F1b. Researched and drawn again** | "Have Doc - Research and plans do some researches to help you out and improve each types of ground shapes again": what each kind really is, how it lies, how it is made; then all eight again, the frozen ones made anew | **Done**, 2026-12-26, the lava last ("Yes, put it in"): researched ([19](19-frozen-shapes.md), [20](20-the-other-shapes.md)); all drawn anew from it, the frozen ground as four plains, each in summer and in snow; **the owner's yes on 2026-12-26 to all but the lava**: "13 lava plains needs more work, where's the lava? Else, yes go". The lava plain is drawn again, with lava that runs and glows (shown on 2026-12-26; then, on their "Yes, correct it", drawn a third time by part 21: by day only what is torn open glows, orange and never yellow, a raised wide bank, crust that grows down its length, smoke at its vent and where plants burn alone; "Needs more work"; drawn a fourth time, whole, from the finished part 21: one river from its fountain to its creeping front, a fall, plates with straight sides, clinker, an island of old land, a tube with one hole alight; **the owner's "Yes, put it in", 2026-12-26**); asked the same day whether it is "realistic and able to appear like this": **living lava only down the slope from a volcano that erupts** (the game's own: `fire.wgsl` `fireMolten_`), its river open and bright near its vent, crusted farther down, then a dark front with glowing cracks; what grows burnt black and brown beside it; every other lava plain cooled, black, grey or mossy by its years |
| **F1c. Eleven more grounds** | The owner, 2026-12-26: "Add them, I want them": woods' floor, meadow and steppe, bare rock and high ground, shore, dried sea bed and cold desert, airless ground, river flats, boreal bog, hot springs, limestone country, burnt ground ([the list](28-more-grounds.md)). Each researched by Doc - Research and plans, a page a kind; then drawn like the others | **In hand**, begun 2026-12-26: all eleven researched, a page each, [29](29-floor-of-woods.md) to [39](39-burnt-ground.md): the floor of woods, meadow and steppe, bare rock and high ground, the shore, dried sea bed and cold desert, airless ground, river flats, boreal bog, hot springs, limestone country, burnt ground; all drawn twice, and agreed on 2026-12-27 ("Yes, put them in"): going in one at a time, the woods' floor first (`rust/world/rules/woodland.wgsl`). Rivers and lakes are being researched apart (the owner, 2026-12-26: "that'll come later on"): the river flats wait for it |
| **F2. The rule they share**. **Begun**, 2026-12-26 ( "How they are built") | How low, how high, how sheltered, how wet a place is by its form; read by the ground's kinds, the grass, the stones, the snow. The shares of it first, for the whole world, then the form that fills them ("From space down") | |
| **F3. Into the game**, a biome at a time, whole each time: the frozen plain and the moor first (the picture's) | The land's heights, its light and colour, what grows and lies on it, near and far; the world in its colours from space; one way down from space over each with nothing that appears; timed | **Begun on 2026-12-26**, the owner's yes: the four frozen plains and the moor, then the stony desert, the sand sea, the badlands, the savanna; then the lava plain (its yes the same day; the drawing: `forms-ideas/lava.wgsl`, outside the repository). **2026-12-26, evening**: all five written (`washes.wgsl`, `dunes.wgsl`, `badlands.wgsl`, `savannas.wgsl`, and `lavaShape_` in `made/fire.wgsl`, on the flows the volcanoes had already), seen a first time the same night: see below |
| **F4. Cliffs** | The owner, 2026-12-26: "cliffs will need a work in that kind of direction" (the ice walls'): [part 41](41-cliffs.md), its steps C1 to C4 | **Moved** to its own steps there, counted there: C1, C2 and C3 done, and of C4 the other stones and the teeth, 2026-12-30; bends, shores and troughs left |

**The dry grounds and the lava, 2026-12-27** (world 3000; seen in an open copy by day, each from 300 km down to 30 m). As drawn: the dunes, the badlands, the stony desert, the savanna's hollows, a cooled flow, a living one with its river and its rafts of crust. **Mended on the way**: a flow's rock and river lost from near; a savanna's hollows and a moor's gullies that stopped short; the sand's and the desert's fields, unseen over 30 km up; a badland's front in smooth blots; bare rock on dunes and clay; the rain's sheen on fresh rock; a lake of lava as round as a coin from 100 km; a savanna's hollows cut in straight pieces (they went by every gully and bump: by its broad hills now, `relief.wgsl` `hillsWay_`). **Handed over that night.** Timed alone at 2560x1440 from 120 m up, frames a second, the shared game's first: stony desert 110, 91; sand sea 118, 93; badlands 95, 77; savanna 106, 105 (before its last mend); moor 86, 85; a living flow in its jungle 49, 46, under 60 before this too: for the speed's work, later (the owner).

**The moors from above, 2026-12-27**: their camouflage came from a soft noise cut at one value (`rules/landTone.wgsl`): wherever that is done, a print comes out, however its edges are broken. Now tones with no edge, a grain laid by the wind and single tufts; seen from 450 m to 12 km, in the shared game (`2159f196f`). The stony desert has the same fault from 1 km to 30, in its own shapes (`rules/washes.wgsl`): its old flats one dark tone and its young ground one pale one, parted by a noise cut at one value (seen in the game on 2026-12-27; what was softened in `landTone.wgsl` was not it). Its stones' skin now darkens little by little to each flat's heart: seen in an open copy at 450 m, 1.5, 5, 12 and 30 km, in the shared game the same day. Left there: from 30 km the sand among it lies in hard, squarish patches (its cover's own border, not a shape).

**Left, for whoever goes on**: (1) hard-edged patches of two tones, worst on a badland's clay from 30 m and on a flow, and on meadows from 450 m: the borders between two kinds of bare ground (`near_kept.wgsl` `gCrumb`, `gGrav`, `gCrust`), done with the airless ground's (part 34) once World - Better land has given `near_kept.wgsl` back; (2) straight down from 300 m, the hollow right under the eye is greener than the others, whose far cards show their seed heads; (3) a sand sea from 300 km has no fields yet: the far land there takes `formsMean_` alone (`made/globe.wgsl`, `formsTold_`); (4) a mean of the savanna's hollows (`SAVANNA_MEAN_`) summed anew since they are joined and narrower. **Then**: the cliffs, once the owner has said yes to the five drawn ([part 41](41-cliffs.md)); until then the eleven further grounds, drawn first ([28](28-more-grounds.md)).

**The four frozen plains and the moor, 2026-12-26**: built, the owner's yes ("Else, yes go", of the fourteen drawn), handed over that night once low flight was faster. Mended last: their small bumps are let be to their own mean, not to the gate's bump (`pieces.wgsl`): an island in a small lake stood up to 3 m sheer from its water. At 2560x1440 from 120 m up, frames a second, the shared game's first: mounds 64, 57; frozen plain 71, 58; moor 55, 50; meadows as before; on foot over 100. The cost is the paint of several grounds side by side (`near_kept.wgsl`, 5 to 7 ms a frame from there), and proper ground where a cold plain was bare rock.

**Next for the speed, not begun**: the near ground kept in rings (`draw/src/rings.rs`: six, the last 128 m each way) is of no use from over some 100 m: rings of coarser points as the eye climbs (the six taken higher up the same doublings) would spare that paint in flight over every ground. Bare of near paint, those three places ran at 77 to 80.

**Found on the way**: grass had the season of its gate's half of the planet (`moment/meadow.rs` `season_at`); far grass was worked out before its place's climate was read (`draw/src/meadow.rs` `lies`). Still missing: the moor's pools on its flat tops.

## From space down [the design, 2026-12-25; nothing of it built]

One rule at every height, worked from the largest down (docs/rust-plan/13-one-flow-from-space.md: "a thing keeps its place, width, height and mean colour at every distance; coming nearer only adds to it"):

1. **The shares first.** For each place, by its climate, its broad slope and a slow chance of its own (fields of 1 to 8 km), the rule says how much of the ground is which form, and how much of that lies low, stands wet, is bare, is water. It takes no pixel's width, so it is the same from
   300 km up and on foot. A frozen plain's lakes, a sand sea's sand and its floors, a lava field's young and old flows, a moor's bare peat are so seen from space, as fields of their own colour, which the world lacks today.
2. **Then the form fills them**, one size after another (a field, its lakes or valleys of 100 m and more, its cells of 10 to 30 m, its edges): each size gives, over its own cells, the shares it was told. So a field from high up has the colour its lakes, sides and floors have together.
3. **Each size comes in between four pixels wide and two, from its mean.** Today's two do not: `frostOf` and `peatOf` (`made/relief.wgsl`) go to nought as `lost` takes them, so the ground rises by the mean depth of its cuts as they go, and their colour never was there.
   Whatever a threshold is put to (water, snow, bare earth) fades by the share of the pixel it covers, never by the height's mean put to the same threshold.
4. **Its light too**: what is too small to be seen still darkens the ground by the shade its sides cast, and spreads its glints: the share of the ground that is steep, told with the others.
5. **What grows and lies on it** thins and thickens by the same shares, so the far trees, the grass's colour and the stones' agree with the near ones.
6. **The mesh** takes a size only once it holds it (three of its points a side) and turns into its parent as today; from the size's coming in until then the pixel alone tells it (`draw/shaders/finer.wgsl`, the pages: they keep slopes and heights, and would keep how low a place lies beside them).

**How it is checked**, for each biome before it is handed over: the same place from 300 km, 100, 30, 10, 3 and 1 km, 300 m, 100 m and 30 m, the mean colour of the ground under the middle of each held against the next's; and one way down flown in an open copy, watched for anything that appears (`desk --pops`).

## How they go in the game [read in the code, 2026-12-25; nothing of it built]

- **Where the heights are made**: `world/rules/made/pieces.wgsl` `landAt`, its one line `let cut = frostOf(...) + peatOf(...)` (`made/relief.wgsl`): one rule for the card and for what one walks on. There the new rule stands in the place of both, as `iceOpens_` was
  added (`world/rules/iceOpens.wgsl`: the pattern to follow): it is given the place, its way up, its slope and which way it falls (`slopes_`), its climate, the pixel's width, how far the gate is.
- **Cracks and polygons**: the lattice's cells as today, but told by how far from the nearest crack in metres (the plane between two cells' middles, along the ground), then each cell cut again by one straight crack or two, which end on the older ones. That gives the crack's own age and
  the piece's own height, so a rim, a dome, a wet middle, for the cost of the cells read once more.
- **What water cuts** (peat, badlands, a desert's washes): each gully runs into the next (`forms.wgsl` `hags_`): 49 points strewn round a place, each running to the neighbour it falls to fastest by the land's
  slope there and a broad swell; as the slope turns, one run fades as the other grows, so nothing jumps. Tried first with the gullies' own waves (`gullies.wgsl`): loose hooks that led nowhere, seen in the game on 2026-12-26.
- **Lobes, crescents, flows, mounds**: one thing a cell, or none, the highest of those round a place; turned by the slope or by the wind of the place.
- **What tells its low and its high to the paint**: a value beside the height, kept as `scree_` and `cliff_` are for the ledges, and worked out again by the pixel near, where a side is sharper than the mesh.
- **What else must know**: the grass and its kinds, the stones' places, the leaves, the snow (deeper low, thin high), the wet ground. A saved world's land moves: its stored copies made again.

## How they are built [the design, 2026-12-26, F2; what of it is built is said in the steps]

1. **A flat sheet to lay them on.** The drawings are plans on flat ground; the land's lattices are boxes in space, which cut slivers. So each of the planet's six faces is a sheet in metres (equal angles, `Lattices` telling the eye's and each piece's place on it in whole cells of 1,024 m and the rest, so that 32 bits hold):
   nine cells are read in place of 27, and the drawings' own rules go in nearly as they are. A form's cell is 1,024 m over a whole number. A sheet's lengths are 0.7 to 1 of the true ones; none stands across a face's edge.
2. **One rule, `world/rules/forms.wgsl`**, given the place, its way up, its climate, its broad slope and the pixel's width: how much higher it makes the land, and **how low (wet) and how high (dry) it lies by its form**, two numbers from 0 to 1. `landAt` asks it in the place of `frostOf` and `peatOf`.
3. **Those two go with the land**: four bits each beside each point's big slopes (12 bits each in place of 16), so nothing more is kept or read. As a size grows too fine for a piece it gives its mean share, told by climate and slope alone (`formsMean_`), which the far land and the world's map ask too: that is what colours the land from space, and why nothing appears on the way down.
4. **The covers read them**: a low place's ground turns to its bog and marsh, a high one's to stones and dry heath, before anything else asks. So the paint near and far, the grass, the plants, the stones and the snow all follow by the rules they have.
5. **Lakes and old lakes' floors** are the small lakes' own machinery (`meres.wgsl`: one level, real water, ice in winter, a floor one walks on), with a finer sheet of cells, long ovals all one way, and some of them dry.
6. **What is finer than the land's points** (a crack a metre wide, a bank's rim) is told again by the pixel, once the rest is seen in the game.

The order: the sheet and the two numbers; the net of cracks; the lakes and old floors; the peat's mounds; the hillsides' tongues; the snow over them; then the moor's gullies.

**Seen in the game, 2026-12-26** (world 3000, `forms_found`: places read by the metre): of 26 places of a creeping hillside's climate 18 had them, of 15 frozen plains 8, of 9 mires of mounds 7, of 15 moors 8. Not there: dried basins, held level.
The snow's edge went in smooth ovals: broken by the ground's own finer noises (`ragged_`), longer in what lies low.
