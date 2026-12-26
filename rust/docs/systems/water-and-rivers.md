# Water and rivers

## Job

Where a map's rain goes: its rivers, its lakes, salt flats and land without a way out, the valleys they carved, their shapes; and what its past climates left there (terraces, old shorelines, loess, canyons, a megaflood's land).
**Not its job**: a river's own curve, its bends and streams between the cells ([the tiles](tiles-of-the-map.md)); near water on foot (phase 3).

## Owns

- `world/src/map/water.rs`
- `world/src/map/valleys.rs`
- `world/src/map/shapes.rs`
- `world/src/map/marks.rs`

**Door**: `water`: `Water` (`next`, `lake_of`, `stands`, `is_ocean`), `Lake`, `Hollow`; `valleys`: `Valleys` (`runs`, `into_cell`, `main_of`), `width_of`, `ridge_over`; `shapes`: `Shapes`, `hash_of`; `marks`: `Marks`, `mark_hash`.

Door sum: `ee8af2d5`

## In and out

In: each cell's height, rain, summer, what its air could take back, what made its hollows. Out, a cell: where its water goes (-1 the sea), its flow (m³/s), what it drains (km²), its lake, its ground once its rivers' rock settled; its river's bed (m over the sea, NaN where none runs), its valley's sides and floor.

## How it is built

- Runoff: rain less what the air takes back, only where the summer thaws.
- A flood in from its oceans, each cell reached from the lowest beside it: no water runs uphill, every hollow is found. Off the hollows each cell then turns to one of those lower beside it, the steepest most often, so that streams meet.
- Flows are added from the farthest up. Each hollow in turn: kept full and spilling, filled by its rivers' rock, or shrunk to what its inflow can keep, closed and salt.
- Beds from the mouths up by the steady state of rivers, never over their land; cut down to the low sea of its last ice age.
- Marks, each where its conditions meet. Canyons twice: every river that might run in one, then those whose fall lets them cut deep.

## What is modular

A mark: its conditions as a function of `MarkFacts`, its number in `marks_of`'s last step, and `MARKS`. A river's pattern: `ShapeFacts::pattern`.

## What must hold

- It is what it was, through the map's lists, which way each cell's water goes among them: `every_list_is_as_it_was_by_its_sum`.

## Why so

- The flood's heap is the standard library's: its order is whole (height, then the ground under, then who came first), so any heap gives the same.
- A height of nought counts the same whatever its sign: the bits of a zero would reorder the flood.

## Cost

14 ms of the map's 360 for the water, 23 for marks, valleys and shapes; one thread, since each cell waits for those below it.

## State

Works. No mark of a dried sea on the nine worlds of the test: `dried_seas` is moved and held by none of them.
