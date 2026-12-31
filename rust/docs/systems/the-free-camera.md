# The free camera

## Job

The eye that flies by itself (F6; the Ascended Editor's view opens with it), anywhere in the system one is in: low down it goes with the ground, out in space it is untied from its world and goes where it points, and it comes down on any world there (the owner, 2026-12-30; [its plan](../../../docs/rust-plan/32-the-free-camera.md)).
**Not its job**: worlds made ahead and one taking the frame ([a world flown over](a-world-flown-over.md), `switching.rs`: the same as for a ship); the ships' flight ([play](play.md)); the keys themselves (`desk/src/fly.rs`, [the window](window-and-devices.md)).

## Owns

- `sim/src/freed.rs`
- `desk/src/freed.rs`
- `ui/src/pointed.rs`

**Door**: `sim::freed` (`Freed`: `new`, `eye`, `step`; `Goes`, `Skies`; `Pace`; `is_out`, `pointed`, `left`); `desk`'s `freed::Freed` (`bodies`: the sky's, for `switching.rs`) and on `Flown` `flies_free`, `is_out`, `pointed`, `free_speed`, `stays_by_its_world` (a test that puts the eye by other worlds without going over to them); `ui::Pointed` (`Here::pointed`, `Here::speed`).

Door sum: `6bcdeb68`

## In and out

In: each beat, what the hands ask (`sim::beat::Asked`: right, up and ahead, how fast, the turn), and the sky's bodies as they are from the world there, told anew as its clock goes on (`piloting::told`). Out: the eye over the world there (`world::moment::At`), the same eye everything else is drawn and heard from; the body pointed at, for the screens.

## How it is built

**Tied, untied** (`is_out`): over its world's ground by more than a fiftieth of its radius (some 130 km on an Earth; 20 km at least) the eye is kept from a body's middle in the ways of the stars (`Freed`), a little lower again over the ground, as `beats.rs` has it: there its way bends round with the ground, and higher up it would miss what one points at. It is kept by the body whose pull holds it, a moon it is close to first, so that it goes along with that one as it goes round. Told by the bodies' numbers on the system's map, which are the same from every world: another world takes the frame and nothing of the eye changes (`freed_over`). Put elsewhere by anything else (an order, a spot, a gate), it is taken from there anew: the eye told last is compared.

**Where it points** (`Freed::step`): W goes straight where one looks. A body too small to be aimed at, within 2 degrees of the middle, is gone to straight (`pointed`); a moon not yet seen apart from its planet stands for the planet; a ring, its name and how far it is are drawn there (`ui/src/pointed.rs`).

**How fast** (`left`, `Pace`): a share a second (0.5; the wheel changes it, Shift five times) of what is left to the ground that is nearest, and no more than of how far off what is ahead is, or 6 million km with nothing there. So it is fast between worlds and slow by one, never past it nor into it. It never comes to that at once: from a gentle start it grows by e times a second at the most, whatever is asked and however suddenly the ground falls away, and slows in a moment; from on foot or a seat, and as a run starts again, it sets off from rest. Tied to its world it goes by the same share of its height and the same pace. How fast it goes is written low in the middle of the view as it goes, and as the wheel is turned, with how many times as fast that has it (`free_speed`, `ui/src/pointed.rs`).

**The world gone to is made ahead from afar, one rule for it and for a ship** (`sim::near`; the owner, 2026-12-30: "The way we prioritize load etc, with the goal of making it seamless should be the same in a ship or in freecam. And include neightboring bodies likes moons etc"). Only who says where one goes differs (`Flown::goes_to`): the camera, the body last pointed at with W held (`Freed::aims`); a ship, the body set on its list, from the moment it is set, else what its nose was last held on for a second in space (`near::Nose`: turning past a world begins nothing and lets go of nothing). What is made, one at a time (`worlds_wanted`, by `Part`): the world gone to, another half made let go of for it; one about to take the ship; once the first has its scene, its neighbours (a planet's moons; of a moon, its planet and the other moons), two at the most, the largest as seen from it, a giant's moons at once, for it has no ground; the others, as each is neared; out in space the neighbours of one's own world, kept while one is in a ship. Four are held at the most: past that the last ranked goes, never for one ranked after it, never one drawn beside. The neighbours of the world gone to have scenes too, after the worlds one is by, three in all as ever. Each world is told in the log as it comes, and how far off it still is (`ahead: …`). Not made yet, a world keeps the camera off by a quarter of its radius, where its ball is still good to look at, and it goes on down as that world takes it.

**How it turns** (`turned`, `levelled`): left and right round its up, up and down as far as straight, and always level by that up. Its up is the one it left with; coming down to a body, and only then, it becomes that body's (`LEVEL_BY`), so nothing rolls by itself as one looks at a body or leaves it.

**By a body** (`about_a_body`, `with_land`): gone aside while one looks at it, from as far as some thirty of its radii (`ROUND_SEEN`), it goes round it, the view with it; gone level low over it, along its ground; gone up, or at another body, straight. Close over the world there it turns with the land, so that at rest the land lies still; from 0.5 to 3 of its radii that goes, and farther off it is still among the stars.

**On foot** (F6) only where there is a ground: out in space it stays, and a toast says so (`has_ground`). A ship stays where it was left.

## What is modular

Its numbers are the constants at the top of `sim/src/freed.rs`.

## What must hold

- It stays among the stars as the world under it turns, and goes with the moon it is by: `it_stays_among_the_stars_as_its_world_turns`.
- One key held, it is at the world it points at in under a minute (15 s with Shift), slower as it nears, never into it: `it_goes_where_it_points`; a little off a far one too, and with nothing before it it does not run off: `it_goes_to_what_is_pointed_at_and_never_runs_off`.
- The world gone to is made before any other, but one about to take the ship: `the_world_aimed_at_is_made_first`. It has its neighbours: `a_world_gone_to_has_its_neighbours`; they wait for it: `its_neighbours_wait_for_it`. A nose that sweeps past sends nowhere: `a_nose_that_sweeps_past_sends_nowhere`. With all held that may be: `none_is_let_go_of_for_one_ranked_after_it`.
- Another world's frame changes nothing of it: `another_worlds_frame_changes_nothing`.
- A moon far off is not told from its world, nearer it is: `a_moon_far_off_is_not_told_from_its_world`.
- It never shoots off: into space in some twenty seconds, some ten with Shift however far the wheel is turned, and no leap over a cliff's edge: `it_never_shoots_off`; nor off at the speed it had before one walked: `a_recorded_walk_and_flight_end_at_the_same_place`.
- In the open it never leans, and left alone does not move: `it_never_leans_in_the_open`. What one comes down on does not turn round on the view: `it_comes_down_with_the_ground_under_it`. Leaving, nothing rolls: `nothing_rolls_as_it_leaves`.
- Gone aside by a body it goes round it, as far off as before: `it_goes_round_the_body_it_is_by`. At rest close over a land that turns, that land lies still: `it_turns_with_the_land_close_by`.
- It is untied high up and tied again lower, so that it never goes to and fro: `it_is_untied_high_up_and_tied_again_low`.
- A game opened out in space has it where it was put, from the first beat (`clocked::at_hour` tells how the world is turned before it): `the_night_side_from_afar_stays_dark`.
- How far and how fast are told in the words that fit: `how_far_is_told_in_the_words_that_fit`, `how_fast_is_told_in_the_words_that_fit`.

## Why so

A share of the way left is the one speed that fits a hill and a planet alike. Kept from a body and not from the sun: at the sun's distance the numbers would still do, but a moon would leave it behind.

## Cost

The bodies told and a few sums each beat; nothing on the card.

## State

Works.
