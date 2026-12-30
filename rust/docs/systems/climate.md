# Climate

## Job

A world's year, cell by cell: its warmth, its rain, its seasons, its driest moment, what its sun could evaporate, its class (Köppen's).
**Not its job**: the weather of a moment ([what a seed is](a-seeds-world.md)); what grows there (the covers, to come).

## Owns

- `world/src/map/climate.rs`
- `world/src/map/warmth.rs`
- `world/src/map/currents.rs`
- `world/src/map/year.rs`
- `world/tests/earth/main.rs`
- `world/tests/earth/given.rs`
- `world/tests/earth/score.rs`
- `world/tests/earth/picture.rs`
- `world/tests/earth/solar.rs`
- `world/tests/earth/weather.rs`

**Door**: `climate`: `swings_in`, `sunward_of`, `today_s_round` (for what is held to today's alone), `real_orbit` (a planet of the Sun's), `past_noon`, `edge_of`, `Winds`, `Bands`, `jet_at`, `Koppen`, `MOMENTS`; `Climate::table`, what the weather keeps of it; `year`'s `climate_of` is the map's, and the Earth's check's, which gives it a land whole (its door through `map`'s, with `warmth`'s `years_by_latitude`).

Door sum: `4d45d1c4`

## In and out

In (`ClimateFacts`): the cells' heights, its oceans, its warmth by latitude, its tilt, year, spin, air and sunlight. Out (`Climate`): °C, m a year, each cell's four moments' warmth and rain, and four numbers a cell for the land's rules: how much warmer its warmest moment is than its year, what its rain's season adds to its dry edge (m), its driest moment's share, its belts' rain.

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

- It is what it was, through the map's lists: `every_list_is_as_it_was_by_its_sum` (one locked world among them, 66).
- The Earth has its tropics at 30°, one jet, its winds, its year's swing: `the_earth_has_its_tropics_and_its_jet`.
- Given the Earth's real heights and seas, orbit, tilt and sun, its classes are as near the real Earth's as first measured, or nearer:
  `the_earth_s_climate_against_the_real_one` (`world/tests/earth`, its data `world/tests/given/earth` made by `scripts/earth`; its score and what
  each pass gets wrong: docs/terrain/4.10-the-earth-check.md at the root of the repository). It prints the score; its pictures go to `out/earth/`.
  Its sunlight is the Sun's light over its distance squared, its orbit the Earth's real one (`real_orbit`).
- The solar system's bodies with air are each within 8 °C of their real mean by the air's rule: `the_solar_system_s_warmth` (the owner's
  benchmark, 2026-12-22). In the same test Mars on its real land (MOLA's, `world/tests/given/mars`), its heights over its areoid, is within
  8 °C of its real mean by the map, its heights over its lowest place as the map has a dry world's (it was 23 °C too cold before fix 6).
- A dry world's air has its pressure at its mean ground, whatever its heights' zero; land under it is warmer (`ground_of`,
  `ClimateFacts::ground`, `high`): `a_dry_world_s_air_stands_on_its_mean_ground`.

## Why so

- A sweep is worked out where it is asked, the four of a coast kept with it (`Coast`): today's kept all of them by their way, in a list a cell.
- The rings are all made at once, 721 of them: each cell then reads without waiting.
- An ocean's sides are read along nine latitudes round a place, and where two winds or two halves meet they give way by degrees: along its own latitude alone the rain ended in lines (docs/terrain/4.10, "The rain's lines", 2026-12-29).
- A land's winter half keeps only 0.55 of its sun's swing where its world has the Earth's sea and air, an ice sheet's summer half 0.35
  (`HELD`, fix 2 of docs/terrain/4.10, 2026-12-22): the swing alike both ways left the Earth's land winters 5.9 °C too cold, its ice sheets'
  summers 18 too warm. A dry world, or one of thin air, keeps its whole winter: `a_land_s_winter_is_held_by_its_sea_s_air`.
- Under a subtropical high, a land beyond its coasts' reach is on the high's dry side, and a continent's east coast takes the sea's air of its
  west flank 2.5 times; the belts bend 5° by the seed, the Earth's own wander (`HIGHS`, `BENDS_BY`; fix 3 of docs/terrain/4.10, 2026-12-22).
- A sea swings half as much under its jets, where the westerlies mix its water deep (`SEAS.mixed`; fix 4 of docs/terrain/4.10, 2026-12-22:
  the Southern Ocean at 55° froze in winter).
- A planet of the Sun goes round on its real orbit (its eccentricity from the ephemeris, its nearest approach in its season, `nearest_season`;
  `real_orbit`, the Earth's check); a seed's world as its system's bodies go round (below); the map is told which (`MapOrbit::round`).
- **Its orbit its system's** (2026-12-22, with the orbits made oval and tilted, docs/planet-plan/03-orbits.md): the map drew its own eccentricity and nearest season (`orbit_of`, stream 2014), which no sky showed; it reads its world's body now. Every world's climate moved by it. What is held to today's maps is given today's draw (`today_s_round`, `Facts::orbits`).
- What today's climate tells and nothing but its viewer's panels reads (its aridity, its clouds, its contrast, its belts by latitude alone) is not moved.

## Cost

96 ms of the map's 360 alone, 22 with the pool.

## State

Works.
