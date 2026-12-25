# A sun's face

## Job

What a star looks like, whatever draws it: the colour of its light, how much of it an eye gets, how bright its surface is, how it darkens to its edge, its spots, its cells, its bands, its corona, a black hole's disc; its flares, the storms' great ones and a red dwarf's daily small ones, moment by moment.
**Not its job**: what a star is, where it stands ([star systems](star-systems.md)); what an air leaves of its light ([the air's light](the-airs-light.md)); drawing it ([the star map](screens.md); in a sky, [the suns in a sky](the-suns-in-a-sky.md)).

## Owns

- `rules/src/face.rs`
- `rules/src/light/star_light.rs`
- `rules/tests/faces.rs`
- `rules/src/showers.rs`
- `rules/src/dead.rs`
- `rules/tests/dead.rs`
- `rules/src/oval.rs`
- `rules/tests/ovals.rs`

**Door**: `face_of` (a star's `Face` at a moment), `color_of` (its light's colour alone), `Flares` (`of` a system, once; `at` a moment, a `Flare` or none; `flash`, when a storm's was; `of_strength`; `thrown`, the gas its last storm threw, a `Thrown` or none; `gone`, how far a storm's is so long after; `rained`, the loops its flare left, a `Rained` or none, for `RAINS` hours of life), `showers::showers_on` (the small rains no flare begins, up to `SHOWERS` of them, a `Shower` each, for `SHOWER_LASTS` hours of life), `SmallFlares` (`of` a star, once; `at` a moment, all that burn as one `Flare`, or none; `slot`, `of_slot`, a `SmallFlare`), `both` (the great one and the small ones as one), `with_flare`, `flare_of` (one made to order, for an order and for pictures); `Edge`, `SUN_EDGE`, `Spots`, `SPOTS_MOST`, `Cells`, `Corona`, `HoleDisc`; `oval::oval_of` (a hot star's `Oval`, or none: its two radii, its two warmths, `warmth` between them, `bright`, `wider`, `power`), `Oval::of_share`; `star_light`: `surface`, `eye_share`, `glow_color`, `dwarf_color`, `SUN_SURFACE`, `SUN_K`.

Door sum: `541f61bc`

## In and out

In: a `Star`, its system's seed, the server's ms; for flares, the `StarSystem`. Out: plain numbers, copied: in the star's own radii, shares of its own light, the Sun's = 1; colours as light, as bright as 1, the Sun's white. No memory asked for, but by `Flares::of` and `SmallFlares::of`. Any thread; a `SmallFlares` is its asker's own, for it keeps those that burn.

## How it is built

- `star_light` walks a black body's light through the eye's three curves, 380 to 780 nm: its surface to an eye, what an eye gets for the same heat, its colour. A dwarf's colour is a table's, worked out by others from true spectra: red dwarfs less red than a black body, hot stars bluer.
- `face_of` reads the star's warmth, size, mass, storms and where it is in its storms' cycle. It changes over days: whoever draws each beat keeps one and asks again now and then.
- **Flares and the aurora have one clock**, `SpaceWeather`: each storm its star sends (`from_its_star`, none of a giant's own field) has its flash before it begins, by the time its wind takes: a day of life an AU for the greatest, some two for the least. The storm's strength says how much light the flash adds, how long it stays, how wide its patch is; where on the disc is drawn from stream 2031, on the side the planet sees.
- **A red dwarf's small flares have no storm and no clock but chance**: a slot of five minutes of life has one or none, by the star's warmth and how often it storms, drawn from stream 2032 by the world's seed, the star's id and the slot. It begins in its slot and is over within thirteen times its length, so all that burn began in the last 64: `SmallFlares` looks through them as a slot ends, keeps the few still alight, and adds those up each beat. What it answers hangs on the moment alone, never on what was asked before. From 0.02 of the star's light to 3; over that they are the storms'.
- **A dead star turns and flashes as an eye can bear** (`dead.rs`, for the map and the sky alike): a pulsar's turn is slowed to 2.4 to 9 seconds, the fastest still the fastest; a magnetar's is its own. `beam` is the way one of its two beams goes, half a radian off what it turns round; `flash` a magnetar's, seven in ten slots of 50 seconds have one, by stream 2034.
- **A hot star that spins fast is oval** (`oval.rs`): its waist's speed by its warmth and a share of its own (stream 2033, the world's seed and the star's id), its two radii and the warmth of its waist and poles from that speed; none cooler than 6,450 K, none held round by a mate that goes round it in under ten days, none under a hundredth wider than tall.

## What is modular

A thing more on a face: its field, a struct of plain numbers, and what gives it from a `Star`. A story that moves a sun (a sun turned red over days): give `face_of` a `Star` of another warmth.

## What must hold

- How bright a star is to an eye, from 1,300 to 100,000 K, is the science's table's within 5 %: `a_star_is_as_bright_to_an_eye_as_the_table_says`; its colour within 4 %, the Sun's white: `a_star_s_color_is_the_table_s`.
- The Sun's edge, spots and cells are its own; hot stars have neither spots nor corona; every star of 4,000 systems has a face, every kind met: `each_kind_has_the_face_its_warmth_gives`.
- A sun of the gate's sky and the map's of the same name have one face: `a_sun_of_the_sky_has_the_map_s_star_s_face`; the map draws by it alone: `a_star_is_drawn_by_the_face_the_sky_has_of_it`.
- The aurora's storm begins as long after a flare as its wind takes, nothing of it there at the flash: `a_flare_and_the_aurora_s_storm_are_of_one_clock`.
- Small rains come and go on the stars that boil, the more the more restless: `small_rains_come_and_go`.
- The gas a flare throws is its storm's, at the planet as the storm begins, and its loops stand where it left: `a_flare_s_gas_is_the_storm_the_aurora_reads`.
- A flare rises once and falls once in under an hour and a half of life, by no more than 6 % of the light a second: `a_flare_rises_once_and_falls_once`; it whitens its star: `a_flare_whitens_its_star_s_light`. The greatest adds some 25 times a red dwarf's light: `the_greatest_flare_is_some_twenty_five_times_a_red_dwarf_s_light`.
- Small flares come as often as the plan's table has it, within a tenth over a thousand years: `small_flares_are_as_many_as_the_table_says`; on red dwarfs alone: `only_red_dwarfs_flare_by_the_day`; a star's own, not its neighbour's: `small_flares_of_neighbours_have_nothing_in_common`.
- They are the same forwards, backwards and by leaps, none left out: `small_flares_are_the_same_in_any_order`; they add up with no step, by some 1 % of the light a second at the most where a great one may have 6: `small_flares_add_up_with_no_step`.
- An oval's width and warmths are the plan's table's, no cool star has one: `an_oval_is_as_the_table_says`; a quarter of the hot suns are a tenth wider than tall, no close pair is: `one_hot_sun_in_four_is_a_tenth_wider_than_tall`.
- A dead star's turn takes 2.4 to 9 seconds: `each_turns_as_an_eye_can_bear`; its beam and its flash go softly: `its_beam_sweeps_softly`, `a_magnetar_flashes_now_and_then`.
- `both` leaves out no light: `a_great_flare_and_the_small_ones_are_told_as_one`; `flare_of` is as long as the rules' own: `a_flare_made_to_order_is_the_rules_own`.

## Why so

- Its figures, their sources and how sure each is: docs/render-tricks/09-what-a-sun-looks-like.md, at the root. Taken from memory, not from a source opened: the eye's curves' fit, the red dwarfs' first number of the edge, how a flare falls.
- `star_color` (the air's light) stays as it was: the sky's numbers are held to today's.
- The oval's figures and where each is from: docs/rust-plan/19-the-suns/05-flares-and-ovals.md, at the root.
- A star's own number (where its spots lie) is the one the map had, so that its face there kept its spots.
- Only the star whose wind the planet feels most has great flares: the rules time no other's storms. Of two of them at once the brighter alone is told; small ones add up, for several at once are common on a restless star. Their patch is the brightest one's: it goes from one place to another as that changes.
- **The rules' clock runs its worlds sixty times as fast as life** (`EARTH_PACE`), and the game goes through it as slowly: what a flare takes is written in life's minutes and days, and told in the clock's.

## Cost

2026-12-24, one core: a face 78 µs (a spotted star's: a black body walked four to twelve times through the eye's curves); the map asks each star of a system once, as it is made. 2026-12-25, one core, other jobs beside: `SmallFlares::at` 10 to 45 ns a beat, from the middle red dwarf to the most restless; 0.4 to 3 µs for the first beat of a slot, one in five seconds; made, some 60 µs.

## State

Works. Read by the star map; and by the sky (`world/src/sky/faces.rs`). The ovals: built and tested on 2026-12-25, drawn by the sky since that day (kinds.wgsl).
