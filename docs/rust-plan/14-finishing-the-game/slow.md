# What is slow, and who has it

Part of [finishing the game](../14-finishing-the-game.md), its "Speed" (V5, V7). The one list for the sessions that work on speed since the night of 2026-12-30 (the owner: "focus sessions on bugfixing and optimization right now ...
Full steam on it"). A line for each thing found, its figure with how it was taken; a line done says what it became and goes to the bottom. Where things stand in full, and what was tried and left: V5's row there.

The look stays the same. Figures: 2560x1440, Ultra, the owner's card, alone (`--timing`), a still eye, unless said. The game's own limit is 60 frames a second.

| What | Figure | Who | State |
|---|---|---|---|
| The ground no ring keeps and no cliff's paint, from 250 m up | 4.4 to 6.7 ms of the colour's 10 to 13 | Debug - Optimization | in hand: why no ring holds it, and what each part of it costs |
| A shore on foot (10.320747,119.006848, hour 9.4) | 52 a second; colour 11.1 of 19.1 ms (0.1.0) | Debug - Optimization | next |
| A warm sea's bank from 200 m (-11.74357,-113.87645) | colour 27 ms | Debug - Optimization | next: 2.5 m deep, so not sorted as open sea |
| From 2,500 km up | 50 a second (0.1.0) | Debug - Sky and space speed | |
| From 12 km up, a cold sea | 57 a second; clouds 8.7 ms (0.1.0) | Debug - Sky and space speed | |
| The pass `pack` | 1.4 to 1.6 ms at a ravine's foot | Debug - Sky and space speed | |
| "Out of Memory" on a card of 4 GB | the game stopped (four runs, a laptop, 30 December) | Debug - Freezes | in hand: a card that runs short is met as a lost one, then holds less; what the memory holds, counted by name (the order `held`) |
| Memory taken 256 MB at a time | held in play 2.8 to 3.8 GB, to 6.7 GB with other worlds beside | Debug - Freezes | next: smaller blocks compared (`--blocks`) |
| The walls' two sets of kept pictures | 88 MB of the card | Debug - Freezes | counted with the rest |
| Stops of 2 to 5 s as one comes to a new world | seen in play beside other jobs, never yet alone | Debug - Freezes | next: the window's thread sampled as it happens |
| Single frames in play, "the card's orders written" | 80 to 216 ms, 2 to 8 s after a start and now and then later | Debug - Freezes | next: the same; nothing of ours is named in them |
| Single frames, "the screen's picture" (the card is waited for) | 130 to 282 ms, often the frame after "the woods: pictures wanted, afar" | Debug - Freezes | |
| Out of the gate at another world, one frame | 326 to 345 ms, 185 to 199 of it the world changed | Debug - Freezes | last: it is hidden in the white as the tunnel begins |
| A world's first frame | 430 to 560 ms: the gate 170 to 214, the woods 150 to 170 | Debug - Freezes | last: behind the loading screen |
| After a jump of the eye: near trees listed, what lies about | 73 to 126 ms, 50 to 100 ms | Debug - Freezes | |
| Tests that open a world each | 10 of 72 hours in three days | Debug - Optimization | [ND3](../../workflow/17-nothing-done-twice.md), a program at a time |

## Done

| What | Before | Now |
|---|---|---|
| Cliffs' paint kept from frame to frame (2026-12-30) | 68 at a cliff's foot, 45 from 90 m up | 77, 48 |

## Looked at, and left

- **A ravine's foot on world 3000**, 112 to 103 since the cliffs' paint is kept: its rock looked for more sparingly, three ways, wins 0 to 0.2 ms.
