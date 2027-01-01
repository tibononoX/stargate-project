# 11. The steps

Part of [the second research](01-the-second-research.md). Marks as there. They carry on from C11 of [the plan](../27-caves.md). **"Go ahead with the caves" (the owner, 2026-12-30): C12 now; each of the others once the owner has seen the one before.** Hours are guesses [M]; files are from `rust/`. One step at a time, each seen in an open copy before the next; a step's timing is a job of its own, alone.

| | What one sees | Hours | Waits on |
|---|---|---|---|
| **C12** | **Walls that are rock**: beds, cracks, the scars of fallen blocks, in every cave there is; the fallen roof's sides and the hole's sides with them; the wavy bands gone | 16 to 26 | Nothing |
| **C13** | **A mouth that belongs**: a funnel round a hole, a rock face over a hillside mouth, a tube's broken end, bare rock round it | 10 to 16 | C12 |
| **C14** | **Formations and paint**: stones grown from the rock, in rows and crowds, by the cave's age; flowstone, curtains, dams; the walls painted by their beds, wet and dry, clay, films | 12 to 18 | C12 |
| **C15** | **Light**: the shaft in the air, the patch with the hole's own outline, the lamp's shade in cracks and its glints | 8 to 14 | C12 |
| **C16** | **More than one passage**: side passages, a braid, an upper level; walked by floors baked from the mesh; a way out tested | 14 to 22 | C12; best after C13 |
| **C17** | **Water**: pools, rings under the drops, a stream, a passage that ends at water | 8 to 12 | C16 for its floors |
| **C18** | **Life at the mouth**: green film, moss and ferns by the light left; lights on a wet roof, if the owner wants them | 5 to 9 | C13 |
| **C19** | **A crystal cave**, rare, if the owner wants it | 6 to 10 | C14 |

79 to 127 hours [sum]. C9's sea and ice caves and C11's gates in caves stay as they are in the plan, built on the field once C12 is in: a gate's hall wants C14 and C15 first.

**Why the walls first**: they are in every picture taken inside, and the two worst pictures from outside (`3_in1.png`, `hole.png`) are bad by their sides as much as by their rims. And every later step is built on the field C12 brings. If the owner says the mouth or the light is what falls short, C12 still comes first, but is kept to its least: no cups, no second mesh.

## C12. Walls that are rock

All of [part 9](09-the-walls-field.md).

- **Begins with a trial**, a day at the most: `build.rs`, `field.rs` and `nets.rs` for the limestone hall alone, drawn through today's `walled.rs` with its light flat; its seconds, its triangles, and one look with the lamp, stones that dripped and all. [Part 8](08-sheets-or-field.md) says what result stops it.
- Then: `forms/src/caves/build.rs`, `field.rs`, `nets.rs` (new); `mesh.rs` (its rings out); `world/src/caves/walled.rs` (`seen`, `under`, `land`, `cells`, `lid`, `spilt`); `world/src/caves.rs` (`OVER` with what the roof may go back, `fits`); `draw/shaders/pass/cave.wgsl` (`ran` by the stones alone); `draw/src/caves.rs` (`Told`: the beds' table); `forms/examples/cave_plan.rs`; the tests of `forms/tests/caves.rs`, `halls.rs`, `world/tests/caves.rs`.
- **Checked by**: the tests of part 9; in an open copy, the hall, a tube, a fallen roof and a hole, each from outside and inside with the lamp; a timing of the four views of 2026-12-30.
- **Moves no land.** Caves whose roof had under 3.2 m of rock are no longer there: a few on each world.
- [Caves made](../../../rust/docs/systems/caves-made.md) says the new way.

## C13. A mouth that belongs

**Asked for by the owner on 2027-01-01 ("the caves entrances needs to be much improve"): next after C12.** Its steps, M1 to M7, from photographs: [part 15](15-mouths-photographs.md). Its first thoughts: [part 10](10-the-rest-built.md), "Mouths".

- `forms/src/caves/mouths.rs` (new: the funnel, the hollow and its face, the broken end, as shapes of the field); `tube.rs`, `halls.rs` (their floors there: `fell_in`, `Mouth::ramp`, `Hole`); `world/src/caves.rs` (`cave_of`: 22 degrees for a hillside mouth; `open`, `reach`); `world/src/caves/walled.rs` (the skin of bare rock in place of `spilt`), `bare.rs` (the wider outline).
- **Checked by**: tests: one still walks in and out of every cave of a thousand seeds; nothing stands in the wider outline; the land and the funnel meet with no step over 5 cm. In an open copy: each kind of mouth from 300 m, from 30 m, from its lip, from under it.
- **To mend with it**: sky over the far end of a fallen roof, seen from in it, in the game since C4. The land over the opening is drawn whole, then taken away; where it is a hump, the land it hid is gone too ([caves made](../../../rust/docs/systems/caves-made.md), "The hole in the land"). The way: each mouth's outline as a small picture seen from over it, made with its lid (`lids.rs`), and the few pieces of land that hold a mouth drawn by a program that leaves out what is in it; C15's shaft wants the same picture.
- **Risk**: a funnel on a slope has one side higher than the other; it ends where it meets the land, wherever that is. Looked at on three slopes before it is called done.

## C14. Formations and paint

[Part 10](10-the-rest-built.md), "Formations and paint"; figures in [part 3](03-formations.md).

- `forms/src/caves/grown.rs` (new: the large ones as shapes taken from the field); `drips.rs` (the shapes of the small ones, curtains); `halls.rs` `dripped` (rows along `Build`'s cracks, by age); `sheets.rs` `Drip` (its kind); `draw/src/caves.rs` `Corner` (four bytes more); `cave.wgsl` (all of the paint); `desk/src/caved.rs` (`LIME`, `CLAY`, `LAVA` and the new tones).
- A cave's **age**, one number from its seed, weighed by its world's wetness and warmth.
- **Checked by**: tests: nothing grown in the way through; every stone hangs from rock or stands on it. In an open copy: a young, a middling and an old cave side by side, each with the lamp; **no band that follows a noise's level anywhere**.

## C15. Light

[Part 10](10-the-rest-built.md), "Light".

- `world/src/caves/walled.rs` (`Opening`: its outline as a picture); `draw/src/caves.rs` (the pictures, eight at the most); `cave.wgsl` (`caveSun_`; the shaft; the lamp's shade and glints); a cave's haze in `desk/src/caved.rs`.
- **Checked by**: in an open copy, under a hole at three hours of the day and under cloud: the shaft follows the sun, fades as it sinks and dims under cloud, as [the look rules](../../LOOK_RULES.md#rare-gates-and-caves) ask; on a world with no air, a patch and no shaft. A timing inside a hall, shaft in view.

## C16. More than one passage

[Part 10](10-the-rest-built.md), "Networks".

- `forms/src/caves/sheets.rs` (`Hollowed`: `lines` for `line`), `network.rs` (new: the lines, where they join, how each ends), `walk.rs` (new: floors and roofs baked from the mesh); `tube.rs` (a braid), `halls.rs` (side passages, an upper level); `desk/src/caved/met.rs` (`Hollow::sheets` by the feet's height); `desk/src/caved.rs` (pieces made ahead, those out of sight not drawn); `world/src/caves.rs` (`fits` for all of it).
- **Checked by**: tests over a thousand seeds: the way out from every square one can stand on, or, in a cave with no exit, the way to its gate and its dialling device; no passage through another but where they join; the echo and the camera still stopped by rock (`one_walks_in_it_and_never_through_it`). In an open copy: a fork taken both ways, the upper level reached and left.
- The largest step after C12, and the one most likely to be cut in two: side passages first, levels after.

## C17. Water

- `forms/src/caves/pools.rs` (new: the fill); `walled.rs` (a face a pool); `cave.wgsl` or a small program of its own for still water; `desk/src/caved/met.rs` (`drops`: where rings are); the sound of a stream is Game - Sound's.
- **Checked by**: tests: no pool over 0.3 m deep in the way; every pool level. In an open copy with the lamp.

## C18. Life at the mouth

- `cave.wgsl` (green by `sky`: the figures of [part 5](05-light-life-sound-worlds.md)); ferns and moss asked of World - Plant generator's forms, placed by `world/src/caves/walled.rs` where enough sky is seen and the land is wet; lights on a roof as points in the cave's mesh.
- On worlds with life alone. Animals wait for a plan of their own ([the backlog](../../BACKLOG.md)).

## C19. A crystal cave

- `forms/src/caves/crystals.rs` (new, a kind: a hall, beams as prisms); `world/src/caves.rs` (where: hot ground, one world in many).
- Its heat is felt only once harm and survival are in the game.

## What each step leaves for the next

Said in the plan's page as each ends, by file and function, as C1 to C8 did.
