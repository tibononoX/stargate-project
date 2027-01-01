# A sheet of the weather

A world's weather drawn with no game and no card: what weather 2a's shapes are judged on ([weather](../systems/weather-and-ground.md)).

1. Build it, in a turn: `cargo build --profile live -p world --example weather`.
2. Ask it: `weather <seed> <what> <file.png> ...`, a day being 24 hours of its time since the epoch (20,000 will do), places as the game's `go` has them, `lines` at the end for the fronts (blue cold, red warm) and the pressure, a line each 8 hPa:
   - `sheet x.png 20000 24 50 0`: six moments 24 hours apart, seen from over 50° N, 0° E (a number more, `0.15`: so much of its half alone, for one cyclone): do they read as commas, their tails toward the equator, turning with the hemisphere?
   - `map x.png 20000`: the whole map at one moment; `year x.png 20000`: twelve of its year.
   - `climate x.png`: what its climate gives it, twelve maps, four a row: heights, the year's warmth and rain, classes; warmth in July, rain in January and July, July's thirst; low, middle, high clouds and towers over the year. A straight line along a latitude is a fault of the map's.
   - `find low 20000 45`: when next a low of 45 hPa, and where; `find cyclone 20000 50`; `find block 20000`.
3. Change the shape: `world/rules/weather.wgsl` `low_`, `frontAt_` with `systems/shape.rs`; look again; then `cargo test --profile live -p world --test systems`, which counts them over ten years.
4. On the card: `WEATHER_PICTURE=<file> cargo test --profile live -p desk --test weather_map` writes its own map of the same.
