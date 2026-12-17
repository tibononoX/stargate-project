# The air's light

## Job

What a world's air does to its star's light: what each part of it scatters and takes by height, how much is left anywhere, what the whole sky sends down to the land; its glow at night, its fog, its aurora; how bright its day is; how another planet's air looks from far off.
**Not its job**: where the bodies are ([the bodies of a sky](the-bodies-of-a-sky.md)); who shines on a world at an hour, and the cards' numbers ([a sky at an hour](a-sky-at-an-hour.md)).

## Owns

- `rules/src/light/mod.rs`
- `rules/src/light/atmosphere.rs`
- `rules/src/light/air.rs`
- `rules/src/light/sky_light.rs`
- `rules/src/light/planet_air.rs`
- `rules/src/light/aurora.rs`
- `rules/tests/skies.rs`

**Door**: `optics`, `star_color`, `night_glow`, `sky_exposure`, `night`, `overcast`; `air_layers`, `AirLayers`, `sun_left`, `sun_on_land`, `air_mass_table`; `mist_of`, `mist_at_eye`, `mist_veil`; `many_table`, `sky_light_at`, `SkyLight`; `PlanetAir`, `spread_of`, `reach_of`; `aurora_at`, `aurora_on_land`; `lum`, `reflects`, `SUN_CD`.

Door sum: `7cb9829c`

## In and out

In: an environment, and its body's scale height and radius, m. Out: numbers by colour (red, green, blue), light as a share of the star's or of the Sun's at Earth; heights and thicknesses in the planet's radius. Any thread; nothing is kept: who asks for a table each beat keeps it.

## How it is built

- `optics` says how much an air scatters and takes straight up. `air_layers` lays that over its height: its gas by its scale height, its dust low, its haze higher, its ozone and its glow each a layer.
- `sun_path` walks 80 steps to the star and adds up what is in the way. `air_mass_table` is that for every height of the star and of the place, as a card reads it.
- `sky_light_at` is the processor's own coarse table of the sky's light; a card makes a finer one, which `SkyLight` reads the same way.
- An aurora is its oval by its field and its stars' wind, its brightness by its strength; its light on the land is summed over the sky above.

## What is modular

A gas that scatters or takes light: its place in `SCATTER` and its `ABSORB_` row. A line of the aurora: a `Line`, and its share in `aurora_light`.

## What must hold

- For 60 seeds and more, every number is today's to its last places, the sky's light over eight worlds to one part in 10^10: `light_through_an_air_is_today_s`.

## Why so

An airless world has layers of a made-up height that hold nothing: divided by nothing, its whole view was black.

## Cost

2026-12-17, one core: a way to the star 8 µs; the table a card reads (256 by 64) 126 ms, so it can be made row by row (`air_mass_row`); the many times scattered light 230 ms; `sky_light_at` 4 ms; a planet's `spread_of` 0.3 ms; an aurora's light on the land 0.2 ms; the rest under 2 µs.

## State

Works.
