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
- **Straight sides**: its outline goes by the map's own cells, some tens of metres a side, where the step begins between two of them. Not the mesh's triangles, as guessed: `iceFaced_` alone would not mend it.
- **So C3 needs**: how far up its riser a place is told with the map's height (the step's height and where its foot is), so that a pixel knows its own wall, its foot and its lip, and breaks them finer than the cells. World - Rivers and lakes' files, `tile.wgsl` and `tileRivers.wgsl`: asked of it first (again on 2026-12-27, with the yes): that `carvedAt` keeps two numbers of a cell, `abs(v_stepHigh)` and where its step begins (`g_h - v_bed` before `stepped`, in steps), so that `made/pieces.wgsl` `landAt` cuts the riser at its own points, every 2.4 m, not between two cells of the map. **Answered the same day**: Game - Rust conversion does it on its own branch; room for one number a cell (`runs_.w`, `tile.wgsl` `besideOf`; `TileNumbers.runs`, its fourth, always 0 today), both packed in it and so never blended between cells, or else a new kind of tile (`tiles/mod.rs` `KINDS`, an eighth more memory); **not before Rivers and lakes' RW6 is in the shared game** (it has `carvedAt`, `shoredAt`, `filledAt` and `markedAt` in hand).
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
- Straight cracks and level beds, never waves; blocks of very unequal size; the beds of one hill go on from one cliff to the next.
- Near is as far: from space a line of its stone's colour, from some km its bands and its shade, near its blocks. Nothing appears at a line on the way down.
- One walks along its top and its foot, and falls off it, as it is drawn.
- **Its cost**: the ice's wall took 16.9 ms a frame at 2560 by 1440, against 12.1 without (2026-12-25): at the very limit of 60 a second. Rock's cliffs stand on many worlds, so they must cost less; timed before it is handed over.

## The steps

| Step | What | Done when |
|---|---|---|
| **C1. What stands today** | The picture's place, asked of World - Rivers and lakes; which rule makes a canyon's walls there, how high and how steep they come out; each guess above checked | Said here, with its causes. **The place** (from World - Rivers and lakes): `3000 8.769000N 46.899500E 450m h301.0 d16.0 t1765000000 fly`, hour 13. **Done, 2026-12-27**: the causes above |
| **C2. Drawn** | Granite, limestone, sandstone, slate and basalt, each from the air, from its foot and from its lip, outside the game | The owner's yes on the pictures. First shown 2026-12-26 to 27, to be improved first (the owner); drawn again. **Done, 2026-12-27: "Yes, cliffs too"** |
| **C3. The first in the game, whole** | One stone, on a river's canyon, the picture's kind: its face, lip, foot and ends, near and far | An open copy walked and flown, 60 a second at 2560 by 1440, the owner's yes |
| **C4. The other stones, then where else** | One at a time; then outer bends, shores and troughs | As C3, each |

**When**: C3 right after the woods' floor, the first of the eleven, which is being built; then meadows and the others in turn with C4: three of these ([bare rock](31-bare-rock-and-high-ground.md), [the shore](32-shore.md), [limestone](38-limestone-country.md)) are built on cliffs. This order is Game - Rust conversion's; the owner has not ruled on it.
Open beside it: ticket 189 (a few plumb steps of 2 to 4 m on steep high ground), World - Plant generator's.
