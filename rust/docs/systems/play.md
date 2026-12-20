# Play

## Job

Play at a fixed beat: what is asked, the state it moves, the clock its worlds go by; the same state and the same asks give the same result, to the bit. Begun: the clock, walking, the beat, the puddle jumper's body, the binds.

**Not its job**: what a world's sky is at a moment ([sky](sky.md)); the window's keys ([window and devices](window-and-devices.md)); drawing.

## Owns

- `sim/src/lib.rs`
- `sim/src/beat.rs`
- `sim/src/binds.rs`
- `sim/tests/binds.rs`
- `sim/src/clock.rs`
- `sim/src/foot.rs`
- `sim/tests/walk.rs`
- `sim/src/met.rs`
- `sim/tests/met.rs`
- `sim/src/ship.rs`
- `sim/src/aloft.rs`
- `sim/tests/ship.rs`

**Door**: the jumper's body (`ship`): `Body` (`parked`, `powered`, `flight_mode`, `height_over`), `Ask`, `World` (`plain`), `Near`, `Flight`, `Limits`, `FLIGHT`, `flown`, `chart_field`, `spun`, `Way`, `way_on`, `guard_of`, `closing_at`, `speeds_at`, `well_at`, `matrix_of`, `round_up`, `LONG`, `WIDE`, `HANG`, `STANDS`, `FEET`, `GEAR_LEAST`, `GUARD`. It high up (`aloft`): `Aloft`, `Space` (`plain`), `Other`, `Pull`, `flown_aloft`, `aloft_of`, `chart_of`, `quat_of`, `apses_of`, `carried`, `MOVING_NEAR`, `OTHERS`. The binds (`binds`): `Binds` (its `Default` the owner's), `FootKeys`, `Key` (`of`, `code`), `Press`, `Source`, `Device`, `AxisBind`, `Tuning`, `TUNING`, `DEAD`, `AXES`, `BUTTONS` and each one's place (`POWER`, `MODE`, `REVERSE`, `LIGHTS`, `RAMP`, `LEAVE`, `LOOK`), `Now`, `Pad`, `tuned`, `press_of`, `raw_of`, `held_of`, `ramped`, `flight_of`, `stick_moved`, `recentred`, `Throttle` (`on`, `set`), `THROTTLE_SLIDES`, `LEVER_MOVES`, `LEAVE_HOLD`, `from_keys`, `from_pad`, `Feet` (`read`). The beat (`beat`): `BEAT`, `MOST`, `Beats` (`due`), `Asked`, `written`, `read`. `clock::DayClock` (`live`, `held`, `moment`, `is_live`, `paced`, `moved_to`, `arrived`), `REAL`, `PACES`, `DAY_LEAST`, `day_ms`, `pace_of`, `real_moment`, `day_words`, `sky_every`. On foot (`foot`): `moved` (him so many seconds later, asked so, on such a ground, under such a pull), `Mover` (`standing`), `Input`, `Pace`, `STILL`, `Ground` (its `earth`, its `blocks`), `Solid` (`boxed`), `turn_to`, `MOVES`, `RADIUS`, `TALL`, `DUCK`, `STEP`, `BUMP`, `G`. What he meets (`met`): `RockHere` (`top`, `solids`), `rocks_top`, `laid` (`Lies`), `round_solid`.

Door sum: `ee984e2d`

## In and out

In: the real clock's reading (ms since 1970), a pace picked, a world's day (ms of the rules' clock). Out: the moment a world shows (ms of the rules' clock), which its sky, its seasons and its light are all worked out from.

## How it is built

Today's `camera/dayClock.ts`. The rules' clock (the 2D game's) runs its worlds sixty times as fast as life (`rules::ephemeris::EARTH_PACE`: an Earth's day in 24 minutes); a moment here is one of that clock's, gone through at a speed: `REAL`, a sixtieth, as life goes (1x, the default: the moment is the real date's, so every player's sky is the same and the Earth's is the one outside now); 0, held; faster by the pace picked (10x, 60x, 300x), but never so fast that a day passes in under four seconds. A clock is four numbers: the moment it showed at a real time, its speed, the pace asked. Through the gate the moment goes on, at the pace the world arrived at allows.

**On foot** (`foot.rs`; today's `camera/onFoot.ts` `moved`, as Play in 3D calls it). The ground is one height at a place (the land, a rock's top or a ship's floor where they are higher: whoever asks puts them together) and what one bumps into (`Solid`: a box with a level or sloping top, an underside if one can go under it, or an outline of its own with its top over each place, a rock's). A beat is cut in steps of 1/90 s at the most. In each: his speed goes towards what is asked as fast as his legs can (14 m/s² to start, 15 to stop, 20 to turn back, 6.5 in the air; walk 1.5 m/s, run 3.8, sprint 6.2, crouched 0.95), no further ahead of his legs than 1.6 m/s where his body says how they carry him; a wall stops him and takes his speed that way, a rock's side as it is, its top walked up where it is no steeper than some 48 degrees; what is up to 30 cm over his feet he bumps onto, risen at 2.5 m/s; more than 22 cm down, he falls; a jump leaves the ground at 4.65 m/s after his knees bend 0.06 s, counts if pressed 0.12 s early or 0.09 s late, is cut short if let go; under what hangs lower than he is tall he stays crouched. He turns to the way he goes, 15 radians a second at the most. Not here, because Play in 3D's own frame never meets them: the 2D game's screen sides, its gate's ring, its steps and what is climbed with the hands (today's acts: no solid to stand on is told there; a thin low block could be vaulted, which is left out).

**What he meets** (`met.rs`; today's `camera/rockSolids.ts`). A rock is met as it is drawn: its shape (`forms::rocks::shape`: each piece's outline seen from above and its peak, and its top's height over a grid of 32 by 32) laid where it lies by the same nine numbers as its model (`laid`: the worn and the broken lean a little their own way, the flat slab lies nearly level, on their ground's slope). Each piece is a `Solid` with its outline on the chart and its top over each place of it (the way straight down taken into the rock's frame, three steps); where one stands on a rock its top is the ground. A stump is a post of eight sides. The program gathers the rocks and stumps within 6.5 m of him each metre he goes (`desk/src/underfoot.rs` `met`, `walking.rs`); trees' trunks stop nobody, as in today's game.

**The beat** (`beat.rs`). Play goes on by beats of 1/120 s however long a frame took (`Beats::due`: the time owed, in whole beats; a late frame does eight at the most, then time slips), so that the same asks from the same place give the same result. What is asked in a beat (`Asked`: to the right, up, ahead; faster; on foot or flying; the eye's way; a free eye's speed) can be kept and played again (`written`, `read`: 49 bytes a beat). The program goes by them (`desk/src/flown.rs` `go`, `keep`, `kept`, `play`; `--keep=<file>` writes the asks as the window closes, `--play=<file>` plays them before a picture): played again from the same place, a walk and a flight end at the same place to the bit, as long as the land they cross was there both times (a square of land or a tile of rocks that comes later one time than the other is met later: what whoever plays must wait for is not yet said by the beat).

**The puddle jumper's body** (`ship.rs`; today's `camera/jumperFly.ts` `flown`). A body: where it is on the chart, its speed, how it is turned (a quaternion), its turning about its own axes, its power and how far that has come up, its pods' way out. Each beat, in steps of 1/240 s: the world's pull (straight down, or `chart_field`: Newton's on the chart, with what the chart's curving and the planet's turning take); the ground under its belly's six points, pressed into it as springs with their damping and friction (stiff enough to sink a centimetre under its weight, never softer than on the Moon); and, powered and not resting, its drive, a flight computer: what is asked (`Ask`: ahead, aside, up, three turns, each -1 to 1) is a speed along each of its own ways and a turning about each axis, reached as fast as its limits there allow (`Flight`: pods in, hover, its speeds grown with its height over the land; pods out, flight mode, from 7 m up, with its altitude, never past what the air lets it go), the pull met, its push ahead eased in. In flight mode it never comes under 7 m over the land, looking up to 3 s ahead; it never closes on the ground or on another body (`Near`) faster than it could stop from, braking at 0.4 of the 12 g its drive bears. Powered off anywhere it falls as it was going; at rest and asked nothing it sleeps. High up, where the chart no longer holds a place true, it is kept from its planet's middle (`aloft.rs`, today's `flownAloft`): flown each beat by the same step in a level frame of its own where it is, its pull as the square of how far it is, the land's frame turning under it, a moon's pull that carries it, the other bodies about guarded against (sixteen at the most), a small moon's own shape its ground; `aloft_of` and `chart_of` pass between the two, `apses_of` is its orbit as Kepler has it, `carried` moves it with the chart. The owner's saved flight numbers (`web/src/defaults/jumperFlight.ts`) are none yet: `FLIGHT` is today's own.

**The binds** (`binds.rs`; today's `camera/binds.ts`, and `footControls.ts` for who walks). What is held (`Now`: the keys down, each by its place on the keyboard under the name browsers give it; the mouse as a stick; the devices, each with its name, its axes and its buttons) becomes what is asked, so that the rules never see a key. In flight each of the six ways (`AXES`) takes the strongest of its axes, each tuned as DCS World's are (turned round, a dead zone, a saturation, a curve, a throttle's whole way one way), and of its keys and buttons together, ramped over 0.3 s; the mouse is a stick in a circle of 250 px that comes back to its middle; in flight mode the throttle is a setting kept where it is left (`Throttle`), slid by keys, set by a lever where it stands. A device is told by its name, or none for any controller laid out as the standard one. On foot (`Feet::read`): the keys' way and each standard controller's stick (or its cross), the strongest; sprinting by Shift or a stick pressed, walking by a tap of the walk key or the left bumper until one sprints somewhere. The walk key's tap is told from what is held beat by beat (held with a key that is not his: no tap), where today's page told it from the browser's own key events.

## What is modular

Another pace: a number of `PACES`.

## What must hold

- Frames of any length make whole beats, and asks are read as written: `frames_of_any_length_make_whole_beats`, `asks_are_read_as_they_were_written`.
- A minute on foot among the rocks then a flight, kept and played again, end at the same place to the bit: `a_recorded_walk_and_flight_end_at_the_same_place` (desk's).
- The jumper flies as today's: over the same made-up hills, parked, powered, lifted, flown by the same asks, in flight mode and back, powered off in the air, landed, powered again; 9000 beats twice (a plain world with a sea and an air; Newton's on the chart with another body about, carried, held against a speed); every twentieth moment is today's to the bit: `it_flies_as_today`.
- High up it flies as today's: 3000 beats over a turning world with an air and a moon about, 3000 over a small rock of a moon come down on, its orbit, back on the chart and carried; to the bit: `high_up_it_flies_as_today`.
- The controls are read as today's: 2400 beats of keys, a mouse, a standard controller, a lever and a stick of their own by the same seeded chance; what flight is asked, the throttle's setting, the buttons held, what who walks is asked, to the bit: `the_controls_are_read_as_today`. The walk key's tap: `a_tap_of_the_walk_key_toggles_walking`.
- A rock is met as today's: how it lies (three ways), its top over sixty places, its outline and box, a round post, to 1e-9: `a_rock_is_met_as_today`.
- He walks as today's: the same made-up ground (a slope with a ledge, a post, a low beam, a rock with its outline and sloping top), the same asks, 6000 beats, half of them under 0.4 of the Earth's pull; every twentieth moment is today's to 1e-9 (4e-16 found): `he_walks_as_today`, where today's answers are at hand.
- Live, it shows the real moment and stays live through the gate; 1x is real life, an Earth's day a real day; a day never passes in under four seconds; held is held: `live_it_shows_the_real_moment_and_stays_live_through_the_gate`, `one_is_real_life_and_a_day_never_passes_in_under_four_seconds` (today's `dayClock.test.ts`, what of it is the clock's own).

## Why so

One moment for all a world shows, as today: nothing in the sky has a clock of its own.

## Cost

Nothing: a few sums a beat.

## State

Begun on 2026-12-20 (plan, part 06, phase 5, step a). Walking since the same day (step c): the program walks by it (`desk/src/walking.rs`: the land as it is drawn, the rocks and stumps near), under the Earth's pull on every world as today's game has him. The beat and the asks kept and played since the same day (steps a, h). The jumper's body since the same day (step f, begun): not flown by the program yet; its views that follow, its ramp and its seats are not moved. Where a ground is made of sines, V8's sine and ours part in the last bit now and then, and a hard landing spreads it (5e-12 after 9000 beats): the test's hills are sums and shares alone. Not yet: one state for all that plays (the walker is the program's own, `desk/src/walking.rs`); the binds are moved (step d) but the window's keys still ask directly, and no controller is read yet; binding by hand, the binds kept, and their names come with the options (phase 8); which surface is underfoot (land, rock, floor: for footsteps); a ship's floors and walls; the gate's posts and the DHD; an hour or a day picked by hand (`setHourDay`, which needs the sky's hour); the program still keeps its own pace (`desk/src/flown.rs`).
