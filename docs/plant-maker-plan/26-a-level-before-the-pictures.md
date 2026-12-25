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
| **V1. The second level further** | Trees keep it to 100 m in place of 60, for a tree 20 m across (180 points high). One place says it for the card (`rust/draw/shaders/shaped.wgsl` `pictured_`), a test holds the two alike | in, 2026-12-25; looked at, timed |
| **V2. A third level for trees** | From 70 m to 150 (120 points high): some two fifths of the second's triangles, its leaves in fewer, larger sprays that end where the second's did, its wood folded further; made as the two others are, from the same skeleton, within a limit of its own (`rust/forms/src/mesh/tree.rs` `LIMITS`), bamboos' too; a tall cactus's second is light enough to be its third. The second then ends at 70. The Nature Viewer shows it alone ("All at their far level") | in, 2026-12-25; looked at in a jungle and a snowy wood, its tests pass; timed |
| **V3. All else that has pictures** | Its second model is some hundreds of triangles already, so it goes on in place of a third one: bushes, low cacti and the larger small plants down to 12 points in place of 22; what carpets the ground to 32 in place of 48, its picture's own points, so that none is stretched. Mounds, stumps and stones keep theirs, never stretched: a wide one kept further would be looked for past the 420 m things near are (`rust/desk/src/lying.rs` `REACH`), and be gone before its picture is there | in, 2026-12-25, with V2; a wide thing is a picture sooner, before it is farther than anything near is looked for (`Own::reach`); timed |
| **V4. The picture as its model** | The last level and the picture side by side, the same trees, at noon and at a low sun: what still differs is the picture's, and mended there. Seen on 2026-12-25: little firs smooth cones, small jungle trees smeared, a fifth darker, bare trees in snow posts with no crown. Mended: read as fine as the screen has them each way (`rust/draw/shaders/made/afar.wgsl` `lookFine_`); each spray of leaves off one of the three pictures round the eye, with its gaps and its own way to the light; the sun's shade read a little out of the crown; the larger pictures made with the leaves a tree bears now (`rust/desk/src/pool.rs` `want`, `turned`), by the half of the planet its pole tells (`north_at`: the gate's way up told the wrong one, and bare trees came out in full brown leaf); their twigs there or not, never added up; what climbs a tree green all year not tinted by its dead leaves, a bare crown's boughs not shaded as under leaves (`stemLeft`). Farther, as a **dot**, a bare tree is still a trunk with no crown: the small pictures are in full leaf all year, the land's colour from afar is read off them | in, 2026-12-25; looked at beside the models in a snowy wood, a jungle and southern woods in summer; timed |
| **V5. Far grass out of its rings** | The owner, 2026-12-25, on a picture taken 40 m up: "the grass cards forms circles around the camera, is there a way to prevent that?" Every card past 32 m was square to the eye, so side by side they drew arcs round it. Each now has a way of its own, up to an eighth of a turn from facing it (`rust/draw/shaders/grass/card_corners.wgsl` `way_`): half of them do not turn at all as one goes by | in, 2026-12-25; looked at from 15, 40 and 90 m up on world 27: no arcs |

How one level gives way to the next, the dots one sees while it does, is ticket 152's.

## What it costs

Timed on 2026-12-25 on world 3000, 2560 by 1440, High, the shared game against V1 to V5 with the plant maker's other pieces of those days, twice by turns (the two runs within 0.1 ms), the card's ms a frame:

| Place | Before | After | Of it: the models | Their pictures |
|---|---|---|---|---|
| A snowy wood, on foot | 7.8 | 8.3 | +0.4 | -0.1 |
| A jungle, on foot | 9.8 | 9.7 | +1.4 | -1.5 |
| Over that wood, 45 m up | 8.7 | 9.1 | +0.2 | +0.1 |
| A wooded slope, on foot | 10.7 | 11.8 | +1.2, and 0.6 in what is drawn with the land | -0.75 |
| The gate among its trees | 8.7 | 9.5 | +1.1 | -0.4 |

Over the half millisecond said below on the slope and at the gate, so the distance goes by the Graphics setting's Trees (`Reach::models`, `rust/desk/src/screened.rs`): High and Ultra 150 m,
Medium 100, Low 60 as before, its bushes too (`Sown::sooner`). Low and Medium are not timed. The setting changed in the game's own menu, High to Low, over the snowy wood and
the jungle: the trees change at once and the wood holds together; at Low the very largest jungle trees, 45 m off, show smeared leaves, their picture stretched.

**What is left**, taken up only if the owner asks: bare trees seen as dots (trunks with no crown: the small pictures are in full leaf all year, `rust/desk/src/pool.rs` `taken`; the land's
colour from afar is read off them).

## What it might have cost, thought out first

- **Triangles**: trees within 60 m of the eye are some 190 all round in a close wood (170 a hectare), within 100 m some 530, within 160 m some 1,400. V1 is then up to three times the
  second level's triangles; V2 brings them back near today's. A quarter or so is in view, less behind the nearest.
- **The card's time is in the cut-out leaves**, not the triangles: timed in a wet forest, a close wood and on a heath, before and after, at the owner's window size. If it costs over
  some half a millisecond, the distance goes by the Graphics setting, Low keeping today's 60 m.
- **Memory and loading**: a third level is about a tenth more corners and a tenth more meshing a tree (0.2 to 0.5 s each today). To be measured, not assumed.
