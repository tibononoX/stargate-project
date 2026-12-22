# Climate

## Job

A world's year, cell by cell: its warmth, its rain, its seasons, its driest moment, what its sun could evaporate, its class (Köppen's).
**Not its job**: the weather of a moment ([what a seed is](a-seeds-world.md)); what grows there (the covers, to come).

## Owns

- `world/src/map/climate.rs`
- `world/src/map/warmth.rs`
- `world/src/map/currents.rs`
- `world/src/map/year.rs`

**Door**: `climate`: `swings_in`, `sunward_of`, `today_s_round` (for what is held to today's alone), `past_noon`, `edge_of`, `Winds`, `Bands`, `jet_at`, `Koppen`; `year`'s `climate_of` is the map's alone.

Door sum: `88a0d7c0`

## In and out

In (`ClimateFacts`): the cells' heights, its oceans, its warmth by latitude, its tilt, year, spin, air and sunlight. Out (`Climate`): °C, m a year, and four numbers a cell for the land's rules: how much warmer its warmest moment is than its year, what its rain's season adds to its dry edge (m), its driest moment's share, its belts' rain.

## How it is built

A fixed number of passes at four moments of the year, nothing iterated until it settles:

1. Sunlight by latitude, tilt and orbit: its eccentricity and nearest season its system's (`MapOrbit::round`, from `SystemBodies::round_of`). The year's warmth by latitude (`Warmths`), from what its air makes it, its spin, its sea.
2. Winds and belts from its spin: trades, westerlies under its jets, polar easterlies; the rain belt follows the sun, over land further than over sea, and bends along its way.
3. Each cell of land sweeps back along its wind for its sea (`Skies::sweep`): how far, how high what is between.
4. The sea's currents: which side of its ocean a cell lies on, read off rings along each quarter of a degree; warm and cold coasts, fog, mild west coasts.
5. Warmth at each moment, by how far inland and how long the year is; rain by its belts, carried inland as far as its forests send it on, lost over ranges.
6. Ice's white in one step, cyclones, then the year's numbers and its class.

A world with one face for ever to its sun goes by how high that sun stands in place of its latitude: no belts, one storm under it.

## What is modular

A pass: between two others in `Seasons::new` or `moments`. A number: a constant at the head of its file, with what it is. A class: `koppen_of`, and who asks for it (`desert`, `dry`, `rotting`).

## What must hold

- It is today's, through the map's lists: `the_maps_are_today_s` (one locked world among them, 66).
- The Earth has its tropics at 30°, one jet, its winds, its year's swing: `the_earth_has_its_tropics_and_its_jet`.

## Why so

- A sweep is worked out where it is asked, the four of a coast kept with it (`Coast`): today's kept all of them by their way, in a list a cell.
- The rings are all made at once, 721 of them: each cell then reads without waiting.
- **Its orbit its system's** (2026-12-22, with the orbits made oval and tilted, docs/planet-plan/03-orbits.md): the map drew its own eccentricity and nearest season (`orbit_of`, stream 2014), which no sky showed; it reads its world's body now. Every world's climate moved by it. What is held to today's maps is given today's draw (`today_s_round`, `Facts::orbits`).
- What today's climate tells and nothing but its viewer's panels reads (its aridity, its clouds, its contrast, its belts by latitude alone) is not moved.

## Cost

96 ms of the map's 360 alone, 22 with the pool.

## State

Works.
