# Other worlds of a system

## Job

Another planet of a gate's star system, or a moon, as a world of its own: its seed, its environment, its body, what its map reads of its system; true to what the system says of it.
**Not its job**: what the system is ([star systems](star-systems.md)); making the world ([worlds](worlds.md)); what it looks like from another.

## Owns

- `world/src/other_world.rs`
- `world/tests/bodies.rs`

**Door**: `Which` (`gate`, `named`), `Body`, `MoonId`; `world_of`, `world_of_planet`, `own_moon`, `OwnWorld`; `system_of_planet`, `way_on_planet`, `lat_lon_on_planet`; `neighbour_seed`, `moon_seed`.

Door sum: `1a753925`

## In and out

In: a gate's environment, its star system and its seed, and which body. Out: an `OwnWorld`, as any gate's world is told, or none (a giant, the gate's own, one that is not there). Any thread; nothing is kept.
**Two seeds**: `Which::seed` is the gate's, the system's: its stars, its sky, who lives by which light. `OwnWorld::seed` is the body's: its land, its colours, its forms, its weather, where one comes down, its prime meridian.

## How it is built

- A planet: its air, its size, its mass, its day are the system's; its biome is drawn by that air and its warmth, as a gate's is for its own. One that always faces its star has its sun over its equator, at its prime meridian.
- A moon: its ground by its surface (rock, dark, ice, sulphur, haze); its day one round of its planet, its year its planet's; no tides of its own.
- A world that has no gate is placed as if it had, on a place drawn by its own seed; or where one comes down (`Worlds::ask_at`, `Stand::Landing`), whatever the ground.

## What is modular

A body more: a name in `Body`, what makes its `OwnWorld` in `world_of`. `Worlds`, the map, the numbers read `Facts` and know no difference.

## What must hold

- Every planet and moon of 60 systems and more is today's, name by name: `what_a_body_is_is_today_s`.
- Of six (three moons, a rock, a Titan, a lava; a frozen, a dusty, a burning planet), every list of their maps to the bit: `a_body_s_map_is_today_s`.
- Their place, drawn or told, is what it was (the Rust's own answers, kept, since the mountains of 2026-12-23), and, where today's answers are written out, their block of numbers to the byte: `one_comes_down_on_a_body_where_it_did`.
- Bodies of one seed are worlds apart, to `Worlds` and to who reads their ground: `bodies_of_one_system_are_told_apart`.

## Why so

A moon is told by numbers, not by its name on the map: `Which` is then copied and compared at each beat. The name is today's address, read by `Which::named`.

Under 300 km of radius a moon is a rock (phase 9a, 2026-12-21: "Part of the one generator, why not?"): a world as any other, its land its shape alone ([its plates and its sea](plates-and-sea.md), `map::rock`). Flown to as any moon (`desk/src/switching.rs`: every moon a world).

## Cost

See [worlds](worlds.md): the same as a gate's. What a body is: the system's bodies worked out once, 0.1 ms.

## State

Works.
