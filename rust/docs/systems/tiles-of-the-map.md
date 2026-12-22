# The map's tiles

## Job

The map's finer levels, a tile of 64 by 64 cells at a time, four levels down to some half a kilometre a cell (a small moon fewer: `finest`): what each tile is worked out from, then its land and its water.
**Not its job**: the map itself ([a planet's map](a-planets-map.md)); the hills between these cells ([relief](relief.md)); which tiles are wanted, and keeping them (who asks).

## Owns

- `world/src/tiles/*`
- `world/rules/tile.wgsl`
- `world/rules/tileNumbers.wgsl`
- `world/rules/tilePlates.wgsl`
- `world/rules/tileRivers.wgsl`
- `world/rules/tileShapes.wgsl`
- `world/rules/cube.wgsl`
- `world/rules/noise.wgsl`
- `world/tests/tiles.rs`
- `world/tests/tile_lists.rs`
- `world/tests/shelves.rs`
- `world/tests/edges.rs`
- `world/tests/common/tile.rs`

**Door**: `Planes::new` once a world; `make` a tile, or `set_up` for its numbers and lists alone; `TileKey`, `Lists`, `TileNumbers`; `finest::Underfoot`, the finest level's ground as the gate's place asks it; `finest`, how many levels a world has.

Door sum: `52296d9c`

## In and out

In: a world's map and plan, its `Planes`, a key (level 1 to 4, face, along, down). `Lists` and `TileNumbers` are the caller's, one of each a thread, filled again. Out, 66 by 66 cells, one more all round than the tile's: `land`, height (m over the sea), warmth (°C), rain (m a year), mountains; `water`, its surface (m),
how much of it a river covers, its salt, its gravel, then the same room again for each of the three rivers beside a cell: how far off (m), how wide, its bed, which it is. Under each bed, six bits of room: the first's, how far the land's relief is let be by the map's lakes, a 63rd at a time; the second's, its lake district's share of lake (to 0.126, a 63rd of it at a time), the third's its kind (1 the ice's, 2 the frozen ground's): what the near land draws its smallest lakes by (9b, q, `meres.wgsl`).

## How it is built

1. `Planes`: the map's six planes as the rule reads them, where each cell's river wanders, all its small volcanoes: worked out once, changed by nobody, read by any number of threads.
2. `set_up`: which of the map's cells, and of its streams' cells, the tile's own may fall in once led aside; for each of those the pieces of river round it; the volcanoes, fans and mouths that reach the tile. All in one list, four numbers at a time, its beginnings in `Tile_`.
3. Streams (`Twigs`): two levels under the map's rivers. A cell's sixteen children each send their water to the one beside it nearer their parent's rivers; none crosses another river; one that meets a river's source goes on as it.
4. The rule, `world/rules/tile.wgsl`, eight cells at once: the plates again with finer noises, the sea, the volcanoes, the valleys cut in, lakes, deltas, benches; then the rivers beside. A small moon's cells: its shape alone (`rockAt`), its heights over its lowest place.
5. A world's own new land (`Facts::ranges`; not one held to today's): a coarser level's cells where the sea reaches (their water's surface 0), from 2,500 m under it to 30 m over (`LOW`), take the finest level's mean height over each, read 4 by 4 with the finest level's noises (`shelves.rs`): its sea's floor as deep as 300 m at most, its land as none under the sea; the cell is the sea's where that mean lies under it and some of it is sea. So a coarser level's coast and shelves lie where the finest level's do, on the whole. A cell of the open sea, all deeper than 300 m, keeps its own, as does a hollow under the sea's level that it does not reach. Each level is worked out on its own, its cells a point each, so the second (some 7 km on world 3000) and the third (1.7 km) put the depths a shelf's banks and reefs go by kilometres apart, and its banks grew some 10 km wider on the way down (the owner, 2026-12-22: "Store it in the levels").
6. How many levels (`finest`): all four for any world of 300 km and more; a small moon's map holds its shape, which finer levels would only tell again, so it has those whose squares are wider than what a tile of what lies reads round it (3.3 km), four of them read at most: none for one of 12 km, two for one of 125 km.

## What is modular

What a tile's cells read more: a plane in `Planes::new` and its number in `tileNumbers.wgsl`, or a list in `set_up` with its beginning in `Tile_`. How deep the streams go: `TRIBUTARIES`.

## What must hold

- A tile's numbers, its planes and its lists are today's to the bit, 76 tiles of the eight kept worlds: `a_tile_s_lists_are_today_s`.
- A tile made from its seed is today's, within a metre but for 6 cells in 331,000: `a_tile_made_here_is_today_s`.
- The rule by itself, from today's own lists, by one and by eight, the same bits: `a_tile_is_today_s_by_one_and_by_eight`.
- A coarser level's shelf is its finest level's mean, as deep as 300 m at most: on world 3000's shelf, off it by 0.7 m on the second level (12.7 m on its own), by none on the third (3.0): `a_coarser_level_s_shelf_is_its_finest_level_s`.
- The finest level's squares meet along their edges, their borders their neighbours' own to the bit, over world 3000's shelf (8 by 8 squares): `the_finest_squares_meet_along_their_edges` (rust-plan/13).

## Why so

- Nothing is kept from one tile to the next but what is known once for the world: with the small volcanoes found beforehand, a tile's streams cost less to make again than to share under a lock.
- The small shields of a lid that floods over are drawn again by each tile: close on a million places, and they ask nothing of the map.
- The lists in 64 bits, then told in 32: which way a stream runs hangs on a hair, which the rule's 32 bits would tip.

## Cost

2026-12-17, seed 3000 at 96 cells a face, one core, a tile, lists and rule, by `how_long_a_tile_takes` (with `--nocapture`): level 1 0.3 and 4.7 ms, level 2 1.0 and 3.2, level 3 1.4 and 2.9, level 4 0.7 and 3.0. Its `Planes` 26 ms with the pool. A coarser level's shelves and low coasts, on world 3000's own map: level 2 from 6.0 ms a tile to 8.9, level 3 from 6.6 to 11.3 (2026-12-22, `how_long_shelves_take`).
No memory asked from the second time round over 300 tiles of all levels: counted by hand, held by no test (this crate may hold no `unsafe`).

## State

Works. The rule lies 1.7 mm from today's on average; six cells of 331,000 lie over a metre off, 5.3 m at most: why was not looked for.
