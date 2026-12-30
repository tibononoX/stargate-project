# Water and rivers

## Job

Where a map's rain goes: its rivers, its lakes, salt flats and land without a way out, the valleys they carved, their shapes; and what its past climates left there (terraces, old shorelines, loess, canyons, a megaflood's land).
**Not its job**: a river's own curve, its bends and streams between the cells ([the tiles](tiles-of-the-map.md)); near water on foot (phase 3).

## Owns

- `world/src/map/water.rs`
- `world/src/map/valleys.rs`
- `world/src/map/shapes.rs`
- `world/src/map/marks.rs`
- `world/tests/closed_lakes.rs`

**Door**: `water`: `Water` (`next`, `lake_of`, `stands`, `is_ocean`, `leaves_lake`), `Lake`, `Hollow`; `valleys`: `Valleys` (`runs`, `into_cell`, `main_of`), `width_of`, `floor_by` (how wide a valley's floor is by its river's width and its fall), `ridge_over`, `fall_of` (how steep a river runs, a great one gentler), its `trough` and `ice` a cell (how wide a glacier left a valley, and by what line: [the map's](a-planets-map.md) `ice.rs`); `shapes`: `Shapes`, `hash_of`, `LAID` and `COVERS` (a delta's size from the rock its river brings); `marks`: `Marks`, `mark_hash`, `CanyonRuns` (`canyon_runs`: the canyons chosen before the land comes down, given to `marks_of`).

Door sum: `8fe4dad6`

## In and out

In: each cell's height, rain, summer, what its air could take back, what made its hollows. Out, a cell: where its water goes (-1 the sea), its flow (m³/s), what it drains (km²), its lake, its ground once its rivers' rock settled; its river's bed (m over the sea, NaN where none runs), its valley's sides and floor, half its trough where the ice age's glaciers came (m, 0 elsewhere); how many of its streams begin in a tarn or are dammed (`map/shapes.rs` `tarns`).

## How it is built

- Runoff: rain less what the air takes back, only where the summer thaws.
- A flood in from its oceans, each cell reached from the lowest beside it: no water runs uphill, every hollow is found. Off the hollows each cell then turns to one of those lower beside it, the steepest most often, so that streams meet.
- Flows are added from the farthest up. Each hollow in turn: kept full and spilling, filled by its rivers' rock, or shrunk to what its inflow can keep, closed and salt.
- A lake shrunk so leaves dry land in its hollow, whose water the flood had sent to the hollow's rim: a river ran from the salt lake up to the pass, as wide as all that came in (rust-plan/24, RW2, 2026-12-26). It is turned round (`turns`): from the lake's shore outward, each place's water to the lowest beside it nearer the lake, what flows and
  what is carried added again down to it, where they end; a lesser hollow on the way is filled level with its way out. Its rivers have beds of their own there, down to the lake's level, no more level with it (`cut`); the order of the flood is put right after (`reorder`: each place after the one its water goes to).
- The cell a lake's water leaves it by (`leaves_lake`, 2026-12-27, rust-plan/24, RW6) has no bed, but counts among the rivers that flow into the next cell, and has a number as they have (`join`, `Valleys::stem`): so the river out of a lake is laid from the lake's middle (`tiles/beds.rs`).
- A delta is as large as its river's rock builds since the sea stood still, a fan by how fast its basin wears; funnels and estuaries by their flow.
- Beds from the mouths up by the steady state of rivers, never over their land; cut down to the low sea of its last ice age.
- Marks, each where its conditions meet. Canyons twice: every river that might run in one, then those whose fall lets them cut deep.

## What is modular

A mark: its conditions as a function of `MarkFacts`, its number in `marks_of`'s last step, and `MARKS`. A river's pattern: `ShapeFacts::pattern`.

## What must hold

- A closed lake's rivers run down to it, none leaves over its rim, no bed lies under the next one down, over six worlds' 400 such lakes: `a_closed_lake_s_rivers_run_down_to_it`.
- It is what it was, through the map's lists, which way each cell's water goes among them: `every_list_is_as_it_was_by_its_sum`.

## Why so

- The flood's heap is the standard library's: its order is whole (height, then the ground under, then who came first), so any heap gives the same.
- A height of nought counts the same whatever its sign: the bits of a zero would reorder the flood.

## Cost

14 ms of the map's 360 for the water, 23 for marks, valleys and shapes; one thread, since each cell waits for those below it.

## State

Works. No mark of a dried sea on the nine worlds of the test: `dried_seas` is moved and held by none of them.
