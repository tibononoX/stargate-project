# Its plates and its sea

## Job

How a world's land stands before any rain: its plates and continents, what they raise and open where they meet, its volcanoes, its big craters; then the sea that fills its lowest, its coasts, its worn heights, its glaciers.
**Not its job**: the order of it all ([a planet's map](a-planets-map.md)); craters under 82 km and hills ([relief](relief.md)).

## Owns

- `world/src/map/plates.rs`
- `world/src/map/land.rs`
- `world/src/map/coasts.rs`
- `world/src/map/stands.rs`
- `world/src/map/sea.rs`
- `world/src/map/volcanoes.rs`
- `world/src/map/lattices.rs`
- `world/src/map/fire.rs`
- `world/src/map/lava.rs`
- `world/src/map/craters.rs`
- `world/src/map/map_craters.rs`

**Door**: `plates::Ground` (`round`, `shape`, `crust`), `finer_for`; `stands::Standing`, `stand_at`; `Volcano` (`rise`, `rough`); `lattices::SmallFacts` (`spots`, `at`); `craters::crater_world`, `CraterWorld`; `fire::LiveFire`; `lava::off_fires`.

Door sum: `2eeee78d`

## In and out

In: a world's regime, size, heat, age, its share of sea. Out: each cell's height in its plates' own heights (m; the sea at `Sea::level`), how mountainous, its continents' crust, what made its hollows; its volcanoes and craters as a list; its shelves, four numbers a cell.

## How it is built

- Plates: some seven big and as many small (the Earth's size), each turning about its own pole. A place is on the nearest, read a little aside so that no edge is straight. How two push at their edge says what is there (`Meet`): a range, a cordillera, an arc, a trench, a ridge, a rift.
- A continent's crust is its plate's, a noise over all, thinned towards an ocean's plate; they spread until its water fills what is left. An ocean's floor sinks with its age from its ridge.
- A world without plates: one crust, broad swells, its volcanoes by its regime.
- Volcanoes: the big ones by one run of draws, in order; the small ones on lattices, each place its own (`SmallFacts::at`), so that a tile asks only for those near it.
- Its sea: the lowest land filled to its share. Its continents' insides worn down towards it (`lowered`), its coasts filled by what its land sends down (`shelves_of`), its sea then as its history left it, higher or lower; its ranges cut near their snow line.
- A crater as a cell too wide for it sees it: a smooth dip that holds as much (`crater_seen`).

## What is modular

A regime: its volcanoes in `big_volcanoes`, its lattices in `Lattice::of`, its ages in `crater_world`. What plates make where they meet: `Here::makes`, and `Meet`.

## What must hold

- All of it is today's, through the map: `the_maps_are_today_s`.
- Land is worn, never raised nor drowned by it, and higher land stays higher: `land_is_worn_never_raised_nor_drowned`.
- What a crater holds, written as a number, is its shape summed: `the_craters_hold_what_is_written`.

## Why so

- `Sea::settle` reads the land from its sea's level now, where `shores` reads it from the one it was worn down to: so does today's game, and the two differ on a world whose sea has risen or fallen since.
- A square of a length is `x * x` in `ShelfFacts::edge` (1.3 million of them at 96 cells), `pow(x, 2.0)` elsewhere, as the recipe has it: to the bit the same here.

## Cost

Of the map's 360 ms alone: its plates 63, its land and volcanoes 33, its sea 22, its live volcanoes some 90 (half a million places of its lattices asked).

## State

Works. **Fires**: `map/fire.rs` draws them all: which volcanoes live (`live_fire`), their flows and ash (`Drawn`), their hot springs, one at most each, on a share of them (`SPRING_AT.share`: 0.6, so at most 1.67 times as many). Read by `lava.rs` (a gate keeps off them, so gates move with them) and by `patch/fires.rs` (the ground, what grows, what is painted). Of today's `fire.ts`: which volcanoes live, where their springs lie, and whether a place is off their lava, ash and springs (`lava.rs`, for the gate's place). How thick their lava is, how old, what is painted there, is the card's too: a rule of land, to come, and `lava.rs` then goes into it. Same for how bright a far disc's young craters are (`discFresh`).
