# Render tricks, section 13: far from the origin

A part of [RENDER_TRICKS.md](../RENDER_TRICKS.md), its index. What was done: web/src/tuner/camera/farOrigin.ts (the owner, 2026-12-15, of the jumper flown
from one planet to another: "the character basically bugged out (coordinates issue probably)", then "What if when we leave the influence of a body, we
just switch the reference to the ship itself so it becomes 0,0,0, and we moved the actual start system around that until another planet "captures" it
again?").

## 13.1 What 32-bit numbers hold

What it is: a graphics card's numbers are 32-bit floats, 24 bits of figures: a number is held to one part in some 17 million of its own size. Near the
origin that is nothing; far from it, the step between two numbers it can hold grows with them. From the play log of 2026-12-15, the jumper flown from
seed 10's gate world to its planet 7, in the gate world's frame:

| From the page's origin | A 32-bit step |
|---|---|
| 300 km up | 3 cm |
| 30,000 km out | 2 m |
| 25 of the planet's radii | 16 m |
| 200 radii, the planet a disc | 128 m |
| The next page taking the ship over, 1.5e10 m | 1 km |
| By planet 7 on the first page, 1.1e12 m (7 AU) | 131 km |

JavaScript's own numbers are 64-bit, 53 bits of figures: a tenth of a millimetre at 7 AU. The game's reckoning (where the jumper is, how it moves, the
seat, the walker) holds; what goes to the card in the page's frame does not. A character's bones carry their place (model.ts skinOf): rounded to the
same step, a bent limb leaves the body, the whole of him drawn kilometres off. The jumper's shader worked out its lamps from its place on the chart
(glShip.ts v_chart), lit from nowhere out there.

## 13.2 Floating origin, and drawing from the eye

What games do: Kerbal Space Program moves its origin with the ship (its "floating origin"), the whole system shifted round it each time it has gone
some kilometres, and its velocities too ("Krakensbane"); Star Citizen and Elite Dangerous reckon in 64-bit and draw from the camera. Unity and Unreal
offer both: world origin rebasing, and large world coordinates in 64-bit drawn relative to the camera.

What it costs: rebasing everything (the land, its tiles, all that is placed on it) is a change to every frame the world is kept in, at each shift a jolt
to hide. Drawing from the eye costs nothing on the card: each matrix is made in 64-bit with the eye taken out of it, the big numbers cancelling before
they are rounded.

What we do (farOrigin.ts): the second, where it is needed. Past FAR_FROM (100 km from the page's origin, 32-bit steps under a centimetre nearer) the
eye's place is the drawing's origin: the pilot's bones made again from his hips less it (`skinFrom`), the jumper's place and its eye less it, the
views' matrices turned to it in 64-bit (`seenFrom`); the gate's light still from where the jumper truly is. The land, the sky, the other planets, the
moons and the rocks were drawn from the eye already. The reckoning keeps the page's frame till a planet takes the ship: its own page, its origin near.

Its limit: anything new drawn near the eye far out must be given so too (from `v.origin` in glTrial.ts); 64-bit numbers themselves hold to a tenth of a
millimetre at 7 AU and a centimetre at 700 AU, past which the page's frame itself would have to move.
