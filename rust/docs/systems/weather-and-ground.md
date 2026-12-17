# Weather and wet ground

## Job

The weather at a gate at a moment (clouds, what falls, fog, warmth), its wind and gusts, its lightning, and what lies on its ground. The same for every player, from the seed and the time alone.
**Not its job**: its climate over the planet ([climate](climate.md)); what it looks or sounds like.

## Owns

- `rules/src/weather.rs`
- `rules/src/weather/*`
- `rules/src/ground.rs`
- `rules/src/lightning.rs`

**Door**: `Skies` (`of`, `at`, `worked_out`, `between`, `shown`, `round`), `weather_at`, `climate`, `storm_power`, `local_temperature`; `wind_at`, `gust_factor`, `squalls_between`; `ground_since`, `ground_wetness`, `ground_after`; `storm_flashes`, `flashes_of`, `lightning_at`.

Door sum: `abd7e1f1`

## In and out

In: an environment, its seed, the server's ms. Out: a `Weather` (parts from 0 to 1, °C), a `Wind` (m/s, radians in the gate's view), a `Ground`, flashes. Any thread.

## How it is built

- Four waves pass over, a planet's own; their sum, made even, is how severe a moment is. The biome's climate, in its season, cuts that into clear, cloud, rain, storm; fog, dust, mist and ash have dice of their own in fair weather.
- It is worked out every half minute and drawn between by a curve through four. `Skies` holds what never changes of a world. At each frame: keep the four of `worked_out`, ask `between`.
- The ground is followed 24 steps a spell, from a bare one ten spells back. Keep the `Lying` that `ground_since` gives: the next call follows only what is new.

## What is modular

A weather: a name in `WeatherKind`, its parts in `parts_of`, how often in `climates`, what the air makes of it in `allowed`. A gust or a flash draws by its own slot of time.

## What must hold

- Climates, storms and, at three moments, weather, warmth, wind and gusts of a thousand seeds are today's: `its_weather_is_today_s`.
- Ground, squalls, flashes and weathers asked for, 300 seeds: `its_ground_and_its_storms_are_today_s`.
- The table that makes the waves even is their own sums: `the_knots_are_the_waves_sums`.

## Why so

Today's keeps the weather it worked out in the module; here who asks keeps it. The table is 80,000 sines, worked out once and written down.

## Cost

2026-12-17, one core: a `Skies` 14 µs; the weather all anew 70, between four kept 0.6; a wind 0.9; the ground from a bare one 1.07 ms: never at a frame.

## State

Works.
