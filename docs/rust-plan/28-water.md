# 28. The water made anew: seas first, then every water

Part of [RUST_PLAN](../RUST_PLAN.md). Asked by the owner on 2026-12-26 ("start a new high intensity research to make a plan about oceans and improving our water render in general"); it is the page "the water is to be made anew" (the owner, 2026-12-25) had not, which [rivers and lakes](24-rivers-and-lakes.md) waits for. Researched on 2026-12-27 by Doc - High Intensity. **Registered on 2026-12-27 on the owner's word ("Only register it"): nothing starts, and no session has it, until the owner says; the five choices are still to be answered.** Nothing was built, tried, timed or looked at for it. Read again on 2026-12-29: [what was built since](28-water/05-the-steps.md#what-was-built-since).

| Part | What it holds |
|---|---|
| [1. What there is, and its faults](28-water/01-what-there-is.md) | What draws water today, by file and function; what it costs; twelve faults, the largest first |
| [2. What real water does](28-water/02-what-real-water-does.md) | Figures: waves by wind, room and gravity; the shore; seen through and from under; wakes; tides; other worlds |
| [3. How others do it](28-water/03-how-others-do-it.md) | Twelve ways, who uses each, what they cost where said, which fit us; sources |
| [4. The design](28-water/04-the-design.md) | One set of waves; the water apart from its bed near the eye; the shore by rule; what touches it, under it, tides |
| [5. The steps](28-water/05-the-steps.md) | WA0 to WA11: files, checks, hours, a budget in ms each, risks, what each waits on |
| [6. Who, choices, what was left](28-water/06-who-and-choices.md) | Who builds what beside the other sessions; the owner's five choices; what was looked at and left; what was not checked |

## In short

- **What is right stays**: the sea's light is the same from orbit to a boot, with no switch; its colour comes from its depth and what lies on its bed; a river runs. None of that is made again.
- **The five largest faults**, by reading: the sea is flat (its waves are only light); nothing happens where it meets the land (the surf is heard, not seen); no white at any wind; calm water gives back the sky alone; shallows are a colour, not a depth one sees into.
- **One change opens most of the rest**: near the eye, the land is drawn as its bed and the water laid over it in a pass of its own (WA3). The game already draws the bed so for an eye under water. From it come the bed seen through and bent, legs under the top, a true waterline, mirrors, wakes, the top from below.
- **The waves stay one rule**, which gains heights, a swell, white where it folds, and its world's gravity and air (WA1, WA2). No picture of waves that repeats, no artist's shore: every form by a rule, as the land's.
- **The shore is by rule from the depth** (WA7): waves slow, rise, turn, break at 0.8 of the depth, run up and leave the sand wet. Its risk is the plan's largest: lines along the depth must stay long, straight and in pieces.
- **Two things are the owner's**: a mesh that moves the sea near the eye (WA6), and tides (WA10).
- Twelve steps, 130 to 211 hours; by guess 1 to 2.4 ms a frame more than today at a windy shore, less elsewhere: each step is timed against its budget before it is merged.

## The steps

| | Step | Hours | Budget, ms | Waits on |
|---|---|---|---|---|
| WA0 | **The views kept, and today's costs** | 4 to 6 | 0 | Nothing |
| WA1 | **One set of waves**: heights, swell, gravity, air, the wind's room | 8 to 12 | 0 to +0.1 | Nothing |
| WA2 | **White on the sea** | 8 to 14 | +0.2 to 0.4 | WA1 |
| WA3 | **The water apart from its bed** | 25 to 40 | +0.3 to 0.8 | Nothing: RW5 is built |
| WA4 | **Light on the bed** | 5 to 8 | +0.1 to 0.2 | WA3 |
| WA5 | **A mirror in a calm** | 10 to 16 | +0.3 to 0.6 | WA3 |
| WA6 | **The sea moved** (choice 1) | 12 to 20 | +0.1 to 0.3 | WA1, WA3 |
| WA7 | **The shore** | 20 to 35 | +0.2 to 0.4 | WA2, WA3 |
| WA8 | **What touches it** | 10 to 16 | +0.05 to 0.15 | WA3 |
| WA9 | **Under it** | 14 to 22 | +0.3 to 0.5 | WA3, WA4 |
| WA10 | **Tides** (choice 2) | 10 to 16 | 0 | WA7; the land |
| WA11 | **Shown** | 4 to 6 | | The others |

## What holds, and how

| | |
|---|---|
| 60 frames a second at 2560 by 1440 | A budget a step, timed before it is merged; the mirror only in a calm, the shafts only under water |
| The same at every height, no pop | Everything near fades into today's sheet by the pixel's width; a wave leaves the mesh as it grows narrower than four of its edges |
| Painterly, never photoreal | Rollers of white, not sculpted tubes; the game's own colours by depth |
| No marbled or contour-like pattern | The shore's lines from a depth four times coarser than the wave, in pieces 20 to 100 m long; looked at first in WA7 |
| What cannot be seen is not drawn | The bed apart only where a pixel can show it; no top, no rings, no pass where no water is near |
| A mirror only in a dead calm | Gone by 3.3 m/s |
| The browser's version the same | No pass of sums, no picture that feeds on itself: one picture more |
| No new dependency, no download | None |

## The owner's choices

1. The sea moved by its waves near the eye (WA6). Advised: yes, after WA3 is seen.
2. Tides (WA10). Advised: yes, last.
3. How wild a sea may be where one stands. Advised: as the rule says, no cap.
4. Breaking waves by rule, not sculpted. Advised: by rule.
5. A session for the water. Advised: one of its own, begun at WA0 and WA1.
