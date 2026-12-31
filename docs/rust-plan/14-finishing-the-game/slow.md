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
| "Out of Memory" on a card of 4 GB | the game stopped (four runs, a laptop, 30 December) | Debug - Freezes | a card that runs short is met as a lost one now, then holds less; left: a smaller first view for a real card of 4 GB; what the memory holds, counted by name (the order `held`) |
| Memory taken 256 MB at a time | 5.6 GB taken for 3.7 used after a moon and another world and back; 32 MB at a time, 3.9 for 3.4 by a moon | Debug - Freezes | 32 MB at a time now (`desk/src/card.rs`); its frame rate not yet timed |
| Stops of 2 to 5 s as one comes to a new world | seen in play beside other jobs, never yet alone; caught on 2026-12-31 from world 3000 to its moon with a sampler at work: 2.1 s, 1.1 s, a dozen of 150 to 450 ms | Debug - Freezes | three causes, two of them mended, not yet flown again: each pass of a frame is written in lists the driver makes one by one, waiting for the card, where the recorder it is handed has none (up to four fifths of those frames): next. Each list holds 0.22 MB of the computer's memory for good too, 44 MB for a recorder that wrote 100 passes, and all that go round come to that: a frame's orders are to be cut in short recorders, so that few lists are ever made; the pool's threads go after all else on the computer, and one kept off the processor with a lock in its hand keeps the picture still till Windows lets it run: they go first while a frame is late (`base/src/late.rs`), a likely cause, not proved; the window's own thread pushed aside by other programs, 0.1 s at a time: a step before the rest now |
| The prints on the ground told anew every 16 m flown, a megabyte, where there are none | a wait of 0.3 s sampled once, behind a job taking memory of the card | Debug - Freezes | mended: none is told once (`draw/src/tracked.rs`), and a list so long goes by the kept memory |
| The clouds' shapes made smaller on the window's thread as a world's clouds first come | 40 % of a frame of 334 ms, sampled | Debug - Sky and space speed | told them (`Scene::clouds_put`) |
| A new world 22 to 40 s to open on 8 cores (ticket 260) | its far trees, stones, caves and baked land waited for: 130 s of the processor, shared out | Debug - Freezes | in hand: sampled on world 242. Nine tenths of a tile of trees is the land's height, read five times a cell, and a third of its cells were its neighbours'; each is worked out once now (`world/src/grown.rs`), not yet timed. A cell's streams, told again by each square round it, are told once too (`world/src/tiles/streams.rs`), the squares the same to the last number on worlds 242 and 3000; not yet timed. Next: what is left of the coarse squares of land, their rule's noises and valleys |
| The computer's memory kept by the makers of trees, stones and grass, besides ticket 257's | a reader of the ground each, one or two: 1.1 GB of the game's 2 | Debug - Freezes | the map lends them now, six kept with it at the most (`Ground::lent`, `Mapped::reads`); to be counted in the game |
| One frame as one comes down under 50 km | 60 ms, sampled | Debug - Freezes | in: the near ground's 320 MB made on a job's thread (`desk/src/ringed.rs`) |
| The jumper's seat in flight | 52 to 57 on the mean over 3 km, 82 with the eye still | Debug - Sky and space speed | a lead from the runs' logs: steady, it holds the limit; the mean falls by late frames as new land and looks come (Debug - Freezes has those). To be timed flown, steady |
| The walls' two sets of kept pictures | 118 MB of the card, 88 before the far ground's | Debug - Freezes | counted with the rest for small cards |
| Tests that open a world each | 10 of 72 hours in three days | Debug - Optimization | [ND3](../../workflow/17-nothing-done-twice.md), a program at a time |

## Done

| What | Before | Now |
|---|---|---|
| What a square of land is made in, lent to who makes one and given back (ticket 257, Debug - Freezes, 2026-12-31) | 9.2 GB of the computer's memory kept by 84 makers of trees and stones after 420 places of a moon 27 km in radius, 0.9 GB on world 3000; a player's game 52 GB | 2.1 GB at the most for the whole game over 26 places low on that very moon; its makers 0.7 GB on every world, no more however far one flies (four lists of land lent out in place of one a maker); the squares the same to the last number on three moons and world 3000 |
| Cliffs' paint kept from frame to frame (2026-12-30) | 68 at a cliff's foot, 45 from 90 m up | 77, 48 |

## Looked at, and left

- **Gaps of 180 to 720 ms in which the run's log names nothing**, 22 in 11 of the 26 runs made alone: nine lie 0.2 to 0.4 s before the run's end, as the copy closes, ten in the first moments of two runs of the plants'. Three in the middle of a run (249 to 523 ms) have no cause found yet: the window's thread sampled is to tell.
- **A ravine's foot on world 3000**, 112 to 103 since the cliffs' paint is kept: its rock looked for more sparingly, three ways, wins 0 to 0.2 ms.
- **The ships' corner shade** (`forms/src/nooks.rs` `lay`), worked out again at each start, 20 s of the processor beside other work for the two ships (the Tel'tak's alone took 4): a triangle cut by its real width rather than as many ways across as along takes a fifth to four fifths of it, but the hull's surfaces read another shade, over 4 of 255 on 4 % of the jumper's: seen, so not taken. The same pieces by quicker sums: the same shade, no quicker. Left to try: what it makes kept on disk, 71 MB for the two.
