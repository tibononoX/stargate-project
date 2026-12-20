# Play

## Job

Play at a fixed beat: what is asked, the state it moves, the clock its worlds go by; the same state and the same asks give the same result, to the bit. Begun: the clock, and walking.

**Not its job**: what a world's sky is at a moment ([sky](sky.md)); the window's keys ([window and devices](window-and-devices.md)); drawing.

## Owns

- `sim/src/lib.rs`
- `sim/src/clock.rs`
- `sim/src/foot.rs`
- `sim/tests/walk.rs`
- `sim/src/met.rs`
- `sim/tests/met.rs`

**Door**: `clock::DayClock` (`live`, `held`, `moment`, `is_live`, `paced`, `moved_to`, `arrived`), `REAL`, `PACES`, `DAY_LEAST`, `day_ms`, `pace_of`, `real_moment`, `day_words`, `sky_every`. On foot (`foot`): `moved` (him so many seconds later, asked so, on such a ground, under such a pull), `Mover` (`standing`), `Input`, `Pace`, `STILL`, `Ground` (its `earth`, its `blocks`), `Solid` (`boxed`), `turn_to`, `MOVES`, `RADIUS`, `TALL`, `DUCK`, `STEP`, `BUMP`, `G`. What he meets (`met`): `RockHere` (`top`, `solids`), `rocks_top`, `laid` (`Lies`), `round_solid`.

Door sum: `589e57ea`

## In and out

In: the real clock's reading (ms since 1970), a pace picked, a world's day (ms of the rules' clock). Out: the moment a world shows (ms of the rules' clock), which its sky, its seasons and its light are all worked out from.

## How it is built

Today's `camera/dayClock.ts`. The rules' clock (the 2D game's) runs its worlds sixty times as fast as life (`rules::ephemeris::EARTH_PACE`: an Earth's day in 24 minutes); a moment here is one of that clock's, gone through at a speed: `REAL`, a sixtieth, as life goes (1x, the default: the moment is the real date's, so every player's sky is the same and the Earth's is the one outside now); 0, held; faster by the pace picked (10x, 60x, 300x), but never so fast that a day passes in under four seconds. A clock is four numbers: the moment it showed at a real time, its speed, the pace asked. Through the gate the moment goes on, at the pace the world arrived at allows.

**On foot** (`foot.rs`; today's `camera/onFoot.ts` `moved`, as Play in 3D calls it). The ground is one height at a place (the land, a rock's top or a ship's floor where they are higher: whoever asks puts them together) and what one bumps into (`Solid`: a box with a level or sloping top, an underside if one can go under it, or an outline of its own with its top over each place, a rock's). A beat is cut in steps of 1/90 s at the most. In each: his speed goes towards what is asked as fast as his legs can (14 m/s² to start, 15 to stop, 20 to turn back, 6.5 in the air; walk 1.5 m/s, run 3.8, sprint 6.2, crouched 0.95), no further ahead of his legs than 1.6 m/s where his body says how they carry him; a wall stops him and takes his speed that way, a rock's side as it is, its top walked up where it is no steeper than some 48 degrees; what is up to 30 cm over his feet he bumps onto, risen at 2.5 m/s; more than 22 cm down, he falls; a jump leaves the ground at 4.65 m/s after his knees bend 0.06 s, counts if pressed 0.12 s early or 0.09 s late, is cut short if let go; under what hangs lower than he is tall he stays crouched. He turns to the way he goes, 15 radians a second at the most. Not here, because Play in 3D's own frame never meets them: the 2D game's screen sides, its gate's ring, its steps and what is climbed with the hands (today's acts: no solid to stand on is told there; a thin low block could be vaulted, which is left out).

**What he meets** (`met.rs`; today's `camera/rockSolids.ts`). A rock is met as it is drawn: its shape (`forms::rocks::shape`: each piece's outline seen from above and its peak, and its top's height over a grid of 32 by 32) laid where it lies by the same nine numbers as its model (`laid`: the worn and the broken lean a little their own way, the flat slab lies nearly level, on their ground's slope). Each piece is a `Solid` with its outline on the chart and its top over each place of it (the way straight down taken into the rock's frame, three steps); where one stands on a rock its top is the ground. A stump is a post of eight sides. The program gathers the rocks and stumps within 6.5 m of him each metre he goes (`desk/src/underfoot.rs` `met`, `walking.rs`); trees' trunks stop nobody, as in today's game.

## What is modular

Another pace: a number of `PACES`.

## What must hold

- A rock is met as today's: how it lies (three ways), its top over sixty places, its outline and box, a round post, to 1e-9: `a_rock_is_met_as_today`.
- He walks as today's: the same made-up ground (a slope with a ledge, a post, a low beam, a rock with its outline and sloping top), the same asks, 6000 beats, half of them under 0.4 of the Earth's pull; every twentieth moment is today's to 1e-9 (4e-16 found): `he_walks_as_today`, where today's answers are at hand.
- Live, it shows the real moment and stays live through the gate; 1x is real life, an Earth's day a real day; a day never passes in under four seconds; held is held: `live_it_shows_the_real_moment_and_stays_live_through_the_gate`, `one_is_real_life_and_a_day_never_passes_in_under_four_seconds` (today's `dayClock.test.ts`, what of it is the clock's own).

## Why so

One moment for all a world shows, as today: nothing in the sky has a clock of its own.

## Cost

Nothing: a few sums a beat.

## State

Begun on 2026-12-20 (plan, part 06, phase 5, step a). Walking since the same day (step c): the program walks by it (`desk/src/walking.rs`: the land as it is drawn, the rocks and stumps near), under the Earth's pull on every world as today's game has him. Not yet: the fixed beat itself, what is asked from keys, the state; which surface is underfoot (land, rock, floor: for footsteps); a ship's floors and walls; the gate's posts and the DHD; an hour or a day picked by hand (`setHourDay`, which needs the sky's hour); the program still keeps its own pace (`desk/src/flown.rs`).
