# 16, part 3: the outside camera, step by step

Part of [16. Flying better](../16-flying-better.md), its phase 1: chosen first by the owner on 2026-12-23, and since 2026-12-24 after the two on speed ("starting with speed, then camera"). **Done** 2026-12-24, all five steps, on the owner's word ("Start on the outside camera while you wait"), flown four times and mended; its figures the owner's to judge. What it rests on: [part 1](01-what-was-found.md); the ideas it comes from:
[part 2](02-the-ideas.md#the-outside-camera). Every figure is a first guess, tuned in the open game.

## What there is to build on

- **The camera itself**: `rust/desk/src/chased.rs` (56 lines: `Chased::eye`), its springs in `rust/sim/src/views.rs` (`followed`, `CHASE`, `orbit_back`), told each beat in `rust/desk/src/beats.rs` (the view key, `VIEW`).
- **The comfort slider** is in the game (`settings.game.motion`, 0 to 1) and reaches it as `motion`.
- **What stands near**: `rust/desk/src/hud_stands.rs` `around` tells every tree (its trunk's radius, its crown's foot, top and width), rock, bush, the gate and its DHD near a place, a share a frame, asking for no memory. The
  hologram keeps them in `hud_relief.rs`, but only from the seat: the camera needs its own list, or that one kept while outside too.
- **The walker's camera stops before things** already: `rust/sim/src/rig.rs` `room`, `Stops`. The same idea, for a ball instead of a point.
- **The view's width may change from frame to frame**: `Flown::widen`; the smoothing reads the width of this frame and of the last (`draw/src/smooth.rs`). To watch: the trees' levels of detail go by the width, so a tree could
  change level as it widens; if seen, they are kept to the player's own width.
- **Missing beside the web game's**: the wheel (8 to 90 m, times 1.15 a notch: `web/src/tuner/camera/CameraTrial.tsx`, `orbit.far`); any speed or height (`rust/desk/src/hud.rs`: no HUD when `chased`).

## The steps

Each is a commit of its own, tried in the open game and handed over before the next.

| | Step | What it does | Ends when | Time |
|---|---|---|---|---|
| 1 | **Distance and width**. **Done** | The wheel, 12 to 90 m, remembered from one sitting to the next. By itself, times what the wheel set: 0.7 hovering, 1 in flight, eased over 1.5 s. With speed the view widens by up to 10° and the camera nears so the jumper keeps its size | hover, 300 m/s and 1 km/s told apart with no figure seen; the jumper as wide on the window, within a tenth, whatever the speed | 1 h |
| 2 | **It trails as in the owner's video** (2026-12-24, below, "The camera asked for"). **Done**. In place of what was planned and written first: (it turned towards the way it goes and met the stick's turn before the jumper did: taken out, the contrary of the video.) A spring damped just enough turns it after the jumper, its roll as the rest, 0.45 s behind; the view half as much again behind the place, so that the jumper slides to the inside of the turn; the jumper low on the window. Coming down, it looks down up to 10° more | flown in hard turns and rolls: pictures at each quarter second beside the video's | 1 h |
| 3 | **Never through anything**. **Done**, but for the leaves near the eye, not thinned: it stays out of the crowns. A hill between, in its test alone | A ball of 1 m round the eye, its way from the jumper felt against trunks, crowns, rocks, the gate and the land's height at several places between. It starts to near 0.5 s before it would touch (the jumper's speed foretold), and goes back out slower (1.5 s). A hill between: over it. A trunk under half a metre may cross. Leaves within 3 m of the eye thinned as the far trees' are | hovering among the trees of world 3000 and through the gate's ring, fifty pictures along the way: the jumper whole in each, no leaf nor trunk over the lens | 2 h |
| 4 | **A HUD for outside, on or off**. **Done**: O, or "HUD from outside" in the options (the owner, 2026-12-24: "You'll need to make a version of the HUD for external view as well, toggleable one"; until then one line and the marks were all it would have had) | The same HUD in the same look, laid on the window in place of the windshield: a straight line along its foot with the two tabs (mode and its bar; speed, heights, time left), the marks that speak of the world (where one goes, the destination and its time, one's places), those out of sight docked on the window's edges, and the displays, called by the same keys, at its sides so that the jumper in the middle is never covered. In hover the hologram only when it is asked for: the ground itself is seen. **Its own key** (on the Controls page, bound like the others) and a row in the options, both the same choice, kept from one run to the next; on at first. Off: nothing on the window | flown to a target and down to a landing from outside without going back in, the jumper never covered; the key takes it away and brings it back | 3 to 4 h |
| 5 | **In and out, and landing**. **Done** | V slides from the seat out through the windshield and back, 0.5 s (a cut at 0 % comfort). Hovering under 15 m, it rises and looks down so the feet and the ground under them are seen; left as one climbs | a landing on a slope judged from outside; V pressed twice quickly turns back half way | 1 h |

In all some 8 to 10 h.

### The camera asked for

The owner, 2026-12-24, with a video of a jet low through the Welsh valleys in Microsoft Flight Simulator 2024 (the Mach Loop, 160 s, seen from behind): "Here is an exemple of the kind of external camera I want. Maybe just a little bit more stiff, and
with roll following the jumper instead of being locked to the horizon (with the same dampening, smoothing etc)". The video is kept whole with the references: `clips/mach-loop-camera_outside-camera.mp4`, tag "Outside camera" (docs/workflow/10-show-references.md). Measured in it, by its pictures four a second through two hard changes of bank:

| | The video | Ours |
|---|---|---|
| Where the craft is on the window | two thirds down, the horizon a little over the middle | as low |
| In a turn it slides to its inside by | 7 to 10 % of the width | as much at the fastest it pulls or banks; **as it yaws, some 20 %** (the owner, the same day, below) |
| Its turns are followed after | some 0.7 s | 0.45 s: a little stiffer |
| Its bank | a quarter of it, some 1.2 s after | all of it, by the same spring as its turns |
| It starts and settles | from still, with no jerk, never past where it goes | the same |

Then, having seen it said: "When yawing the jumper should move more towards the left/right part of the screen". **Built**: the place it looks from follows a yaw nearly as the jumper does while the view stays as far behind, so that the jumper goes well over to that side, and back to
the middle as the yaw ends, by the same spring; its pulls and banks as in the video.

## The owner's second look, 2026-12-24

Flown by the owner: "External camera is much better but there is still room for improvements, the jumper doesn't move enough to the sides the the screen and we can see it's yaw too early, same for pitch and up/down of the screen, not moving enough. Also default
camera looks too much down, and add bindings to orbit it around the jumper like with holding left alt, and don't cap the rotation like it is right, 360 around it should be possible". And of the seat's view: "Internal camera motion is harsh and bugged I think, not smooth enough and reacts
too easily".

| | Step | What was wrong | What is built | State |
|---|---|---|---|---|
| 6 | **Farther aside, up and down** | How far it slides was set for a turn of 60° a second, which it only makes slowly in flight mode; hovering it turns 30° a second at the most, and in flight less the faster it goes. A pull slid it a third as far as a yaw | the slide by how hard it turns, most of it from a moderate turn on, as well up and down as aside; its own turn seen last | **done** |
| 7 | **Level by default** | the view 3.4° down always, and up to 26° more wherever it hovered or stood under 15 m, parked too | level; down at the feet only as it really comes down to land | **done** |
| 8 | **All round it, by a binding of its own** | Left Alt turned the view round it, but only 150° each way and 74° up or down, and nothing said so on the window | "Look round the jumper from outside", held or tapped, Left Alt at first, changed on the Controls page; its hint at the bottom right; the right stick pressed and pushed, on a controller. Round it with no end; up and down it stops straight over and straight under it (the owner, the same day: "Orbit view shouldn't be fully free on pitch, to avoid having it upside down, so stop it when it reaches the top of bottom"), and at the ground by it | **done** |

| 9 | **Back behind as free view is let go** (the owner, 2026-12-28: "If you tap LAlt (free view binding) once it toggles the freeview, but if you HOLD it, it lets you use the freeview, and the views should recenter when letting go of it, in external and internal views") | From the seat it did so. From outside, let go, the view stayed turned a second and came back only going ahead: hovering, never | let go, or tapped off, it comes back behind and level at once, standing or going, in under a second; tapped on, it stays as turned, and the hint says "Back to flying" for a key too; in both ships | **done** |

The seat's view: [part 4](04-the-feel-of-speed.md), step 6.

## What must hold

- **Kept as the owner asked them**: the lag behind its turns and rolls, its push; back behind as free view is let go (since 2026-12-28; before, by itself 1 s after the hand); the jumper a little low on the window; free view (Left Alt) turning it round; the hand always wins.
- **Nothing sickens**: never a shake; every ease on a spring damped just enough. At 0 % comfort: no lag, no widening, no slide, no leaning into turns; nearing for a tree stays, since going through one is worse.
- **In space the same**: far from any ground, nothing is felt for; the planet kept in view when it is what one goes to.
- **Its cost**: under 0.1 ms a beat, no memory asked (`desk --test memory`). A camera that nears a tree draws more leaves: the frame's time at step 3's worst place is measured before and after, alone.
- **Its rules in `sim`**, pure and tested there: how far, how wide, where it looks, the ball's way past what stands. `views.rs`'s own numbers are the web game's to the last figure (`its_views_follow_as_today`): new rules go beside, not into them.
- The pages put right: `rust/docs/systems/play.md` ("Its views"), the hints and "?" texts for the wheel, `rust/docs/MAP.md` for a new file.

## Left for later

Views kept on keys, a camera the jumper flies past, "keep the horizon level".
