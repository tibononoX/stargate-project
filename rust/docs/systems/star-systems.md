# Star systems

## Job

The stars a seed has, the planets and moons round them, where each is at a moment, where it stands in the gate's sky, what comes next (an eclipse, a full moon, a rise); Earth's own system as it really is.
**Not its job**: the gate's world itself ([what a seed is](a-seeds-world.md)); drawing any of it ([sky and air](sky-and-air.md)).

## Owns

- `rules/src/stars.rs`
- `rules/src/system.rs`
- `rules/src/giant.rs`
- `rules/src/moons.rs`
- `rules/src/bodies.rs`
- `rules/src/bodies_ahead.rs`
- `rules/src/sky.rs`
- `rules/src/solar.rs`
- `rules/src/solar_bodies.rs`
- `rules/src/ephemeris.rs`
- `rules/src/vec3.rs`
- `rules/tests/more.rs`

**Door**: `star_system`, `planet_body`, `space_weather`, `tidal_lock`; `system_bodies` and what it gives, `SystemBodies` (`by_id`, `gate`, `places`, `places_in`), each `SystemBody` with its `facing` and its `BodyOrbit`; `GateSky`, `sky_of`; `next_eclipse`, `next_horizon`, `next_nearest`, `next_full`, `in_shadow`; `planet_giant`, `giant_atmosphere`, `giant_color`; `system_sky`, `system_motion`; `neighbour_world`, `neighbour_moons`; `solar_system`, `earth_environment`, `nearest_season` (when a planet of the Sun is nearest it).

Door sum: `9dc87f06`

## In and out

In: an environment and its seed; the server's ms. Out: AU from the system's middle, x and y in the plane the planets go round in, z its north; degrees in the gate's sky; km for what is near. Any thread.

## How it is built

- `Lit` places the planet: where its stars give it the light it was told, never within their tearing tides nor too near two suns. Then its body, its neighbours by a ratio, the far stars moved off until all keep their ways.
- `system_motion` is the one clock of the sky and of the map: both read it, so they agree.
- A body's way round (`Way`) and how it turns (`Facing`) hold all they need: no body looks another up. The gate's world round a giant is put where that giant stands in its sky.
- `GateSky` works a moment's sky out once for all the bodies asked of it.

## What is modular

- A kind of star: a name in `StellarKind`, its own draws beside the others', how often in the list of kinds.
- A giant set by hand, or a system's stars: in the `Environment`. One placed by hand in a viewer: in `StarSystem::giant`, before `system_bodies`.

## What must hold

- Systems and bodies of a thousand seeds are today's, and their sky: `a_seeds_facts_are_today_s`, `its_sky_is_today_s`.
- Where every body is, how it faces, what it does next, 300 seeds; systems set by hand: `the_rest_of_a_seed_is_today_s`.
- Earth's, its planets and their 25 moons: `earth_is_today_s`.

## Why so

- `sums::power` in place of `pow` where a planet goes round for a million years, or a light is rounded to three figures at a half: the cube of a distance is there the very number today's is. Elsewhere libm's, seven times as fast.
- Closures of today's are enums: a body can be copied, compared, and sent to another thread.
- **Left today's game on purpose** (2026-12-22, the owner through the Optimization session: "The only planets that needs to be fixed are solar
  system's ones, we can use them as a benchmark"): the air's warmth (`surface_temperature`, a-seeds-world) fitted on the Earth, Mars, Venus and Titan under the Sun's light at their
  real distances, and the fall of `gate_temperature` on the Earth's sea (docs/terrain/4.10-the-earth-check.md at the root). A seeded world draws
  its warmth and solves its sunlight from it: its sunlight, its distance and all that follows (its bodies' orbits, its sky, its weather) moved. The
  tests hold the Rust's own since, where it differs (`given/ours`; rust/docs/recipes/leaving-todays-game.md).

## Cost

2026-12-17, one core: a system 22 µs, its bodies 46; all its places at a moment 6 µs; the gate's sky, every body, 19; the next eclipse looked for over six days 58 on average.

## State

Works.
