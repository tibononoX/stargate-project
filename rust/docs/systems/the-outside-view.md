# The view from outside the jumper

## Job

Where the eye is as one sees the jumper one flies from outside it: how it turns after it, how far off, how wide the view, what it goes round; from the seat out to it and back. [Plan 16, phase
1](../../../docs/rust-plan/16-flying-better/03-the-outside-camera.md). **Not its job**: the web game's two following views ([play](play.md), "Its views"), of which the push back as it speeds up alone is used here; the views on foot ([the person](the-person.md)); its HUD laid on
the window there ([the HUD](the-jumpers-hud.md), "From outside").

## Owns

- `sim/src/outside.rs`
- `sim/src/trail.rs`
- `sim/src/clear.rs`
- `desk/src/chased.rs`
- `desk/src/kept_clear.rs`

**Door**: `sim::outside`: `WHEEL`, `FAR`, `WIDER`, `wheeled`, `orbited`, `STEEPEST`, `held_over`, `UNDER`, `kept_on`, `back_behind`, `Going`, `Seen`, `Outside` (`step`), `Slides` (`with`, `step`). `sim::trail`: `Trail` (`with`, `step`, `lag`), `way_of_turn`, `held_to`, `swelled`, `RIGID`, `STILL` (the seat's view turns by its `Trail` too). `sim::clear`: `BALL`, `LEAST`, `Solid`, `goes`, `Clear` (`step`). `desk::chased`: `Asks`, `Far`, `Chased` (`there`, `begun`, `is_in`, `hud`, `eye`, `orbit`, `left`, `keeps`, `wider`, `back`,
`motion`); `Flown::outside_wheel`, `seen_from`, `outside_far`. `desk::kept_clear`: `LOW`, `Keeps` (`told`, `kept`), `About`; `Flown::outside_told`.

Door sum: `b63b144c`

## In and out

In: the jumper flown (`Piloting`: its body, its way, its mode, its height, what is felt of its speed), what the wheel set, how far round it is turned by hand (`Asks::orbit`), the comfort asked for; the land's height on the chart; the trees, the rocks and what is built near
(`hud_stands::around`), the gate's ring and its DHD. Out: the eye (`At`) each beat; how much wider each half of the view is (`Flown::wide`); whose HUD is seen on the way (`Chased::hud`). The Tel'tak's hull by the gate too, as posts (`stops::posts`).

## How it is built

**How far, how wide** (`Outside`): the wheel sets 12 to 90 m, 1.15 times a notch, 22 at first, kept as the game starts itself again. Hovering, 0.7 of that, eased over 1.5 s. Its speed widens the view twice as much as from the seat (`felt`, up to 10° in all), and the eye nears by as much as
keeps the jumper as wide on the window.

**Where it looks** (`Slides`, on a `Trail`): after the jumper, on a spring damped just enough: from still with no jerk, never past it, never the other way. By its yaw and its nose's rise it is 0.65 s behind as that hardly turns, up to 1.7 in a real turn, never more than 38° aside, 23 up, 16
down: the jumper goes over to the side it turns to (0.45 of half the window at 22° a second, 0.63 at 52; up or down 0.4 to 0.65), then the view comes round after it; its bank 0.45 s behind. The place it looks from is 0.13 as far behind, and 1.1 s later: the jumper's own turn is seen
under a degree in the first second. The jumper sits a quarter of the way from the window's middle to its foot, the view **level**. It is kept as how far it is turned from the jumper, so that nothing is put right as the chart under both moves on. As the jumper speeds up, it is pushed back
a little (`views::followed`, its push alone; a third of it sideways and up). Hovering under 12 m and really sinking, hardly moving over the ground, it rises and looks down by up to 16° at 3 m, the jumper's feet and the ground under them seen; level again once down.

**Round it** (`orbited`; the binding `ORBIT`, Left Alt at first, held or tapped as free view is; or a controller's right stick clicked, on till it is clicked again, its left stick flying on: `Controls::free_asked`; the owner, 2026-12-25): the mouse, the right stick or the arrows turn the view round the jumper from where it is, with no end, up to straight over it and down to straight under it, where it stops, never upside down, to the hand's side; the jumper flies on, by a flight stick too. By the ground its eye stops at that (`held_over`): round it and over it still, not under; the jumper come down over it, it is pushed out. Let go (its key held till then, or tapped or clicked off), it comes
back behind and level at once, standing or going (`back_behind`, a spring from still, 95 % of the way in 0.8 s; the owner, 2026-12-28); left on by a tap, it stays where it is turned.

**Never through anything** (`Clear`): the way from the jumper out to the eye is felt with a ball of 1 m against stems, crowns and rocks (balls stretched up) and the gate's ring (through its hole it goes); where it would touch, the eye comes in as far as that, 7.5 m at the nearest, and rises over the jumper's roof there, by up to 1.5 m, looking down as much more, or that would hide all that is ahead. It looks a
quarter and half a second ahead, by the jumper's own speed, and nears over 0.16 s; it goes back out over 1.5 s. A stem under half a metre may cross; one it began inside (the jumper in leaves) does not hold it. What stands near is told a tenth a frame (`Keeps`), under 90 m over the ground
only, along where the two of them go in 0.65 s. **A hill between**: the land's height is looked at in four places of the way out, one a beat in its turn, and the eye raised over it, in some 0.12 s, back down over 0.6 s, looking down as much more; never under a metre over the ground.

**Out and in**: the view key slides it from the seat, bent over the windshield, in half a second (a second from right before it), or back; pressed on the way, it turns back. At no comfort asked for, a cut.

## What is modular

Another thing to go round is another `Solid`, or another line of `hud_stands::around`, which the hologram and the landing read too. How stiff it is: `BEHIND`; how far the jumper slides at the most: `MOST`; how much of its own turn is seen, and how late: `SEEN`, `LATE`; how low it sits: `LOW`.

## What must hold

- The jumper goes well over to the side it turns to, up and down too, never out of the window; its own turn seen under a degree in the first second; the view from still, never the other way, never past, rigid at no comfort asked for: `it_slides_to_the_side_it_turns_to_and_its_turn_is_seen_late`; its spring right as the
  jumper turns all ways at once: `it_turns_after_it_all_ways_at_once`.
- Moved off its place by a hill, the ground or what stands behind, its eye is turned as much (`kept_on`), so that the jumper stays where it was on the window, under it too: `under_it_by_the_ground_the_jumper_stays_seen`.
- By the ground it goes round it, not under: `by_the_ground_it_goes_round_it_not_under`.
- It is turned all round with no end, stops straight over and under it, and comes back level, from still, never past: `it_is_turned_all_round_it_and_stops_over_and_under_it`; by its binding, a controller's too, the jumper not turned by it: `from_outside_its_binding_turns_the_view_all_round`.
- The jumper is as wide on the window, and as low, however wide its speed makes the view: `the_jumper_keeps_its_size`; it is level but as the jumper really comes down to land: `it_is_level_but_as_it_lands`.
- It stops a ball short of a trunk, a crown, a rock: `it_stops_before_what_stands_behind`; goes through the gate's ring, not its side: `it_follows_through_the_ring`; never in anything going past a wood, nearing sooner than it leaves:
  `it_nears_before_and_leaves_slower`.
- It goes over the land between: `it_goes_over_the_land_between`; it is told what is on its way and no more: `what_is_near_their_way_is_told`.
- No memory asked a frame from outside: `a_frame_at_the_jumper_s_controls_asks_for_no_memory`; the window's HUD there, no words over others, off and on by its key: `it_shows_from_the_pilot_s_seat_in_each_mode`.

## Why so

It trails, its bank with it, because the owner asked for it with a video of a jet in Microsoft Flight Simulator 2024 (2026-12-24): "Maybe just a little bit more stiff, and with roll following the jumper instead of being locked to the horizon"; what looked into a turn before the jumper,
written first, was the contrary of it. Then, having seen it: "When yawing the jumper should move more towards the left/right part of the screen"; and having flown it: "the jumper doesn't move enough to the sides the the screen and we can see it's yaw too early, same for pitch and up/down", "default camera looks too much down"; and of the orbit, first let go over the top and under upside down: "shouldn't be fully free on pitch, to avoid having it upside down". It cannot slide sooner than it turns, or the view would swing the wrong way. The rules are pure, in `sim`, so that a camera can be tried in a test with a wood round it. The comfort asked for quiets all that moves the view by itself, but nearing a
tree: going through one is worse.

## Cost

Nothing to be told from the seat's: a beat of all the play took 339 µs from outside, 339 from the seat (the middle one of 360 each, 2026-12-24, other work beside it). Its two heights of the land a beat are most of it; five of them, as first written, took some 0.2 ms.

## State

Built on 2026-12-24, flown four times that day (a wood, hard turns and rolls, a yaw held, landings, hover to flight and back at 442 m/s, the displays out). Its slide, its level and its orbit were made anew the same afternoon, the same hand flown before and after at 208 m/s: across 0.30 of half the window where it was 0.14, up and down 0.43 in all where it was 0.13; loops, the ground met from under it, its top and its bottom flown, no frame turned more than the hand or the jumper asked. Not seen in the open game: a hill between, a tall or a very wide window, no comfort asked for, from the co-pilot's seat. How stiff and how
far it slides are the owner's to judge.
