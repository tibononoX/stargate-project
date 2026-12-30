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
| **W2**, built, taken out on 2026-12-26 (W5) | **Timings gathered for up to an hour**, not 15 minutes; two waiting no longer close the door by themselves. One the owner puts first still goes at once | Each time the door closes, two or three jobs run out with nothing taking their place | 42 h to 34; the longest wait 68 minutes, from 47 |

Both are in `scripts/turn.mjs` and `scripts/turnLoad.mjs`, which Tool - Overview app keeps. To measure after a day: hours waited over hours run (2.6 now), and the processor's mean.
If jobs beside one another turn out slower, their run time says so.

## The day after, and two more

25 December from 06:30, against the same hours of the day before: 37 hours of work in place of 32, 56 hours waited in place of 53, 1.5 for each hour of work in place of 1.6. Two jobs ran with a third kept out for 2.2 hours of the day, not 5.
Fewer jobs ended, 758 in place of 875, and a usual one took 129 s in place of 97. It isn't that builds slow each other: by the steps kept since that day, a crate compiles in its usual time with one other job that builds, or two, as
with none (1.0 to 1.05 of it in each case, some 1,400 crates looked at). So the jobs themselves had more to do. Built by Tool - Overview app, both by the owner's yes of 2026-12-26 ("Build both"):

| | What | Why |
|---|---|---|
| **W3**, built, taken out the same day | **A timing waits for the night** (0:00 to 7:00), or until nothing else runs or waits, unless its session says what waits for its figures (`--now="..."`) or the owner puts it first | 65 timings, 2 h 47 of work, waited 20 h 36 by day and held the others for 7.8 h more; that night 51 of them waited 1 h 44. The owner, 2026-12-26: "timing runs shouldn't only run during the night, it's okay" |
| **W4**, built, taken out the same day | No third job that builds Rust beside two that do | Agreed before the crates' times above were known: three at once are no slower for it, though they were for 0.8 h of that day only. The owner, 2026-12-26: "No point in limiting if it's not gaining anything" |
| **W5**, built | **From when a timing asks, a job starts only if it should be over before the last of those that run**, by the times told (`fits`, `doorClosed`). An open copy that holds a turn is waited for the same way. In place of W2's hour, and of a door shut to all | The owner, 2026-12-26: "it should prevent jobs that'll take long than the remaining time left to lock for timing of the long job". For that first hour every new job went before it: one asked at 10:42 still waited at 11:33. Three days of turns (2,935, 291 of them timings) played again: a timing waits 2.6 minutes in place of 6.1, 13 at the longest in place of 74; the others 3.3 in place of 1.6; the places left free while some wait, the same (15 hours) |
| **W6**, built | **While a job runs past the time told, short tests and builds (three minutes at most, never the game) may go before a timing**: it is reckoned to go on for 0.45 of what it has run, as such ones did. Those let in so let in nobody | The owner, 2026-12-30: "Yes, let short jobs in when running ones overrun". Both that ran were past their time, so taken for about to end, and a turn stood empty: some 33 minutes in ten hours. A timing starts a minute or two later, at times |

## 27 December: the line is right, the work is too much

The owner: "With our turns slots data, job length etc, is there any more optimization we can do to the workflow?" The last 48 hours, by Doc - Research and plans; **the owner's answer the same day, "All but the timings": W7 agreed, not begun; W8 begun; W6 dropped**.
94 hours of work, 155 waited: 1.8 for each hour of work in the last day, 1.5 in the one before. Some 20 of the 155 were a session waiting behind a job of its own.

- **The computer is full.** With three jobs at once the processor was under 60 % for 6 % of the time only, 83 % the usual. Builds do slow each other after all: from `world` to the game, five sessions of six took longer
  with two jobs beside them, by a third or more (what each had to build is not known to be alike). So neither a fourth place nor another order in the line: what helps is less work.
- **What it waits behind**: three ordinary jobs, 40 h; a timing that runs, 35 h; places kept empty or jobs held back while a timing waits to be alone, 70 h (three may still run then, 40 of the 70).

| | What | Why | The wait, by the model (94 h as things are) |
|---|---|---|---|
| Agreed | **Builds made shorter** ([part 14](14-build-and-test-times.md)) | 36.5 h of the 94 | A third off them: 59 h |
| **W6**, dropped by the owner | **Try whether the graphics card's own times are the same beside builds**: one set of views timed alone, then beside two builds, five times each. The same within 2 %: a timing of the card alone then runs beside builds and tests, never beside another game. Not the same: nothing changes. Frame rates, loads and anything of the processor stay alone in any case | 179 timings took 11 h with the rest of the computer empty, 9 to 57 % of the processor used. Most ask what a shader costs, which builds do not touch [a guess until tried]. It would change the owner's rule of 2026-12-26 that no timing runs beside other jobs, so it was theirs to say: timings stay alone | 7 in 10 of them so: 65 h |
| **W7**, **built 2026-12-27** (Tool - Overview app; [how](1-a-turn.md)), a day of it to look at | **Each start of the game says how long it loaded**, kept with its turn; then the pictures' starts looked at | The game was opened 760 times, 28 h, mostly for pictures, one start a turn. How much of it is loading is not kept: with shaders changed it may be most of it | Pictures and copies a quarter shorter: 67 h |
| **W8**, begun 2026-12-27 (Tool - Merging; [the rule](3-one-session-merges.md)) | **The long tests of a merge once for several merges**: every merge keeps its build, its picture and the small tests; the whole of the land's tests and the memory's run every three hours or so, and before the owner is told that something big is in | Merging takes 13.6 h, 6.4 of it tests that the piece's own session has mostly run. Its jobs are the longest of all, 20 to 30 minutes. The price: a fault between two pieces may be found some hours later, among a few merges | Not played |

With builds a third shorter and pictures a quarter, 44 h; with W6 as well, 29. The model leaves out some of the line's rules and gives 94 h where 155 were waited: go by how the figures compare, not by the hours.

## 30 December: the timings gathered, and the door shut for good

Five timings stood in line all morning while 156 other jobs started: the owner had laid them there ("They're not stuck ,I just keep pushing them back manually to prioritize other jobs"). One laid behind others by hand holds
none of them back. Looked for meanwhile, two small faults of the line, by reading and by tests, how often they counted not known; mended by Tool - Overview app, `scripts/turnTimed.mjs`:

- As a turn with a copy open ended, the timings' tickets named that copy for up to two seconds more; taken for a copy that holds no turn, it let anybody start. Now that has to be so for 20 seconds (`lonely`, `loose` on the ticket).
- A job let in before a timing makes room for others only up to the time it was let in for (`until`), however late it runs or is found to be: else one after another moves the timing's start on.

**The timings gathered, and run together** (the owner, the same day: "let sessions crank as much work as possible until they wait for timings (that accumulates), then a button [...] Or would that slow down overall process?").
In the eight days to then, 523 timings ran in 351 groups, 1,588 minutes; before each group the places stood empty for 2.3 minutes on average (one place's minutes), some 100 a day. Gathered in three or four groups a day, most
of those 100 minutes are won back; the timings themselves take as long as ever. So it is a little quicker for the whole, some 3 %, not slower, but a session whose next step hangs on a figure waits hours for it, not minutes.
Built as the owner's switch ([part 1](1-a-turn.md)), used when they like.

## Looked at, and not worth it

- **A failed turn keeps its place.** 132 turns failed, 93 of them within about a minute, mostly builds and their tests; asking again cost 11.5 hours. But played again, letting them go first makes the
  others wait as much: 46 hours against 42. With W1 the second wait is short anyway.
- **A session's jobs one after the other** (the owner, 2026-12-27: "Would it be more efficient to have an option to "pack" jobs order by sessions?"): two days played again, 1,826 jobs. The wait is the same, 110 hours, and a
  session with several jobs in line is done with them all in 18.2 minutes in place of 18.4. They wait for each other in any case, and what one session gains in line another loses.
- **A fourth place for jobs of a minute or less**: 40 hours against 42.
- **One build for two merges close together**: 41 against 42.

## How it was measured

Each turn has `asked`, `started` and `ended`. Between any two such moments, who ran and who waited is known, hence what kept a place empty. What the processor did at each refusal is not kept,
so W1's reason is read from the code and from when the refusals fell, not seen in each. The model: places, two games at once, timings alone, short jobs first, one job a session while others wait.
