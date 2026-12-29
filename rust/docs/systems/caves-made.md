# Caves made

## Job

Where a world's caves are, and each one's shape, from its seed: a floor and a roof over one place, along a middle line that bends, and the blocks fallen from its roof. One kind so far, the lava tube. The same to the bit for every player.
**Not its job**: their walls' mesh and paint, the hole in the land, their light and sound, walking in them: not built ([the plan](../../../docs/rust-plan/27-caves.md), C3 to C8).

## Owns

- `forms/src/caves/mod.rs`
- `forms/src/caves/sheets.rs`
- `forms/src/caves/tube.rs`
- `forms/tests/caves.rs`
- `forms/examples/cave_plan.rs`
- `world/src/caves.rs`
- `world/tests/caves.rs`
- `world/examples/caves.rs`

**Door**: `caves::sheets`: `Line` (`place`, `beside`, `long`), `Sheets` (`floor`, `roof`, `room`), `Block`, `STEP`; `caves::tube`: `Tube` (`new`, `high_of`, `at`, `line`, `blocks`), `Mouth` (`Hillside`, `Fallen`, `ramp`); `world::caves`: `Cell` (`of`, `way`), `cells_round`, `lava_ran`, `cave_of`, `Site` (`chart`, `high`, `tube`, `open`), `OVER`, `FROM_GATE`

Door sum: `1edc2e26`

## In and out

In: a seed, how much one weighs there (m/s²), how one comes in. Out: at a place (m, from its mouth), its floor and its roof over its mouth's floor, or none outside its walls; its blocks. It knows nothing of the land over it: what stands out over the land is left out by whoever sets it there.

## How it is built

**Its middle line** is a point each half metre (`STEP`), with two or three soft bends; a place is told by how far along it is and how far to its right (`beside`).
**The tube**: a flat arch a third as high as wide, wider on a lighter world, its floor falling half a degree to one; ledges where its lava stood; a heap, and a higher roof, where it came down.
**Its mouth**: level from a hillside, where it runs out some way over the land; or where its roof fell in, a ramp of what fell, from the open land down to its floor.
**Where they are** (`world/src/caves.rs`): each square of the ground, a kilometre wide or about, has one at the most, by its number and the world's seed. Tubes are where a shield volcano's runny lava ran (`lava_ran`), none in lava over ten million years old where water runs. Half of those squares try for one, at up to eight places: from 15 degrees on one walks in from the hillside, on flatter ground its roof fell in. It is there only if the land holds it (`Site::fits`): all of it in its own square, so that no two meet.
**Its numbers** are its seed's own stream (`base::stream::Stream`): caves near each other have seeds near each other, and must not look alike.

## What is modular

Another kind of cave: a file beside `tube.rs`, telling a `Sheets` a place, its `Line` and its `Block`s. What draws, lights or walks a cave asks those alone.

## What must hold

- Room to stand along its whole middle, or to stoop in one short place; no way over 25 degrees; no block in the way: `a_tube_is_walked_from_end_to_end`.
- Where its roof fell in one comes in on foot: `a_fallen_roof_is_a_way_in`.
- Every player's the same to the bit, and nothing in it but numbers: `a_tube_is_every_player_s_own_same_one`; so no `f64::sin` or the like but `base::sums`.
- Two metres of rock over it past its mouth, no water in it, 60 m from the gate, no step at its mouth: `a_world_s_caves_fit_its_land`.
- The next seed's is nothing like it: `the_next_seed_s_tube_is_nothing_like_it`.

## Why so

Two heights a place, not blocks of space: the land stays one height a place, and what walks asks a cave as it asks the land. No passage goes over another: none is needed ([the plan](../../../docs/rust-plan/27-caves.md)).

## Cost

Some 40 ms a square of ground on one thread, half a second at the worst, for the land's squares it reads (beside other jobs, not a timing): for a job's thread alone, never in a frame.

## State

2026-12-29: C1, drawn flat (`cave_plan`) and looked at; C2, counted on seventeen worlds (`world/examples/caves.rs`). In no game yet.
