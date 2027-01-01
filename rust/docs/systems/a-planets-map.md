# A planet's map

## Job

From a world's own numbers, once: its map, six faces of 96 by 96 cells (some 120 km each), and its plan, all that its finer levels and the gate's place are worked out from.
**Not its job**: how its land is raised ([its plates and its sea](plates-and-sea.md)), its [climate](climate.md), its [water and rivers](water-and-rivers.md): it puts them in order; its finer levels ([its tiles](tiles-of-the-map.md)); the hills between its cells ([relief](relief.md)).

## Owns

- `world/src/map/mod.rs`
- `world/src/map/making.rs`
- `world/src/map/ways.rs`
- `world/src/map/crew.rs`
- `world/src/map/kit.rs`
- `world/src/map/wet.rs`
- `world/src/map/grain.rs`
- `world/src/map/graded.rs`
- `world/src/map/ice.rs`
- `world/tests/map.rs`
- `world/tests/graded.rs`

**Door**: `globe_plan`, `globe_steps` and `Stages` (the same map by the same steps, with what three of its steps leave that its end no longer has: its land before its sea wore it, its warmth before its climate, its land as its sea left it; the Ascended Editor's Planet Viewer's, 2026-12-22, agreed with rust-conversion), `gate_orbit`, `MapOrbit` (its `round`: the year its climate reads, its system's, a planet of the Sun's its real one); `GlobeMap`, `MapPlan` (its `weather`: what [the weather](weather-and-ground.md) reads of its climate), `small_facts`; the climate's own, for a land given whole (the Earth's check): `climate_of`, `ClimateFacts`, `Climate`, `years_by_latitude`, `ground_of` (where a dry world's air has its pressure); for who reads it, `ways`: `map_at`, `one_at`, `lake_at`, `aside`, `cell_of`, `face_way`, `way_face`, `neighbours_of`, `noise3`, `fbm`; for the rivers' valleys and the tiles' streams, `ice`: `line_of`, `fed_of`, `trough_of` (where the ice age's glaciers ran and how wide they left a valley), `hangs_by`, `over_floor`.

Door sum: `f5eb90a6`

## In and out

In: an environment, a seed, a body, its star's age (Gyr), the cells a face's side, what is read of its orbit, the pool if there is one. Out: `GlobeMap` (what is drawn and stood on) and `MapPlan`. Lists of numbers by cell: `(face * size + j) * size + i`.
A way is from the planet's middle, its axis up, 64 bits. Any thread; nothing is kept between two maps.

## How it is built

In this order, each step reading only those before (`globe_plan`). A small moon's map is the same, its land its shape alone ([its plates and its sea](plates-and-sea.md)), its sphere (`GlobeMap::radius_km`) at its lowest place:

1. Its cells, their neighbours (`Grid`); its plates and continents (`Crust`); its land as they, its volcanoes and its craters make it (`Raw`); the level that covers its share of sea.
2. Its warmth by latitude (`Warmths`); its land worn to its sea, its history, its shelves, its glaciers' work (`Sea`).
3. `Top`: its climate; its runoff, its rivers and lakes; where their rock settled; its canyons chosen; its quiet land brought down to its great rivers (`graded.rs`, rust-plan/25, ER1: `MapPlan::lowered`, m, a plane of its tiles' too), its canyons and mountains left standing; its past climates' marks; its valleys; its rivers' shapes; its loess.
   Where its glaciers came, and how wide a trough they left (`ice.rs`, rust-plan/25, ER4): over the ice age's snow line less their tongues' reach, by the land over that line that fed them; its rivers' valleys and its streams' both ask it.
4. `Told`: its water as it is drawn, its kit, its craters' numbers, its live volcanoes; which way its mountains lie (`grain.rs`, rust-plan/18, A6), a cell: the way its heights change the most over some 300 km round it, whatever made them, so that no belt's own lengths have to meet another's. Its tiles' streams go by it ([its tiles](tiles-of-the-map.md)).

What a world can have (`kit`): liquid water, plants, ice caps; on a dry world, over what its old high ground lies and under what its old seas' floors.

## What is modular

- A step: between two others in `globe_plan`, reading what those before told. What it adds for who draws is a field of `GlobeMap` or `MapPlan`.
- A loop over cells with no order between them: `Crew::fill`.
- Another planet of a system: `globe_plan` with its own `MapOrbit`.
- A step changed in `globe_plan` is changed in `globe_steps` the same (they run the same steps, one keeping copies): `globe_steps_are_globe_plan_s` fails otherwise.

## What must hold

- `globe_steps`' map and plan are `globe_plan`'s to the bit, on seven worlds: `globe_steps_are_globe_plan_s`.
- On the eight kept worlds at 32 cells, and 3000 at 96, every list is what it was, by its sum: `every_list_is_as_it_was_by_its_sum`; of one world (107) every list and number by its name: `a_world_kept_is_as_it_was`.
  What moves them on purpose keeps them again, `STARGATE_KEEP=1` (`given/map`, what moved since in `given/map/ours`).
- A map is the same whoever makes it, one thread or many: `a_map_is_the_same_whoever_makes_it`, `a_list_is_the_same_whoever_makes_it`.
- No land comes down under what its water runs to: `no_land_comes_down_under_what_its_water_runs_to`. A canyon keeps its land high: `a_canyon_keeps_its_land_high`. The map and its water tell the same ground: `the_map_and_its_water_tell_the_same_ground`.
- A belt lies along itself, a lone height and level land no way: `a_belt_lies_along_itself`.
- A way is back where it was, every cell has its neighbours: `a_way_is_back_where_it_was`, `every_cell_has_its_neighbours`.

## Why so

- Lengths by `long`, not by `sums::hypot`: it is `Math.hypot` step by step (the largest taken out, the rest summed with what is lost). libm's differs by a last bit on four numbers in ten: which cell is beside which hangs on it.
- Bits, not closeness, for the lists: so they came, and a choice on a hair (which way a stream runs) would hide in any tolerance. What differs by a last place is what `Math.pow` makes (a volcano's height): it tips nothing on these nine.
- The map's numbers set by hand in today's planet viewer (its warmth, its water, its ice ages) are not moved: they come with that tool.

## Cost

2026-12-17, seed 3000 at 96 cells a face, 8 cores, its star system worked out with it: 155 ms with the pool (14 threads asked), 360 alone; today's, in node, 2,200 once warm, 2,800 the first time. At 32 cells: 40 to 220 ms alone, 80 with the pool for seed 3000 (today's 700).
Alone: its climate 96 ms, its live volcanoes looked for over all its arcs some 90, its plates 63. Told by `a_map_is_the_same_whoever_makes_it` (with `--nocapture`).

## State

Works. Its finer levels are made from it: [its tiles](tiles-of-the-map.md).
