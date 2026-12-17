# Finer land

## Job

A square of the planet's map at one of its four finer levels: each cell's height, warmth, rain and mountains, its waters, and the three rivers beside it, worked out from the world's map and its plan.
**Not its job**: the map itself, 120 km a cell; the hills between its cells ([relief](relief.md)).

## Owns

- `world/rules/tile.wgsl`
- `world/rules/tileNumbers.wgsl`
- `world/rules/tilePlates.wgsl`
- `world/rules/tileShapes.wgsl`
- `world/rules/tileRivers.wgsl`
- `world/rules/cube.wgsl`
- `world/rules/noise.wgsl`
- `world/tests/tiles.rs`

**Door**: `tileCell(a, b)`, a cell of the 66 by 66, which leaves `land_`, `water_` and `beside_`; on the processor `world::tile::{one, eight}::State::new(tile_, planes, lists, summers)`.

Door sum: `4fd0bfc1`

## In and out

In: `Tile_` (the square's numbers), the world's six planes, the square's lists (river pieces, volcanoes, mouths and fans), its summers by latitude. Out: four numbers of land, four of water, three times four of rivers beside; m, °C, m a year.

## How it is built

- A square is 64 cells a side and one more all round, so that it is read between its cells up to its edge.
- The lists are short and the same for a whole first-level cell: the trees of the rivers are followed once, by the processor, and each cell only measures itself against them.
- Both sides run the one rule; the game makes its squares on the processor, eight cells at a time, off the main thread.

## What is modular

A form of the land (a mouth, a fan, a lake): in `tileShapes.wgsl`, its kind in the lists. A level more: the square's own numbers say how fine it goes.

## What must hold

- A square is today's, by one and by eight, and the two to the same bit: `a_tile_is_today_s_by_one_and_by_eight`.

## Why so

Today the card makes them, and reads them back: the player's feet wait for it, and each world's shader is compiled. The processor is quick enough by eights, so the land under the feet is there as soon as it is asked for.

## Cost

2026-12-17, one thread: 2.5 ms a square by eight, 8.0 by one; today's JavaScript 55 to 90. Over 76 squares of eight worlds: height 1.7 mm apart on average, 0.002 % of the cells over 1 m.

## State

The rule works; its lists are still today's, read from the answers (`tools/today/answers/tiles.ts`).
