# A level before the pictures

The owner, 2026-12-25: "Can we have the 2nd LOD (the one before the impostors) to display a bit further away? Right now the impostor are very obvious since they show close.
Maybe add another layer of LOD between the 2nd one and the impostors to smooth that out? If so, do it for everything using impostors". Read in the code that day.

## Where each thing turns into its picture

Seen so many points high on the screen; a picture shows well only while it has as many points as the screen gives it.

| | Whole, then folded | Its picture from | The picture's own points | So it is stretched |
|---|---|---|---|---|
| Trees, bamboos, tall cacti (`rust/desk/src/forest.rs` `LEVEL_AT`) | 18 m, for a tree 20 m across | 60 m: some **300 points** | 64 | **nearly five times** |
| Low bushes, small plants of the ground (`rust/desk/src/sown.rs` `reach`) | 150 to 120 points | 48 points | 32 | one and a half |
| Bushes, low cacti, mushrooms, mounds, stumps | 150 to 120 points | 22 points | 32 | no |
| Small herbs | 150 to 120 points | 16 points | 32 | no |
| Stones (`rust/desk/src/stones.rs` `LEVELS`) | 130 to 122 points | some 22 points | 32 | no |

So the trees are what one sees change.

**A third model, not finer pictures.** The owner, the same day: "either a new LOD in 3d between 2nd and impostors or more detailed impostors, you choose". Pictures with twice the points a
side, for the 32 trees that have the large ones, are some 600 MB more on the card, and are still three flat views blended, which show as one walks past. A light model has its own depth and is lit
as the others are.

## The steps

| Step | What | State |
|---|---|---|
| **V1. The second level further** | Trees keep it to 100 m in place of 60, for a tree 20 m across (180 points high). One place says it for the card (`rust/draw/shaders/shaped.wgsl` `pictured_`), a test holds the two alike | written, 2026-12-25; to be looked at and timed |
| **V2. A third level for trees** | From some 70 m to some 160 (110 points high): under half of the second's triangles, its leaves in fewer, larger sprays, its wood without its thin boughs; made as the two others are, from the same skeleton, within a limit of its own (`forms/src/mesh/tree.rs` `LIMITS`), bamboos and tall cacti too. The second then ends at 70 | in hand, 2026-12-25 |
| **V3. The same for all else that has pictures** | Bushes, low cacti, mushrooms, small plants, mounds and stumps, stones: a third level from 60 points down to some 12, so that the picture comes only where it is smaller than its own points. Stones have such a model on the card already, for the sun's far map (`Level::Rough`) | after V2 |
| **V4. One light** | The last level and the picture side by side, the same tree, at noon and at a low sun: what still differs is the picture's, and mended there | after V3 |

How one level gives way to the next, the dots one sees while it does, is ticket 152's.

## What it may cost

- **Triangles**: trees within 60 m of the eye are some 190 all round in a close wood (170 a hectare), within 100 m some 530, within 160 m some 1,400. V1 is then up to three times the
  second level's triangles; V2 brings them back near today's. A quarter or so is in view, less behind the nearest.
- **The card's time is in the cut-out leaves**, not the triangles: timed in a wet forest, a close wood and on a heath, before and after, at the owner's window size. If it costs over
  some half a millisecond, the distance goes by the Graphics setting, Low keeping today's 60 m.
- **Memory and loading**: a third level is about a tenth more corners and a tenth more meshing a tree (0.2 to 0.5 s each today). To be measured, not assumed.
