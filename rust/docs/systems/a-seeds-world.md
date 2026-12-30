# What a seed is

## Job

From a seed alone, or from what a hand set over it: a gate's world. Its biome, its air, its warmth, its day and its year, its rock, how its crust moves, its water, its long history, why nobody could live there.
**Not its job**: the stars and worlds round it ([star systems](star-systems.md)); its [weather](weather-and-ground.md); its land, cell by cell ([a planet's map](a-planets-map.md)).

## Owns

- `rules/src/lib.rs`
- `rules/src/environment.rs`
- `rules/src/environment/*`
- `rules/src/calendar.rs`
- `rules/src/geology.rs`
- `rules/src/history.rs`
- `rules/src/limits.rs`
- `rules/tests/facts.rs`
- `rules/tests/common/mod.rs`

**Door**: `limits::livable` (whether a person can live by its gate: where [a player begins](window-and-devices.md)); `environment`: `seeded_planet`, `resolve_environment`, `rock_of`, `variant_of`, `surface_temperature`, `gate_temperature`, `normalized_gases`, `sky_clock`; `calendar`: `year_of`, `season_at`, `season_turn`, `seasonal_temperature`, `tidal_heat`; `geology`: `globe_land`, `spin_of`, `moon_days`, `regime_of`, `water_layer`; `history`: `history_of`, `raisers_in`; `limits`: `gate_survival`, `saturation`.

Door sum: `04a16a35`

## In and out

In: a seed, or an `Environment` (what a planet is told by: what is missing in it is its seed's); for what moves, the server's ms. Out: plain values, 64 bits, each with its unit beside it. Any thread; nothing is kept.

## How it is built

`seeded_planet`, in this order: its stars; whether it is hostile round them, or an Io under its giant's tides; its biome, one that light suits; its air, its light solved to bring that air to its biome's warmth, its day, its moons; whether one face is always to its star; whether a cave of it is frozen.
Each rule draws on a stream of its own, its draws in today's order, those thrown away too.

- What today's keeps between two calls is worked out again: 20 µs. Who needs a world's system, its year or its giant many times keeps it: the modules take it where that pays (`raisers_in`, `storm_power_under`).
- `planet_body`, and so `rock_of`, work a whole star system out.

## What is modular

- A biome: a name in `Biome`, then every `match` the compiler stops at: its looks, its rocks, its air, its suited stars, its swing, its weather, its colours; how often a gate's world is one, in `seeded.rs`.
- Anything new drawn from a seed: a salt no rule has, or every world after it moves.

## What must hold

- A thousand seeds' worlds, systems, bodies, lands, tides and years are today's, name by name, or the Rust's own where it left today's (below): `a_seeds_facts_are_today_s`.
- At three moments of each, its clock, its season, its warmth and every body of its sky: `its_sky_is_today_s`.
- Worlds set by hand, histories, rocks and looks, 300 seeds: `the_rest_of_a_seed_is_today_s`.

## Why so

Moved from today's TypeScript as it is, not bettered: a difference would hide a fault. A giant's, a moon's and a season's rules call one another there too.

- **Left today's game on purpose** (2026-12-22, the owner through the Optimization session: "The only planets that needs to be fixed are solar
  system's ones, we can use them as a benchmark"): `surface_temperature` fitted on the Earth, Mars, Venus and Titan under the Sun's light at their
  real distances, and the fall of `gate_temperature` on the Earth's sea (docs/terrain/4.10-the-earth-check.md at the root). A seeded world draws
  its warmth and solves its sunlight from it: its sunlight, its distance and all that follows (its bodies' orbits, its sky, its weather) moved. The
  tests hold the Rust's own since, where it differs (`given/ours`; rust/docs/recipes/leaving-todays-game.md).

But a year that is told its orbit (`Year::round`, 2026-12-22, docs/planet-plan/03-orbits.md) counts its phase at Kepler's pace, the sun's true place along it; none told, (0, 0), evenly as today's: `year_of` tells none, the sky and other worlds' years do.

Left in today's game: words for people, what a form may send, the show's worlds (their addresses, their built places), biomes told from old colours, what only the editor asks (`worldLimits`, realism's notes).

## Cost

2026-12-17, one core: all the facts of a seed 0.11 ms; its world 21 µs, its star system 22, its bodies 46.

## State

Works. All to `LAST_PLACES` but how far a body stands from its sun: an arc whose cosine is near 1, 1e-10 of a degree.
