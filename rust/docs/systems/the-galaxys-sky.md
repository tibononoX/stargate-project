# The galaxy's sky

## Job

Where in the galaxy a system is, by its gate's address, and its night sky from there: the same stars for every world, each as bright as it is from there, the Milky Way's light, the other galaxies.
**Not its job**: drawing them ([sky and air](sky-and-air.md)); which addresses have a gate.

## Owns

- `rules/src/galaxy/mod.rs`
- `rules/src/galaxy/place.rs`
- `rules/src/galaxy/region.rs`
- `rules/src/galaxy/seen.rs`
- `rules/src/galaxy/stars.rs`
- `rules/src/galaxy/milky.rs`
- `rules/src/galaxy/galaxies.rs`
- `rules/src/galaxy/sky.rs`
- `tools/today/galaxy.ts`

**Door**: `Galaxy` (`new`, `place_of_seed`, `place_of`, `stars_at`, `suns`, `region`: which of its 24 sectors a place is in); `sector_named`, `constellation`: the one a place is seen in from Earth (docs/STAR_NAMES.md); `galaxy_sky`, `GalaxySky`, `GalaxySeen`; `stars_from`, `star_cells`, `milky_from`, `galaxies_from`, `galaxy_turn`; `STAR_CELLS`, `MILKY`, `MILKY_LOG`.

Door sum: `061ab619`

## In and out

In: a seed. Out: `GalaxySky`: one picture of bytes (the stars' cells, six faces of a cube side by side; under them the Milky Way's rows), the turn from the galaxy's ways to the system's, the galaxies in the system's ways. Light years, the galaxy's middle 0. Any thread; made once for a system and kept by who shows it.

## How it is built

- Space is cut in cubes; each has stars by the galaxy's density there, drawn from a seed of its own. So a star is there for all who are near enough to see it. Each kind is looked for as far as it could be seen.
- A cell of the picture keeps its brightest star: where in it, its magnitude, its colour.
- `chart.f64` is the gate system's calibration (its signals' delays, how its space spreads over the galaxy), `suns.f64` the suns of the 182 worlds the show names. Both are written from today's by `tools/today/galaxy.ts`.

## What is modular

A kind of star: a line of `KINDS`. A galaxy: a line of `OTHERS`.

## What must hold

- The places of 1,200 gates are today's; three skies to the byte, 777,600 of stars and the Milky Way's: `a_system_s_night_is_today_s`.
- Earth, the one world of the book with no sun among the show's, is where its address puts it, on the Sun's own ring: `earth_is_where_its_address_is`; each of the book's has a place: `every_world_of_the_book_has_a_place`.

## Why so

- The calibration is read, not made: making it needs every world the show names, its powers and their homes, which the galaxy's map will bring.
- The other galaxies are a quarter turn off the stars, as today's are (`galaxies.ts` `frameOf` gives our own galaxy a frame that is not its own ways). Kept, to be today's sky.

## Cost

2026-12-17, one core: 0.6 to 1.0 s a sky, off to the side; a `Galaxy` 44 µs, some 60 KB.

## State

Works. A system of another galaxy has none yet: today names no such world.
