# The ground, 13: small stones, painted or solid, and how they are spread

Part of [the ground](../20-the-ground.md). **Asked for on 2026-12-24; settled the same day between Game - Rust conversion (the ground's paint) and World - Plant generator (the solid stones). Waits for the owner's
word on the spread; nothing built.** The owner: "coordinate with World - Plant generator for smaller stones, currently it has them generated in actual 3d procedural, I don't know if it's relevant to keep them or not,
or if 3d stones should be only for bigger ones and parallax used for smaller ones in the texture itself. The way they're spread out too might need more thinking". Marks: [C] read in the code; [W] worked out from
the stones' laws (`forms/src/rocks/laws.rs`) by the plant maker; [S] sourced in [the stones' pages](../../plant-maker-plan/13-stones-lying-and-drawn.md); [M] from memory, a guess.

## What there is

| | Across | Lies | Follows |
|---|---|---|---|
| **Solid, large** (the big cells, 5.6 m) | From 0.6 m or more | At most 250 a hectare | Its kind: one of the world's own, by how it came there [C] |
| **Solid, small** (the small cells, 1.4 m) | 0.3 m to there | 100 to 400 a hectare in woods, meadows and steppe, 700 to 1,760 in deserts, to 2,490 on frozen ground (counted 2026-12-22); 4,000 at most | The same [C] |
| **Painted** (today's game, `littered.wgsl`) | 2 to 18 cm | One at most to a cell of 42 cm and to one of 15 | Its cover alone: not the stone, not the kind lying there [C] |
| **Painted, new** (part 10's sheets) | 3 to 30 cm | Three grids, in crowds | The world's stone ([part 11](11-by-its-stone.md)) |

A walker is stopped only by those over 0.45 m, which alone throw a shadow [C: `desk/src/stones.rs` `FELT`]; three small ones in four are under that [W].

**What the small solid ones cost is not known yet**: a whole stony desert's things, big and small, took 0.94 ms of a frame of 17.1 (2026-12-23). They may cost the ground's paint more: each has a lip of soil, near
which the ground is worked out anew and not read as kept [C: `rings.wgsl` `lipMet`]. The plant maker is timing floors of 0.3, 0.45 and 0.6 m.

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

## One spread for all sizes

**One crowd field, some 4 m wide, read on the globe so that solid and painted ones find the same value at the same place**: the big ones, the small ones and the painted gather in the same spots, with bare ground between.
Its mean is 1, so the laws' counts hold: only where they lie moves.

| How they came | How they gather |
|---|---|
| A field's, an old crater's | Round ragged groups of every size, most small, a few large |
| Broken in place | The same, drawn out along the bed |
| Fallen | Tongues down the slope, the largest at the foot, the small above [S] |
| A river's, a shore's | Bars and lines along the water |
| The wind's pavement, frost ground near its cap | **Not at all**: close and even is what a pavement is [S], and four cells in five are full |
| Ice's | Not at all: alone, anywhere [S] |
| Frost's rings | As now; whether the paint can read them is to be looked at (they are made on the solid ones' cells) |

The field alone comes first; drawn out along a bed, a slope or the water after, each once the first is seen.

**Broken pieces in a ring at the foot of a block: later, if missed.** Only the paint could draw them (two solid ones never touch), and it knows where a block stands only near one, from what changes as one walks: what is kept
painted cannot hang on it. The crowd gives most of it.

**Sketched on 2026-12-24**, 40 m of flat ground from above, a dot a stone, today's rule beside groups for a field, broken rock, a fall and a river: as now, one sees a stony half and a bare half, and even dots in the
stony one; gathered, groups with their blocks in them and bare ground between. Groups of one size look like stamps: most are small, a few large.

## Who does what

| | Who |
|---|---|
| `stonePlaces.wgsl`, `laws.rs`: each kind's floor by its height, the crowd field, sizes sorted on a scree, the rivers' and shores' second middle, the row a cover and the rule that reads it, their tests | World - Plant generator, **first**, merged before the rest |
| The painted ones: their sheets, their stone, their colour, laid by that rule; today's `littered.wgsl` leaving | Game - Rust conversion, with [part 10's M4](10-in-layers.md#the-steps) |
| Pictures of the same places before and after, for the owner, before either is merged into the game | Both |

## The order

1. The owner's word on the spread. 2. The floors timed. 3. The solid ones gathered. 4. The painted ones by the same field. 5. Pictures for the owner.
