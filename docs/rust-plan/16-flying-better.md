# 16. Flying better: the jumper's speeds, feel, outside camera, displays, and what lies on the land

Part of [RUST_PLAN](../RUST_PLAN.md). **Agreed by the owner on 2026-12-23, the whole of it, and given to "UI - Jumper HUD". Its displays (phase 4) were built first and have the owner's OK, 2026-12-24: "Jumper has my okay, have it start working on the better flight plan, starting with speed, then camera". So now: the feel of speed (phase 2), speed that is read and the arrival (phase 3), then the outside camera (phase 1), one after the other with no OK waited for between them; on the land (phase 5): the owner's go on 2026-12-25 ("Start it"), without its gold ribbon.** The owner, when it was first asked for: "Let's brainstorm a plan to improve the feeling and speeds of the jumper's flights, its UX and how we
can bring it on par with modern space games (like Elite and its menus's fluidity, layout etc, and how supercruise speeds scales up or down smoothly etc ...), ideas, how could we improve its
current HUD, should information be directly overlayed on land for example?"; then: "Oh and add "better external camera" to your reserarch too, it really needs improvements".

| Part | What it holds |
|---|---|
| [01-what-was-found.md](16-flying-better/01-what-was-found.md) | How it flies today, worked out from its code; Canonn's paper on Elite's supercruise; Elite's approach, glide and panels; NASA's tests of marks laid on the world; cameras; what could not be read |
| [02-the-ideas.md](16-flying-better/02-the-ideas.md) | Each idea, by subject: the outside camera, the feel, the speeds, the displays, the land; what is advised against |
| [03-the-outside-camera.md](16-flying-better/03-the-outside-camera.md) | Phase 1 step by step: what there is to build on, eight steps, what must hold |
| [04-the-feel-of-speed.md](16-flying-better/04-the-feel-of-speed.md) | Phase 2 step by step: one set of numbers for speed; the view, the seat, the air, the sound, space |
| [05-speed-read-and-the-arrival.md](16-flying-better/05-speed-read-and-the-arrival.md) | Phase 3 step by step: a true time left, the quicker way in, one bar, the jumper that brings itself in |
| [06-the-displays.md](16-flying-better/06-the-displays.md) | Phase 4 step by step: quick displays, a place each, one list, keys alone, the ring; how they are organised, drawn three times ([mockup](16-flying-better/displays/mockup.html)); its third round agreed and being built, 2026-12-23 |
| [07-on-the-land.md](16-flying-better/07-on-the-land.md) | Phase 5 step by step: where to set down, seeing in the dark, names, the sweep; no ribbon to the target |

## In short

- **The speeds themselves are already Elite's** at an astronomical unit from the sun. What is missing is that nothing is felt or read of them: a trip is some two minutes, most of it watching figures fall.
- **On the land: yes, for what belongs to a place** (where to set down, a ridge in the dark, a river's name). What belongs to the jumper (speed, height, mode) stays on the glass's edge.
- **The outside camera** is the weakest part: always 22 m behind whatever the speed, through trees, with no speed nor height shown.

## The phases

One at a time, each tried in the open game by orders, handed over as it is finished, with a line in the owner's overview on what to fly and look at. In the order they are done (the owner, 2026-12-24: "starting with speed, then camera"; phase 3 before the camera is how "speed" was read, both being about it). Hours are guesses.

| | Phase | Ends when | Time |
|---|---|---|---|
| 4 | **Displays as quick as Elite's** ([its eight steps](16-flying-better/06-the-displays.md#the-steps)). **Done**, 2026-12-24: all eight steps, flown nine times and mended, the owner's OK on them that day | a target picked in under two seconds, with the keys alone or the mouse alone | 15 to 18 h |
| 2 | **The feel of speed** ([its seven steps](16-flying-better/04-the-feel-of-speed.md#the-steps), the last two a smoother seat and a still view in space, asked for once flown). **Done**, 2026-12-24, its figures the owner's to judge from the seat | with the figures hidden, 100 m/s, 1 km/s and a cruise are told apart from the seat; nothing moves at 0 % of the comfort slider | 4 to 6 h |
| 3 | **Speed that is read, and the arrival** ([its ten steps](16-flying-better/05-speed-read-and-the-arrival.md#the-steps)). **Done**, 2026-12-24, low flight over the treetops the last; their figures the owner's to judge from the seat | from one planet to another and down to a gate with no figure to work out; a little inertia in its turns, no jolt between hover and flight, an orbit with the engine off (the owner, 2026-12-24) | 8 to 10 h |
| 1 | **The outside camera** ([its eight steps](16-flying-better/03-the-outside-camera.md#the-steps)). **Done**, 2026-12-24, its figures the owner's to judge | hovering by the gate, crossing a forest low and leaving for space, the jumper is always seen whole, never through a tree, and the speed is seen; read from outside too, on a HUD of its own, on or off (the owner, 2026-12-24) | 8 to 10 h |
| 5 | **On the land** ([its four steps](16-flying-better/07-on-the-land.md#the-steps)). **Built**, 2026-12-25; its cost to be timed, a range's name to be seen, its figures the owner's to judge | at night, from 20 km, down onto a spot chosen by the marks on the ground | 4 to 6 h |

Before them, the nine faults of the HUD found on 2026-12-23 ([12, part 7](12-the-jumpers-hud/07-the-polish.md)), the owner to say which: they are the HUD plan's own.
The steps of phases 2 to 5 were written on 2026-12-23 (the owner: "Write the steps for the other four phases"), read against the code of that day: look them over again as each begins, the HUD's nine mends having moved some of it. Phase 3 changes the flight's rules (`sim`), today the same as the web game's to the last figure: its comparisons with today's
(`today/`) are let go where it does, knowingly.

## Asked for on the way, 2026-12-25

The owner, flying it; each seen in an open copy: out of the seat in flight, the world drawn as from the seat (ticket 158); no crouching by oneself in its cabin (159); it stays dark for who walks round it (160); off the ground, its ramp goes down only as it is asked for twice within 4 s, with a warning (163). How: [play](../../rust/docs/systems/play.md), [a world flown over](../../rust/docs/systems/a-world-flown-over.md).
- **On a controller** (a friend of the owner's, on an Xbox one; ticket 174): the displays' ring, held with X, is pushed by the left stick as well, no more both by the right thumb; A accepts, as it did, and the hints now say so: they name the controller's buttons while one plays with it; The layout is the owner's, the same day: "left stick by default should be pitch and roll, right stick left/right should be yaw, and clicking it allow free cam mode in toggle"; so the triggers go forward and back, the right stick up and down goes up and down, the bumpers aside. Then: "make use of D-pad to navigate through menus, and classic X/A to validate, O to go back, Y/triangle to exit/enter seat ect": in every menu and in the displays; the engine, which had Y, is the cross to the right, the lights up, the ramp down, the View button the way of seeing, the Menu button Esc's menu; the bumpers turn the options' pages and the map's levels; the control in hand has a white line round it. Built. The star map had no button (the owner, asked: "Add one"): the View button held 0.4 s, and pressed again to shut it; tapped, it changes the view as before. The cross's left was not free: on foot the cross walks. Built.
- **Fewer hints** (the owner, the same day: "declutter the hints at the bottom right and make them more contextual"): eight at once at the controls before; now what the moment calls for, three at the most, the rest told for 8 s as one comes there. Built.
- **The map opens on what fits** (the owner, the same day: "flying jumper should open planet map, on foot the ground map, flying in space the system map"): by where one is, no more by height; Esc or B shuts it from the level it opened on. Built.
- **Tabs** (the owner, the same day: "navigated either by direct click OR a left/right binding dedicated when the menu is open (would be left/right bumper on gamepad, bindable freely ofc)"): a pair of bindings of their own, the bumpers, comma and period, for Where to go's lists, the options' pages, the map's levels; the arrows turn them no more. Built.
- **From the ground to orbit, evenly** (the owner, the same day: "The jumper should ignore air resistance, right now speed changes from ground to orbit are way too abrupt and going up or down from a planet takes too much time and isn't smooth enough regarding speeds, it needs to be more gradual"; the wind's sound left as it was): no air holds it back; its drive helps from 3 km over the highest land up, by one rule out to space. Up to 200 km in 29 s for 72, down in 29 for 66; its speed changes by a third within a second at the most, for nine times. How: [play](../../rust/docs/systems/play.md), "Space". On the glass, how soon the ground is there is told by the same rule (it left the drive out), and speed and height no longer touch. Built, flown up to 800 km and down in an open copy; how fast it leaves a body (`GROW_NEAR`, `sim/src/space.rs`) is the owner's to judge.
- **Keeps off the ground, an option** (the owner, the same day: "make the auto ground avoidance an option on by default in the jumper"): on as it was; off, it goes where it is pointed and the ground stops it. In the options, and a key (G). Built.
- **Its mode remembered** (the owner, the same day: "when shutting off engines and back on, the jumper should remember its state"): hover or flight, kept while its engine is off; hover once it has come to rest on the ground. Built.
- **Slowing at once for hover** (the owner, the same day: "the speed change should happen as soon as possible and not only when the pods are fully retracted"): built. Seen in an open copy, all seven: from 428 m/s to 42 in four seconds and a half; dived at the forest with nothing keeping it off, the ground stopped it. Not tried: a real controller in the hand.

## Asked for on the way, 2026-12-26

The owner, flying it. Six, then a seventh:

- **What stands out** ("rework the auto listing of POIs, new stuff got added into the game and POIs should really be stuff that stands out of the ones we have currently"): of each kind the few greatest of the world, apart from each other, the greatest called so ("Deepest canyon"): erupting volcanoes, high ones, calderas, craters, basins, canyons, peaks, glaciers, deltas, fjords, lakes, salt flats, hot springs; some 60 a world at the most, 827 before. Each then read on its true ground: a peak at its own summit, a glacier at its own end. No waterfall, arch nor cave: the game has none yet.
- **The arrow** ("is behaving wrongly, and most of the time isn't showing a clear direction"): what is picked has an arrow of its own, larger, always out from the view's middle on the side it points to; behind one, it says left or right along the horizon, not over one's head; all else gives way to it.
- **The hologram's ground** ("isn't moving accurately with either the ground or the jumper"): its land was laid turned over, left for right; its lines now lie on the ground and go by with it, it is seen along the jumper's nose, the little jumper turned as the true one, its height's scale held still.
- **Nearer and farther by their own keys** ("Add a binding to ZOOM in and Out of those "radar" things instead of using up and down menu"): Page Up and Page Down, the pad's + and −; a controller's cross while that display is in hand.
- **The wheel on a controller** ("it should open it instantly and close that menu instead of waiting for your to release"): a stick pushed three quarters of its way, or one of the ways, brings that one out and the wheel goes.
- **The wheel with a flight stick** ("shouldn't take pitch/roll into inputs llike a mouse would"): it never pushes the wheel, and goes on flying the jumper under it.
- **A pitch ladder in flight** ("When in flight mode, I want pitch lines like this, to have better spatial awareness when flying up etc", with a sketch over a picture of ours; "doesnt need to follow the exact visual"): rungs over and under the horizon, each where that angle truly is in the sky, centred on the way it goes: a long one every 10°, its figure in its middle, a short one between; dashed under the level; straight up and straight down marked. In hand.

## For the owner to say

1. Which phase first. **Settled, 2026-12-23: "The outside camera"; changed 2026-12-24: "starting with speed, then camera".**
2. Whether the rest is to be built. **Settled, the same day: "Have [UI - Jumper HUD] work on that whole plan when it's done with its current one".** In the table's order; phase 5 begun on their word, 2026-12-25. The figures in part 2 are first guesses, for the owner's eyes at each phase's end.
