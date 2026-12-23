# The land's colours

## Job

From a world's star, its rock, its biome and its seed: the colour of its plants, of its rock, its soil, its grass, its woods, its snow.
**Not its job**: where each lies, the light on it ([land](land.md)); a species' own leaves.

## Owns

- `rules/src/color.rs`
- `rules/src/palette.rs`
- `rules/src/palette/land.rs`

**Door**: `land_cover`, `plant_color`, `in_pigment`, `usable_light`, `alien_pigment`, `rock_colors`; `Rgb`, `Hex`, `to_hsl`.

Door sum: `cc18a68e`

## In and out

In: an environment and its seed. Out: colours as today's has them, red, green and blue from 0 to 255, whole or not, as a screen shows them (not linear). Any thread.

## How it is built

Plants take their star's light: violet under a red dwarf, green under a Sun, brown under hotter ones, dark where there is little. A biome's ground and hills are made of them, of its rock and of colours of its own; its look changes those; its cover puts them on the land.

## What is modular

A biome's colours: its arm in `earthly` or in `strange`, its look's in `varied`, what covers its hills in `covered`.

## What must hold

- Of 300 seeds, every colour is today's: `the_rest_of_a_seed_is_today_s`.

## Why so

Only what Play in 3D reads: the gradients of the old scene, and colours read out of CSS, stay in today's game.

## Cost

2026-12-17: 29 µs a world, most of it the star system its rock hangs on.

## State

Works.
