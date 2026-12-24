# The ground, 13: small stones, painted or solid, and how they are spread

Part of [the ground](../20-the-ground.md). **Asked for on 2026-12-24; the design by Game - Rust conversion, being settled with World - Plant generator, whose solid stones they are.** The owner: "coordinate with
World - Plant generator for smaller stones, currently it has them generated in actual 3d procedural, I don't know if it's relevant to keep them or not, or if 3d stones should be only for
bigger ones and parallax used for smaller ones in the texture itself. The way they're spread out too might need more thinking". Marks: [C] read in the code; [S] sourced in
[the stones' pages](../../plant-maker-plan/13-stones-lying-and-drawn.md); [M] from memory, a guess.

## What there is

| | Across | Lies | Follows |
|---|---|---|---|
| **Solid, large** (the big cells, 5.6 m) | From 0.6 m or more | At most 250 a hectare; a walker is stopped | Its kind: one of the world's own, by how it came there [C] |
| **Solid, small** (the small cells, 1.4 m) | 0.3 m to there | At most 4,000 a hectare; walked through | The same [C] |
| **Painted** (today's game, `littered.wgsl`) | 2 to 18 cm | One at most to a cell of 42 cm and to one of 15 | Its cover alone: not the stone, not the kind lying there [C] |
| **Painted, new** (part 10's sheets) | 3 to 25 cm | Three grids, in crowds | The world's stone ([part 11](11-by-its-stone.md)) |

## Which are solid

**Solid where one sees round it or meets it, painted under that.** A painted stone cannot stand more than some 4 cm out of the ground: the relief is cut down from the surface that feet stand on. A stone 25 cm wide and
half sunk stands about that; one of 40 cm stands 10 or 15 and shows its side. So the line falls **between 0.3 and 0.45 m**. Where exactly is a matter of cost, being timed by the plant maker (what its stones of
0.3 to 0.45 m take of a frame at the stoniest places). Nothing is lost by moving it: the painted ones go up to 25 cm already, some to 30.

## Why the spread looks wrong

- **One stone at most to a cell, held inside it** [C]: they keep their distances like planted things. Real ones touch, or lie far apart.
- **A place is stony or not, over tens of metres** [C]: nothing gathers at the scale one walks at.
- **Large and small are drawn apart** [C]: no broken pieces round the block they fell from; a large one stands alone on bare soil.
- **Every way of coming there spreads them alike**, but for frost's rings and a river's gravel [C].

## One spread for all sizes

**One field, read by the solid ones and the painted ones alike**: clusters. A cluster has a middle, a width (2 to 6 m), a way it is drawn out, and a shape by how its stones came there. For a place and a size it says how
many of the law's stones lie there: over 1 in it, near 0 between. The mean stays the kind's own law, so the counts do not move; only where they lie.

| How they came | The cluster | Sizes in it |
|---|---|---|
| **Broken in place** | Along the bed's or the joints' line, 4 times as long as wide | The largest on the line, pieces to either side |
| **Fallen** | A tongue down the slope, wide at its foot | The largest at the foot, the small high up [S] |
| **A field's**, an old crater's, stones worked up by frost or roots | Round, ragged, three to six near one another, then none for a stretch | Pieces round each block, fewer with the distance: gone at 3 of its widths |
| **A river's** | Bars along the stream | One size a bar, finer downstream [S] |
| **A shore's** | Lines along the water | One size a line, the largest highest [M] |
| **The wind's pavement** | None: close and even, that is what a pavement is [S] | Small ones side by side, a large one here and there |
| **Ice's** | None: alone, anywhere [S] | Any |
| **Frost's** | The rings, as now | The largest on the borders' middle |

- **Pieces round a block**: near a large solid stone the painted ones are more, of its own rock and shape, thinning outwards. This alone will do most of it. The ground's paint already knows where the nearest rocks
  sunk in it stand, for the lip of soil it raises round them [C: `desk/src/lips.rs`, `Mounds_`]: nothing new to send.
- **Bare ground between is part of it**: at least half of the ground has none, but on a pavement, a bar or a scree.
- **The small gather in hollows**, the large show on rises (step G5).
- **No two in one another**: a solid one is kept from its neighbours as now; painted ones lie over one another as they do in part 10.
- **The painted take the kind's look** where one lies: its rock, how round, how flat. Today they may be of another colour than the stones beside them [C: the stones' page says so].

**Sketched on 2026-12-24**: 40 m of flat ground from above, a dot a stone, today's rule beside clusters for a field, broken rock, a fall and a river. As now, one sees a stony half and a bare half, and in the stony one
even dots. By clusters, groups of every size with their blocks in them and bare ground between. Two things it showed: clusters of one size look like stamps, so most are small and a few large; and the pieces round the
blocks add a third to the painted ones, to be taken off the rest.

## Cost

The field is a few sums and nine cells read [a guess: under 0.05 ms for the ground's paint, which is kept once painted; as little for the placing, done once a tile]. Fewer solid ones cost less. Timed before it goes in.

## Who does what

| | Who |
|---|---|
| The cluster field, a rule of the world both read; the painted stones, their sheets, their number and look by the kind | Game - Rust conversion |
| The solid stones placed by it, where they begin, their caps | World - Plant generator |
| Pictures before and after, at the same places, for the owner | Both, in one go |

## The order

1. The line between solid and painted, once timed. 2. The field, seen from above on a flat piece as a map of dots, for each way they came: judged before anything is built on it. 3. The solid ones by it. 4. The painted
ones by it, in the game with [part 10's M4](10-in-layers.md#the-steps). 5. Pictures for the owner.
