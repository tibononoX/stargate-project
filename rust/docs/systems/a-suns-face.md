# A sun's face

## Job

What a star looks like, whatever draws it: the colour of its light, how much of it an eye gets, how bright its surface is, how it darkens to its edge, its spots, its cells, its bands, its corona, a black hole's disc; its flares, moment by moment.
**Not its job**: what a star is, where it stands ([star systems](star-systems.md)); what an air leaves of its light ([the air's light](the-airs-light.md)); drawing it ([the star map](screens.md), and the sky, which still has the colour and the edge of its own that it had: docs/rust-plan/19-the-suns/04-the-steps.md at the root, step 2).

## Owns

- `rules/src/face.rs`
- `rules/src/light/star_light.rs`
- `rules/tests/faces.rs`

**Door**: `face_of` (a star's `Face` at a moment), `color_of` (its light's colour alone), `Flares` (`of` a system, once; `at` a moment, a `Flare` or none; `flash`, when a storm's was; `of_strength`), `with_flare`; `Edge`, `SUN_EDGE`, `Spots`, `SPOTS_MOST`, `Cells`, `Corona`, `HoleDisc`; `star_light`: `surface`, `eye_share`, `glow_color`, `dwarf_color`, `SUN_SURFACE`, `SUN_K`.

Door sum: `5d2fee39`

## In and out

In: a `Star`, its system's seed, the server's ms; for flares, the `StarSystem`. Out: plain numbers, copied: in the star's own radii, shares of its own light, the Sun's = 1; colours as light, as bright as 1, the Sun's white. No memory asked for, but by `Flares::of`. Any thread.

## How it is built

- `star_light` walks a black body's light through the eye's three curves, 380 to 780 nm: its surface to an eye, what an eye gets for the same heat, its colour. A dwarf's colour is a table's, worked out by others from true spectra: red dwarfs less red than a black body, hot stars bluer.
- `face_of` reads the star's warmth, size, mass, storms and where it is in its storms' cycle. It changes over days: whoever draws each beat keeps one and asks again now and then.
- **Flares and the aurora have one clock**, `SpaceWeather`: each storm its star sends (`from_its_star`, none of a giant's own field) has its flash before it begins, by the time its wind takes: a day of life an AU for the greatest, some two for the least. The storm's strength says how much light the flash adds, how long it stays, how wide its patch is; where on the disc is drawn from stream 2031, on the side the planet sees.

## What is modular

A thing more on a face: its field, a struct of plain numbers, and what gives it from a `Star`. A story that moves a sun (a sun turned red over days): give `face_of` a `Star` of another warmth.

## What must hold

- How bright a star is to an eye, from 1,300 to 100,000 K, is the science's table's within 5 %: `a_star_is_as_bright_to_an_eye_as_the_table_says`; its colour within 4 %, the Sun's white: `a_star_s_color_is_the_table_s`.
- The Sun's edge, spots and cells are its own; hot stars have neither spots nor corona; every star of 4,000 systems has a face, every kind met: `each_kind_has_the_face_its_warmth_gives`.
- A sun of the gate's sky and the map's of the same name have one face: `a_sun_of_the_sky_has_the_map_s_star_s_face`; the map draws by it alone: `a_star_is_drawn_by_the_face_the_sky_has_of_it`.
- The aurora's storm begins as long after a flare as its wind takes, nothing of it there at the flash: `a_flare_and_the_aurora_s_storm_are_of_one_clock`.
- A flare rises once and falls once in under an hour and a half of life, by no more than 6 % of the light a second: `a_flare_rises_once_and_falls_once`; it whitens its star: `a_flare_whitens_its_star_s_light`.

## Why so

- Its figures, their sources and how sure each is: docs/render-tricks/09-what-a-sun-looks-like.md, at the root. Taken from memory, not from a source opened: the eye's curves' fit, the red dwarfs' first number of the edge, how a flare falls.
- `star_color` (the air's light) stays as it was: the sky's numbers are held to today's.
- A star's own number (where its spots lie) is the one the map had, so that its face there kept its spots.
- Only the star whose wind the planet feels most flares: the rules time no other's storms. Of two flares at once the brighter alone is told.
- **The rules' clock runs its worlds sixty times as fast as life** (`EARTH_PACE`), and the game goes through it as slowly: what a flare takes is written in life's minutes and days, and told in the clock's.

## Cost

2026-12-24, one core: a face 78 µs (a spotted star's: a black body walked four to twelve times through the eye's curves); the map asks each star of a system once, as it is made.

## State

Works. Read by the star map; not yet by the sky.
