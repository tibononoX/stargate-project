# Star systems

## Job

The stars a seed has, the planets and moons round them, where each is at a moment, where it stands in the gate's sky, what comes next (an eclipse, a full moon, a rise); Earth's own system as it really is.
**Not its job**: the gate's world itself ([what a seed is](a-seeds-world.md)); what a star looks like, its flares ([a sun's face](a-suns-face.md)); drawing any of it ([sky and air](sky-and-air.md)).

## Owns

- `rules/src/stars.rs`
- `rules/src/system.rs`
- `rules/src/giant.rs`
- `rules/src/moons.rs`
- `rules/src/bodies.rs`
- `rules/src/names.rs`
- `rules/src/orbits.rs`
- `rules/src/bodies_ahead.rs`
- `rules/src/sky.rs`
- `rules/src/solar.rs`
- `rules/src/solar_bodies.rs`
- `rules/src/ephemeris.rs`
- `rules/src/vec3.rs`
- `rules/tests/more.rs`
- `rules/tests/orbits.rs`

 The orbits' shapes (`orbits`): `orbits_of`, `Orbits`, `Lie`, `ahead_of_even`, `nearest_season`, `axis_round`, `around_both_oval`; today's flat ones for the tests held to today's, `flat_orbits`, `system_bodies_as_today`.**Door**: what its bodies are called (`names`; docs/STAR_NAMES.md): `star_of`, `sector_of`, `gate_world`, `body`, `place`; `star_system`, `planet_body`, `giant::planet_giant`, `giant::rolled_orbit` (before its world is known), `giant::moon_round`, `space_weather`, `tidal_lock`; `SpaceWeather::slot` and `from_its_star` (each `Storm` its star sends: when, how long, how strong; a flare is told from it); `system_bodies` and what it gives, `SystemBodies` (`by_id`, `gate`, `places`, `places_in`, `round_of`: a world's eccentricity and nearest season, for its climate; `today_s`: laid as today's), each `SystemBody` with its `facing` and its `BodyOrbit`; `GateSky`, `sky_of`; `next_eclipse`, `next_horizon`, `next_nearest`, `next_full`, `in_shadow`; `planet_giant`, `giant_atmosphere`, `giant_color`; `system_sky`, `system_motion`; `neighbour_world`, `neighbour_moons`; `solar_system`, `earth_environment`, `nearest_season` (when a planet of the Sun is nearest it).

Door sum: `72abecd6`

## In and out

In: an environment and its seed; the server's ms. Out: AU from the system's middle, x and y in the plane the planets go round in, z its north; degrees in the gate's sky; km for what is near. Any thread.

## How it is built

- `Lit` places the planet: where its stars give it the light it was told, never within their tearing tides nor too near two suns. Then its body, its neighbours by a ratio, the far stars moved off until all keep their ways.
- `system_motion` is the one clock of the sky and of the map: both read it, so they agree.
- `orbits_of` draws every seeded orbit's shape and lie by one rule (stream 2014; docs/planet-plan/03-orbits.md), in the gate's world's plane; a body's angle round from the clock, less where its nearest point lies, is its even pace round its ellipse; Kepler's equation (`ahead_of_even`) puts it where it is, quicker near its sun, the gate's world's sun too (`Sunward`). One locked to its sun goes round on a circle. A neighbour's pole leans from its own orbit's plane.
- A body's way round (`Way`) and how it turns (`Facing`) hold all they need: no body looks another up. The gate's world round a giant is put where that giant stands in its sky. As far as its days take it by Kepler's law (`giant::moon_round`), and the giant as wide in its sky as it is from there (docs/planet-plan/03-orbits.md).
- `GateSky` works a moment's sky out once for all the bodies asked of it: its sun, planets and other suns from their bodies' places in the frame the scene's sky has (`heavens`), so the card and the scene agree; for bodies laid as today's (`today_s`), today's flat sky (`system_sky`).

## What is modular

- A kind of star: a name in `StellarKind`, its own draws beside the others', how often in the list of kinds.
- A giant set by hand, or a system's stars: in the `Environment`. One placed by hand in a viewer: in `StarSystem::giant`, before `system_bodies`.

## What must hold

- A giant's width in its moon's sky is its radius over how far its moon goes round it: `a_giant_is_as_wide_in_its_moon_s_sky_as_its_orbit_has_it`.
- Systems and bodies of a thousand seeds are today's, and their sky: `a_seeds_facts_are_today_s`, `its_sky_is_today_s`.
- Where every body is, how it faces, what it does next, 300 seeds; systems set by hand: `the_rest_of_a_seed_is_today_s`.
- Earth's, its planets and their 25 moons: `earth_is_today_s`.
- The orbits follow their rule, neighbours never cross, a close pair keeps its planets: `their_shapes_follow_the_rule`; each body on its ellipse, the gate's world where its clock has it: `bodies_go_round_on_their_orbits`; a world's nearest season the one its sky walks round to: `the_climate_reads_the_sky_s_year`; the Earth's: `the_earth_is_nearest_the_sun_in_its_northern_winter`; Kepler's equation, its pace: `kepler_s_equation_holds`; the gate's world's calendar's sun its sky's, a world locked to its sun on a circle: `the_calendar_s_sun_is_the_sky_s`; the card's sky the scene's: `the_gate_s_card_is_the_scene_s_sky`.

## Why so

- `sums::power` in place of `pow` where a planet goes round for a million years, or a light is rounded to three figures at a half: the cube of a distance is there the very number today's is. Elsewhere libm's, seven times as fast.
- **Orbits oval and tilted** (2026-12-22, the owner: true scale's orbits "not inclined at all"): every seeded planet's and close pair's were round and in one plane, today's. The tests held to today's answers read the bodies laid flat as today's were (`system_bodies_as_today`), so all the rest they check (eclipses, the next nearest, the sky's places) is still held to the TypeScript's; the orbits have tests of their own.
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
