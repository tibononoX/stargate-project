# 8. Two sheets, or what else

Part of [the second research](01-the-second-research.md). Marks as there. **Every time, size and cost on this page is a guess until timed**; the sums say what they start from.

## What two sheets can and cannot hold

A cave today is a floor and a roof over each place [C: `sheets.rs`]. That holds more than it is used for: a bench along a wall, a trench, a pillar, an alcove, a dome in the roof, a funnel open to the sky. What it cannot hold is **anything that changes with height on a wall**: a bed standing out over the one under it, a notch, a lip that overhangs, a block's scar on a wall, a passage over another. And its walls are where the two sheets meet, so a wall has as many points as the mesh adds there: three [C].

The relief asked for "at each scale from 10 m to 1 cm" is, from 2 m down, relief of walls. That is where the sheets are empty by their nature, not by neglect.

## Five ways

| | Shows | Cannot show | Making, memory, triangles | Walking, light, echoes | The same for every player; the browser |
|---|---|---|---|---|---|
| **A. The sheets, their mesh pushed out along its normal** | Beds, grooves, pockets up to some 0.4 m, once the rings have a point every 0.25 m round them | A lip, a deep notch, a block's scar with square corners, forks, levels: a ring cannot fork, and a push larger than the bend at a corner folds the mesh over itself | As today: 0.16 s a cave [D: caves made, "Cost"], some 40,000 triangles [sum] | Unchanged, if the push is only ever into the rock: one is stopped a hand early, never walks through | Yes; yes |
| **B. Several pairs of sheets joined** | Forks, loops, levels: each passage its own pair | Walls as in A; and the joins: two meshes must be cut and sewn where passages meet, each junction a case of its own | As today, a passage | Each asks several pairs | Yes; yes |
| **C. A field of distances, meshed cave by cave** | Everything: beds, lips, notches, scars, forks, levels, formations one piece with the rock, a funnel round a hole | Edges sharper than its cell: a quarter of a metre is bevelled. Sharp things stay rocks laid in it, as its blocks are today | 0.4 to 1.8 s a cave on a job's thread; 1 to 6 MB; 70,000 to 190,000 triangles ([part 9](09-the-walls-field.md)) [sum, M] | Walking and echoes keep the sheets; light asks the field | Yes, by `base::sums` and a fixed order; yes, the mesh is made on the processor and the card sees triangles as now |
| **D. Pieces fitted together** | What its pieces show; fast | Whatever no piece has; it repeats, which the eye tires of [R: Skyrim's makers]; entrances all alike [R: Star Citizen's] | Pieces made once | By piece | Yes |
| **E. Rocks laid on the walls** | Fallen blocks, ledges that stand out, pillars | Anything hollow: a notch, a cup, a scar; seams where rock meets wall; each rock one more thing to bump into | The rocks' own [C: `forms/src/rocks/`] | A solid each | Yes |

D needs pieces somebody makes by hand, or makes by C and keeps: it is C with fewer shapes. E is what the blocks already are, and stays, for what is sharp.

## The verdict

**C, built from the sheets and not instead of them.**

- **The sheets stay the door for whoever walks, hears, or asks where a cave is.** `Hollowed::here` is still what a kind of cave is written as, and what its tests of room and slope hold [C: `a_tube_is_walked_from_end_to_end`]. Walking already asks "how far is this place from any rock" of them [C: `desk/src/caved/met.rs` `met`, its `clear`].
- **The walls are no longer made from them directly.** A field says, for any place, how far it is from rock; it begins as the sheets' own answer and is then carved, only ever outward, by the rock's build: its beds, its cracks, the blocks that fell. Triangles are made from that field ([part 9](09-the-walls-field.md)).
- Since the carving only adds room, **whoever walks by the sheets never walks through rock**, and every test of today still holds. They are stopped up to half a metre before a wall that went back: that is the price, and under head height the carving is kept to that.
- Forks and levels then need no sewing: two passages' fields are joined by taking, at each place, the roomier of the two. Formations of any size are taken out of the room the same way. The funnel round a hole and the rock face over a mouth are shapes of the same field.
- A was the other honest choice. It costs a third of C's first step and changes the walls too. But it stops there: no lip, no fork, no formation grown out of the wall, no mouth, and its work is thrown away the day any of those is wanted.

Why not noise alone, as the games that carve do [R: [part 6](06-the-show-and-games.md)]: a noise gives melted wax. Rock reads as rock by its beds and cracks, which are flat and straight; they are cheap to say in a field and impossible to say in two sheets.

## What would prove this wrong

1. **Time**: a hall and its passage take over 2 s on a job's thread, measured in C12's first days. Then a coarser cell (0.3 m), and if still over, A.
2. **The frame**: before a mouth and inside, the frame rate with the new walls falls by more than 3 a second against the figures of 2026-12-30 [D: [caves made](../../../rust/docs/systems/caves-made.md), "Cost"]. Then the far caves get a mesh four times coarser, and if still over, A.
3. **The look**: at a quarter of a metre the beds' edges read as soft as soap under the lamp. Then the sharp arrises are given by the paint's relief along the same beds, which it has to do anyway under that size; if that fails, a mesher that keeps edges (it needs the field's slope too, and more care [R: 0fps, 2012]).
4. **The owner's own word**: if what falls short is the light, the formations or the mouth and not the walls, C13 to C15 go first and C12 waits; A would then do for the walls.

## Why this mesher

Three were compared, on what was read [R: Mikola Lysenko's comparison, 2012; a rust library's page, fast-surface-nets]:

| | Good | Bad | Same test shape |
|---|---|---|---|
| **A point a cell, at the mean of where the surface crosses its edges** ("surface nets") | Short to write; even, four-sided faces; fewest triangles; 20 million triangles a second on one core for the meshing itself [R] | Bevels sharp edges | 272 corners |
| Triangles by a table of cases ("marching cubes") | Well known | Thin sliver triangles; four times the corners | 1,140 corners |
| A point a cell placed by the slopes ("dual contouring") | Keeps sharp edges | Needs the slope everywhere; its solve is dear and can go wild [R] | not measured there |

The first, written by us in some 150 lines: the library named needs another library for its vectors [R], and ours must add in a fixed order with `base::sums`. Its faces are split along their shorter diagonal [R: a page of the Technical University of Denmark on meshing].
