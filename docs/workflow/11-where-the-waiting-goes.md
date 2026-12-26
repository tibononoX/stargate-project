# 11. Where the waiting goes

Part of [sessions side by side](../WORKFLOW.md). The owner, 2026-12-25: "Find ways to improve and make our workflow even more efficient". Measured that morning by Doc - Research and plans on the
turns' own record (`done.jsonl`) of the last 24 hours. Tokens are in [part 9](9-tokens.md); this is the other half, the computer.

**State: both changes agreed by the owner on 2026-12-25 ("Yes, make both"), built that day by Tool - Overview app** (`MODES`, `roomy`, `GATHER_MS`, `doorClosed`), with the overview's own words and its estimates, which now count on the third place in Normal.
**Live since 2026-12-25, 06:29** (a command that waited at that moment kept the old rules until it ended; the timings that had waited since 05:01 went first).

## What a day looks like

1,111 turns: **47 hours of work, 120 hours of waiting** (the day before: 913, 35 and 91). Merging is not in the way: a finished piece is mostly merged within minutes of its note.
What was happening while somebody waited:

| | Hours of the day | Hours waited, all sessions together |
|---|---|---|
| Three jobs ran: full | 6.7 | 41 |
| **Two ran, a third was not let in** | 5.5 | **33** |
| A timing ran alone | 2.7 | 17 |
| **Nothing new let in, as timings had waited long enough** | 2.1 | **16** |
| The owner played | 0.6 | 9 |
| The rest | 2.5 | 4 |

The computer is close to full, and there a little more room takes away a lot of waiting. The same jobs played again in a rough model: with a third place always open, 42 hours of waiting.
The model leaves out the owner's own game and the memory, and takes each job to last as long as it did, so count on **about half of the waiting gone**, not two thirds.

## What to change

| | What | Why | By the model |
|---|---|---|---|
| **W1**, built | **In Normal, the third place is always open** while the memory and the graphics card have room. Slower stays as it is; Slow has what Normal had (the owner, the same day: "slow should have the current normal mode behavior"; 70 % before) | Today it is given by a guess of what the processor will take (`roomy`, `scripts/turnLoad.mjs`). Since it was eased on the 24th at 12:20 it still said no for 4.3 hours: more than half of that within 30 seconds of another job's start, when a new job is counted by its guess beside a mean that may still hold the one that ended. Yet turns that had two others beside them saw the processor at 69 % on the whole | 120 h to 42 |
| **W2**, built | **Timings gathered for up to an hour**, not 15 minutes; two waiting no longer close the door by themselves. One the owner puts first still goes at once | Each time the door closes, two or three jobs run out with nothing taking their place | 42 h to 34; the longest wait 68 minutes, from 47 |

Both are in `scripts/turn.mjs` and `scripts/turnLoad.mjs`, which Tool - Overview app keeps. To measure after a day: hours waited over hours run (2.6 now), and the processor's mean.
If jobs beside one another turn out slower, their run time says so.

## Looked at, and not worth it

- **A failed turn keeps its place.** 132 turns failed, 93 of them within about a minute, mostly builds and their tests; asking again cost 11.5 hours. But played again, letting them go first makes the
  others wait as much: 46 hours against 42. With W1 the second wait is short anyway.
- **A fourth place for jobs of a minute or less**: 40 hours against 42.
- **One build for two merges close together**: 41 against 42.

## How it was measured

Each turn has `asked`, `started` and `ended`. Between any two such moments, who ran and who waited is known, hence what kept a place empty. What the processor did at each refusal is not kept,
so W1's reason is read from the code and from when the refusals fell, not seen in each. The model: places, two games at once, timings alone, short jobs first, one job a session while others wait.
