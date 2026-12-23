# What the plants cost a frame

Part 22 of [the plant maker](../PLANT_MAKER_PLAN.md), its last step (p3-13). Timed 2026-12-23 on the owner's computer (a GeForce RTX 4060 Ti),
alone on it, 2560 x 1440 with no window (`--time=300`), 300 frames a place, a clear sky, the eye 2.2 m up. Milliseconds a frame on the card, with nothing to wait for (16.7 is 60 frames a second).

Three builds: **before** the new plants (`6cabf0f6`); **this morning's** (05:56, after `b3969c1a`: every bush, small plant, climber, mushroom, cactus and stone in, the land
painted as before); **now** (`4f03e35a`: with the chollas, what is left on the ground, the old models gone, the wind, and the day's work on the land).

| Place | Before | This morning | Now | The plants' own | The land's paint |
|---|---|---|---|---|---|
| Bushes on a heath, 3000 | 7.1 | 10.0 | 17.3 | +3.6 | +6.6 |
| The same from 60 m up | 13.0 |  | 14.7 | +0.1 | +1.2 |
| Small plants in a meadow, 3000 | 8.2 | 8.5 | 11.2 | +1.1 | +1.8 |
| Climbers in a jungle, 2018 | 15.2 |  | 19.8 | -0.4 | +5.0 |
| A wood with all of them, 3000 | 13.1 | 12.8 | 18.4 | -0.3 | +5.4 |
| Stones in a desert, 374 | 13.1 | 13.2 | 17.1 | 0.0 | +3.8 |

"The plants' own" is what the passes that draw them (`things`, `early`, `trees`, `afar`) took more now than before; the land's paint, the same of the pass `colour`.
The land has moved between the builds, so a place is the same spot, not the same view to the leaf.

- **The bushes are the dear ones**, where nearly nothing stood before: 2.7 ms for their depth, 1.6 for their light, less 0.8 the old ones took. A
  meadow's small plants take 1.1 ms more; in the jungle, the wood and the desert the new kinds cost what the old did or less.
- **The wind**: 0.1 ms (a wood 18.3 without, 18.4 with; a meadow 11.1 and 11.2), each timed twice, in turn.
- **What made the game slower that day is not the plants** but the land's paint, 1.8 to 6.5 ms more than that morning, in the desert too, where hardly anything
  grows. It came with the ground's own work of that day, 06:43 to 13:10 (its slopes and hollows, its crevices, small stones, moss,
  litter); which of them takes how much is not measured here. Told to its sessions. With it the heath, the jungle, the wood and the desert are under 60 frames a second.

**Not timed**: cacti and mushrooms by themselves (the owner: "Skip the timings for these"); a bamboo wood; a reed bed by the water; any other card.
