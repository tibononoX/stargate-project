# 8. How others make coasts

Part of [the coasts' plan](../37-coasts.md), **a proposal, nothing built**. Marks and sources: [part 12](12-choices-risks-sources.md#marks). Less was found here than for any other part: the papers' own files would not open for the reader, and games' talks on coasts are few. Said plainly where it is memory.

## Papers

| | What it does | What we take |
|---|---|---|
| **Paris, Galin, Peytavie, Guérin, Gain (2019), "Terrain amplification with implicit 3D features"** | A land of one height a place is brought into a solid told by a function; the rock gets beds of unequal hardness; forms no height map can hold are then cut into it: **sea arches, bedded cliffs, slot canyons, pillars, limestone caves**. Only the pieces that need it are solid. Its abstract read; the paper's file is over the reader's limit [the abstract; S] | **The very way our caves' walls are made since C12**: a field over a box, rock with beds, triangles from it. It shows the same way carries a sea cliff's arch |
| **Its sea scene, in the code its authors gave** (written anew by them, "not the one which produced the scenes seen in the paper") | A cliff 1 km by 1 km and 100 m high, with beds of unequal hardness and one weak bed at the sea's level. 10,000 places are drawn on its surface; those kept are **on a steep face, in soft rock, at least 2 m apart**; at each a ball 8 m across is taken out; done three times over; then triangles by marching cubes [the code, read by a reader] | **The rule in one line: where a soft bed meets a steep face, the rock goes back.** Ours already: `Build`'s beds, each going back by its own amount ([the walls' field](../27-caves/09-the-walls-field.md)). We take the rule, not the balls: balls leave a bubbled rock, and the owner's reference is a wall of beds and cracks |
| **Its karst scene** | Balls of 6 to 12 m walked on in 8 m steps through the softest rock, which branch | Nothing: the caves' plan has its own |
| **Peytavie and others (2009), "Arches"** | Not read: its file came as noise. Columns of stacked stuff (rock, sand, air), with loose rocks that settle [M] | Nothing read to take |

## Games

| | | From |
|---|---|---|
| **A great open-world game's terrain** (its talk's summary alone) | Land of one height a place, drawn by the card; on top, "procedurally generated cliffs and displacement geometry": where the land is steep, rock pieces are laid over it | [the talk's summary; the talk itself is for members] |
| **The common way** | The coast's line drawn by hand; the cliff a kit of rock pieces set on the steep land; a cave a model of its own behind a hole in the land; an arch one more model. Tools grow bedded cliffs from a height map, to be placed by an artist | [M]; one such tool's page read [R: Project Sandstone] |
| **Worlds made of small cubes** | Overhangs, arches and caves for nothing; rock in soft lumps, and a great cost in memory: the paper above was written against that | [M] |
| **What players remember of a game's beach** | The wet edge: how the last thin water darkens the sand and how it dries | [D: the shore, its own judgement] |

## What it comes to for us

1. **Nobody found makes a whole coast by rule from a world's facts.** Games draw the line by hand; the paper starts from a land given to it. The kinds' rule ([part 9](09-the-design.md)) has no model to copy: it is built from [part 3](03-what-decides-a-coast.md).
2. **The cliff is the land plus something laid on it**: everywhere. Ours is the land plus what each pixel finds in it (`rockWalls.wgsl`), which costs no triangles and keeps the owner's rule of no displaced mesh. Kept.
3. **What hangs over, and what one walks through, is a solid in a box**: the paper's way and ours (the caves, the rocks). The arch, the needle and the sea cave are made so, and nothing else is.
4. **Beds of hard and soft rock drive every form**: the paper's one good idea for us, and already our caves'. The coast's plan puts the same beds in the cliff's face, in the arch and in the cave, so that they are one rock.
