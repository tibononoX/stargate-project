# Play

## Job

Play at a fixed beat: what is asked, the state it moves, the clock its worlds go by; the same state and the same asks give the same result, to the bit. Begun: the clock alone.

**Not its job**: what a world's sky is at a moment ([sky](sky.md)); the window's keys ([window and devices](window-and-devices.md)); drawing.

## Owns

- `sim/src/lib.rs`
- `sim/src/clock.rs`

**Door**: `clock::DayClock` (`live`, `held`, `moment`, `is_live`, `paced`, `moved_to`, `arrived`), `REAL`, `PACES`, `DAY_LEAST`, `day_ms`, `pace_of`, `real_moment`, `day_words`, `sky_every`.

Door sum: `3a4477b9`

## In and out

In: the real clock's reading (ms since 1970), a pace picked, a world's day (ms of the rules' clock). Out: the moment a world shows (ms of the rules' clock), which its sky, its seasons and its light are all worked out from.

## How it is built

Today's `camera/dayClock.ts`. The rules' clock (the 2D game's) runs its worlds sixty times as fast as life (`rules::ephemeris::EARTH_PACE`: an Earth's day in 24 minutes); a moment here is one of that clock's, gone through at a speed: `REAL`, a sixtieth, as life goes (1x, the default: the moment is the real date's, so every player's sky is the same and the Earth's is the one outside now); 0, held; faster by the pace picked (10x, 60x, 300x), but never so fast that a day passes in under four seconds. A clock is four numbers: the moment it showed at a real time, its speed, the pace asked. Through the gate the moment goes on, at the pace the world arrived at allows.

## What is modular

Another pace: a number of `PACES`.

## What must hold

- Live, it shows the real moment and stays live through the gate; 1x is real life, an Earth's day a real day; a day never passes in under four seconds; held is held: `live_it_shows_the_real_moment_and_stays_live_through_the_gate`, `one_is_real_life_and_a_day_never_passes_in_under_four_seconds` (today's `dayClock.test.ts`, what of it is the clock's own).

## Why so

One moment for all a world shows, as today: nothing in the sky has a clock of its own.

## Cost

Nothing: a few sums a beat.

## State

Begun on 2026-12-20 (plan, part 06, phase 5, step a). Not yet: the fixed beat itself, what is asked, the state; an hour or a day picked by hand (`setHourDay`, which needs the sky's hour); the program still keeps its own pace (`desk/src/flown.rs`).
