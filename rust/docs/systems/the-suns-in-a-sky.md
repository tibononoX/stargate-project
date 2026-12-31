# The suns in a sky

## Job

Each sun of a sky as it truly is, in [the light shown](the-light-shown.md): how much light it gives an eye and of what colour, its disc by its own edge and spots, its corona at an eclipse, its flares, its rays in the eye; what an eye used to it takes for white.
**Not its job**: what a star's face is ([a sun's face](a-suns-face.md)); where the suns are ([the bodies of a sky](the-bodies-of-a-sky.md)); what an air leaves of their light ([the air's light](the-airs-light.md)); the light on the land ([the light that falls](the-light-that-falls.md)); the map a star is on ([the screens](screens.md)).

## Owns

- `world/src/sky/faces.rs`, `world/src/sky/halo.rs`, `world/src/sky/edge.rs`
- `world/src/sky/looks.rs`
- `world/src/sky/regions.rs`
- `world/tests/suns.rs`
- `desk/tests/suns.rs`
- `rules/src/spots.rs`
- `rules/src/collapsed.rs`
- `rules/tests/collapsed.rs`
- `tools/today/ours.ts`
- `draw/shaders/suns.wgsl`, `draw/shaders/halo.wgsl`, `draw/shaders/clearing.wgsl`
- `draw/shaders/suns_told.wgsl`
- `draw/shaders/kinds.wgsl`
- `draw/shaders/close.wgsl`
- `draw/shaders/life.wgsl`
- `draw/shaders/bent.wgsl`
- `draw/shaders/stream.wgsl`
- `draw/shaders/dead.wgsl`
- `draw/shaders/map/star.wgsl`
- `draw/shaders/map/hole.wgsl`
- `draw/shaders/falls/suns.wgsl`

**Door**: `Sky::comes`, `Sky::seen_past_rim`, `Sky::bent_down` (a sun over the world's edge, `edge.rs`), `Sky::sun_out_there` (what of a sun's light comes to a ship in space, by the same), `Sky::rays` (the player's comfort), `Sky::ordered` (`Ordered`: a flare made for a driven copy, `flare`); `Hour::star` (its light now, its flare in it), `Hour::faces` (`SunFace`), `Hour::left`, `Hour::hides` (how much of each sun is hidden from the eye where it is), `Hour::left_there`; `Sky::give_faces` (`Told`, `SunTold`: the block `suns_`); `spots_on`, `spotted`, `Spot`, `SPOTS`. `LandLight::beside` and `Told::lit_beside` (the strongest other sun, for what it lights from its own side). `SunTold::seen_whole` (a star's own, for what measures its disc). In shaders: `whitened_`, `sunWide_`, `sunOff_`, `onSun_`, `sunDisc_`, `sunCorona_`, `sunVeil_`; `besideFalls_` (on what stands), `besideLand_` (on the land).

Door sum: `c1e0cd43`

## In and out

In: a sky, told each beat how strong the player wants their rays (Settings, Game). Out: `Hour::star`, read by all that read a star's light; `Told`, written to the card with the frame (`Scene::told`), read by the sky's pass and by the last one.
**It lives**: the faces in the `Hour`, made again each hour of life, their flares asked each beat; no memory asked for once made.

## How it is built

- **A sun's light is what an eye gets of it**, not what it warms: a red dwarf that warms its world as the Sun does ours gives it a third of the light. `Suns::of` makes both once; two suns that light the days together each give their own share (their sum was given to one, and the second came on top).
- **The eye opens by the suns' light together**, and is told little of a flare (`told_of`): it would close as the light rises, and none would be seen. Of a great one all but the last half, or the view is white for minutes.
- **White** is what the suns light, `WHITENS` of the way, by their light outside the air: no dawn moves it, all of a system's worlds agree; none by night, less in a room by its own lamps.
- **The disc** is drawn on its ball: the way to each point of it, from the star's own axes; its spots where the star map has them (`spots.rs`), worked out here and told as places; a flare a patch, never narrower than a pixel, all its light in it; from close no patch but two torn ribbons of the star's own fire and the ground lit round them (`sunBurns_`), a spark where it is small.
- **The dark glass** (the plan's one liberty): a disc from 0.7 to 1.5 degrees wide is held to one and a half to two of the eye's units (`HELD`), and with it its glare (`VEILED`) and the sky's own glow round it (`GLOW`), so that its edge and its spots are seen. The glow is the part that is easy to forget: a red sun's red taken for white, the air round it is as white as the disc, and drowns it. A sun like ours is never touched.
- **The corona** and the thin pink edge are told once nine tenths of a sun are hidden, and are cut by whatever stands before it. The glare is then the corona's alone (`Hour::straight`), and none of it lies over what hides the sun: a hole in so bright a ring is black to an eye.
- **An eclipse's dusk**: a wholly hidden sun leaves its sky `LEFT` of its light, the same everywhere round (no glow is left where the sun is), and leaves its land as much (`Hour::over_land`, `u_skyShows`); a second sun still up lights both as before. The eye opens for that dusk, so what is still in the sun out there, a giant's crescent, its rings, is held (`LIT`), each colour by itself: brighter is whiter. A sun setting behind a giant is seen through that giant's air.
- **Two suns each light the land from their own side.** What the second gives stays in the sky's light, as it falls on level ground; what faces it is given the difference, `light × (faces × open − up)`: more on a slope turned to it, less on one turned away, nothing on level ground in the open. So no sum is made twice, and under one sun nothing changes. Nearer than 3° they are one light with one shadow (`Sky::land_light`).
- **The second sun's shadows** are a third map of what stands, coarser and wider, drawn at a beat neither of the first's is, only past a tenth of the light (`CASTS`) and never where the trees round the eye are too many (`Forest::crowded`): there it lights with none.
- **A point becomes a disc with no step.** A sun is never told narrower than 0.7 of a pixel (`sunWide_`), and all its light is in whatever is drawn of it, to a hundredth, from a twentieth of a pixel to sixty: a pixel over its edge has the mean of what is in it, a disc hardly wider than a pixel is of one light. How far a way is from its middle is reckoned from their difference (`sunOff_`): by the cosine, a thousandth of a radian has three steps, and a point of a sun trembled.
- **Out in space each sun is hidden by what stands before it from there** (`Hour::hides`): the world flown over, its moons, its giant, its planets, each as it lies from the eye; the world by degrees from 100 to 200 km up, where its ground's edge hid the sun till then. So the corona rises first at an orbit's dawn, the pink edge with it, then the disc, and the eye and the glare follow what is seen.
- **The air raises a sun and its glare as much** (`Sky::raised`, as the sky's pass has it), by its own table of how the light is turned to an eye so high, from the ground out to space (`Sky::bent_down`). The disc alone was raised, everywhere as on the ground: a setting sun stood its own width over its glare.
- **Each kind of star is two tones of its own light** (`looks.rs`, `kinds.wgsl`), one laid over the other: by a swollen star's great cells, by a brown dwarf's straight bands, by a fast hot star's poles over its waist. Each tone is as warm a
  surface as it is bright, and the two together are the star's whole light. The cells and the bands lie where the star map lays them, by the same sums (`map/star.wgsl`): one star has one face.
- **The oval** is met as the ball it is pressed from, all ways stretched along its axis as much: its edge, its latitudes and its darkening are then exact, near or far (`onSun_`). Seen from its world it is too narrow to show; from space and on the map it does.
- **A black hole's disc** lies as wide as the rules have it: a line with a swollen middle, or an open face, white within and orange at its rim, darkened outwards by a quarter of what is true (all of it, only the middle would be seen). It hides the stars behind it.
- **P3W-451 is the show's** (A Matter of Time; `collapsed.rs`), and has a seed of our own (`ours.ts`: the 2D game keeps its own). One of its two suns has collapsed: the hole goes round the other with the world, always 64° east of it, so it is up with the sun by
  day and alone in the evening. It is told in its own radii (`faces.rs`: `hole_shown`, `wide_from`): 139 of them away, 26° wide, its arms wound in, violet-white, its long side toward the sun, its light bent as any near one's. It gives a hundredth of the sun's light: a violet
  dusk. Nothing grows there. **The gas it draws off the sun** (`stream.wgsl`) is a straight way in space between them, met where the look passes nearest: a cone at the sun, then a long clumped stream, orange, pink, violet, to the disc's rim. The map has both (`map/bodies.rs`, `gas_drawn`).
- **From close** (`close.wgsl`; out of any air, a sun 2.5 to 6 degrees wide): its ground boils, cells of three sizes, each only where it is some pixels wide: one or two are drawn at once. Paler than its mean as much as darker, its light is the same. The ball is
  cut out of a room full of cells: cells laid on the ball itself stood in rows, with seams. A white dwarf, a hot star, a neutron star have none. A hot star's own light blows its gas away, a Wolf-Rayet's the most (`blows`, looks.rs; `sunWind_`, close.wgsl): fourteen looks at it by the angle about the star, along which such gas lies evenly. Its spots are no longer round, fine straight streaks about them.
- **The glass is darker there, and the colour its own**: held to less than the white (`CLOSE_HELD`), its glare drawn in, and the eye takes a third of the white it does on a world (`CLOSE_WHITE`), or all its ground is one flat white.
- **The pink edge and its arches** stand on the ball, over its spots, as many as it is stormy: sheets of five strands, met by the eye's own way, so they turn as one flies round; faint before the disc, bright beside it.
- **The gas a storm throws off its star** (`Flares::thrown`, `sunThrown_`) is the very cloud whose aurora comes a day or three of life later: it swells where its flare stands, breaks loose at the flash and goes at its wind's own speed, a radius of the star in 7 to 20 seconds of play
  round a sun as ours, one a second or so off a red dwarf, seen till 12 radii out. An arch of twisted threads on two feet, pink, then paler as it thins, a faint front before it; over the disc a dark red shade. Twenty steps through the slab it lies in, only for the looks that meet it, only while there is one. A star too hot
  to boil, a dead one, a swollen one throw none; nor do a red dwarf's small flares, which bring no storm.
- **The loops a great flare leaves** (`Flares::rained`, `sunRain_`) stand on two rows of feet where it stood, for ten hours: each a flat ring met once by the look, white hot and full at first, then two layers of threads that cross (`sunThreads_`), each with drops of its own that run faster and faster, white at the head, deep red behind (`sunEmber_`), and clots of three sizes among them, the greatest wider than a bundle (`sunClots_`). **Small ones no flare begins** (`rules/src/showers.rs`) come and go all round a star that boils, some four at once on a quiet one, seven on a restless one, drawn by the same `sunLoops_`, each told its shape and how it is made (five `KINDS`: arches, long rows, wide low ones bent round the ball, a few tall strands, dense knots); under a few pixels none.
- **Its life is the real Sun's, sped up till one sees it move** (`LIVES`, `GOES`; the owner, 2026-12-29; `life.wgsl`, `SunFace::pace`; measured: docs/rust-plan/19-the-suns/08-a-suns-life.md): on a star of the main sequence that boils, restless regions where its arches and spots are, fans of threads and three arches in each (where they stand told once a frame, `regions.rs`), small eruptions of five sizes, dark filaments, a glow past its edge, uneven, in soft plumes, tallest by its regions (`sunAura_`). On every star the widest patches live some ten seconds, a smaller one less, none under seven; its gas goes 0.03 of its radius a second; small eruptions last 5 to 24 seconds; rains, loops and thrown gas go sixty times life's pace (`QUICKER`); a hole's disc turns in twenty seconds. The sky's clock is life's sixtieth: `EARTH_PACE` turns it into seconds of play (`pace.x`, `close.x`).
- **One tone from close** (`DEEP`, `deepened`): with `near` a star and all that stands on it is seen in its own colour deepened, crimson orange on the coolest, gold on a sun as ours, white, then blue; one that boils burns (`SunFace::fire`, `high.w`): its ground mottled from ember to gold (`sunGround_`), its edge ember (`sunLimb_`), its rim and gas of that hue (`sunPink_`), its ground wavers and churns as one looks (`sunHaze_`, `sunMottled_`), on a hot star a faint grain; the rain's embers (`sunEmber_`) laid on the same `disc`. From afar, at an eclipse, on the map: its true colours. Only the looks near them reckon them.
- **What it lights there is of the same fire** (`Hour::cast`, `Cast::on`): the jumper, its cabin, the glare and the rays take the deepened tone with `near`, and the light is held as the disc is, by degrees from a disc 0.7 degrees wide on: a cabin beside an orange star was one burnt white.
- **A flare stands on the ball where its world sees it** (`give_faces`, `stands`), wherever the eye is: it went round the star with the eye.
- **Light past a black hole takes its true path** (`bent.wgsl`), near it, in P3W-451's sky and on the star map: it stays in one plane, so it is one number by its angle round the hole, a pendulum's swing, exact in one turn, with the hole's pull laid on between.
  Sixteen turns take it half round. So its disc's far side shows over it and once more under it, the stars run round its shadow, and what is bent by under a fifth of a pixel is not summed at all. The ring in which light went round is thinner than a pixel: it is told, not met.
- **Its disc** is brighter and bluer on the side that comes, redder on the other; a hole with none (`HOLE_BARE`) only bends. Its axes are held in space, so that it lies as it was told from its world; its glass is set for what is round the eye (`Look::bright_at`).
- **A disc's colours go by one over their warmth** (`holeWarm_`), as a body's light does, a coal's blue told as little, not none: gone through evenly from white to orange, it was yellow, then green.
- **A dead star from close** (`dead.wgsl`, `Look`'s `DEAD`): from its world a steady point. It has its true twelve kilometres there (`Sky::sun_across`; the rules' own is a hundred times that, kept for flight). From 400,000 of its radii in (4.7 million km) what stands round it is told: a pulsar's beams, 12,000 radii long, which sweep as on the map, two jets where it turns, all of them streams of matter (`deadStream_`: core, strands, shocks that run out in octaves; bent back the farther out, `deadWay_`, so met by going to it in turn), rings of knots and wisps about its waist; a magnetar's field, a dipole's lines in ten half planes, each a bundle of threads,
  each met once by the look, with a flash that runs out from line to line. None is marched through. The glass is on by how near one is, not by how wide it is, or the point's glare drowned them all; and that glare is held to a small halo (`Cast::glares`), or it was a fog. Its light swells as a beam goes by (`Sky::swells`), by the player's comfort. Its ball has two white hot caps, its ground bent into view round its edge (`sunBent_`).
- **Dark suns' worlds have a dusk at noon**: a brown dwarf's light is nearly all heat, a pulsar's far past violet, and an eye gets what is left. The eye opens for it as far as it can, the stars are out, and lamps are white (`DARK`).
- **Out in space each kind of star has its own glare** (`halo.rs`, `sunHalo_` in `halo.wgsl`; the owner's choices, 2026-12-30), as on an airless world, in place of the one through air and its beams (`Sky::glares_there`, `CLEAN`), as it is shown whatever the eye's opening: faint from far, stronger as one comes till it is a disc, then an edge; its far end a fade (`HALO_ENDS_`, `shafts.wgsl`: cut off, it left a ring on the black); held by what covers a windshield before it (`clearTo_`, `clearing.wgsl`, off the alpha the sky leaves at 0). It lies behind what is solid ([smooth edges](smooth-edges.md) keep how much of a pixel is open sky) and behind a world or a moon (`worldsLeave_`). A sun's first part over a world's edge has the other still. **One that has set has none** (`Sky::over_edge`): its colour is told by what is seen of it, never none, and at midnight it shone red through the ground.
- **A sun that comes up over a world's edge** (`edge.rs`): its disc, its glare and its beams (`Sky::shafts`) go by one sum, what of it is seen and what the air leaves of that (`Sky::comes`). While but a part of it is over the edge (`PART`; `askew_rest.w`) its glare has no hard middle, as round as a whole sun, and no rays. Its first light has more of a glare than a high sun's share (`glares_by`), and is seen near white where ozone takes its red (`dazzles`). A black hole, its gas and the stars past it are looked at the way the air turns the look (`rimTruly_`, `rim.wgsl`), or its disc came up after its glare. (A trap: `close.w` above nought says a sun is a black hole; whether a moon or the world's edge hides it is told in `rest.w`.)
- **The rays** are an eye's own, fixed in its ways, as bright on the whole as with none; washed out by a wide disc.

## What is modular

A thing more on a disc: its numbers in `SunTold` and in `SunFace` of suns.wgsl (their sizes are held to each other as it is built), its lines in `sunDisc_`.

## What must hold

- Nothing changes under a sun like ours; a red dwarf's day is its own light: `a_sun_gives_an_eye_its_own_light`.
- Two suns give what both do, and the one hidden, the sky and the land still have the other's: `two_suns_give_what_both_do`.
- The lesser of two suns has its own side, and level ground has no more for it: `the_other_sun_lights_from_its_own_side`; its shadows are drawn apart from the first's: `the_other_suns_is_drawn_apart`.
- A wide sun's edge and spots are seen, its glow held well under it: `a_wide_sun_is_seen_down_to_the_edge`.
- However wide it is drawn, a disc has all its light: `a_disc_gives_all_its_light_however_wide`; whatever its kind has on its face: `each_kind_gives_its_own_light` (on the card).
- However low, its ground has something on it, and it stands still under an eye that goes: `its_ground_is_there_at_every_height` (on the card); low over it a jumper is carried
  round with it: `a_star_carries_it` (sim/tests/orbit.rs).
- Low over it, its air is heard on a ship's hull, by its height alone, and never shakes it (the owner, 2026-12-29): `a_star_is_heard_and_never_shakes_it` (sim/src/felt.rs). Its light is then no beam, but comes from all it fills of the view: `wideShip_`, `wideIn_` (falls/ship.wgsl), looked at from the seat, no test.
- Low over a star nothing is cut a quarter turn from its middle, and a soft edge fades to the last: `nothing_over_a_star_is_cut` (on the card); nor anything on it, where it is passed by unlooked at: `nothing_on_a_star_is_cut`, `what_is_passed_by_has_nothing_to_show` (on the card), `a_suns_own_ways_are_square`. What lives on it: as much of it bright and dark as on the real one, at its true pace: `a_sun_lives_as_the_real_one_does` (on the card), `a_sun_lives_in_real_time`.
- A boiling sun gives as much light as a still one: `a_boiling_sun_gives_its_own_light`. A look past a hole ends where the exact sum has it, its shadow is 2.6 of its radii: `a_hole_bends_light_as_it_truly_does`.
- From orbit the corona is told before the disc, which comes by degrees: `from_orbit_the_corona_rises_first`; the glare is where the disc is seen, at every height, and none is left once it has set: `the_air_raises_a_sun_and_its_glare_as_much`.
- What a near sun lights has its colour and is no brighter than its disc: `what_a_near_sun_lights_is_of_its_fire`.
- A dead star is a steady point from its world, wakes from close, and never flickers: `a_dead_star_wakes_from_close`, `a_dead_star_never_flickers` (on the card).
- A corona at an eclipse, no sun's glare through what hides it, the same dusk on the land as in the sky: `an_eclipse_shows_a_corona`.
- A flare is seen, a great one does not blind: `a_flare_is_seen`, `the_eye_is_told_little_of_a_flare`.
- A star's spots lie where the map has them: `the_map_lays_them_so`; more and bigger the stormier: `a_stormier_star_has_more_and_bigger`.
- No memory asked for: `a_sky_asks_for_no_memory`.

## Why so

- How it looks is judged by seventeen views, each with what it is for: `node tools/today/light.mjs take <folder> --list=suns --clear` (`tools/today/suns.views`).
- Its design, the liberties, the figures: docs/rust-plan/19-the-suns.md at the root; the science: docs/render-tricks/09-what-a-sun-looks-like.md.
- A block of its own, not fields of the frame's: the frame's is laid out as today's programs have it, and the views recorded with it stay readable.

## Cost

On the card, at 2560 × 1440, timed alone twice, against the suns as they were till that day (2026-12-25, `noon-3517` and `dusk-5046`): the rays and the dark glass 0.017 ms more in the last pass on a world like the Earth, 0.026 under a wide red sun; the disc 0.02 to 0.03 ms more in the sky's pass at noon, 0.01 less at dusk. From space on, step 3's build, twice each: under one sun nothing over 0.03 ms in any pass; under world 182's two, 0.10 to 0.18 ms more in the land's and what stands' own colour pass, 0.03 in the last. From close, with all that moves on it, 1.1 ms in the sky's pass, of a frame of 2 ms; one that lives, 2.0 to 4.2 ms more than that at 2560 × 1440 (2026-12-27: 84 to 106 frames a second near a yellow one and a red dwarf, 111 to 150 before). An eclipse is not timed.

## State

The game's own, the only ones, since 2026-12-25 (the owner: "make those new suns the default straight away, old ones can be dropped"). Every step of its plan is built.
