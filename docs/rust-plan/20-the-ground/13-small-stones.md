# The ground, 13: small stones, painted or solid, and how they are spread

Part of [the ground](../20-the-ground.md). **Asked for on 2026-12-24; settled the same day between Game - Rust conversion (the ground's paint) and World - Plant generator (the solid stones); the owner said yes to the
spread the same day ("Yes, gather them"). The groups' rule and both kinds of stones are written; the solid ones go in the game now (the owner, that day: "Now"), the painted ones once their pictures are seen.** The owner: "coordinate with World - Plant generator for smaller stones, currently it has them generated in actual 3d procedural, I don't know if it's relevant to keep them or not,
or if 3d stones should be only for bigger ones and parallax used for smaller ones in the texture itself. The way they're spread out too might need more thinking". Marks: [C] read in the code; [W] worked out from
the stones' laws (`forms/src/rocks/laws.rs`) by the plant maker; [S] sourced in [the stones' pages](../../plant-maker-plan/13-stones-lying-and-drawn.md); [M] from memory, a guess.

## What there is

| | Across | Lies | Follows |
|---|---|---|---|
| **Solid, large** (the big cells, 5.6 m) | From 0.6 m or more | At most 250 a hectare | Its kind: one of the world's own, by how it came there [C] |
| **Solid, small** (the small cells, 1.4 m) | 0.3 m to there | 100 to 400 a hectare in woods, meadows and steppe, 700 to 1,760 in deserts, to 2,490 on frozen ground (counted 2026-12-22); 4,000 at most | The same [C] |
| **Painted** (`littered.wgsl`, the game's until [part 16](16-into-the-game.md)'s fourth piece) | 2 to 18 cm | One at most to a cell of 42 cm and to one of 15 | Its cover alone: not the stone, not the kind lying there [C] |
| **Painted, new** (part 10's sheets) | 3 to 30 cm | Three grids, in crowds | The world's stone ([part 11](11-by-its-stone.md)) |

A walker is stopped only by those over 0.45 m, which alone throw a shadow [C: `desk/src/stones.rs` `FELT`]; three small ones in four are under that [W].

**What the small solid ones cost** (timed by the plant maker, 2026-12-24: RTX 4060 Ti, 2560 by 1440, on foot by day, the stoniest place found on each world, both polar deserts; ordinary ground not timed):

| Begun at | World 374: frames a second; things; colour, ms | World 3000: the same |
|---|---|---|
| **0.3 m** | 135; 0.83; 4.28 | 123; 0.76; 4.71 |
| 0.45 m | 135; 0.67; 4.46 | 137; 0.55; 4.10 |
| 0.6 m | 158; 0.46; 3.56 | 148; 0.48; 3.68 |

Those of 0.3 to 0.45 m cost 0.2 ms as things, and up to 0.6 in the ground's colour, most likely for their lips of soil, near which the ground is worked out anew [C: `rings.wgsl` `lipMet`; not measured apart]. **No reason to begin wider.**

## Which are solid: by how high they stand

**Solid from 5 cm out of the ground, painted under that**: a painted one stands 4 cm at the most, since the relief is cut down from the surface feet stand on. Most kinds stand 6 to 17 cm at 0.3 m wide [W], so **they stay
solid from 0.3 m**. Slate and schist are plates, 3 cm high at that width: theirs begin wider, some 0.36 m where the widest painted piece ends (they reach 5 cm at 0.5 m). Higher for the others only if the timing says so.

Known gap: a loose stone 10 to 25 cm wide would stand 4 to 12 cm. Half sunk in soil, sand or crust it does not show; lying **on** scree, a gravel bar or frost ground it would look pressed in. There the ground is
itself painted of stones (scree, gravel), and those carry it.

## How many painted ones

The solid ones' own laws carried down to 2 cm, as the share of the ground they cover, % [W]:

| Kind | 2 to 5 cm | 5 to 10 | 10 to 20 | 20 to 30 | In all |
|---|---|---|---|---|---|
| Field stones | 0.5 | 0.6 | 0.7 | 0.3 | 2 |
| Frost's, the wind's desert | 0.9 | 1.3 | 2.0 | 1.5 | 6 |
| A fresh crater's | 1.6 | 2.4 | 4.0 | 3.1 | 11 |
| Scree, massive rock | 0.4 | 0.4 | 0.5 | 0.3 | 2 |
| Scree, other rock | 8.0 | 4.0 | 2.8 | 1.3 | 16 |

- **Rivers and shores need a law of their own under 0.3 m**: theirs is one size, 0.24 to 0.42 m, made for cobbles, and gives no pebble at all. A second middle, some 2 to 8 cm [M].
- **A row a cover** in the world's block, worked out once from the kinds that lie there: the share at each of the three grids' sizes, how round. One rule multiplies it by the place (its stony patches, its slope, its
  gravel, its shore): `stonesUnder_(cover, gravel, steep)` gives the shares of the large, the middle and the small, and how round.

## Why the spread looks wrong

- **One stone at most to a cell, held inside it** [C]: they keep their distances like planted things. Real ones touch, or lie far apart.
- **A place is stony or not over some 26 m, and nothing varies under that**, but for frost's rings [C]: nothing gathers at the scale one walks at.
- **Large and small are drawn apart** [C]: a large one stands alone on bare soil.

## One spread for all sizes: groups

**One rule, read by the solid and the painted ones alike, at a place on the globe**: groups some 2 to 6 m wide, each with a middle; the big ones, the small ones and the painted gather round the same middles, bare ground
between. A large solid stone is moved toward its group's middle within its cell, and the painted pieces gather round that same middle: **a block and its broken pieces meet, at any distance, with neither told of the
other**. (Not from the block of the rocks' lips, as first thought: it holds the nearest 96 within 16 m, and pieces would come up before a walker.)

| How they came | How they gather | When |
|---|---|---|
| A field's, an old crater's | Round ragged groups, most small, a few large | **First** |
| Broken in place | Drawn out along the bed | Once the way it is drawn out can be told, one way for a whole group |
| Fallen | Tongues down the slope, the largest at the foot, the small above [S] | The same |
| A river's, a shore's | Bars and lines along the water | The same: a river's way is in `tileRivers.wgsl`, handed out to nobody yet |
| The wind's pavement, frost ground near its cap | **Not at all**: close and even is what a pavement is [S] | |
| Ice's | Not at all: alone, anywhere [S] | |
| Frost's rings | As now | |

- **As many stones as now**: the rule's mean is 1. But a cell holds one stone, so where the ground is full groups cannot fit: with no mend 10 to 14 % of a desert's small ones would be lost and 40 to 50 % of the most frozen
  ground's [W]. So **the groups weaken as the cells fill**: whole on soil (2 to 8 % of cells full), 0.86 at 14 %, half at 25 %, a fifth at 49 %, never more than 5 % lost.
- **The stony patches some 26 m wide stay under them, weaker**, or every stretch of a plain looks alike from far.
- **Read by the way on the globe, never by the chart** (`lookAt_` does it): the chart is laid anew each 1,500 m [C: `world/src/moment/place.rs` `follow`], and whatever goes by it changes place there, today's painted small
  stones too. Part 10's pieces go by it in the viewer: to be put right with M4.

**Sketched on 2026-12-24**, 40 m of flat ground from above, a dot a stone, today's rule beside groups for a field, broken rock, a fall and a river: as now, one sees a stony half and a bare half, and even dots in the
stony one; gathered, groups with their blocks in them and bare ground between. Groups of one size look like stamps: most are small, a few large.

**No grid (the owner, 2026-12-24, on that sketch: "Some faint grid-like pattern is still visible")**. The cause: a stone was kept wholly inside its cell. Measured as how far their places keep the cells' own step (1: all
in rows; by chance: under 0.01 for the small, 0.04 for the middle-sized), on 20 m of stony ground in groups:

| Cells | Kept inside | Their middle anywhere in the cell |
|---|---|---|
| 5.6 m, the large solid ones | 0.16 to 0.26 (chance 0.13) | 0.07 to 0.10 |
| 1.4 m, the small solid ones | 0.35 to 0.40 | 0.03 to 0.07 |
| 36 cm, painted | 0.62 | 0.002 to 0.008 |
| 17 cm, painted | 0.54 | 0.002 to 0.005 |

So **a stone's middle is anywhere in its cell, and it may cross the edge**. The painted ones and the fallen leaves: a place reads the four cells nearest it, what cannot reach it let go first (written). The solid ones: of two that
would lie in one another, the one whose number is higher gives way, 1 in 500 at 30 % full in the sketch (proposed to World - Plant generator, whose file it is).

## Who does what

| | Who |
|---|---|
| The groups' rule, a file of its own (`world/rules/clusters.wgsl`): for a way of coming and a place, how many (mean 1), how large there (0 to 1), the group's middle; the most it can be there, cheaply, so that cells are let go early; its peak, a number; a test that each way's mean is 1 | Game - Rust conversion |
| All that calls it for the solid ones, `stonePlaces.wgsl` and `laws.rs`: the caps, the weakening as cells fill, each kind's floor by its height, sizes, the rivers' and shores' second middle, the row a cover and `stonesUnder_`, their tests | World - Plant generator |
| The painted ones: their sheets, their stone, their colour, laid by both rules; `littered.wgsl` gone | Game - Rust conversion, with [part 10's M4](10-in-layers.md#the-steps) |
| Pictures of the same places before and after, for the owner, before either is merged into the game | Both |

## The order

1. The owner's word on the spread (**yes, 2026-12-24**). 2. The floors timed (**done: 0.3 m**). 3. The groups' rule, round ones (**done**, `clusters.wgsl`, tested), and no grid (**done, painted and solid**). 4. The solid ones by it (**done by World - Plant generator, before and after shown; into the game now, the owner's word of 2026-12-24**, with `stonesUnder_`: on soil they are one to a group or fewer, so there the groups are seen by the painted ones). 5. The painted ones by it (**done in the Texture Viewer**; the game with M4). 6. Pictures for the owner. 7. The groups drawn out along a bed, a
slope, the water.
