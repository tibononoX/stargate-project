# The arrival

## Job

How soon the jumper is at a place, how much of the most it may go it goes, and its going there by itself: the way to a place, gone down in thought by the flight's own rules; a hand that flies it there as a pilot's would. [Plan 16,
phase 3](../../../docs/rust-plan/16-flying-better/05-speed-read-and-the-arrival.md). **Not its job**: the rules of the flight ([play](play.md): nothing here changes them); how the tabs are laid ([the HUD](the-jumpers-hud.md)); which
place is picked ([its displays](the-jumpers-hud-displays.md)).

## Owns

- `sim/src/arrive.rs`
- `sim/src/bring.rs`
- `sim/tests/arrive.rs`
- `sim/tests/bring.rs`
- `sim/tests/by_hand/mod.rs`
- `desk/src/arriving.rs`
- `desk/src/bringing.rs`

**Door**: `sim::arrive`: `To`, `OVER_PLACE`, `HOVERS`, `BESIDE`, `EASES`, `NEARS_OUT`, `LEVELS`, `Route` (`of`, `told`, `at`, `long`), `Rules` (`of`, `over`, `over_land`, `level`, `nears`, `sea`, `radius`, `flight`), `time_left`. `sim::bring`: `Bring` (`new`, `set`, `beat`), `Sees`, `Gives`, `Stands`, `heads`, `NOSE`, `ALONE`, `LEAST`.
`desk::arriving`: `Aim`, `Soon`, `Arriving` (`target`, `bringing`, `left`, `told`, `on`, `step`, `over`), `Read` (`of`; `free`: nothing keeps it off the ground, its mode amber), `CLIMB`; `Piloting::from_middle`. `desk::bringing`: `Bringing` (`off`, `says`, `has`, `since`, `has_it`, `by`, `let_go`, `beat`).

Door sum: `c2cc97e7`

## In and out

In: the jumper flown (`Piloting`), the world it is by and the sky's bodies as play was last told them, the throttle; what is picked (`Go::aim`), or with nothing picked what one goes at, within 7° of the way one goes. Out: how long it still is
(`Soon`, for the marks; `Read`, for the tabs: how much of the most it goes, where the throttle takes it, the notch, who holds it back, how far up space mode takes over); while it brings itself in, what is asked of the jumper this beat, in the
pilot's place.

## How it is built

**The way** (`Route`): straight from where it is; round a body that stands between, twice as high as space begins over it, where space mode has wholly come in (hugging the air's top it goes 3 km/s, up there 40 times that): an arc between the
two places where the straight way touches it, up to it first if it is lower. To a place of the ground no farther than 5 km, as high as it is; farther, up as steep as it is long, to a quarter of what is more, that same height at the most, then
down as steeply to 60 m over the ground 700 m before it, and in low. To a body, to 100 km over it, or a quarter over where space begins there.

**The time** (`time_left`): 96 places of that way at the most, each at a share of what is left, nearer each other as it nears; at each the most it may go there by the flight's own functions (`space_most`, `limits_of`, `grows_in`), the throttle's
share of it, looked at nearer by halves where it must be far slower, as down into the air; to a place of the ground never more than it can slow down from (`Rules::nears`: by three tenths of what flight mode can, a fifth of its most a second; its speeds by its height over the land, as high as it is under it and at the place, `Rules::over_land`; its drive's part more from 16 km off, to 45 m/s at 220 m, then as hovering, to 25 m beside it), over a body no faster than its hand would go, and its stop there added (14.5 s from 4 km off, less from slower), since it is to stop there; between them its speed grows and falls as the drive's does. It goes down the way as it is really flown (`Route::told`): out of the air at 119 km/s the jumper turns down some
1.2 s after its way does, so it comes down nearer the place and steeper; by the way itself (`Route::of`) a third too much was told, half way. Four times a second (`Arriving`); between, it counts down, and a small difference is taken by and by, so that the figure never jumps. None where it would take over 6 hours.
Hovering, the distance over the speed, but while it is brought in; so in orbit mode.

**The hand** (`Bring`): it looks some way ahead on the way and turns the nose there, asks for a speed that would take it to the end in 2.5 s (in the air, to a place of the ground, `Rules::nears`), never past the throttle the pilot had set; ten times a second it looks at the land eight places ahead, 10 s of its way, and rises to pass 200 m
over it, less as it nears the end; within 220 m of a place (or 2.5 s) it goes on in hover, level, to 25 m beside it and 30 m up, over the ground really there where that is higher than its world's map told (`over_place`; ticket 235); over a body it brings its nose down to the horizon, then hovers. It gives a pilot's asks only (`Gives`: the ways, the throttle, the mode), before they are kept: a flight played again is the same.
No nearer in 20 s, it hovers and says it knows no way.

**Who has the hand** (`Bringing`): it takes it in flight and space mode, a place picked, the nose within 10° of the way, of the place or, to a place of the ground, of what lies between the two (a level nose towards a place far round the world: ticket 279), over 6 s to go, the throttle not at nothing, nothing touched for 2 s. A way moved by 4 % or held, the throttle, the
mode, the engine, the seat give it back at once, as it is, the throttle where it was left; a device's lever that stands where it stood is no touch. The player's option "Auto-approach" (among the settings of [its display](the-jumpers-hud-displays.md)) is the last word. The tab says BRINGING IN, or NO WAY IN; a
light runs along the edge as it takes the hand or gives it back.

## What is modular

Another end than hovering beside is another stage of `Bring::beat`; setting down is the player's. Whatever asks how soon a place is reached asks `time_left`, never a distance over a speed.

## What must hold

- The time told is the time it takes to a stop there, within a tenth and three seconds from two fifths of the way on, and always goes down, from planet to planet at full throttle and at three quarters: `the_time_told_is_the_time_it_takes`; and as
  its hand brings it in, over a body or beside a gate a third of a world away, within a fifth and four seconds from a tenth of the way on: `it_stops_over_a_body`, `it_comes_to_a_gate_from_orbit`.
- The way goes round what stands between and never through: `the_way_goes_round_what_stands_between`.
- Brought in, it stops over a planet, level: `it_stops_over_a_body`; from orbit it comes to a gate behind a ridge, 30 m up beside it, and is never on the ground: `it_comes_to_a_gate_from_orbit`.
- Any touch is known, a lever that stands still is none: `any_touch_is_known`.
- No memory asked a frame, a place kept and its time told: `a_frame_at_the_jumper_s_controls_asks_for_no_memory`.

## Why so

By the flight's own rules, not a table: the distance over the speed read the same 7 s for most of the last minute, since the speed falls as the distance does. A hand and not a rail: every guard of the flight holds as under any pilot, and what it
does can be taken from it at any moment.

## Cost

The time left: 0.033 ms, four times a second (`it_is_quick`), under its limit of 0.05. The hand: a way made each beat, and eight heights of the land ten times a second.

## State

Built on 2026-12-24, flown four times that day on world 3000: from orbit to its gate, any touch giving it back at once. Told and true, at the most past four seconds: 6 % and 3 % off from orbit, 12 % from 4.5 km. Over mountains on 2026-12-27, world 114: from 1 km over the snow, a peak of 9,197 m between, to a mark 144 km off on a steep slope: up to 32 km, there in 95 s, hovering 46 m over it. Not flown yet: a body standing between; a ridge it can only just clear (its test has one).
