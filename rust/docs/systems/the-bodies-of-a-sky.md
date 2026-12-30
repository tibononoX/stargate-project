# The bodies of a sky

## Job

Where the sun, the moons, the giant, the other suns and planets are at a moment as seen from a place of any world of a system, and what each is as it shines: its face, its ground, its phase, what hides it.
**Not its job**: what the system is and where its bodies go ([star systems](star-systems.md)); what light they send down ([a sky at an hour](a-sky-at-an-hour.md)).

## Owns

- `rules/src/heavens/mod.rs`
- `rules/src/heavens/shine.rs`
- `rules/src/heavens/now.rs`
- `rules/src/heavens/reflects.rs`
- `rules/src/heavens/giant_face.rs`

**Door**: `SkySystem` (`of`, `at`, `body_of`: a planet's place on the map by its place among the planets, `sun`: the star it goes round, there), `Seat`, `Heavens`, `MoonNow`, `SunNow`, `PlanetNow`, `GiantNow`, `Round`, `WayRound` (`SkySystem::way_round`: a body's own way, laid through where it is), `gate_basis`; `GiantFace`, `giant_face`, `giant_albedo`; `moon_phase`, `lambert_phase`, `albedo_of`, `law_of`, `planetshine`, `Shine` (`of_ground`, `of_ball`, `with`, `times`, `told`) and `ShineTold` (what a lit ball sends to a place: a colour, a way, how wide), `planet_over`, `planet_albedo`, `Veil`; `covered`, `seen_middle`, `sun_on_moon`, `lit_share`, `apart`, `hill_of`, `laplace_axis`.

Door sum: `6fd7d533`

## In and out

In: a system's bodies and which of them one is on (`Seat`), once; then the server's ms, a latitude (degrees), how far the view is turned from facing the equator and how far east of the prime meridian (radians). Out: `Heavens`, ways and m in the land's frame there: x right, y up, z back, from the world's middle. Any thread.
**It lives**: a `SkySystem` as long as its world. A `Heavens` is kept and filled again: once it has held a system's bodies it asks for no memory.

## How it is built

- The stars stay still; the land turns. `at` finds the land's three ways in the system's frame, then tells every body in them.
- The gate's world's moons go round as its sky has always had them, each on a plane of its own: between its equator's and its orbit's, a few degrees off. Seen from another world they are there too.
- A moon's face is to what it goes round. All moons are one list, each with what it goes `Round`.
- `shine.rs`: what a ball lit from afar sends to a place out from it, summed over 448 places of the face it shows there.

## What is modular

A moon's ground: its line in `measured`. A giant's kind: its line in `giant_albedo`, its clouds' in `giant_air_of`.

## What must hold

- From a gate, every other planet and four moons of 64 systems, 708 skies: every number is today's: `the_sky_s_bodies_are_where_today_s_are`.
- What a disc hides of another, 400 cases: `what_hides_what_is_today_s`.

## Why so

Bodies are told by their place in the system's map, not by name: no text is made or compared in a beat.

## Cost

2026-12-17, one core, seed 3000: a sky 3.5 µs; a `SkySystem` 12, after its system's bodies' 95.

## State

Works.
