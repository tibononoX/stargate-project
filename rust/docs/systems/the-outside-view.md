# The view from outside the jumper

## Job

Where the eye is as one sees the jumper one flies from outside it: how it turns after it, how far off, how wide the view, what it goes round; from the seat out to it and back. [Plan 16, phase
1](../../../docs/rust-plan/16-flying-better/03-the-outside-camera.md). **Not its job**: the web game's two following views ([play](play.md), "Its views"), of which the push back as it speeds up alone is used here; the views on foot ([the person](the-person.md)); its HUD laid on
the window there ([the HUD](the-jumpers-hud.md), "From outside").

## Owns

- `sim/src/outside.rs`
- `sim/src/clear.rs`
- `desk/src/chased.rs`
- `desk/src/kept_clear.rs`

**Door**: `sim::outside`: `WHEEL`, `FAR`, `WIDER`, `BEHIND`, `wheeled`, `Going`, `Seen`, `Outside` (`step`), `Trail` (`with`, `step`). `sim::clear`: `BALL`, `LEAST`, `Solid`, `goes`, `Clear` (`step`). `desk::chased`: `Asks`, `Far`, `Chased` (`there`, `begun`, `is_in`, `hud`, `eye`, `keeps`, `wider`, `back`,
`motion`); `Flown::outside_wheel`, `seen_from`, `outside_far`. `desk::kept_clear`: `LOW`, `Keeps` (`told`, `kept`), `About`; `Flown::outside_told`.

Door sum: `7e5e5aff`

## In and out

In: the jumper flown (`Piloting`: its body, its way, its mode, its height, what is felt of its speed), what the wheel set, one's head in free view, the comfort asked for; the land's height on the chart; the trees, the rocks and what is built near
(`hud_stands::around`), the gate's ring and its DHD. Out: the eye (`At`) each beat; how much wider each half of the view is (`Flown::wide`); whose HUD is seen on the way (`Chased::hud`).

## How it is built

**How far, how wide** (`Outside`): the wheel sets 12 to 90 m, 1.15 times a notch, 22 at first, kept as the game starts itself again. Hovering, 0.7 of that, eased over 1.5 s. Its speed widens the view twice as much as from the seat (`felt`, up to 10° in all), and the eye nears by as much as
keeps the jumper as wide on the window.

**Where it looks** (`Trail`): after the jumper, on a spring damped just enough, 0.45 s behind as that turns steadily, its bank by the same spring as the rest: it starts from still with no jerk and never goes past. The place it looks from is two thirds as far behind as the view, a fifth as it yaws, so that the
jumper slides to the inside of its turns, 7 to 10 % of the window's width at the fastest it pulls or banks, some 20 % at the fastest it yaws; the jumper sits a third of the way from the window's middle to its foot. It is kept as how far it is turned from the jumper, so that nothing is put right as the chart under both moves on. As the
jumper speeds up, it is pushed back a little (`views::followed`, its push alone; a third of it sideways and up, or the jumper would slide too far as it turns). Coming down, it looks down 0.4 of how steeply, up to 10° more. Hovering under 15 m and hardly moving over the ground, it rises and looks down by up to 26° at 3 m, the jumper then in the window's middle, so that its
feet and the ground under them are seen. Turned round it by hand (free view), it stays there a second, then comes back behind by itself, going ahead.

**Never through anything** (`Clear`): the way from the jumper out to the eye is felt with a ball of 1 m against stems, crowns and rocks (balls stretched up) and the gate's ring (through its hole it goes); where it would touch, the eye comes in as far as that, 7.5 m at the nearest, and rises over the jumper's roof there, by up to 1.5 m, looking down as much more, or that would hide all that is ahead. It looks a
quarter and half a second ahead, by the jumper's own speed, and nears over 0.16 s; it goes back out over 1.5 s. A stem under half a metre may cross; one it began inside (the jumper in leaves) does not hold it. What stands near is told a tenth a frame (`Keeps`), under 90 m over the ground
only, along where the two of them go in 0.65 s. **A hill between**: the land's height is looked at in four places of the way out, one a beat in its turn, and the eye raised over it, in some 0.12 s, back down over 0.6 s, looking down as much more; never under a metre over the ground.

**Out and in**: the view key slides it from the seat, bent over the windshield, in half a second, or back; pressed on the way, it turns back. At no comfort asked for, a cut.

## What is modular

Another thing to go round is another `Solid`, or another line of `hud_stands::around`, which the hologram and the landing read too. How stiff it is, is one number (`BEHIND`), how far the jumper slides another (`PLACE`), how low it sits a third (`LOW`).

## What must hold

- It turns after the jumper by as much whichever way that turns, starts softly, never goes past it, the jumper as far to the inside as in the owner's video, over twice as far in a yaw, rigid at no comfort asked for: `it_turns_after_the_jumper`; so too as that turns all ways at once:
  `it_turns_after_it_all_ways_at_once`.
- The jumper is as wide on the window, and as low, however wide its speed makes the view: `the_jumper_keeps_its_size`; its feet are looked at as it lands, not as it goes on low: `it_looks_down_as_it_lands`.
- It stops a ball short of a trunk, a crown, a rock: `it_stops_before_what_stands_behind`; goes through the gate's ring, not its side: `it_follows_through_the_ring`; never in anything going past a wood, nearing sooner than it leaves:
  `it_nears_before_and_leaves_slower`.
- It goes over the land between: `it_goes_over_the_land_between`; it is told what is on its way and no more: `what_is_near_their_way_is_told`.
- The web game's springs are as they were: `its_views_follow_as_today`.
- No memory asked a frame from outside: `a_frame_at_the_jumper_s_controls_asks_for_no_memory`; the window's HUD there, no words over others, off and on by its key: `it_shows_from_the_pilot_s_seat_in_each_mode`.

## Why so

It trails, its bank with it, because the owner asked for it with a video of a jet in Microsoft Flight Simulator 2024 (2026-12-24): "Maybe just a little bit more stiff, and with roll following the jumper instead of being locked to the horizon"; what looked into a turn before the jumper,
written first, was the contrary of it. Then, having seen it: "When yawing the jumper should move more towards the left/right part of the screen". The rules are pure, in `sim`, so that a camera can be tried in a test with a wood round it. The comfort asked for quiets all that moves the view by itself, but nearing a
tree: going through one is worse.

## Cost

Nothing to be told from the seat's: a beat of all the play took 339 µs from outside, 339 from the seat (the middle one of 360 each, 2026-12-24, other work beside it). Its two heights of the land a beat are most of it; five of them, as first written, took some 0.2 ms.

## State

Built on 2026-12-24, flown four times that day (a wood, hard turns and rolls, a yaw held, landings, hover to flight and back at 442 m/s, the displays out). Not seen in the open game: a hill between, a tall or a very wide window, no comfort asked for, from the co-pilot's seat. How stiff and how
far it slides are the owner's to judge.
