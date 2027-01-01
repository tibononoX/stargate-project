# The free camera

## Job

The eye that flies by itself (F6; the Ascended Editor's view opens with it), anywhere in the system one is in: low down it goes with the ground, out in space it is untied from its world, and it comes down on any world there. Three cameras, C from one to the next (the owner, 2026-12-31: "multiple camera modes like : fly camera, orbit (planet) camera, ref camera"; [its plan](../../../docs/rust-plan/32-the-free-camera.md)).
**Not its job**: worlds made ahead and one taking the frame ([a world flown over](a-world-flown-over.md), `switching.rs`: the same as for a ship); the ships' flight ([play](play.md)); the keys themselves (`desk/src/fly.rs`, [the window](window-and-devices.md)).

## Owns

- `sim/src/freed.rs`, `sim/src/freed/pace.rs`, `sim/src/freed/round.rs`
- `desk/src/freed.rs`
- `ui/src/pointed.rs`

**Door**: `sim::freed` (`Freed`: `new`, `eye`, `step`; `Camera`: `of`, `next`; `Round`: `new`, `wheeled`; `Goes`, `Skies`; `Pace`, `Push`, `allows`; `is_out`, `pointed`); `desk`'s `freed::Freed` (`bodies`: the sky's, for `switching.rs`) and on `Flown` `flies_free`, `is_out`, `pointed`, `free_speed`, `next_camera`, `camera_wheel`, `camera`, `camera_shown`, `stays_by_its_world` (a test that puts the eye by other worlds without going over to them); `ui::Pointed` (`Here::pointed`, `Here::speed`, `Here::camera`).

Door sum: `1d120eb9`

## In and out

In: each beat, what the hands ask (`sim::beat::Asked`: right, up and ahead, how fast, the turn), and the sky's bodies as they are from the world there, told anew as its clock goes on (`piloting::told`). Out: the eye over the world there (`world::moment::At`), the same eye everything else is drawn and heard from; the body pointed at, for the screens.

## How it is built

**Which camera** (`Camera`; C, `Flown::next_camera`). One alone guessed what was wanted from what one looked at, and turned or steered the view by it: "The snapping or focus ehavior when looking at a body is very weird". Now each does one thing, and nothing is guessed. Its name and its body's are low in the middle of the view, the next one's key in the corner for a while.

- **Fly** (the first; after a walk or a seat, always): exactly where one looks, drawn to nothing. Its up is the one it left with; only close over a body, from a third of its radius down (`LEVEL_BY`), does that body's become its own.
- **Reference** (`Camera::Over`): over a body as over its ground, however high. All of it turns with the way out from that body: gone level it keeps its height, gone aside while it looks at the body it goes round it; let be, its land lies still under it. That up becomes its own as it comes down (`LEVEL_OVER`), not from far off: looking at a body with the way out from it for an up, the mouse would only spin the view. The body: the one pointed at from within sixty of its radii, else the one it is by; low down, the ground there.
- **Orbit** (`Camera::Round`, `round.rs`): the body in the middle, the eye behind it as the view is turned by the mouse or A, D, Space, Ctrl; W, S and the wheel nearer and farther. It turns to it and the system's north becomes its up as it begins, softly; begun on the ground, it rises to a radius over it. Never lower than where the land would tie it.

**Tied, untied** (`is_out`): over its world's ground by more than a fiftieth of its radius (some 130 km on an Earth; 20 km at least) the eye is kept from a body's middle in the ways of the stars (`Freed`), a little lower again over the ground, as `beats.rs` has it: there its way bends round with the ground. It is kept by the body it goes by, else by the one whose pull holds it, a moon it is close to first, so that it goes along with that one as it goes round. Told by the bodies' numbers on the system's map, which are the same from every world: another world takes the frame and nothing of the eye changes (`freed_over`). Put elsewhere by anything else (an order, a spot, a gate), it is taken from there anew: the eye told last is compared.

**How fast** (`pace.rs`; the owner: "Make it behave like ships, in terms of accelleration, with mouswheel to multiply it"). How fast a ship may go where it is (`allows`: near a ground what it stops over, `closing_at`; higher, what each body allows, `space::allowed_in`) and how soon it comes to it (`drive::grows_in`), the jumper's figures. Held, a key speeds it up from rest; let go, it slows in under half a second; asked back, it brakes first. The wheel multiplies how fast and how hard, Shift five times more; it never grows by more than e times in 0.8 s, and never goes more than so large a share of what is left a second, so that no turn of the wheel shoots it off or takes it into a world. From on foot or a seat, and as a run starts again, it sets off from rest. Tied or not, one rule. How fast it goes is written low in the middle as it goes, and as the wheel is turned, with how many times a ship's (`free_speed`).

**What it points at** (`pointed`): a body, or one too small to be aimed at within 2 degrees of the middle, has a thin ring, its name and how far it is (`ui/src/pointed.rs`); a moon not yet seen apart from its planet stands for the planet. It is told alone: it moves nothing. The one its camera goes by is told low in the view instead (`camera_far`).

**The world gone to is made ahead from afar, one rule for it and for a ship** (`sim::near`; the owner, 2026-12-30: "The way we prioritize load etc, with the goal of making it seamless should be the same in a ship or in freecam. And include neightboring bodies likes moons etc"). Only who says where one goes differs (`Flown::goes_to`): the camera, the body last pointed at with W held (`Freed::aims`); a ship, the body set on its list, from the moment it is set, else what its nose was last held on for a second in space (`near::Nose`: turning past a world begins nothing and lets go of nothing). What is made, one at a time (`worlds_wanted`, by `Part`): the world gone to, another half made let go of for it; one about to take the ship; once the first has its scene, its neighbours (a planet's moons; of a moon, its planet and the other moons), two at the most, the largest as seen from it, a giant's moons at once, for it has no ground; the others, as each is neared; out in space the neighbours of one's own world, kept while one is in a ship. Four are held at the most: past that the last ranked goes, never for one ranked after it, never one drawn beside. The neighbours of the world gone to have scenes too, after the worlds one is by, three in all as ever. Each world is told in the log as it comes, and how far off it still is (`ahead: …`). Not made yet, a world keeps the camera off by a quarter of its radius, where its ball is still good to look at, and it goes on down as that world takes it.

**How it turns** (`turned`, `levelled`): left and right round its up, up and down as far as straight, and always level by that up. Close over the world there it turns with the land, so that at rest the land lies still; from 0.5 to 3 of its radii that goes, and farther off it is still among the stars.

**On foot** (F6) only where there is a ground: out in space it stays, and a toast says so (`has_ground`). A ship stays where it was left.

## What is modular

Another camera: a kind of `Camera`, its beat in `Freed::step`, its place in `next`, its word in `Flown::camera` and `hinted.rs`. Its numbers are the constants at the top of `freed.rs`, `pace.rs` and `round.rs`; the ship it goes as, `ship::FLIGHT`.

## What must hold

- It stays among the stars as the world under it turns, and goes with the moon it is by: `it_stays_among_the_stars_as_its_world_turns`.
- One key held, it is at the world it points at as a ship is, sooner with Shift, slower as it nears, never into it: `it_goes_where_it_points`.
- Flying, nothing draws it nor turns its view: `nothing_draws_it_as_it_flies`; looking straight at a body, it turns aside as the hand has it: `looking_at_a_body_it_turns_as_the_hand_has_it`.
- It speeds up while a key is held, slows once let go, brakes before it goes back, the wheel multiplying all that: `it_speeds_up_and_slows_as_a_ship_does`. It never shoots off, however far the wheel is turned, nor over a cliff's edge: `it_never_shoots_off`; nor off at the speed it had before one walked: `a_recorded_walk_and_flight_end_at_the_same_place`.
- Over a body as over its ground, it keeps its height and its body where it was on the view, from close by and from far: `it_flies_over_a_body_as_over_its_ground`; going aside keeps it though one looks beside it: `going_aside_keeps_its_height`.
- Round a body, that body stays in the middle, come to softly, and the view level: `the_body_stays_in_the_middle`; nearer and farther, never too low, risen from the ground evenly: `it_goes_nearer_and_farther_and_rises_from_the_ground`.
- The next camera goes by what one looks at, or by what it is by: `the_next_camera_is_by_what_one_looks_at`.
- At rest close over a land that turns, that land lies still; from any height as it flies over it: `it_turns_with_the_land_close_by`.
- The world gone to is made before any other, but one about to take the ship: `the_world_aimed_at_is_made_first`. It has its neighbours: `a_world_gone_to_has_its_neighbours`; they wait for it: `its_neighbours_wait_for_it`. A nose that sweeps past sends nowhere: `a_nose_that_sweeps_past_sends_nowhere`. With all held that may be: `none_is_let_go_of_for_one_ranked_after_it`.
- Another world's frame changes nothing of it: `another_worlds_frame_changes_nothing`.
- A moon far off is not told from its world, nearer it is: `a_moon_far_off_is_not_told_from_its_world`.
- In the open it never leans, and left alone does not move: `it_never_leans_in_the_open`. What one comes down on does not turn round on the view: `it_comes_down_with_the_ground_under_it`. Leaving, nothing rolls: `nothing_rolls_as_it_leaves`.
- It is untied high up and tied again lower, so that it never goes to and fro: `it_is_untied_high_up_and_tied_again_low`.
- A game opened out in space has it where it was put, from the first beat (`clocked::at_hour` tells how the world is turned before it): `the_night_side_from_afar_stays_dark`.
- How far and how fast are told in the words that fit: `how_far_is_told_in_the_words_that_fit`, `how_fast_is_told_in_the_words_that_fit`.

## Why so

The ships' own rule fits a hill and a planet alike, and one who flies both knows it already. Kept from a body and not from the sun: at the sun's distance the numbers would still do, but a moon would leave it behind.

## Cost

The bodies told and a few sums each beat; nothing on the card.

## State

Works.
