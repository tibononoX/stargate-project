# The air's light

## Job

What a world's air does to its star's light: what each part of it scatters and takes by height, how much is left anywhere, what the whole sky sends down to the land; its glow at night, its fog, its aurora; how bright its day is; how another planet's air looks from far off.
**Not its job**: where the bodies are ([the bodies of a sky](the-bodies-of-a-sky.md)); what a star is like itself ([a sun's face](a-suns-face.md)); who shines on a world at an hour, and the cards' numbers ([a sky at an hour](a-sky-at-an-hour.md)).

## Owns

- `rules/src/light/mod.rs`
- `rules/src/light/atmosphere.rs`
- `rules/src/light/air.rs`
- `rules/src/light/sky_light.rs`
- `rules/src/light/planet_air.rs`
- `rules/src/light/rim.rs`
- `rules/src/light/low_sun.rs`
- `world/rules/lowSun.wgsl`
- `rules/src/light/aurora.rs`
- `rules/tests/skies.rs`
- `rules/tests/air_from_above.rs`

**Door**: `rim`: `Rim` (its table for the card), `Turns` (`turn`, `leaves`, `edge`; `low_sun`: `path`, `left`, `on_land`, `on_ship`, `in_shadow`, `table`, and `low`: how much of the low sun's sum there is), `WIDE`, `HIGH`, `SUN_ROWS`, `MANY_ROWS`; `LAST_RIBBON` (how far the ribbons of an aurora go into its ring, km), `optics`, `star_color`, `night_glow`, `exposure_to` (how far an eye opens by day to a light of a colour, so strong), `sky_exposure`, `night`, `overcast`; `air_layers`, `AirLayers`, `sun_left`, `sun_on_land`, `air_mass_table`; `mist_of`, `mist_at_eye`, `mist_veil`; `many_table`, `sky_light_at`, `SkyLight`; `PlanetAir`, `Spread` (`of` an air, once; `over` a ground), `reach_of`; `aurora_at`, `aurora_on_land`; `lum`, `reflects`, `written`, `SUN_CD`.

Door sum: `242ad969`

## In and out

In: an environment, and its body's scale height and radius, m. Out: numbers by colour (red, green, blue), light as a share of the star's or of the Sun's at Earth; heights and thicknesses in the planet's radius. Any thread; nothing is kept: who asks for a table each beat keeps it.

## How it is built

- `optics` says how much an air scatters and takes straight up. `air_layers` lays that over its height: its gas by its scale height, its dust low, its haze higher, its ozone and its glow each a layer.
- `sun_path` walks 80 steps to the star and adds up what is in the way. `air_mass_table` is that for every height of the star and of the place, as a card reads it.
- `Rim::of` (`rim.rs`, since 2026-12-29; [the plan's part 11](../../../docs/rust-plan/15-the-new-light/11-the-sunrise-from-orbit.md)) is the same for the rim of the air seen from outside it, its sun low: by four wavelengths,
  turned into colours at the end, where all other air is by three taken for red, green and blue; the star's way bent by the air (the Earth's bend, by how much gas there is); what is scattered many times, its columns close
  together round the level; and the air's own numbers at the four, its ozone the Earth's true 300 Dobson units (`REAL`: the other air's has a third more). How far what is seen is turned on its way to an eye at each height, from the ground out to space (`Turns`; of `Sky::air_now`, the air its sky is drawn with, made again as that changes). One table, 64 by 114.
- **A low sun, from the ground** (`low_sun.rs`, `lowSun.wgsl`, since 2026-12-30; [part 12](../../../docs/rust-plan/15-the-new-light/12-sunrises-from-the-ground.md)): the same four wavelengths and the same table for the sky, the far land's air, the light on the land and the sun's
  own colour: all of it under 5 degrees, none from 15, so that full day is as it was. `Turns::in_shadow`: what an air bends into its world's shadow, on a moon there.
- `sky_light_at` is the processor's own coarse table of the sky's light; a card makes a finer one, which `SkyLight` reads the same way.
- An aurora is its oval by its field and its stars' wind, its brightness by its strength; its light on the land is summed over the sky above.

## What is modular

A gas that scatters or takes light: its place in `SCATTER` and its `ABSORB_` row. A line of the aurora: a `Line`, and its share in `aurora_light`.

## What must hold

- For 60 seeds and more, every number is today's to its last places, the sky's light over eight worlds to one part in 10^10: `light_through_an_air_is_today_s`.

- The Earth's air looked straight down through from over it, its star overhead, sends up 0.026, 0.051 and 0.110 of what a white ground would (red, green, blue), of which 0.015, 0.032 and 0.070 by one scattering, and lets 0.87, 0.83 and 0.74 through: what the Earth's does (some 0.02, 0.05, 0.12 measured from orbit over dark water): `the_earth_s_air_from_above_is_the_earth_s`. A seed's own is told beside it, and never sends up more than falls on it: `a_seed_s_air_from_above_is_told`.

## Why so

An airless world has layers of a made-up height that hold nothing: divided by nothing, its whole view was black.

## Cost

2026-12-17, one core: a way to the star 8 µs; the table a card reads (256 by 64) 126 ms, so it can be made row by row (`air_mass_row`); the many times scattered light 230 ms; `sky_light_at` 4 ms; a planet's `Spread::of` 0.3 ms at a phase, told over a ground (`over`) next to nothing; an aurora's light on the land 0.2 ms; the rest under 2 µs.

## State

Works. Measured from above on 2026-12-20 (plan, part 11, A1): the air's strength is no fault. World 3000's own air has haze (0.06: straight up it scatters 0.11, 0.18, 0.29, beside its gas's 0.04, 0.10, 0.24), as the Earth's on a hazy day: from over it at noon its air sends up 0.038, 0.072, 0.137 where a wood's ground gives 0.062, 0.050, 0.032. The light scattered many times counts a ground that sends back a quarter of its light everywhere (`many_value`): over dark woods and seas that is some 15 % too much in the veil. Both are for phase 5b (haze by place; the ground's own share).

From high up (plan, part 11), behind `Sky::from_high` till the owner has seen it: the eye metered by the planet itself, not with the black round it (`eye.rs` `wanted`).
