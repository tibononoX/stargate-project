# What is slow, and who has it

Part of [finishing the game](../14-finishing-the-game.md), its "Speed" (V5, V7). The one list for the sessions that work on speed since the night of 2026-12-30 (the owner: "focus sessions on bugfixing and optimization right now ...
Full steam on it"). A line for each thing found, its figure with how it was taken; a line done says what it became and goes to the bottom. Where things stand in full, and what was tried and left: V5's row there.

The look stays the same. Figures: 2560x1440, Ultra, the owner's card, alone (`--timing`), a still eye, unless said. The game's own limit is 60 frames a second.

| What | Figure | Who | State |
|---|---|---|---|
| The ground no ring keeps and no cliff's paint, from 250 m up | 4.4 to 6.7 ms of the colour's 10 to 13 | Debug - Optimization | in the game since 2026-12-31 (6b4ec4b12), not yet timed: its paint kept from frame to frame as the cliffs' is (`pass/walls.wgsl`), where a pixel is over 1.4 m wide |
| A shore on foot (10.320747,119.006848, hour 9.4) | 52 a second; colour 11.1 of 19.1 ms (0.1.0) | Debug - Optimization | in the game since 2026-12-31 (6b4ec4b12), not yet timed: no ground painted under shallow sea, which its planet's own colour hid whole (`seaWhole_`) |
| A warm sea's bank from 200 m (-11.74357,-113.87645) | colour 27 ms | Debug - Optimization | the same change |
| World 75, on the ground and low over it (ticket 259: a player's run of 0.1.0 on High, not a timing) | 26 to 31 a second; colour 19 to 22 ms of 27 to 31 | Debug - Optimization | found: it is a frozen sea, seen into nearly all over the screen: each pixel of clear ice works out the cracks its sight goes through (`ground/clear.wgsl` `cracksIn_`). A timing waits: none of it, all but the cracks, the cracks looked for alone (The land has moved since: that spot is snow now. To be timed on a frozen lake of another world.) |
| World 75 from 21 and 66 km up (the same ticket) | 34 to 41 a second; sky 8.6 to 11.1 ms, pack 3.7 | Debug - Sky and space speed | not begun: dearer than from space |
| From 2,500 km up | 50 a second (0.1.0) | Debug - Sky and space speed | in hand: some 110 picture reads a pixel in its clouds; their shade and their tops towards the sun worked out at half size: written, not yet built nor timed |
| From 12 km up, a cold sea | 57 a second; clouds 8.7 ms (0.1.0) | Debug - Sky and space speed | the same change |
| The pass `pack` | 1.4 to 1.6 ms at a ravine's foot; 5.1 from 2,500 km | Debug - Sky and space speed | in hand: a piece's triangles laid so that fewer corners are worked out twice (400 a piece for 544), not yet timed; next, by the timing: its corners or its pixels |
| The sky from space | not timed yet: a lead from the runs' logs, as dear there as the clouds | Debug - Sky and space speed | a timing waits, its parts left out in turn |
| The jumper from 3 m, the Tel'tak from 9 | not timed yet: a lead from the runs' logs, their own pass three times what it is at the gate | Debug - Sky and space speed | a timing waits: its metal, its wear, its shade, its mirrored sky and its windshield left out in turn |
| The jumper's seat in flight | 52 to 57 on the mean over 3 km, 82 with the eye still | Debug - Sky and space speed | a lead from the runs' logs: steady, it holds the limit; the mean falls by late frames as new land and looks come (Debug - Freezes has those). To be timed flown, steady |
| Stops of 2 to 5 s as one comes to a new world | not a timing: seen in play | Debug - Freezes | |
| The walls' two sets of kept pictures | 118 MB of the card, 88 before the far ground's | Debug - Freezes | counted with the rest for small cards |
| Tests that open a world each | 10 of 72 hours in three days | Debug - Optimization | [ND3](../../workflow/17-nothing-done-twice.md), a program at a time |

## Done

| What | Before | Now |
|---|---|---|
| What a square of land is made in, lent to who makes one and given back (ticket 257, Debug - Freezes, 2026-12-31) | 9.2 GB of the computer's memory kept by 84 makers of trees and stones after 420 places of a moon 27 km in radius, 0.9 GB on world 3000; a player's game 52 GB | 2.1 GB at the most for the whole game over 26 places low on that very moon; its makers 0.7 GB on every world, no more however far one flies (four lists of land lent out in place of one a maker); the squares the same to the last number on three moons and world 3000 |
| Cliffs' paint kept from frame to frame (2026-12-30) | 68 at a cliff's foot, 45 from 90 m up | 77, 48 |

## Looked at, and left

- **A ravine's foot on world 3000**, 112 to 103 since the cliffs' paint is kept: its rock looked for more sparingly, three ways, wins 0 to 0.2 ms.
