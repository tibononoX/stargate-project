# 10. Mouths, paint, networks, water, light

Part of [the second research](01-the-second-research.md). Marks as there. How each is built on [the field](09-the-walls-field.md). First numbers to try; every cost a guess.

## Mouths: the cave owns the land round its mouth

The land is still never changed. But the field may hold room **above** the cave: where that room meets the land, the land is wiped as under any lid, and the cave draws what is there instead. So a cave may lower the ground round its mouth, within its own outline.

| | What is added to the field | Figures |
|---|---|---|
| **A hole in a roof** (limestone's `Hole`, a tube's `Mouth::Fallen`) | A funnel from the hole's edge up to the land: a slope of fallen rock at 30 to 38 degrees round most of it, and for a third of the way round a sheer side whose top overhangs by 0.5 to 1.5 m. Under the hole, the heap that is there today | Its rim at the land 3 to 10 m beyond the hole's edge. Real ones are round, a few metres to hundreds across [R]; a heap under each [R, P] |
| **A mouth in a hillside** | A hollow cut level into the slope before the passage, as wide as twice the passage, so that a rock face stands over the mouth; fallen blocks fanned out downhill for 3 to 8 m | 8 m into a slope of 25 degrees leaves a face 3.7 m high; of 15 degrees, 2.1 m [sum]. So a hillside mouth asks 22 degrees and more (`world/src/caves.rs` `cave_of`: 15 today), and flatter ground takes the funnel |
| **A tube's broken end** | The roof's plates, 0.3 to 1 m thick, ending in a jagged arch: the cells of the tube's cooling cracks, fallen one by one back from the edge | [P] |
| **Bare rock round it** | A skin on the land for 1 to 3 m beyond the rim, bare rock ending raggedly by cells: what `walled.rs` `spilt` does with earth for 0.6 m today | Rock always shows round a mouth [P] |

- Whoever walks: the funnel's slope and the hollow's floor are the sheets' floor there, as the ramp is today; the way in keeps under 25 degrees, the other sides may be steeper.
- Trees and what lies in a tile keep off by `world/src/caves/bare.rs`, grass by the lid's outline, both as now, over the wider outline.
- **From far**: the 0.5 m mesh of the mouth alone, from 1.5 km as now: a pale face over a dark opening, or a dark ring with a lit slope.
- Plants at it: C18.

## Formations and paint

| | How |
|---|---|
| **Those 0.3 m thick and more** | In the field, so one piece with the rock: a mound under each great drip, wider than what hangs over it; columns; flowstone as a swelling down a wall under a crack, ending in a lip. Joined softly over 0.2 to 0.5 m, for calcite is smooth as wax and here that is true |
| **Those 3 to 30 cm** | Meshes laid in as `forms/src/caves/drips.rs` does, with new shapes: a stalactite thick at the root and narrowing fast, five to fifteen times as long as wide [M]; a curtain as a thin wavy sheet down a sloping roof |
| **Those under 3 cm** | Straws, popcorn: the paint's relief, and for straws thin needles drawn within 10 m |
| **Where** | Rows along `Build`'s cracks in the roof [R], as many as the cave is old and its land wet; none on a stretch between; flowstone and curtains only where a crack meets a wall or a sloping roof; dams and pools down a sloping floor [R] |
| **How large** | By the cave's age ([part 3](03-formations.md)): a young one has straws and bumps, an old one columns |

Paint, in `draw/shaders/pass/cave.wgsl`, all of it **by the rock's build and the corner's own facts, never by the level of a smooth noise**:

- **Beds**: the table of 64 goes to the card with the cave (`draw/src/caves.rs` `Told`), so the pixel finds its bed as the field did: its tone, a dark line at its parting, the small relief of its edge. Straight and parallel.
- **A clay band** from the floor up to an old flood's height, one height a cave; **dark film** on roofs; **rust and white** in straight streaks down from a crack that drips.
- **Wet or dry** a corner: darker and shining where wet.
- **Green** by how much sky a corner sees: C18.
- Cups under 0.5 m: relief from cells, the steep side upstream, one size a passage.
- A corner gets four bytes more for this: which stuff (rock, calcite, clay, fallen), how wet, how deep in a crack.

## Networks

- **A cave is several lines**: the main one as today; one to three side passages that join it at 30 to 70 degrees, each smaller than what it joins, as streams do [R: branchwork]; in one tube of three, a braid: the tube parts round a pillar for 10 to 30 m and meets again [R]; in one limestone cave of four, an old dry level 6 to 15 m over part of the main one, reached by a slope of fallen blocks [R, M].
- **How a side passage ends**: under fallen blocks; at water; too low; at a second mouth.
- Under 400 m of passages in all, all in the cave's own square of ground [C: `world/src/caves.rs`].
- **The field** of several is the roomiest of each at a place, joined softly over half a metre: no sewing.
- **Walking**, once one passage may lie over another: the floor and roof are no longer one pair a place. They are baked from the mesh, on 0.25 m squares, up to three pairs a square; `desk/src/caved/met.rs` `Hollow::sheets` takes the feet's height and gives the pair they are in.
- **A way out on foot** is tested, but in a cave with no exit (the owner, 2026-12-30: "Some caves can have no exit"), where its gate and its dialling device are what is reached: from every square one can stand on, the mouth is reached over slopes under 25 degrees with room to stand, or to stoop in one short place.
- **Made in pieces**, each some 60 m of passage, the next made before one reaches it; a piece two bends away is not drawn ([what the player cannot see is not drawn](../../../CLAUDE.md)).

## Water

- **Pools**: the hollows of the baked floor, filled to their rim, found by a fill in a fixed order; a pool on the way through is under 0.3 m deep. A level face over each: dark, showing the lamp and, under it, the floor.
- **Stone dams** step a sloping floor into pools [R].
- **Drops** make rings where the drops that are heard today fall [C: `Hollows::drops`].
- **A stream** in a trench, a hand deep, with a small fall at each step; where the roof comes down to it, the passage ends.
- The water's own plan ([28](../28-water.md)) is not waited for: still water in the dark needs none of it.

## Light

- **The shaft**: where the eye's line passes through the sun's light under an opening, the air glows, by how much haze the cave has. The opening's outline is kept as a small picture, 64 by 64, a picture an opening; a pixel's line toward the sun is followed to the opening's plane and the picture read there. The same picture gives the patch on the floor the hole's own outline, its edge soft by the sun's width (9 cm at 10 m [sum]): `cave.wgsl` `caveSun_`, its oval and its noise taken out.
- **Haze**: caves' air is nearly wet through [R]; mist stands at a mouth on a cold morning [M]. A number a cave: more in a wet one, none on a world with no air.
- **The lamp**: the crack's shade of [part 9](09-the-walls-field.md) on its light too, at half strength; a glint on wet stone and on crystals; and, if the owner wants it, a shadow thrown by what the lamp passes, found in the frame's own depths within a few metres. Its cost is not known.
- **The day's colour**: blue from the sky, green where leaves stand before the mouth, warm where the sun's patch lights the walls (which is there today: `given`).

## The other kinds on it

- **Sea** (C9): a wedge along one of `Build`'s cracks, tall and narrow, a notch along it at the sea's level, cobbles on its floor. It still waits for the cliffs.
- **Ice** (C9): smooth, the cups large, no beds; the day through the roof by how thin it is. It still waits for the ice's look.
- **Crystal** (C19): a hall, and beams as six-sided prisms laid in as rocks are.
