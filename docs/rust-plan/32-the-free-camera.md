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

## What was chosen

- **No key to fly to a body by itself**: pointing at it and holding W is the whole of it. A minute at the most from one planet to the next, some fifteen seconds with Shift [sums of `it_goes_where_it_points`].
- **No key to roll**: it is always level by its own up, the one it left with, till it comes down to another world. So it stops at straight up and straight down.
- **With nothing ahead it holds back** (6 million km counted as the way left): else, with no ground near to slow it, a few seconds of W took it 39 times as far as the Earth is from the sun [first try, 2026-12-30].
- **F6 out in space puts nobody on foot**: no ground there; it says so.
- **Only the system one is in**: another star is reached through the gate.
