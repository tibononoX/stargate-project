# A sky at an hour

## Job

Every number the shaders are given of a world's sky, its light and its seasons, at any moment, in any weather, from any eye; how far the eye opens by what it sees.
**Not its job**: where bodies are ([the bodies of a sky](the-bodies-of-a-sky.md)); what an air does to light ([the air's light](the-airs-light.md)); the land's own numbers and its pieces ([land](land.md), [relief](relief.md)); drawing ([sky and air](sky-and-air.md)); what a sun gives and how it looks ([the suns in a sky](the-suns-in-a-sky.md)).

## Owns

- `world/src/sky/mod.rs`
- `world/src/sky/hour.rs`
- `world/src/sky/bodies.rs`
- `world/src/sky/neighbours.rs`
- `world/src/sky/light.rs`
- `world/src/sky/northern.rs`
- `world/rules/northernOn.wgsl`
- `world/src/sky/eye.rs`
- `world/src/sky/shine.rs`
- `world/src/sky/colors.rs`
- `world/src/sky/ground.rs`
- `world/src/sky/seasons.rs`
- `world/src/sky/shed.rs`
- `world/src/sky/given.rs`
- `world/tests/sky.rs`
- `world/tests/sky_hours.rs`
- `world/tests/eye_in_space.rs`
- `world/tests/night_lights.rs`
- `world/tests/common/frame.rs`
- `desk/tests/memory_sky.rs`
- `desk/tests/ball.rs`

**Door**: `sky::northern` (`Northern`, `under_the_ring`, `share`, `side`, `shown`, `STRONGER`: what the northern lights cast on their land, from where, as strong as the sky shows them); `Tones::later` (how much later the south's year is); the cold of a place (`Year`: `Year::now` by the moment's own season, `warmth`, `snowed`, `snow_on`, `SNOWS`: whether snow lies, for what is heard and for a lamp's light by night); `Sky` (`new`, `look_from_high` (that look, or today's: its air, its planets' balls), `at`, `wide_at` (how wide what lights the land is, seen from it, and `SUN_SIZE`, our own sun's: [the light that falls](the-light-that-falls.md)), `turned` (its heavens alone told at a moment, for whoever needs its planet's turn before its beat), `land_light`, `ship_light` (the light on a ship in the air, at its own height), `sun_out_there` (a sun's light on what is in space, by the air it came through), `shine` (what the world's lit side sends back out, `shine::ShineTold`, and `shine::ByHeight`, what it keeps from beat to beat), `wanted`, `opened_by_lamp` (how far the eye opens to a land lit by the Ascended Editor's lamp alone, as a room's walls are metered: [a moment](a-moment.md)), `shafts` (the sun's light through what stands, as it is laid: [a world on the card](a-world-on-the-card.md)), `give`, `give_own`, `give_seasons`, `give_aurora`; `tinted`: the far land coloured by its levels, F4), `Eye`, `frame_at`; `Hour`; `LandLight` (its `beside`: the strongest other sun's way and light, [the suns in a sky](the-suns-in-a-sky.md)), `land_around`, `north_of` (how much of the north's season a place has, by its latitude's sine: ticket 102); `Opened`, `Read`, `Round`, `Room`, `Wanted`, `eye_for`; `Seen`, `give_light`, `give_galaxy`, `give_first_crowns`, `planet_airs`; `Tones`; `Neighbour` (`grounded`); `Grounds` (the grounds the card keeps, as `Sky::grounds` is told them each frame), `SkyPlanet` (its `shone`: what lights its dark side; its `body`, its `ground`: its place among the sky's grounds and its turn, `near`: the finer one's turn), `PLANET_SLOTS`, `Turn`, `ground_turn`, `moon_face`, `turned`; `horizon_dip`, `under` (a body wholly under the horizon), `Sky::culls`, `Sky::grounds_from` (those told to the sky one leaves for this one), `Sky::tell_grounds` (the grounds told, each kept one's mean and the finer one's highest land), `Close::relief`.

Door sum: `21adaa90`

## In and out

In: a world placed (`worlds::Placed`), once; then the server's ms, a weather chosen or none, an `Eye`. Out: an `Hour`, light as a share of the star's, ways in the land's frame or the sky's (right, up, ahead); then the fields of `Frame`.
**It lives**: a `Sky` as long as its world, made aside (40 to 70 ms). An `Hour` is kept and filled again: it asks for no more memory. `Opened` alone goes from a beat to the next: it is told, and answered anew.
In a beat: `at`; `wanted` with what was read of the sky's picture; `settled`; `land_light` with the sky's light table; `give`, `give_seasons`, `give_light`, `give_galaxy`, and `give_aurora` where there are northern lights.

## How it is built

- `Hour` holds what moves. Each body's light is worked out from what it reflects, its phase and what hides it; the six brightest light the land and the air.
- Within 5 km of the gate the sky is the gate's; farther, the place's under the eye; over 100 km each body is seen from the eye itself (`ORBIT_FROM`).
- The land's light: the strongest body's comes one way and casts the shadows; the others', the sky's and the night's are the shade's.
- What a star gives now is `Hour::star`, its flare in it, never `Sky::star` alone, which is its steady light; what a hidden one leaves is `Hour::left`. How much of each is hidden is `Hour::hides`: by moons and planets, and from orbit by the world under the eye.
- `Sky::weather` (`weather::AtEye`) is the weather where the eye is, told by whoever draws the clouds over the sky (`desk::clouded`): how much of the sun they hide, which its glare and rays go by (`Hour::before`), and of the sky overhead, by which a low sun lights the land (`Hour::under`, beside `Sky::night`); its rain, snow and fog. The clouds drawn hide the stars, the moons and the northern lights themselves. None told: clear. One forced (`When::forced`: `--clear`, the Ascended Editor, a test) is taken in its place.
- The eye meters the sky, the land round it, the sun, what is under it; it opens by how much less an eye sees in the dark, not all the way; in a room (`Room`), by the room as much as it sees of it: `share` to close for its lamps, `opens` to open for its dark: as to the light of all that is on screen on the whole, a fifth at the least, whatever a ship's engine, its mode and its HUD do (the owner, 2026-12-28: parked or hovering by day, the land outside was white): `by_a_window_the_eye_is_used_to_the_day`. Aboard a ship both go by what is on screen, not by where the eye is (`sim::aboard::in_view`; the owner, the same day): `the_eye_goes_by_what_is_on_screen_not_by_where_it_is`.
- A cover's colours are four, one a season; the planet's south is half a year behind its north. Its plants' are made of its grass where grass grows on it (`Tones::new` given the world's grass: its kinds' green, dried towards their straw as the land's seasons dry it, by how much of it grass takes; docs/plant-maker-plan/14), never its grass of its ground.

- **The sun looked at from space** (`eye.rs` `sun_veil`, since 2026-12-29; the owner: "the sun washes out everything"): what a small sun closes the eye by grows as one looks nearer to it, and is held to what it is twenty degrees beside it (`LOOKED_AT`). Without that a sun rising over a planet shut the eye some three hundred times over in a second: the lit rim, the stars and the planet went black round a white dot. A sun wide in the sky, close to, closes it as before (`SMALL_SUN`): `a_small_sun_looked_at_does_not_shut_the_eye`.
- **A sun under the level still lights high ground** (`light.rs` `light_at`, 2026-12-31, ticket 277): seen from a summit it sets some degrees under the level (4.5 from 18 km up). As long as any of its light comes, the land's light is told from the level on its side; from overhead only once there is none. Told from overhead at once, the snow round the eye was as bright as at noon.
- **What a world's lit side sends back** (`shine.rs` `Sky::shine`, since 2026-12-30; [the plan's part 12](../../../docs/rust-plan/15-the-new-light/12-sunrises-from-the-ground.md)): one sum from the ground to deep space, over all of the face in view, each place lit by its own
  sun's height; told as a colour, a way and how wide it is. What is in space is lit by what truly comes to it through the air it came by (`edge.rs` `sun_out_there`, `Sky::ship_light`), and the eye out there goes by the same (`Sky::metered`): by the ground's light, a ship in a rising
  sun was 26 to 65 times too bright. How bright a place is by its sun's height (`ByHeight`, 81 ways down through the air) is kept while the air and the table on the ground stay as they are.

## What is modular

A body more that gives light: a name in `LightOf`, its line in `Sky::lights`. A cover: its line in `paint_of`, or in `after` and what follows it.

## What must hold

- A planet's ball in the sky is of its own scene's colours at every phase, its ground there once it is in view, wherever one stands: `a_planet_s_ball_is_lit_as_its_own_scene`, `a_body_in_the_middle_of_the_view_is_in_it_wherever_one_stands`.
- Ten hours of five worlds (a giant's moon, another planet, one by a black hole), on foot, high, far out, in several weathers, the eye through three beats: the sky's, the light's and the seasons' numbers, the land's light and the eye's opening are what they were (`given/ours/hours`, kept again with `STARGATE_KEEP=1` by what moves them on purpose): `a_sky_at_any_hour_is_as_it_was`.
- Bodies wholly under the horizon are left out (the owner's rule: nothing drawn that cannot be seen): the world's own ball between the eye and them (`horizon_dip`: the horizon sinks as the eye rises), their top edge too; the moons kept are then the widest of those over it, and no ground is baked for those left out (the game asks only for what the sky lists). `bodies_under_the_horizon_are_left_out` (33 left out in the 10 hours kept here). Hills are not yet counted, only the ball; nor the giant, drawn apart.
- Once filled, it asks for no memory: `a_sky_asks_for_no_memory`.
- Its calendar goes at its orbit's pace, its system's bodies': `its_seasons_go_at_its_orbit_s_pace`.
- From high up, for now, no haze over the land: the near air's haze and dust none, the weather's fog and dust none, its gas kept; today's look keeps them (`HAZE_ON_LAND`, [sky and air](sky-and-air.md)): `the_land_is_seen_through_its_gas_alone`.

## Why so

- **Its year at Kepler's pace** (2026-12-22, docs/planet-plan/03-orbits.md): the sky's environment carries its year with its orbit (`Year::round`: the gate's world's from its system's bodies, `round_of`; another world's its own), so its seasons, its sun's height and its tones follow where the scene's sun is.
- On foot the land's passes are given no `u_globe`, and the sky's is. One block cannot hold both: `give_own` goes over a copy, for the sky's pass.
- **An eclipse dims the star for all alike** (`give_eclipse`: `u_star` what is left of it, `u_sunShows` and every other body's light shares of that). Dimmed for the sky's pass alone, till 2026-12-31, the air before the land and the clouds stayed lit as by day to an eye open for the dusk: from the air, a wood under its giant's shadow stood drowned in blue. The eye is told it too, of the land it sees from high up (`metered`): by day's light there it closed, and from 12 km all was black. A moon's eclipse gives way as one rises past its shadow (`in_its_shadow`): the shadow itself, a spot crossing the world, is not drawn.
- **A moon's light and the giant's come from where their discs are seen** (`Sky::lights`: from the ground under the eye, as `discs`; from far out, by degrees, from the world's middle). Told from its middle at all heights, till 2026-12-31, a near moon's glow in the air stood four degrees over the moon, up to nineteen on some worlds (`a_moon_s_light_comes_from_its_disc`).
- A giant holds its moons as any planet, but is never `Close`: today gives its sky no relief, no glow.
- A body's ground is drawn on its disc once the card keeps it (today's planetsFrom `ground` and `near`), and its light told by what that ground reflects, from what its air does at 49 phases, worked out once as the sky is made (`Drawn::by`: 15 ms a planet with air, worked out again for all of them in a frame each time one's ground came, till 2026-12-25): the game tells the sky which (`Sky::grounds`, by each body's place on its system's map, none the world itself, and how each lies on its ball), and each body seen gets its place among the sky's grounds (a planet's its place among its neighbours, the world itself from far out the last of the planets', the moons' after them, by how wide they look) and its turn now (`ground_turn`: by its axis and its prime meridian, a moon's face to its planet), in `u_planetAirs` (its fifth row's fourth, -1 none; its sixth's, 1 the finer one) and `u_planetTurn`. One finer ground is drawn, the widest-looking body's that has one. That the turn takes the land's way onto its map: `a_ground_is_turned_onto_its_map`. Once a planet's or the world's own ground is kept, it is lit by what that reflects on the mean in place of its seed's estimate (`Sky::tell_grounds`, today's groundLight: its light, its spread, the land's light by it), and again by its estimate once let go of (going over to another world, its sky is told them at once: `Sky::grounds_from`; the balls were bare for a frame); a moon is drawn by it (`SkyPlanet::mean`); the planet holding the eye, with its finer ground drawn, is lit with its relief (`u_nearClose`'s first: that ground's highest land, its radii; its heights in that ground's alpha). That the relief is told: `a_near_planet_s_relief_is_told`.

## Cost

2026-12-17, one core, seed 114 (a giant's moon), an hour with all it gives: 48 µs at life's pace, 0.3 ms as an aurora's light is worked out again, every 2 s of its time.

## State

Works. `u_auroraOn` is told (`give_aurora`). Not here yet: the crowns of woods from afar, but for a world without plants (`give_first_crowns`): `u_crowns`, `u_crownWays`, `u_cover*` are read off the trees' pictures, and turn with each species' year, whose leaves and colours are not made yet ([a world's numbers](a-worlds-numbers.md)), the light tables a card makes (`u_manyTimes`, `u_skyLight`).
