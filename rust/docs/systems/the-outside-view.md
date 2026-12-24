# The view from outside the jumper

## Job

Where the eye is as one sees the jumper one flies from outside it: how far off, how wide the view, which way it looks, what it goes round; from the seat out to it and back. [Plan 16, phase
1](../../../docs/rust-plan/16-flying-better/03-the-outside-camera.md). **Not its job**: the springs that follow a jumper as it turns ([play](play.md), "Its views": the web game's, to the last figure); the views on foot ([the person](the-person.md)); its HUD laid on
the window there ([the HUD](the-jumpers-hud.md), "From outside").

## Owns

- `sim/src/outside.rs`
- `sim/src/clear.rs`
- `desk/src/chased.rs`
- `desk/src/kept_clear.rs`

**Door**: `sim::outside`: `WHEEL`, `FAR`, `WIDER`, `wheeled`, `Going`, `Seen`, `Outside` (`step`). `sim::clear`: `BALL`, `LEAST`, `Solid`, `goes`, `Clear` (`step`). `desk::chased`: `Asks`, `Chased` (`there`, `is_in`, `hud`, `eye`, `keeps`, `wider`, `back`,
`motion`); `Flown::outside_wheel`, `outside_far`. `desk::kept_clear`: `LOW`, `Keeps` (`told`, `kept`), `About`; `Flown::outside_told`.

Door sum: `00000000`

## In and out

In: the jumper flown (`Piloting`: its body, its way, its mode, its height, what is felt of its speed), what the wheel set, what the stick asks, one's head in free view, the comfort asked for; the land's height on the chart; the trees, the rocks and what is built near
(`hud_stands::around`), the gate's ring and its DHD. Out: the eye (`At`) each beat; how much wider each half of the view is (`Flown::wide`); whose HUD is seen on the way (`Chased::hud`).

## How it is built

**How far, how wide** (`Outside`): the wheel sets 12 to 90 m, 1.15 times a notch, 22 at first, kept as the game starts itself again. Hovering, 0.7 of that, eased over 1.5 s. Its speed widens the view twice as much as from the seat (`felt`, up to 10° in all), and the eye nears by as much as
keeps the jumper as wide on the window.

**Where it looks**: behind the jumper by its springs (`views::followed`), 2.4 m over it; leaning to the way it goes, not its nose, by up to 8° from 20 m/s on (whole at 45), and 4° more to where the stick asks, before it has turned; coming down, 0.4 of how steeply, up to 10° more. Hovering
under 15 m, it rises and looks down by up to 26° at 3 m, so that its feet and the ground under them are seen; as it climbs, that leaves it. Turned round by hand (free view), that alone, and back behind by itself a second after, going ahead.

**Never through anything** (`Clear`): the way from the jumper out to the eye is felt with a ball of 1 m against stems, crowns and rocks (balls stretched up) and the gate's ring (through its hole it goes); where it would touch, the eye comes in as far as that, 7.5 m at the nearest. It looks a
quarter and half a second ahead, by the jumper's own speed, and nears over 0.16 s; it goes back out over 1.5 s. A stem under half a metre may cross; one it began inside (the jumper in leaves) does not hold it. What stands near is told a tenth a frame (`Keeps`), under 90 m over the ground
only, along where the two of them go in 0.65 s. **A hill between**: the land's height is looked at in four places of the way out, and the eye raised over it, looking down as much more; never under a metre over the ground.

**Out and in**: the view key slides it from the seat, bent over the windshield, in half a second, or back; pressed on the way, it turns back. At no comfort asked for, a cut.

## What is modular

Another thing to go round is another `Solid`, or another line of `hud_stands::around`, which the hologram and the landing read too. What it leans to is one line of `Outside::step`.

## What must hold

- The jumper is as wide on the window however wide its speed makes the view: `the_jumper_keeps_its_size`; at no comfort asked for, no lean, no widening: the same test; it looks where one goes, never far: `it_looks_where_one_goes`.
- It stops a ball short of a trunk, a crown, a rock: `it_stops_before_what_stands_behind`; goes through the gate's ring, not its side: `it_follows_through_the_ring`; never in anything going past a wood, nearing sooner than it leaves:
  `it_nears_before_and_leaves_slower`.
- It goes over the land between: `it_goes_over_the_land_between`; it is told what is on its way and no more: `what_is_near_their_way_is_told`.
- The web game's springs are as they were: `its_views_follow_as_today`.
- No memory asked a frame from outside: `a_frame_at_the_jumper_s_controls_asks_for_no_memory`; the window's HUD there, no words over others, off and on by its key: `it_shows_from_the_pilot_s_seat_in_each_mode`.

## Why so

The rules are pure, in `sim`, so that a camera can be tried in a test with a wood round it. The springs are the web game's own, kept: what is new is told to them (how far, how much more turned), never put in them. The comfort asked for quiets all that moves the view by itself, but nearing a
tree: going through one is worse.

## Cost

COST

## State

STATE
