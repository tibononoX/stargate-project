# 9. The walls from a field

Part of [the second research](01-the-second-research.md). Marks as there. How the way chosen in [part 8](08-sheets-or-field.md) is built: this is what step C12 makes. Files are from `rust/`, as they stand in World - Better land's folder. **Every figure of ours here is a first number to try, and every time a guess.** Put right in five places on 2026-12-30 by Doc - Research and plans, after a trial of it on paper ([the trial](#tried-on-paper)).

## What is added, what stays

| | |
|---|---|
| **Stays as it is** | Each kind's own file (`forms/src/caves/tube.rs`, `halls.rs`) and its `Hollowed::here`; where caves are (`world/src/caves.rs`); walking, the camera and the echo (`desk/src/caved/met.rs`), which go on asking the sheets; the blocks and the stones that dripped as rocks and cones laid in; the vertex the card gets (`draw/src/caves.rs` `Corner`: `at`, `out`, `sky`, `over`); the hole in the land (`caveLid`, `caveHole`) |
| **New** | `forms/src/caves/build.rs`: a cave's rock, from its seed: its beds, its cracks, which blocks fell. `forms/src/caves/field.rs`: how far a place is from rock. `forms/src/caves/nets.rs`: triangles from a field |
| **Replaced** | `forms/src/caves/mesh.rs`: its rings go; `Mesh` keeps its corners and faces, and loses `ring`, `columns`, `rings`, `roof` |
| **Changed** | `world/src/caves/walled.rs`: the light of each corner, the lid, and where blocks and stones stand no longer go by ring and column (`seen`, `under`, `land`, `cells`, `lid`, `spilt`). `draw/shaders/pass/cave.wgsl`: the bands taken out, the beds told |

## The field

For a place `p` (the cave's own x, its height over the mouth's floor, its z), `clear(p)` is over 0 in the room and under 0 in rock. **Only that is to be believed, never how much**: at a ledge it jumps, so nothing may read a distance or a slope from it.

1. **From the sheets**: `base(q)`: with `[s, right] = line.beside([q.x, q.z])` and `here([s, right])`: the lesser of `q.y - floor` and `roof - q.y`; where there is no room at that place (`here` says none), any number under 0.
2. **Which way the middle is**: `toward(p)`: the way from `p` to the middle line at its own `s`, at half the room's height there. That height is kept in a table, a number each `STEP` of the line.
3. **The rock's build**: `relief(p)`, 0 or more, in metres: how far the wall has gone back at `p`, below.
4. `clear(p)` is the greater of `base(p)` and `base(p + toward(p) * relief(p))`: **a place is in the room if it is in the sheets' room, or would be once moved toward the middle by as much as the wall went back there.** Never moved past the middle.
5. **The floor is not carved**: under the sheets' floor `clear` is `base` alone. One walks on the sheets' floor: were the drawn one lower, one would walk on air.

So the sheets' room is always inside the field's room, whatever its shape. `relief` is cut off sharply at a bed's or a crack's face: that is what makes a ledge.

Formations and whatever else takes room away come in C14 as shapes whose distance is taken off: `clear = min(clear, far from that shape)`, kept out of the way through (`halls.rs` `WAY`, 0.9 m each side, as its stones are today).

## The rock's build

`Build::new(seed, kind)`, by the cave's own stream (`base::stream::Stream`), the same for every player:

| | Limestone | Lava | From |
|---|---|---|---|
| **Beds** | Level planes a thickness `T` apart, tilted up to 8 degrees one way; `T` 0.5 to 0.8 m in three caves of five, 0.8 to 2 m in the others; thinner beds, 0.15 to 0.5 m, are the paint's, for a cell of 0.25 m steps over them. A table of 64, a bed each, read round: how far that bed went back, and its tone. 70 in 100 beds: 0 to 8 cm; 25: 10 to 30 cm; 5: 30 to 80 cm, a soft bed, a slot | Along the tube, falling as it does: lines where the lava stood, a hand to half a metre apart, 2 to 5 cm: too small for the mesh, kept for the paint | [P], [M] for every size |
| **Cracks** | Two sets of upright planes, crossing at 60 to 90 degrees, each 2 to 6 m apart, the gap drawn anew each time. Along each, a groove 15 to 40 cm wide and 10 to 35 cm deep, to 60 cm in the roof | Cooling cracks 0.5 to 2 m apart both ways, a finger wide: paint, but they bound what fell | [P], [M] |
| **Blocks that fell** | A cell between two beds and two pairs of cracks, in the roof or the upper wall: 8 in 100 in a passage, 25 in a hall. All of it within 1.2 m of the wall is room: a flat scar with square corners. Its block is listed for the floor under it, as large as its cell | A panel of lining 5 to 20 cm thick, 0.5 to 2 m across, fallen from 10 to 30 in 100 of roof and walls: a shallow flat scar, rough behind | [R: fallen blocks angular, to a truck's size], [P] |
| **Cups** | Only where the old water was slow: cups 0.5 to 1 m long, an eighth as deep, the steep side upstream, placed by cells and never by a smooth noise's level. Smaller ones are the paint's | None | [R: 1 cm to 1 m, steep side upstream], [sum: [part 2](02-limestone.md)] |
| **The most it may go back** | 0.5 m up to 2.2 m over the floor at the middle; 1.2 m higher | 0.3 m | Ours: so that one is never stopped far from a wall one can touch |

`world/src/caves.rs` `OVER`, the rock left over a roof, 2 m today, becomes 2 m over the most the roof may go back: 3.2 m.

## The triangles

- **Where**: cells of 1 m first, over boxes round the middle line; a cell is gone through finely if it, or one that touches it, has both room and rock among 27 places (its corners, its middles). Not by how large `base` is at its middle: under a high roof that is metres even beside a wall, and the wall is missed. Where the wall may go back over 1 m, cells two away count too. In each such cell, 4 by 4 by 4 cells of **0.25 m**.
- **How** (`nets.rs`): a corner for each fine cell whose eight samples are not all of one sign, at the mean of the places where `clear` crosses its edges, each found by halving the edge five times and asking "in the room?" (8 mm), as the echo's rays already do (`met.rs`); a four-sided face for each edge crossed, split along its shorter diagonal, turned to be seen from the room. A corner's `out`: the mean of the faces round it by their size; where two of them turn from each other by over 40 degrees the corner is given twice, so that a ledge's edge stays sharp under the lamp.
- **In a fixed order**, cells by their three numbers, so that two machines give the same list; shared out by 1 m cells on a job's own loops (`Pool::asker_for`), which changes no number.
- **Two meshes a cave**: this one, and one of 0.5 m cells for a cave one is not in and is over 300 m from.

- **What hangs from the roof** (`walled.rs` `drips`) starts today at the sheets' roof: once that is carved it would hang in the air. Until C14 the roof is not carved within a stone's width of one, or the stone starts at the carved roof.

## Under the land

The room that is drawn ends at the land: what is meshed is the lesser of `clear(p)` and `land(x, z) - y`, the land's height read once on the same 0.25 m squares wherever the room comes within a metre of it (as `walled.rs` reads it for `over` today).

- The faces that the land's term gave **are the lid**: set on the land's own height and drawn by `caveLid` as now. The others are the walls. They share their edge, so the strip of rock 8 cm high (`walled.rs` `lid`) and the earth spilt over the grass (`spilt`) are no longer needed to close it.
- The outline for the grass (`Gap`) is the lid's, as now.

## The light of a corner

- **The sky it sees**: today worked out a ring. New: at the middles of the 1 m cells that are in the room, how much of each piece of each opening is seen (`walled.rs` `opened`, `Piece::fills`), going toward it through the field in steps of half a metre and stopping at rock; a corner takes the value of the cells round it, by how it faces.
- **Deep in a crack**: a corner whose `clear` 0.4 m out along its `out` is less than 0.4 has that share of its light, never under a third. This is in `sky` for now; the lamp gets it in C15.

## What it comes to

For a hall 30 m wide and 12 high with 50 m of passage: some 2,100 m² of wall, floor and roof [sum].

| | | From |
|---|---|---|
| Faces | 34,000 four-sided, 68,000 triangles; today some 40,000 [sum from `mesh.rs`] | 16 a m² |
| On the card | 1.1 MB of corners, 0.8 MB of faces | 32 bytes a corner |
| Samples | 40,000 coarse, 300,000 to 750,000 fine, the halving with them | The cells above; half as many again for the halving, by the trial |
| Time, a job's thread | 0.3 to 1.5 s for the field at 1 to 2 millionths of a second a sample; 4 ms for the triangles [R: 20 million a second]; 0.1 to 0.3 s for the light. **0.4 to 1.8 s**, against 0.16 today [D] | [M] |
| A frame | As today within the error of a timing [M]: the same program, two thirds more triangles | |

## What is checked

- Tests, in `forms/tests/caves.rs` and `halls.rs`, over a hundred seeds: the same to the bit made twice, and with one thread or eight; every edge of the mesh has two faces; **no corner of a wall lies in the sheets' room** (`base` at it is under 2 cm); its triangles and its area within bounds; the old ones all still pass.
- `forms/examples/cave_plan.rs` tells the samples, the triangles and the seconds of each seed given.
- In an open copy, driven: the hall and a tube walked with the lamp on; the fallen roof's sides and the hole's looked at from outside.
- **A timing, alone** (`turn.mjs --timing`): the four views of 2026-12-30 again, with and without, and the seconds a cave takes while one flies toward it.

## Tried on paper

A cut through a hall 30 m wide and 12 high, beds tilted 8 degrees, cells of 0.25 m, worked out in a short script; not in the game, not timed [sum].

| | As first written | As it stands now |
|---|---|---|
| How far off the wall is where the mesh crosses it | 1.4 to 3.4 cm on average, **up to 24 cm at a ledge**: saw teeth along every tilted bed | 0.2 cm, 0.4 at the worst |
| Crossings that lie under the floor one walks on | A third of all | None |
| Cells of 1 m the wall goes through and the rule missed (holes) | 4 of 92 | None, of a few cells fewer gone through |
| Beds 0.2 m thick that no sample saw | A fifth | Left to the paint |
| Samples | 1 | 1.5 |

## What the next step needs of it

`Hollowed::clear` (given once for all kinds from `here` and a `Build`); `nets::mesh(field, boxes, cell)`; `Build` (`bed_at`, `crack_near`, `fell`): C13 adds shapes to the field, C14 takes shapes from it and paints by `Build`, C16 joins several.
