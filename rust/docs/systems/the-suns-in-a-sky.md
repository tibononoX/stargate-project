# The suns in a sky

## Job

Each sun of a sky as it truly is, in [the light shown](the-light-shown.md): how much light it gives an eye and of what colour, its disc by its own edge and spots, its corona at an eclipse, its flares, its rays in the eye; what an eye used to it takes for white.
**Not its job**: what a star's face is ([a sun's face](a-suns-face.md)); where the suns are ([the bodies of a sky](the-bodies-of-a-sky.md)); what an air leaves of their light ([the air's light](the-airs-light.md)); the light on the land ([the light that falls](the-light-that-falls.md)); the map a star is on ([the screens](screens.md)).

## Owns

- `world/src/sky/faces.rs`
- `world/src/sky/looks.rs`
- `world/tests/suns.rs`
- `desk/tests/suns.rs`
- `rules/src/spots.rs`
- `draw/shaders/suns.wgsl`
- `draw/shaders/suns_told.wgsl`
- `draw/shaders/kinds.wgsl`
- `draw/shaders/map/star.wgsl`
- `draw/shaders/falls/suns.wgsl`

**Door**: `Sky::look_at_suns` (its suns so, or as they were: its star's light, its colour, how far the eye opens by day), `Sky::rays` (the player's comfort), `Sky::ordered` (`Ordered`: a flare made for a driven copy, `flare`); `Hour::star` (its light now, its flare in it), `Hour::faces` (`SunFace`), `Hour::left`, `Hour::hides` (how much of each sun is hidden from the eye where it is), `Hour::left_there`; `Sky::give_faces` (`Told`, `SunTold`: the block `suns_`); `Light::look_at_suns`; `spots_on`, `spotted`, `Spot`, `SPOTS`. `LandLight::beside` and `Told::lit_beside` (the strongest other sun, for what it lights from its own side). `SunTold::seen_whole` (a star's own, for what measures its disc). In shaders: `sunsTold_`, `whitened_`, `sunWide_`, `sunOff_`, `onSun_`, `sunDisc_`, `sunCorona_`, `sunVeil_`; `besideFalls_` (on what stands), `besideLand_` (on the land).

Door sum: `b658101f`

## In and out

In: a sky, told each beat whether its suns are so (not `Flown::old_suns`: the key Insert, `--new-suns`; off till the owner's yes to them) and how strong the player wants their rays (Settings, Game). Out: `Hour::star`, read by all that read a star's light; `Told`, written to the card with the frame (`Scene::told`), read by the sky's pass and by the last one. All noughts, it changes nothing: the pictures and tests held to today's answers have it so.
**It lives**: the faces in the `Hour`, made again each hour of life, their flares asked each beat; no memory asked for once made.

## How it is built

- **A sun's light is what an eye gets of it**, not what it warms: a red dwarf that warms its world as the Sun does ours gives it a third of the light. `Suns::of` makes both once; two suns that light the days together each give their own share (their sum was given to one, and the second came on top).
- **The eye opens by the suns' light together**, and is told little of a flare (`told_of`): it would close as the light rises, and none would be seen. Of a great one all but the last half, or the view is white for minutes.
- **White** is what the suns light, `WHITENS` of the way, by their light outside the air: no dawn moves it, all of a system's worlds agree; none by night, less in a room by its own lamps.
- **The disc** is drawn on its ball: the way to each point of it, from the star's own axes; its spots where the star map has them (`spots.rs`), worked out here and told as places; a flare a patch, never narrower than a pixel, all its light in it.
- **The dark glass** (the plan's one liberty): a disc from 0.7 to 1.5 degrees wide is held to one and a half to two of the eye's units (`HELD`), and with it its glare (`VEILED`) and the sky's own glow round it (`GLOW`), so that its edge and its spots are seen. The glow is the part that is easy to forget: a red sun's red taken for white, the air round it is as white as the disc, and drowns it. A sun like ours is never touched.
- **The corona** and the thin pink edge are told once nine tenths of a sun are hidden, and are cut by whatever stands before it. The glare is then the corona's alone (`Hour::straight`), and none of it lies over what hides the sun: a hole in so bright a ring is black to an eye.
- **An eclipse's dusk**: a wholly hidden sun leaves its sky `LEFT` of its light, the same everywhere round (no glow is left where the sun is), and leaves its land as much (`Hour::over_land`, `u_skyShows`); a second sun still up lights both as before. The eye opens for that dusk, so what is still in the sun out there, a giant's crescent, its rings, is held (`LIT`), each colour by itself: brighter is whiter. A sun setting behind a giant is seen through that giant's air.
- **Two suns each light the land from their own side.** What the second gives stays in the sky's light, as it falls on level ground; what faces it is given the difference, `light × (faces × open − up)`: more on a slope turned to it, less on one turned away, nothing on level ground in the open. So no sum is made twice, and under one sun nothing changes. Nearer than 3° they are one light with one shadow (`Sky::land_light`).
- **The second sun's shadows** are a third map of what stands, coarser and wider, drawn at a beat neither of the first's is, only past a tenth of the light (`CASTS`) and never where the trees round the eye are too many (`Forest::crowded`): there it lights with none.
- **A point becomes a disc with no step.** A sun is never told narrower than 0.7 of a pixel (`sunWide_`), and all its light is in whatever is drawn of it, to a hundredth, from a twentieth of a pixel to sixty: a pixel over its edge has the mean of what is in it, a disc hardly wider than a pixel is of one light. How far a way is from its middle is reckoned from their difference (`sunOff_`): by the cosine, a thousandth of a radian has three steps, and a point of a sun trembled.
- **Out in space each sun is hidden by what stands before it from there** (`Hour::hides`): the world flown over, its moons, its giant, its planets, each as it lies from the eye; the world by degrees from 100 to 200 km up, where its ground's edge hid the sun till then. So the corona rises first at an orbit's dawn, the pink edge with it, then the disc, and the eye and the glare follow what is seen.
- **The air raises a sun and its glare as much** (`Sky::raised`, as the sky's pass has it), less the higher the eye is and not at all from orbit (`Sky::bends`). The disc alone was raised, everywhere as on the ground: a setting sun stood its own width over its glare.
- **Each kind of star is two tones of its own light** (`looks.rs`, `kinds.wgsl`), one laid over the other: by a swollen star's great cells, by a brown dwarf's straight bands, by a fast hot star's poles over its waist. Each tone is as warm a
  surface as it is bright, and the two together are the star's whole light. The cells and the bands lie where the star map lays them, by the same sums (`map/star.wgsl`): one star has one face.
- **The oval** is met as the ball it is pressed from, all ways stretched along its axis as much: its edge, its latitudes and its darkening are then exact, near or far (`onSun_`). Seen from its world it is too narrow to show; from space and on the map it does.
- **A black hole's disc** lies as wide as the rules have it: a line with a swollen middle, or an open face, white within and orange at its rim, darkened outwards by a quarter of what is true (all of it, only the middle would be seen). It hides the
  stars behind it. **P3W-451's alone** is the show's: 26° wide, its arms wound in, violet-white, its middle dark, its light bent round it by the star map's own sum.
- **Dark suns' worlds have a dusk at noon**: a brown dwarf's light is nearly all heat, a pulsar's far past violet, and an eye gets what is left. The eye opens for it as far as it can, the stars are out, and lamps are white (`DARK`).
- **A sun that has set has no glare** (`Sky::over_edge`): its colour is told by what is seen of it, never none, and at midnight it shone red through the ground.
- **The rays** are an eye's own, fixed in its ways, as bright on the whole as with none; washed out by a wide disc.

## What is modular

A thing more on a disc: its numbers in `SunTold` and in `SunFace` of suns.wgsl (their sizes are held to each other as it is built), its lines in `sunDisc_`.

## What must hold

- Nothing changes under a sun like ours; a red dwarf's day is its own light; turned back, all is as it was: `a_sun_gives_an_eye_its_own_light`.
- Two suns give what both do, and the one hidden, the sky and the land still have the other's: `two_suns_give_what_both_do`.
- The lesser of two suns has its own side, and level ground has no more for it: `the_other_sun_lights_from_its_own_side`; its shadows are drawn apart from the first's: `the_other_suns_is_drawn_apart`.
- A wide sun's edge and spots are seen, its glow held well under it: `a_wide_sun_is_seen_down_to_the_edge`.
- However wide it is drawn, a disc has all its light: `a_disc_gives_all_its_light_however_wide`; whatever its kind has on its face: `each_kind_gives_its_own_light` (on the card).
- From orbit the corona is told before the disc, which comes by degrees: `from_orbit_the_corona_rises_first`; the glare is where the disc is seen, at every height, and none is left once it has set: `the_air_raises_a_sun_and_its_glare_as_much`.
- A corona at an eclipse, no sun's glare through what hides it, the same dusk on the land as in the sky: `an_eclipse_shows_a_corona`.
- A flare is seen, a great one does not blind: `a_flare_is_seen`, `the_eye_is_told_little_of_a_flare`.
- A star's spots lie where the map has them: `the_map_lays_them_so`; more and bigger the stormier: `a_stormier_star_has_more_and_bigger`.
- No memory asked for: `a_sky_asks_for_no_memory`.

## Why so

- How it looks is judged by seventeen views, each with what it is for: `node tools/today/light.mjs take <folder> --list=suns --clear` (`tools/today/suns.views`; `--new-suns`: as they truly are; else as they were).
- Its design, the liberties, the figures: docs/rust-plan/19-the-suns.md at the root; the science: docs/render-tricks/09-what-a-sun-looks-like.md.
- A block of its own, not fields of the frame's: the frame's is laid out as today's programs have it, and the views recorded with it stay readable.

## Cost

On the card, at 2560 × 1440, timed alone twice with the suns so and as they were (2026-12-25, `noon-3517` and `dusk-5046`): the rays and the dark glass 0.017 ms more in the last pass on a world like the Earth, 0.026 under a wide red sun; the disc 0.02 to 0.03 ms more in the sky's pass at noon, 0.01 less at dusk. From space on, step 3's build, twice each: under one sun nothing over 0.03 ms in any pass; under world 182's two, 0.10 to 0.18 ms more in the land's and what stands' own colour pass, 0.03 in the last. An eclipse is not timed.

## State

Built, the plan's steps 2 to 4. Steps 5 and 6 are in hand (docs/rust-plan/19-the-suns/04-the-steps.md at the root).
