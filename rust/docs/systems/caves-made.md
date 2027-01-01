# Caves made

## Job

Where a world's caves are, and each one's shape, from its seed: a floor and a roof over one place, along a middle line that bends, and the blocks fallen from its roof. Two kinds so far: the lava tube, and limestone's passage to its halls. The same to the bit for every player.
Then its walls in the land, their paint, the light that comes in by its mouth, and the hole in the land there.
**Not its job**: how a sound is echoed ([what is heard](what-is-heard.md)): it only says where its rock is.

## Owns

- `forms/src/caves/mod.rs`
- `forms/src/caves/sheets.rs`
- `forms/src/caves/tube.rs`
- `forms/src/caves/halls.rs`
- `forms/src/caves/drips.rs`
- `forms/src/caves/mesh.rs`
- `forms/src/caves/build.rs`
- `forms/src/caves/field.rs`
- `forms/src/caves/mouths.rs`
- `forms/src/caves/finer.rs`
- `forms/src/caves/nets.rs`
- `forms/tests/caves.rs`
- `forms/tests/halls.rs`
- `forms/tests/walls.rs`
- `forms/examples/cave_plan.rs`
- `world/src/caves.rs`
- `world/src/caves/bare.rs`
- `world/src/caves/few.rs`
- `world/src/caves/brows.rs`
- `world/src/caves/lids.rs`
- `world/src/caves/walled.rs`
- `world/tests/caves.rs`
- `world/examples/caves.rs`
- `draw/src/caves.rs`
- `draw/shaders/cave.wgsl`
- `draw/shaders/cave_mouth.wgsl`
- `draw/shaders/cave_skin.wgsl`
- `draw/shaders/pass/look_deep.wgsl`
- `draw/shaders/pass/cave.wgsl`
- `draw/shaders/pass/cave_corners.wgsl`
- `draw/shaders/pass/caveLid_corners.wgsl`
- `draw/shaders/pass/caveHole_corners.wgsl`
- `draw/shaders/pass/cavePack.wgsl`
- `desk/src/caved.rs`
- `desk/src/caved/met.rs`
- `desk/src/caved/snowed.rs`

**Door**: `caves::sheets`: `Hollowed` (what any cave tells: `line`, `mouth`, `half`, `half_at`, `high`, `blocks`, `drips`, `hole`, `here`, `at`), `Cave` (`Lava`, `Limestone`), `Line` (`place`, `beside`, `long`), `Sheets` (`floor`, `roof`, `room`), `Block` (`flat`), `Drip`, `Hole`, `STEP`; `caves::tube`: `Tube` (`new`, `high_of`); `caves::halls`: `Halls` (`new`, `high_of`, `may_open`, `opened`); `length_of`; `caves::drips`: `laid`, `rooted`, `by_its_rock`; `Mouth` (`Hillside`, `Fallen`, `ramp`), `caves::mouths::UNDER` (how far its thin roof goes); `world::caves`: `Cell` (`of`, `way`), `cells_round`, `lava_ran`, `limestone`, `hollow`, `ground`, `cave_of`, `Site` (`chart`, `high`, `cave`, `open`, `reach`), `OVER`, `FROM_GATE`; `caves::mesh::Mesh`; `caves::field`: `Field` (`new`, `roof`, `land`), `Land` (`over`, `at`); `caves::nets`: `net`, `Net`; `caves::build`: `Build` (`beds`, `back`, `told`); `caves::finer`; `Site::beds`, `Site::free`, `Site::walled` (`Walled`, with how light it is along its floor, `day`; `Opening`, `lets`: the sun through it; `Gap`: its outline, where no grass grows; `Rubble`); `Placed::cave`, `caves::bare::Bare`; `draw::caves` (`Walls`, `Corner`, `Told`; `Scene::caves_put`, `Gap`, `cave_walls`, `caves_told`, `caves_gapped`)

Door sum: `5d47c8ef`

## In and out

In: a seed, how much one weighs there (m/s²), how one comes in. Out: at a place (m, from its mouth), its floor and its roof over its mouth's floor, or none outside its walls; its blocks. It knows nothing of the land over it: what stands out over the land is left out by whoever sets it there.

## How it is built

**Its middle line** is a point each half metre (`STEP`), with two or three soft bends; a place is told by how far along it is and how far to its right (`beside`).
**The tube**: a flat arch a third as high as wide, wider on a lighter world, its floor falling half a degree to one; ledges where its lava stood; a heap, and a higher roof, where it came down.
**Limestone's** (`halls.rs`, since 2026-12-30): a passage 26 to 58 m long goes down to a hall 14 to 38 m wide, wider on a lighter world, and on to a second in two of five; round where water filled it, some with a stream's trench along its middle, some with a low place before the hall. Stones hang in rows along its roof's cracks over what rose under them (`Drip`), as many as the land over it is warm and wet; those that met are pillars. In one of three its first hall's roof fell in (`Hole`), where whoever knows the land over it finds 9 m of rock or less (`Site::settled`): a second opening, with its own part of the lid, its own oval for the sun and its own outline for the grass (`walled.rs`, `openings`, `gaps`: the mouth's, the hole's).
**Its mouth** (`mouths.rs`, since 2027-01-01): where its roof fell in, a bowl, a ramp of what fell going down through it; in a hillside, a hollow that goes in level. Its sides are the land's earth slid in, or rock, round at their foot and lip, humped, as far out as the land is high over its floor (`widened`, `wide_at`). Across its inner end (`face`) its roof begins, 1.3 m thick at its edge (`roofed`), over an opening wider than the passage (`flares`), in beds of blocks that hang over one another, over the way in three times as far (`hangs`, `THIN`), the edge a bay (`edge`); blocks lie along its foot (`fallen`). The land round it, as far as what fell of it lies, is on one tile of the map too (`Site::fits`).
**Where they are** (`world/src/caves.rs`): each square of the ground, a kilometre wide or about, has one at the most, by its number and the world's seed. Tubes are where a shield volcano's runny lava ran (`lava_ran`), none in lava over ten million years old where water runs; limestone's, on a world of that rock, where half a metre of rain falls a year and plants grow (`limestone`). Half of those squares try for one, at up to eight places: from 15 degrees on one walks in from the hillside, on flatter ground its roof fell in. It is there only if the land holds it (`Site::fits`): all of it in its own square, so that no two meet.
**Its walls are rock** (C12, since 2026-12-30). Three files after its sheets, for a job's thread. `build.rs`: how its rock is built, from its seed: limestone in beds 0.5 to 2 m thick that dip a little, cut by two sets of upright cracks into blocks; a bed here and there gone back half a metre, a block of the roof or the upper wall fallen out whole (1.2 m), joints and cracks as grooves; a lava tube's in the blocks of a flow, its beds falling as the tube does, its roof in the middle of one. `field.rs`: what is at a place, room, rock or floor: the sheets' room, and as much more as the rock went back there. **Never less**: whoever walks goes by the sheets and is stopped before the rock. Nothing goes back where little land lies over it, so its mouth's edge is still its sheets'; its floor goes on level under a wall that went back. `nets.rs`: triangles from that, a corner a cell.
**No teeth like a saw's** (the owner's word, that day): the cells lie along its beds and its cracks, each joint in the middle of a row of its own; a corner by a joint is put on it, and on the wall that meets it there, walked to in the field; a cell that holds both walls of a ledge, its edge and the foot of the wall behind, has a corner for each (`Place`), and the ledge's top is laid between them; and no step of a rock is smaller than half a metre (`STEP`): what is smaller has no step. A joint between two blocks that went back unlike has no groove: its edge is the step alone (`Build::back`), for one as shallow as a cell, on that edge, was caught and missed by turns. Tried and dropped, each worse than that: a thin plate under a hollow falls too; nothing goes behind a block that still stands; a flat roof loses whole slabs from crack to crack; steps that fade out toward a flat roof.
**Its walls' foot** (`halls.rs` `footed`): what broke off them lies along it in heaps, 0.2 m to 2.6 m wide in a hall, each slab or block by its own number (`Block::flat`); off the way through. Each stands on the floor by its form's own lowest point (`walled.rs` `laid`), a hand of it under. Round a large stalactite hang up to six thin ones; a large one, or a pillar, is fluted and swollen by what ran down it (`drips.rs` `FOLDS`).
**By a hole in its roof** no block is gone (`field.rs` `CLEAR`): between the two a curtain of rock was left.
**What is asked once** (the biggest hall's walls, before they were in the game, took longer than they may): a wall stands, so the edges over one another are halved at the same places, each place's column told once for them all (`crossings`); and how high its floor lies past its sheets' edge, long to find, is asked last (`Field::room`, `ledge`).
**Limestone's skin** (since 2027-01-01; [from photographs](../../../docs/rust-plan/27-caves/13-the-photographs.md)). Five pictures of its own rock are painted with the world's stones' (`dress.rs` `CAVE`, on a world that may have caves, `world::caves::hollow`; `pass/look_deep.wgsl`: their relief 5 % of their side): water's cups, rock broken in flakes, thin beds, the floor's clay and stones, the grain one sees from a hand's breadth. `cave_skin.wgsl` `skin_` lays them on a wall by its beds and its cracks and sees into them. A corner is told how far it may wander from where it was cut (`Site::free`: not where one walks, nor at its mouth) and the way out of all that meets there (`finer.rs` `worn`), by which its edges are worn in patches; near, its triangles' sides are halved to 17 cm (`finer`), from 40 m past it they are as they were cut. Its beds are told to the card by where each begins (`Told.ends`). A lava tube wears the same pictures but the cups and the thin beds, which water made, in its own black, rust and ochre (`skinMelted_`), till its melted lining is drawn.
**Its rings** (`mesh.rs`), what its light, its loose rocks and its dripped stones are told by, are never drawn: rings across it, 0.2 to 0.4 m apart, each its floor, a wall, its roof back, the other wall. In the land (`walled.rs`) each corner of its walls keeps how much land lies over it (read finely only where that is under 3 m, `DEEP`: farther under, by the cave's own coarse land) and how much of the sky it sees: of each piece of the opening, by a sum, as freely as it is seen from there (asked at five places across it, or a hall's sides were lit as its middle is), then a quarter of what falls on the walls round it. The sun comes in where the line to it goes through the opening, told as one oval.
**Its rim** (`lids.rs`): its walls end where they come out of the land (`ended`: each triangle cut where the land over it is none), and the lid, the land over the hole, is what lies within that very line (`lid`: in strips, following the land each 0.7 m), so that the two close on each other and no sky shows between them. Cut apart, as they first were, a thin ring of rock stood round a hole. From its floor earth is spilt out over the grass to 0.6 m, ragged (`spilt`), or it was a kerb; drawn as near as if it lay 5 cm higher (`cave_corners.wgsl`), for the land as it is drawn stands off its own height by some, and showed through it in lines.
**A few of them, for a list** (`few.rs`, since 2027-01-01): `starts` says where to look, `nearest` finds the cave nearest each, for a ship's glass and the star map ([its places](the-jumpers-hud-places.md)).
**To the ear** (`Hollows::met`, asked by `round.rs` `InCave`): its rock stops the ear's rays, so steps ring as long as its room has them; boots are on rock; the wind falls off with the daylight, and all that is outside is shut out by as much (`round.rs` `KEPT_OUT`), as by a ship's walls. In a wet cave one stone in seven drips, each at its own pace (`Hollows::drops`, `sound::events::drop_falls`).
**The grass over it**: it grows on the land as it was; a tuft within the lid's outline is not drawn (`grass/tuft.wgsl` `overMouth_`: the outline in thirty-two pairs of sides, `Gap`).
**In the dark** (`desk/src/caved.rs`): `cave_lit` tells how much of the sky's light and of the sun's comes to a place. By it the eye opens, as in a ship's cabin (`cave_seen`), nine tenths of the way (`OPENS`), by the light of what it looks at, the rock farther in or the mouth (`seen_from`: the mean of its logs, its sky's light and its sun's each by its own share), not of where it stands; whoever one plays is lit (`Personed::dark`); the air is as dark as the cave is (`cave.wgsl`); and the walls that hang from the land's pieces are not drawn from under it (`from_under`).
**The flashlight in it** (`torch.rs` `torch_beat`): it lands on the cave's rock (`Hollows::met`). Measured against the land overhead it was held to light a wall at one's nose, and the eye was told a light so strong that the walls stayed black (ticket 232).

**Walking in it** (`desk/src/caved/met.rs` `Hollows`): the ground is its floor for one under its roof or where the land is open; its walls, its low roof and its larger blocks are given as what one bumps into, squares of 0.25 m round one; the view behind stops at its rock.
**Its blocks** are four forms of the world's own way of making fallen lava (`Rubble`), in the same mesh; the season's snow lies on what is flat and sees the open sky.
**The hole in the land** (`draw/src/caves.rs`): the land is drawn whole. The sheet of it over the opening is drawn over it, a little nearer, marking where it is the nearest (`caveLid`); there the land's depth and mark are taken away (`caveHole`), and the walls drawn behind show. The land's own program is untouched. **What stands behind it** (ticket 298, since 2027-01-01): of the land only the nearest is kept, so a hill behind a hump over an opening, or over the edge one looks up to from the bowl, went with it, and sky showed there. The land is drawn once more in those pixels alone (`cavePack`, by the marks), all but what lies over an opening (`Gap`, each opening's outline), before its tiles are sorted. None of it where no cave near is drawn (`When::Hollowed`).
**Its mouth is bare** (`bare.rs`): the trees and what lies in a tile are asked, once made, whether they stand over what is open of a cave near (`patch::stand::Maker::bare`). A world keeps the caves it was asked for (`Placed::cave`).
**Those near** (`desk/src/caved.rs`): the squares within 2 km asked of the jobs, the nearest first: those within 1.2 km, which a world is waited for, three at once and before the tiles seen from afar (`the_caves_a_world_is_waited_for_go_first`), the rest one at a time after all else; four caves at the most on the card, from 1.5 km.
**Its numbers** are its seed's own stream (`base::stream::Stream`): caves near each other have seeds near each other, and must not look alike.

## What is modular

Another kind of cave: a file beside `tube.rs` whose type is `Hollowed`, and its name in `Cave`; where it is, in `cave_of`; its colours, in `caved.rs`. What draws, lights or walks a cave asks `Hollowed` alone.

## What must hold

- Room to stand along its whole middle, or to stoop in one short place; no way over 25 degrees; no block in the way: `a_tube_is_walked_from_end_to_end`.
- Where its roof fell in one comes in on foot: `a_fallen_roof_is_a_way_in`.
- Every player's the same to the bit, and nothing in it but numbers: `a_tube_is_every_player_s_own_same_one`; so no `f64::sin` or the like but `base::sums`.
- Two metres of rock over it past its mouth, no water in it, 60 m from the gate, no step at its mouth: `a_world_s_caves_fit_its_land`.
- No gap in its walls, all seen from inside: `its_walls_are_whole_and_seen_from_inside`. Next to no light far in: `light_comes_in_by_its_mouth_alone`.
- Its walls and its lid close on each other, seen from over them as large to a hundredth of a square metre: `light_comes_in_by_its_mouth_alone`; a lid has no gap and nothing past its line: `a_lid_fills_its_line` (`lids.rs`).
- The grass's outline holds all that is open: `light_comes_in_by_its_mouth_alone`. Nothing stands over it: `its_mouth_is_kept_bare`.
- One walks in to its end and out, never through its rock: `one_walks_in_it_and_never_through_it` (desk). It rings far in, 1.7 s, and not outside: `a_cave_rings`.
- Its rock (`forms/tests/walls.rs`): `its_walls_are_whole`, `none_of_its_rock_is_in_the_way`, `its_mouth_is_as_its_sheets`, `a_cave_s_walls_are_everybody_s`.
- Limestone's: `one_walks_through_to_its_halls`, `a_hall_and_its_passage_do_not_cross`, `its_stones_hang_and_stand`, `its_walls_are_whole`, `a_roof_falls_in` (`forms/tests/halls.rs`); it drips, on its floor, for who is in it: `a_wet_cave_drips` (desk).
- The next seed's is nothing like it: `the_next_seed_s_tube_is_nothing_like_it`.

## Why so

Two heights a place, not blocks of space: the land stays one height a place, and what walks asks a cave as it asks the land. No passage goes over another: none is needed ([the plan](../../../docs/rust-plan/27-caves.md)).

## Cost

Some 40 ms a square of ground on one thread, half a second at the worst, for the land's squares it reads (beside other jobs, not a timing): for a job's thread alone, never in a frame. Its walls some 120 ms more, there too. Its walls as rock (C12) 0.5 to 1.2 s more (2.3 s in the largest hall), beside other jobs, on the job's thread: half of what it was, by plain roots in place of V8's `hypot` and quicker maps (`QuickMap`).
A frame at 2560 x 1440, timed on 2026-12-30, the same build with its caves and without, twice: before a mouth in a wood 82 a second with, 77 without; in a bog 92 and 88; from 14 m over that one 101 and 95; a mouth behind one 73 and 74. Its walls are cheaper than the ground they stand in for. Since their entrances (2027-01-01) the land is drawn a second time before a mouth near, in the hole's pixels alone; a lava tube's walls are up to some 340,000 triangles, and five pictures of cave rock are painted on every world that may have a cave, not on limestone's alone: their timing is in line. Limestone's, timed the same day the same way, on world 1: before a mouth in a hillside 72 a second with, 71 without; from 5 m over a hole 98 and 99; turned away from the mouth 63 both.

## State

2026-12-29: lava tubes, C1 to C8 of the plan: found, drawn, lit, walked in, heard. 2026-12-30: limestone's. 2026-12-31: their walls of rock (C12), the reference for every cave by the owner's word of 2027-01-01. 2027-01-01: their entrances (C13), a lava tube's walls built of blocks with them. No sea or ice cave yet, no gate in one.
