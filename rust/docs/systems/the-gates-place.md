# The gate's place

## Job

Where a gate can stand on its planet, where its seed draws it, and what it is there: its ground's slope, its biome, whether people could live there.
**Not its job**: changing the land for it: nothing is. The gate's address and machine ([what a seed is](a-seeds-world.md)).

## Owns

- `world/src/map/place.rs`
- `world/src/map/own.rs`
- `world/src/map/rolling.rs`
- `world/src/map/covers.rs`
- `world/tests/place.rs`

**Door**: `place`: `Places` (`new`, `draw`, `place_at`, `spot`), `Placed`, `dangers_of`, `placed_environment`, the trait `Finest`; `covers`: `biome_at`, `QuickBiome`; `rolling`: `mid_of`, `mid_shift`, `rugged_of`, `shored`.

Door sum: `8fa327fd`

## In and out

In: a map, its environment, its gravity, what its sky does to people. `draw` is handed two answers it does not give itself: whether a way is off a live volcano's lava, ash and springs (`cold`: `lava::off_fires`), and its finest level's ground (`Finest`: [the tiles](tiles-of-the-map.md)' `Underfoot`; none: the map alone judges). Out: `Placed`.

## How it is built

- Each cell's middle is judged as the land is drawn there: dry, over its lakes, its own ground under 1°, its region under 10°. The relief round a gate is the same round every gate, only more or less of it (`OWN_AT`): its slopes are worked out once for each step of how mountainous and how cut (`Rings`).
- One of those cells is drawn, four times likelier where people could live, twice by water; then a place in it; then, with its tiles, places round one till one is flat enough.
- No such cell: the gentlest dry one; none dry: the highest.
- Its biome is the first that holds of the covers' chain, without the field that breaks their borders.

## What is modular

What makes a place likelier: `Places::new`. A biome: `QuickBiome`, its line in `Year`, its game's biome in `game_biome`.

## What must hold

- On the eight kept worlds at 96 cells, every cell that can hold a gate is today's, and all that a place tells, read at the way today's drew: `the_gate_stands_where_today_s_does`.
- A place is drawn as today's, from the map alone and with tiles made up, 192 times: `a_place_is_drawn_as_today_s`.
- A gate's place from its seed alone, tiles, fires and all, is today's on 47 of 48 seeds, to the last places but for its ground's slope, 0.01° apart at most: `a_gate_s_place_is_drawn_by_its_seed_alone`.
- The relief it judges by is the land's rule, to a centimetre: `the_gate_s_relief_is_the_land_s`.
- A place is the biome it is today, 6,000 of them, on worlds with all, without plants, without water: `a_place_is_the_biome_it_is_today`.

## Why so

`own.rs` writes the relief of `relief.wgsl` a second time, in 64 bits, against the law that a rule is written once. By the rule itself, in 32, 3 cells of 442,000 stood on the other side of 1°, on three of the eight worlds: each moves the sum the draw is taken in, and a world's gate may then be drawn elsewhere than today's (seed 41's was, at 32 cells), with all that is compared at it. It goes when today's game need no longer be matched.

## Cost

Some 23 ms a world at 96 cells, with the pool, for where it could stand; 28 to 37 with the one or two tiles its draw asks.

## State

Works. Seed 1017's gate stands elsewhere than today's, some 2.5 thousandths of its planet's radius off: a place tried before was 0.999° here and over 1° there, its tile's heights by tenths of a metre, its rule in 32 bits. The covers' chain is to be a rule of land too, with its field, its wet ground and its fires: then `covers.rs` asks it, and goes.
