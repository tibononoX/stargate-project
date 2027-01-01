# The ground, 41: cliffs

Part of [the ground](../20-the-ground.md). **Asked for on 2026-12-26; begun that night**: the picture's place is known (C1), the five stones are drawn, from the air and from the foot (C2: `cliff-ideas/rock.wgsl`, outside the repository), and were shown. **The owner, 2026-12-27: "Improve them first"**: drawn again (`rock4.wgsl`, its pictures in `out5`), below, and shown the same morning at 07:05; **the owner, the same day: "Yes, cliffs too"**: they go in the game, one stone on one real canyon first (C3), shown before the four others (C4). The owner, with a view of our own game, from a test run of the new rivers: "We'll also need work on cliffs in general, I really like what you did with rhe "ice walls", so cliffs will need a work in that kind of direction, add it to the plan".
The picture: `F:/Stargate/shows-refs/pictures/cliffs-to-rework_ground-cliffs.webp` (tags Ground, Cliffs). Of the ice walls: [part 15](15-ice.md#how-the-ice-cliffs-and-the-open-cracks-are-made-i6-and-i7-begun-2026-12-25).

## What is wrong in it [seen in the picture; the causes marked ? are guesses, to be checked in an open copy]

| Seen | Why |
|---|---|
| The rock is smeared from top to foot, in soft pale and grey streaks | The ground's paint is kept as seen from straight above, and hangs down a steep face (?): what the ice had before `paintFacing_` painted a wall by its own face |
| No depth: one smooth curved sheet, no blocks, no ledges, no cracks | The rock has no shape of its own between the mesh's points and its texture's stones |
| A row of teeth along the foot | The face is narrower than the mesh's cells, and its triangles are told rock or grass by their points (?): the ice's `iceFaced_` |
| Grass runs straight to the foot and to the lip | Nothing fell before it: no scree, no blocks; no broken edge above |
| Every one the same pale rock, one height for hundreds of metres | It follows nothing of its stone |
| Two of them open on either side of a stream | **Right, and kept** (the owner, the same day): the view is World - Rivers and lakes' test run of the new rivers ([plan 24](../24-rivers-and-lakes.md)), "and I'm pretty sure those kind of "canyon" formation is accurate". A stream that cuts through a hard layer leaves just that: a gap, a wall on each side. What lacks is their rock |

**What an open copy and the code say (C1, 2026-12-27, the picture's place)**:

- **What makes the wall**: the valleys' steps (`tile.wgsl` `carvedAt`, `noise.wgsl` `stepped`; each river's own height of step, `v_stepHigh`). A side rises by treads, and the last quarter of each step's height is its riser, all of one height for as far as the river keeps it: the wall. The hard layers (`ledges.wgsl` `cliff_`) make none here.
- **The smear is mended** since the picture (`paintFacing_`, ticket 124). What is left is one smooth sheet in soft light and shade, a lip lost in a blur, a foot cut as with a knife: the rock has no shape under the map's cells, and no stone lies before it.
- **Corrected on 2026-12-27, measured**: the map's finest cells are some 460 m wide, not tens of metres, and the steps of a canyon (100 to 150 m high, as wide or less) are left out at that size: a true canyon came out as a smooth bowl, 570 m deep and 3 km wide in world 3000. The picture's own walls are gone, their stream having moved with World - Rivers and lakes' rework: what stood there was no canyon of the map's.
- **So C3 cuts them at the land's own points** (`world/rules/canyons.wgsl`): the map tells only how much of a canyon a cell lies in (`runs_.w`, the fourth number of how its rivers run, `tile.wgsl` `g_canyon`); each point finds its bed of rock by how high it stands, so walls run level on both sides of the river and turn with its bends. Two parts: the land (walls, slopes of fallen stones, ledges), then the face as a pixel sees it.
- **The place**: `3000 34.780560S 108.419980E 500m h45.0 d18.0 t1765000000 fly`, hour 13; the other canyon of that world, 320 m deep, `31.29742N 99.18276W`. Canyons are rare: 4 in world 3000, 2 in 331, 1 in 162, none in 2, 27, 33 and 66. Where else walls stand is C4's.
- **As first built (2026-12-27; in the shared game since the 29th, below)**: `canyons.wgsl` `canyonWalls_` (beds 96 m thick, `CANYON_*`; heaps at the foot, a broken lip; the climate's small forms nearly gone there, `canyonSide_`, in `made/pieces.wgsl` `landAt`); `rockWalls.wgsl` `rockWallMet_` (the pixel's own way in, called by `pass_pack.wgsl` `rockMet_`), `rockCut_` (beds, blocks, depth, lean by the stone), `rockTold_` (how much of a pixel is wall, its beds' tones, `rockTone_`), read by `made/cover.wgsl` `coverWeights` (`wallHere_`: a wall is told as rock where the covers are chosen) and `made/ground.wgsl` (`stone_`). Pictures and orders: the tool `wall_at` finds the tallest walls and writes the camera's orders. Timed alone at 2560×1440 on world 3000 (land and sky together, with it / without): at its foot 11.6 / 4.6 ms (73 frames a second; without it that view is a bare slope), the whole wall 8.1 / 6.3 and 6.8 / 7.7, from 500 m up 14.2 / 10.4 (69); another program drew on the card at the start, so the foot's may be a little high. All of the world's and the drawing's tests: 312 pass, 14 fail, the same 14 with the same words on the shared game without it. **Shown to the owner, 2026-12-27, about 22:30: "improve it"**: being made again closer to the drawing agreed: heaps of fallen blocks under its bays (`canyonTold_`, told with the forms, `fell_`), flat slabs in place of round towers (`canyonSlab_`), deeper blocks, its face without its paint's small stones. **Left**: its look accepted by the owner; fallen blocks at its foot (the stones' pass reads `scree_` of `ledgesOf` alone, never the canyon's heaps: `stonesUnder.wgsl` pattern 3); its far edges still in small steps; `layout` and `relief.md` rows.
- **Improved since "improve it" (2026-12-28 and 29), looked at from near, far and above, at three hours**: great flat slabs (`canyons.wgsl` `canyonSlab_`), granite in blocks 24 m high in place of courses (`rockWalls.wgsl` `rockCut_`), heaps as gentle as loose stones lie and a low one all along the foot (`canyonTold_`, told by the forms, `soils.wgsl` `fellBy_`), their boulders solids that a pixel's way meets, so that no slope draws them out (`rubble_`, `rubbleMet_`, `rockForm_`; tones in `rockTold_`). **The owner, 2026-12-29: "You have my go to hand the cliffs off for merge if they pass"**. All of the world's and the draw's tests: 60 programs of 62 whole; in `lamp` and `pieces` five ran past their time beside other work, and pass alone, as fast as without the cliff; the lamp on snow fails without it too (ticket 210). Timed at 2560×1440 beside the shared game without it: before its walls 126 and 125 frames a second (120 and 110 without), from 500 m up 65 (78 without), close to its foot 71 (173 without): its boulders by the pixel are what costs there. Handed to `merging` 2026-12-29. **Next, C4**: canyons of the other stones, found by seed (the stone by its number in `rockCut_`): 1 on world 10 (32.70677N 131.19086W, 1475 m deep) and 24 (36.92973S 41.42590E, 647 m); 2 on 18 (50.64709N 107.96711W, 695 m); 3 on 1 (29.55990N 83.48447E, 696 m); 4 on 8 (24.82129N 34.76024W, 865 m) and 16 (20.64842N 89.47906E, 521 m); none yet of 5.
- **In the shared game since 2026-12-29** (5fd96b823), and **a fault found there the same night by `merging`**: from some 500 m up the wall broke into loose pale pieces in the grass. The land's points lie wide apart there, so the wall is told as a gentler slope, and grass was laid on it.
- **No orange line along a wall's top** (ticket 236, 2026-12-30; `canyons.wgsl` `canyonTold_`, `made/pieces.wgsl` `landAt`): where a wall just begins, how much of a wall and how high on it are told in fifteenths, and the lowest of them read as washed ground, orange in a desert. How high is now never told under two fifths of how much, and the land's own small forms fade out where a wall begins. What tells a wall's edge from washed ground is taken off once, in `made/cover.wgsl` `formed_` (`rimOut_`): by two steps, the second went by what the first had left, and a thin strip came through between them. Gone round the pits; the thin bits left along some tops, seen from 400 m up, went the day after:
  Since 2026-12-31 only where a point near is told low and high at once (`made/inputs.wgsl` `bothPoint_`): a desert's beds were taken for a wall's foot too (ticket 267). The last strokes, at a wall's foot and top, came through where its edge met the old dark ground, in a mix of the two no limit had foreseen: right beside a wall a desert has no washed ground at all now (`noWash_`; `world/tests/steps.rs` holds it).
- **C4, the other stones, begun 2026-12-29** (on its branch): each stone's own colour (`rockWalls.wgsl` `rockOwn_`; a desert's basalt was as pale as granite), basalt in upright columns, slate in thin sheets that lean, thin level beds in sandstone and some limestone (`rockBlock_`, `rockTold_`), no snow on a wall's face, neither the winter's nor what lies all year (`made/ground.wgsl` `faces_`). **How a wall is told, made anew**: `canyons.wgsl` `canyonTold_` tells the wall and its heap each by a share that changes evenly over two of the land's points, `rockForm_` reads it: by how steep each triangle is alone, the lip, the sand on slate and the heaps' tops ended in rows of teeth, and the wall was lost from afar. Places, each a canyon by its seed: 10, 24 basalt; 18 sandstone; 1 limestone; 8, 16 slate.
- **What C3 has to go by already**: the ice's `iceWall_`, `iceWallThere_`, `paintFacing_` (`rules/ice.wgsl`) and `iceWallMet_`, `iceBlock_` (`rules/iceWalls.wgsl`); the drawing agreed, `cliff-ideas/rock4.wgsl`. Its shapes written anew for rock, not a second copy of the ice's.

## What the ice walls have, to be had by rock

1. **Blocks set in and out**, by up to a metre there, small ones broken off them and dark gaps between, met by the pixel's own way to the wall (`world/rules/iceWalls.wgsl`), lit and shaded by themselves.
2. **Painted by the face that is drawn** (`ice.wgsl` `paintFacing_`, `inputs.wgsl` `iceFaced_`): no smear, no teeth.
3. **A lip that is broken**, blocks of unequal height, some standing out.
4. **A foot**: what broke off lies before it, the larger the nearer, in heaps all along it (`stonePlaces.wgsl` `stoneLand_`).
5. **It ends**: it sinks into its slope at both ends, never cut off.

**A canyon has more**: the same beds on both its walls, at the same heights, as one layer cut through; what fell from each at its foot, down to the stream or washed away by it; a side stream's own notch in the lip.

## Each by its stone ([part 11](11-by-its-stone.md), [part 31](31-bare-rock-and-high-ground.md#the-kinds-by-the-rock))

| Stone | Its cliff |
|---|---|
| Granite | Great upright slabs and corners, few cracks, rounded at the top; black streaks where water runs |
| Limestone | Thick beds in steps, pale, a ledge of grass on each; holes at its foot |
| Sandstone | Level bands, right-angled corners, overhangs |
| Slate | Leaning blades all one way, a long scree of flat chips |
| Basalt | Columns side by side, broken off at unequal heights, their pieces below |
| Soft rock and earth | No true cliff: a gullied bank, slips at its foot ([badlands](26-badlands.md)) |

## Drawn again (C2, asked for on 2026-12-27)

What the first five lacked, by my own look at them; the owner said only "Improve them first":

- **No form at the size of a house to a tower**: each wall one curtain of even height. Now corners and buttresses, and gullies cut from the lip down; the heap below lies where a gully ends.
- **A lip as clean as a knife's**: now in blocks, some sunk, some gone, the grass held back from it.
- **Flat patches that looked painted on** (granite, limestone), **planks** (sandstone), **bark** (slate): fewer sizes of block, each facing its own way, small breaking in places only; sandstone in great bands with hollows between soft thin beds; limestone's thick beds over thin ones eaten back; slate's great smooth slabs with packets of thin ones between.
- **One row of even columns** (basalt): now the even ones below and thin crooked ones over them, as a thick flow cools.
- **Wavy lines on the heaps**: their grit took its colour from the beds; now from its stone's mean.

## Rules

- **A cliff has a cause**: a hard layer on a steep slope (today's `cliff_`), **a river cut down through one (a canyon, a gap)**, a river's outer bend, a shore, a glacier's trough, a crater's or a volcano's rim. None without.
- **No teeth, anywhere** (the owner, 2026-12-29, on a crop of the basalt cliff from the air: "This kind of spikyness i've seen it on many places, glaciers etcmostly places with "cliffs", it needs to be avoided, happens near the ground too"):
  what follows holds for every wall of the land, ice's and lava's too: [no teeth](#no-teeth).
- Straight cracks and level beds, never waves; blocks of very unequal size; the beds of one hill go on from one cliff to the next.
- Near is as far: from space a line of its stone's colour, from some km its bands and its shade, near its blocks. Nothing appears at a line on the way down.
- One walks along its top and its foot, and falls off it, as it is drawn.
- **Its cost**: the ice's wall took 16.9 ms a frame at 2560 by 1440, against 12.1 without (2026-12-25): at the very limit of 60 a second. Rock's cliffs stand on many worlds, so they must cost less; timed before it is handed over.

## No teeth

**Asked for on 2026-12-29, done on the 30th**. The teeth are in the land's shape, not in its paint alone. The land is drawn by points 2.4 m apart up to some 300 m from the eye, twice that at twice as far, and so on; a wall is a fast change between two heights.
Drawn over too few points, its line can only go by whole points, and comes out as a saw. Measured outside the game, a straight wall at every angle over such triangles, its worst teeth and their mean as a share of its height:

| Its width, in points | 1 | 1.6 | 2.5 | 3.5 | 4 | 6 |
|---|---|---|---|---|---|---|
| Teeth | 41 %, 27 | 25 %, 14 | 13 %, 6 | 8 %, 3 | 6 %, 2 | 3 %, 1 |

The causes found, each against a rule from now on (`lattice.wgsl` `WALL_POINTS_`, `apart_`):

1. **Too thin**: canyons' walls were 1.6 to 2.5 points wide, a glacier's end 1. A wall is 4 points wide at the least, the finest land's too.
2. **Bends finer than the points can follow**: its bays, turns and slabs (60, 38 and 16 m) went on where the points stood 10 and 20 m apart, each point then in or out by chance: the lone cones. A bend is faded to its mean before its points stand a quarter of its length apart.
3. **A wall laid by ground whose steepness is not known**: a wall laid by how high the ground stands is as wide as that ground is gentle. By the ground with all its relief on it, told by its map's slope, by its relief's, or by both together,
   walls came out two to three times thinner than asked (basalt from the air: 110 of 300 places toothed by the one, 109 by the last), and their line turned with every bump. Now by its ground without its relief, whose slope is worked out from the map's own cells and its river's banks (`canyons.wgsl` `canyonClimb_`); the relief lies over the wall as it is.
4. **A top laid by the ground before it is cut**: a glacier beside a deeper valley ended in a plumb step of 77 m, at every distance; its edge goes down to its ground as it is cut (`glaciers.wgsl` `glacierOn`, `glacierHolds_`).
5. **Sharp crests**: a badland's ridges are rounded over a point, its ribs gone before the points lose them (`badlands.wgsl`).
6. **A badland over a valley lying lower**: its crests stood at the rim's height again there, a plumb wall of spikes 16 m high in one point. The land is the lower of the two (`forms.wgsl` `badsOver_`): 251 toothed cells to 28 at the snowy ravines of world 3000.
7. **A part left out at a line**: a badland's gullies were left out past 84 m at one stroke. With its crests rounded (5), they still weighed in the big forms the paint tells steep ground by, which stepped there: jagged brown trails, beads and rings of bare rock over snow and sand where the land itself is smooth (the owner: "These dotted patches in your current job needs to go", "Still looks very jagged"; ticket 221). Whatever is summed is let go of by degrees.
8. **Slabs side by side, each its own way out**: an edge between two, up to 8 m deep, was a blade of rock one point wide. Each goes over into the next within two points (`canyonSlab_`).
9. **The paint's own edge**: each point keeps how much of it is wall, 0 to 1. It went out over two points and was read near its top, so between two points the line jumped a whole one: up to 10 m on a lip. It goes out evenly over four and is read in the middle (`canyons.wgsl` `canyonWalls_`, `rockWalls.wgsl` `rockForm_`).
10. **A share that stands at the very line it ends by**: a wall was told rock by how much of a canyon its place is, so a lower one was some three quarters of it all along, and rounding set each point in or out: teeth on basalt from the air, lone dark scraps past its end. Told now by how steep the wall stands as the finest land has it.
11. **A wall that fills its whole band of height**: on steep ground (past some 50° by points 4.8 m apart, 33° by 9.6) it left no level ground past its lip for its share to go out in, and the rock ended at whichever point came first where the next pair of beds begins. Its share goes on into the next (`canyons.wgsl` `past`).
12. **Rock told by steepness alone**: a low bank's steepest triangles, one in and the next out, made a comb from the air; blurred, it was dark smudges on sand. Now only past some 57 degrees, and lost by some 300 m (`rockWalls.wgsl` `rockWall_`, `steepShown_`).
13. **Rock told for finer land than the land it is laid on**: what a point is told as is kept at twice as many points as the triangles have, and was worked out as for land that much finer, where a wall is narrower and its lip stands some metres farther out. So the top of every wall seen from afar was sand, running down its face in teeth: the last of them, on basalt, shown outside the game from the very points before it was mended. Told now as the triangles are made (`canyons.wgsl` `canyonShape_`, asked twice).
14. **Half-way between two spacings**: a piece of land turning into its coarser parent has a wall half-way between two, and was told rock by halves of both: the strip that was one's alone was sand on a steep face. Rock as far as either has it, the whole passage long (`made/inputs.wgsl` `formBetween_`).
15. **Lone cones** (slate, seen on 2026-12-29): on gentle ground the wall's turns cut hills off it too narrow for a top. There it turns twice as broadly: mesas (`canyons.wgsl` `canyonTurns_`).
16. **A climb read cell by cell**: how fast the ground climbs, which makes a wall's line and its width, was read from the four of the map's cells round a place, and leapt at each cell's border (0.32 to 0.04 on basalt): the wall's line dropped 40 m from one point to
   the next, a plumb step told as no rock, so a tall patch of sand stood in the middle of the cliff. Read smooth now (`uphill_`): against the land's true climb at four canyons its worst leap went from 0.34 to 0.001, and it is as near the truth or nearer (`canyons.wgsl` `canyonClimb_`). The river that shapes a place alone counts there (`canyonBank_`).
17. **Hollows and clay sides taken for fallen stones**: told low, or low and high a little over one, they passed the bar (`soils.wgsl` `fellBy_`; `world/tests/soils.rs` caught it).
18. **A third kind of ground met at once**: near, the strongest kind shows alone; farther, the mean of all three: gone from one to the other over 18 to 36 cm of pixel, the ground was darker past a ring round the eye. By degrees now, up to 2 m (`met.wgsl` `metFar_`; `desk/tests/rings.rs` caught it).
19. **A dry top told as bare clay**: what lets a cut's low share go (7) gave one to places told high alone: savannas' mounds, deserts' tops (`made/inputs.wgsl` `formSettled_`). Found on the meadows before any of it was handed over.
20. **Blocks pure white beside bare ones** (ticket 283, 2026-12-31, world 7's glacier): rock told by steepness alone is lost by some 300 m, by how wide a pixel is there; cut into blocks by a pixel's width straight across, it was painted by its width on each block's own face, so one seen aslant was told as too far, lost its rock, and took the snow line's white or the paint kept from above, pulled down it in diamonds. By the straight width in both now (`rockWalls.wgsl` `rockTold_`, `across`).

Three edges that were not teeth, seen with them: **pale flat panels in a snowy ravine**, a wall's blocks cut into badlands' clay by its steepness alone, where no rock is painted (`made/pass_pack.wgsl` `rockMet_`; none now in clay or peat); **brown lines on snow** wherever the second kind of ground under it gave way to a third (the first took the colour of all three; `draw/shaders/ground/met.wgsl` `metBy_` takes it by all three), and **an orange rim round every cliff and heap** of a desert, where the rock was not yet whole and its share was read as a low washed place (`made/cover.wgsl` `formed_`).

What it gave, in cells of the land with a tooth, before and after, points 2.4 and 19 m apart: granite 1,780 to 680 and 43 to 20; sandstone 3,097 to 777 and 38 to 10; world 12's worst ravine from afar 205 to 23.
Looked at in the game on 2026-12-29 and 30: basalt, granite, slate, sandstone, the snowy ravine and the glacier, near and from the air: whole walls, no tooth, no lone cone. **Left**: a faint pale panel under one ravine's lip; a thin orange ring round a small pit by the granite's wall.

**What it costs** (2560 by 1440, Ultra, alone, 2026-12-30), the shared game of the day before and this: basalt from the air 67 and 58 frames a second, at its foot 96 and 70. From the air 1.5 ms of it are the walls' (rock over far more of the picture, 0.5 ms of colour and 1 ms of what is packed for it), 0.7 the showers' and the clouds', new too. Under the 60 asked by two: the rock's paint kept from one frame to the next is Optimization's, right after the merge (the owner's yes, 2026-12-29).

A tool finds them on the game's own rules with no game open (`teeth`, outside the repository): the land's triangles against the rule between their corners, over places all round a world, near and far, and what made each.

## The steps

| Step | What | Done when |
|---|---|---|
| **C1. What stands today** | The picture's place, asked of World - Rivers and lakes; which rule makes a canyon's walls there, how high and how steep they come out; each guess above checked | Said here, with its causes. **The place** (from World - Rivers and lakes): `3000 8.769000N 46.899500E 450m h301.0 d16.0 t1765000000 fly`, hour 13. **Done, 2026-12-27**: the causes above |
| **C2. Drawn** | Granite, limestone, sandstone, slate and basalt, each from the air, from its foot and from its lip, outside the game | The owner's yes on the pictures. First shown 2026-12-26 to 27, to be improved first (the owner); drawn again. **Done, 2026-12-27: "Yes, cliffs too"** |
| **C3. The first in the game, whole**. **Done**, 2026-12-29: granite, on the canyons, on the owner's "You have my go to hand the cliffs off for merge if they pass" | One stone, on a river's canyon, the picture's kind: its face, lip, foot and ends, near and far | An open copy walked and flown, 60 a second at 2560 by 1440, the owner's yes |
| **C4. The other stones, then where else**. The stones and the teeth **done**, 2026-12-30 (a quartz canyon not looked at) | One at a time; then outer bends, shores and troughs: left, after the meadows (`glaciers.wgsl` `glacierTrough` is to meet the troughs' width Better land tells now, `Valleys::trough`) | As C3, each |

**When**: C3 right after the woods' floor, the first of the eleven, which is being built; then meadows and the others in turn with C4: three of these ([bare rock](31-bare-rock-and-high-ground.md), [the shore](32-shore.md), [limestone](38-limestone-country.md)) are built on cliffs. This order is Game - Rust conversion's; the owner has not ruled on it.
Open beside it: ticket 189 (a few plumb steps of 2 to 4 m on steep high ground), World - Plant generator's.
