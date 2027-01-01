# 17. Nothing done twice

Part of [sessions side by side](../WORKFLOW.md). The owner, 2026-12-30: "Find ways to optimize and improve the workflow. The latest thing I added to it (the before/after picture running each time) is a good
example of the kind of things we need to optimize to cut time and token cost". By Doc - Research and plans, the same day, from the turns' record and the sessions' own.

**State**: ND1 to ND7 **agreed** by the owner the same day ("Do them all"), given to the sessions named below; what is begun is said in its row. ND2, ND4, ND5 and ND6 are built (2026-12-30), ND1 the day after, and count from the day the main folder has them. Whoever builds one says so in its row, begun and done, with what it saved.

Marks: **[C]** counted in the records or read in the code; **[sum]** worked out from them; **[M]** a guess. Dollars are list prices, as in [9](9-tokens.md).

## Where three days went

The 72 hours to 2026-12-30, 16:30 [C]: 2,527 turns, 177 hours of work, 455 waited (274 of them on the 29th alone).

| | Hours | |
|---|---|---|
| Tests running | 72 | the most by now; on 2026-12-27 it was building |
| Building | 50 | |
| The game or the editor open | 48 | |
| Checks | 2 | |

Tokens, the same hours: 18,000 answers, $2,264, some $750 a day, half of what a day cost on 2026-12-25 ($1,525). 39 % is the conversation read again, 41 % what is new to it, 19 % what is written.

## What is done though its answer is known

- **The "before" is still taken each time, by the tool itself.** [C] The rule of today says once; `tools/drive.mjs … --before=before` opens the old game, then the new one, at every run (`both`), and
  [its page](../../rust/docs/recipes/driving-an-open-copy.md) tells sessions to use it. 82 turns of the three days name a before and after, 8.2 hours, pictures and comparisons of figures together. A rule in words
  against a tool that does otherwise is not kept.
- **The same test programs, by the same session, the same day.** [C] Of 47 hours whose test program is known, 30 are in a second turn or a later one: `desk` hud 20 times in a day by one session, the person's tests 24 by another.
  Much of it is right, the code having changed. But after a mend `rustTests.mjs` runs the whole list again, since every pass is void once a file they all rest on changes; the rule of 2026-12-29 asks only for what failed and
  what the mend touches ([15](15-tests-not-run-twice.md)).
- **A world opened for each test.** [C] The tests opened a world 1,350 times, 17 of their 72 hours; 980 of those, 10 hours, are not the first of their run. Where one world was made to serve a whole program, it took a third to a fifth of its
  time (sea, person: [14](14-build-and-test-times.md), BT6). Next by what they open: `desk`'s own (119 minutes), hud (68), person (46), ball (36), the editor's biomes (28); memory's (36) counts what one world takes, and stays as it is.
- **Waiting by hand.** [C] In 48 hours some 700 answers did little but `sleep` or ask how the line stands: $83 of $1,474, 5 to 6 %. A job in the background tells its session as it ends; each look before that reads the
  whole conversation again, for nothing.
- **Looks one after another.** [C] 2,530 answers of the three days only looked at files, right after another that only looked: $374, 16 % of all. Three looks in one answer cost a third of three.
- **The same note again.** [C] The docs' check left 59 notes, 36 of them with nothing new: it compares its whole answer, and the count of pages in its last line changes at nearly every merge (`docsHeld`, `scripts/workflowHook.mjs`).
- **Tools nobody calls.** [C] In 48 hours: not one call to Claude in Chrome, computer use, Claude Docs, the artifacts or the terminal. Their lists and instructions are in every answer: some 3 % of all cost at most [sum].

## What is to be built

| | What | Who | Work [M] | What it should save |
|---|---|---|---|---|
| **ND1** (built, 2026-12-31) | **The tool keeps the "before".** `--before=` takes it once, with its orders, its clock and the program it came from beside the pictures; later runs open the new game alone and compare. Only views not seen yet are taken from the old one. Its page says so. How: [DG13](../ascended-editor-plan/13-driving-better.md) | Tool - Ascended Editor | 1 to 2 h | Half of each such run; 2 to 4 h of the 177 [M] |
| **ND2** (built, 2026-12-30) | **After a mend, `rustTests.mjs --again`**: what failed or had not run, and the programs named with it; what passed just before the mend is told as such in the note to `merging`, and the night's long run holds it | Tool - Overview app | 1 to 2 h | 3 to 5 h of the 72 [M] |
| **ND3** | **One world for a program's tests**, in the order above (BT6 carried on). No test is lost, each leaves the world as it found it. **Done, 2026-12-30 and 31** ([14](14-build-and-test-times.md), BT6, 8 and 9: what each program takes now; what it saves in all is for the record of some days to tell) | Debug - Optimization | 4 to 8 h | 4 to 6 h of the 72 [M] |
| **ND4** (built, 2026-12-30: `waitsByHand`, `scripts/workflowHook.mjs`; in the background it is let through) | **A wait by hand is refused**: a `sleep` of 15 seconds or more, or a loop round one, outside a turn, is answered by the hook: "your job tells you as it ends: go on with the next piece, or end your turn". Not for a copy that is driven, nor a server just started | Tool - Overview app | 1 h | 3 to 5 % of the tokens [sum] |
| **ND5** (built, 2026-12-30: `looksTold`, there too, by the session's own record; once between two summings up) | **Told at the third look in a row**, once a stretch: "ask for all you still need in one answer". It never refuses | Tool - Overview app | 0.5 h | Some 4 % of the tokens, if a quarter goes, as when the rule was first given [sum] |
| **ND6** (built, 2026-12-30) | **The docs' check speaks only of new faults**: its last line left out of what it compares | Tool - Overview app | minutes | Little; it is noise |
| **ND7** (begun, 2026-12-30: Claude Docs is off, for the whole account; Claude in Chrome and computer use are switches of the app that only the owner can turn) | **The tools nobody calls switched off** | The owner, in the app: it may touch their other projects, and an earlier try from here did not reach them ([9](9-tokens.md), T2) | minutes | 3 % of the tokens at most [sum] |

Together some 10 of the 177 hours, more off the waiting, and some 7 to 12 % of the tokens [M]. **Advice: ND1, ND2, ND4, ND5 and ND6 first**, a day's work at most between two sessions; ND3 beside them, a program at a time.

What they have in common: **a rule is kept when the tool keeps it.** "Taken once", "only what failed", "in one answer" were all written already. So no new page of rules comes with this, and a rule given from now on
is first looked for in the tool it is about.

**How it is judged**: the same counts three days after: the before and after turns' hours, the share of tests in a second turn (30 of 47), worlds opened by tests (450 a day), answers that wait by hand (350 a day), looks in
a row (840 a day). What has not moved by a quarter goes, or is thought again.

## Looked at, and left

- **Shorter tests at the hand-over.** 208 such turns, 31 hours, and 43 of them found something: one in five. They earn their time. **Changed on 2027-01-01**: the owner asked "Are we overly cautious with tests?" and, told of 211 such jobs and 35 hours in a day, of the same tests run again by session after session, and that a fault may then show only the next morning: "Yes, make it the rule". Now once a night for all ([15](15-tests-not-run-twice.md)).
- **Compiled shaders shared by the sessions**: done already, each checkout takes them from the others; so are the tests' steady names, for the graphics driver's own copy. The 12 hours the shaders are still waited for are of programs that changed.
- **Fewer or smaller pictures**: 950 a day, some $40, 5 % [sum]. They are how the work is checked.
- **Jobs that fail within two minutes**: 158, after 28 hours in line. Their code is looked at while they wait already ([1](1-a-turn.md)), and letting them go first gained nothing when played ([11](11-where-the-waiting-goes.md)).

## How it was measured

`done.jsonl` beside the turns (its steps, their marks and `loads`; a test with no mark is in the hours, not in the programs), and the sessions' records as in [9](9-tokens.md), "Measuring it again". A wait by hand: a `sleep`
of 15 s or more or a loop round one in a command not in the background, or a call that only lists the turns; a quarter of those answers did something else too.
