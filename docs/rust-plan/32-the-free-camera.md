# The free camera, free

Asked by the owner on 2026-12-30: "The ingame freecam needs rework, untying it from the gate planet when necessary and letting it go to any place in the solar system with good
controls (go where you point at basically)". By Tool - Ascended Editor. F6 in the game; the Ascended Editor's view is the same camera.

## What was wrong

- Its place was kept on the ground of the world one opened: out in space it was carried round with that world as it turned.
- Its speed was a share of its height over that one world: the farther from it, the faster, so that no moon or planet could be neared: one shot past.
- Only a ship was handed over to another world. The camera saw other worlds from outside, and could never come down on one.
- Up and down stopped a degree short of straight, by the ground of that same world, wherever one was.

## The steps

| Step | What | Hours |
|---|---|---|
| FC1. Untied in space | **Done 2026-12-30.** Higher than a fiftieth of its world's radius (some 130 km on an Earth, 20 km at least), it keeps still among the stars, by the body whose pull holds it (a moon it is close to first). Low down it goes with the ground, as before | 1 |
| FC2. Goes where it points | **Done 2026-12-30.** W goes straight where one looks, S back, A and D aside, Space and Ctrl up and down; Shift five times faster, the wheel for the speed. Each second it does a share of what is left to the nearest ground in its way, whichever world's: fast between worlds, slow by one, never into it. It starts and stops softly; it looks any way, and by a world comes level by itself as it moves. What it points at is ringed, named, and told how far it is; a far one a little off the middle is gone to all the same | 1 |
| FC3. Down on any world | **Done 2026-12-30.** The worlds it nears are made ahead as for a ship, and one takes the camera with nothing to see of it; it goes down to the ground there, and F6 puts one on foot. The ship stays where it was left | 1 |
| FC4. Tried in an open copy | **Done 2026-12-30.** World 3000: from the gate to its moon 4b, down and on foot there; to planet 3, down and on foot there; by the sun; home and back at the gate. Where the world gone to is not made yet, as the first time a card makes a kind of world's shaders or on a busy computer, it is held a quarter of its radius off till it is | 1 |
| FC5. The worlds ahead, one rule for a ship and the camera, their moons too | Asked the same day: "The way we prioritize load etc, with the goal of making it seamless should be the same in a ship or in freecam. And include neightboring bodies likes moons etc". By Game - Spaceships, [16, part 13](16-flying-better/13-the-world-ahead-ready.md) once it is in | - |

Asked again the same evening, once the owner had flown it: "Free cam has lot of issues. Sometimes getting shot up in space, referential issue when looking at a body, hard to
control speeds etc". The faults, found in the runs' logs and the code, each with its mend:

| Step | What was wrong | The mend | State |
|---|---|---|---|
| FC6. Never shot up into space | Three times as fast on any way that rises, five more with Shift, of a height that grows as one goes: W held, looking a little up, went from 78 m to 3 million km in three seconds | Nothing is faster for rising. The speed grows by itself no faster than e times a second, from a gentle start; slowing is at once. From the gate to space: some 20 s, 9 with Shift, however far the wheel is turned | **Done 2026-12-31** |
| FC7. The view keeps with the body one looks at | One's up was swapped for the nearest body's while one looked at it, and the view rolled to it; the land slid under a camera at rest; A and D went straight off from the body | One keeps the up one left with, and takes another body's only in coming down to it. Close by, a camera at rest turns with the land. A, D, Space and Ctrl go round a body one looks at, from as far as thirty of its radii, still looking at it. It never leans | **Done 2026-12-31** |
| FC8. A speed one can see and set | Nothing said how fast one goes, nor what the wheel had done | The speed low in the middle of the view as one goes, and how many times as fast the wheel has it | **Done 2026-12-31** |

Tried in an open copy, World 3000: from the gate, looking 25 degrees up, six seconds of W end 29 m up, three more with Shift 158 m, three more 2.9 km; at rest at 2,200 km the land
lies still; seven seconds round its moon 4b, aside and over the top, end 3,590 km from it, begun at 3,640, the moon in the middle all along.

Asked a third time on 2026-12-31, once the owner had flown that: "Free cam's still not good. Make it behave like ships, in terms of accelleration, with mouswheel to multiply it.
The snapping or focus ehavior when looking at a body is very weird, and I think we need multiple camera modes like : fly camera, orbit (planet) camera, ref camera (close to today's
behavior round planets) and maybe other ones if needed".

One camera did three things at once, guessing which was meant from what one looked at: that guess is the snapping. Each is now a camera of its own, chosen by a key (C, in free flight),
its name in the corner by that key:

| Step | Camera | What it does | State |
|---|---|---|---|
| FC9. It speeds up as a ship does | All | The ships' own rule: how fast a ship may go so high over a ground or so far from a body (`closing_at`, `space::allowed_in`), and how soon it comes to it (`grows_in`), the jumper's figures. Held, a key speeds it up; let go, it slows in about half a second; turned round, it brakes first. The wheel multiplies both, a fifth more a notch, from a twenty-fifth to forty times; Shift, five times more | **Done 2026-12-31** |
| FC10. Fly | The first | Goes exactly where one looks and is drawn to nothing: no steering at what is pointed at, no turning round what one passes. Level with a ground only close over it | **Done 2026-12-31** |
| FC11. Reference | The second | Flies over one body as over its ground, however high: level by it, its height kept as one goes level or aside, looking at it all along as one goes aside, still over its land as it turns. The body: the one pointed at, if it is near; else the one it is by | **Done 2026-12-31** |
| FC12. Orbit | The third | One body held in the middle, the mouse and A, D, Space, Ctrl going round it, the wheel and W, S nearer and farther. The body: the one pointed at, else the one it is by. From the ground, it rises over its own world | **Done 2026-12-31** |
| FC13. Tried in an open copy | All | From the gate to a moon and round it, in each | **Done 2026-12-31.** From the gate of 3000 up, by its moon 4b, round it, nearer it and back over 3000. Looking straight at a moon from space, the mouse spun the view about it: the way out from a body is an up only low over it now. Going aside in Reference, its height slipped where one looked a little beside the body: aside is level now |

C goes fly, reference, orbit, then fly from where one is. The body it goes by is named low in the middle of the view. A camera that follows a ship is there already, the view from outside it; another is
made if something asks for one.

## What was chosen

- **No key to fly to a body by itself**: pointing at it and holding W is the whole of it. A minute at the most from one planet to the next, some fifteen seconds with Shift [sums of `it_goes_where_it_points`].
- **No key to roll**: it is always level by its own up, the one it left with, till it comes down to another world. So it stops at straight up and straight down.
- **With nothing ahead it goes as a ship does** (FC9; before, 6 million km counted as the way left): as fast as the bodies it leaves let it, growing by e times in two seconds at the most.
- **F6 out in space puts nobody on foot**: no ground there; it says so.
- **Only the system one is in**: another star is reached through the gate.
