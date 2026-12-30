# 13. The plan's pace: does it work, and what would make it better

Part of [sessions side by side](../WORKFLOW.md). The owner, 2026-12-26: "Have a look at our 'sessions throttling' based on token usage and current plan use, and find ways to improve it". How it works
today: [9, "By the plan's pace"](9-tokens.md#by-the-plans-pace). Measured by Doc - Research and plans on the overview's own records (`tokens.json`, 49 readings of the plan in `told.jsonl`) and the 294 times
a session was told a level, 2026-12-24 10:28 to 2026-12-26 10:20. **P1 to P6 agreed by the owner the same day ("Yes, all six"), given to Tool - Overview app, P2 first; P7 not asked for.** What is built is said in the table by the one who builds it. Dollars are list prices, as in 9.

## What it did

| Told | Hours | $ an hour, all | Sessions at work | $ an hour each | Merges with code an hour | $ a merge with code |
|---|---|---|---|---|---|---|
| **More** (24, 10:28 to 01:05) | 14.6 | 64 | 8.3 | 7.8 | 3.3 | 20 |
| **Tight** (25, 04:53 to 15:37) | 10.7 | 41 | 10.4 | 3.9 | 2.5 | 16 |
| **Save** (25, 15:40 to 00:11) | 8.5 | 33 | 8.0 | 4.1 | 3.2 | **10** |
| **More** (26, 01:39 to 08:34, a night) | 6.9 | 34 | 4.9 | 7.0 | 1.0 | 34 |

- **Slowing down works.** Under "save" a session's hour cost half, and as many pieces of code were merged. One stretch each, other work each time, pieces of unlike sizes: a strong sign, no proof.
- **"More" brings nothing one can see**: twice the cost a piece or more. It asks for helpers and looking ahead; it cannot wake a session at rest, so a quiet night is not used.
- **It lands well**: told to slow at 69 %, the plan stood at 89 % with 18.6 hours left; the pace of the last day leads to about 100.
- **The first "more" was wrong**: it counted 13 % a day for some 25. Mended on 2026-12-25 (9).

## What is not right

1. **It follows the hour of the day.** A third of the pace is the last six hours, taken as if they went on all day. So a quiet night says "more", and the first busy hour turns it: on 2026-12-26, more until 08:34, usual at 08:36, save at 09:22.
   Played again over 4.4 days it turns 15 times; on two days' use 8 times, and foresees as well (off by 2.4 % against 2.3 six hours ahead, 4.5 against 3.9 at twelve, 9.0 against 9.9 at twenty-four).
2. **The wrong ones ease first**: the four that took the most, whatever they do. On 2026-12-26 that is Game - Rust conversion among them, the main work.
3. **It says nothing one can hold to.** "About 20 % less than now" is no amount: a session knows neither what it may take today nor what it has taken since it was told.
4. **"Only if the owner asked for it" stops nothing**: nearly every piece is of a plan they agreed to. Nothing says what goes last.
5. **Nothing brings the sessions down.** The goal is 100 %, credits beyond the plan are off, and the app tells whole percents, once an hour. At 100 all stop where they stand, perhaps in the middle of a piece.
6. **It needs the overview open**: closed for three hours, nobody is told anything.

## A percent buys half of what it did

$118 a percent until 2026-12-24 at 10, **45 to 65 since**, in each of seven stretches (54 on the whole). In answers: 1,100 a percent, then 370 to 490. No other project on this computer used the plan that week. Why is
not known: another way of counting, another model (Opus 5.5 was over half until then), or a limit started again in the middle.

**If it stays so, a whole week buys some $5,400; this one has cost $7,750 already.** At the pace of these last days ($1,100 to 1,400 a day) next week's plan is gone in four to five days [a sum]. The pace would say "save" from the
first day, which is right; the more reason to have it hold well.

## What to change

| | What | Mends | Work |
|---|---|---|---|
| P1 | **"Save" is how everyone works, always**: its rules against waste at every level. "More" no longer asks for helpers: it says only that the next agreed piece may begin. **Built** | The dearest waste | Texts of the hook |
| P2 | **A landing.** From 97 %, or when what is left is under three hours of the pace: finish the piece in hand, commit, hand over, begin nothing. The plan read every 20 minutes on its last day. **Built on 2026-12-26** in the hook (`landing`): played on the week's 49 readings, it is silent up to 89 % and lands at 97. The Tokens tab says it too | 5 | The hook, a level more in the overview |
| P3 | **A calmer pace**: two days' use for three quarters, the last six hours for one; a level turns only if two readings say so, but for tight and the landing. **Built** (`week.rs`, `pace.rs`): the readings are those of the Claude app; the two days are counted across the start of a week, held by a test | 1 | `week.rs`, its tests |
| P4 | **Who eases first is the owner's to say**: the sessions they favour in the turns' line keep their pace, the others ease. None favoured: all alike. **Built** | 2 | The hook reads `favour.json`, which it never writes |
| P5 | **An amount each**: "yours may take 1.5 % today, 0.9 is gone", told again as half and all of it is gone. A share by what it took in the last two days, a favoured one's double. **Built**, told under "save" and "tight" alone: the sessions that rest leave theirs, and at the other levels those at work may take it. **Taken away on 2026-12-30** with P4: H3 below | 3 | Overview and hook |
| P6 | **An order of what goes last**: what the owner asked today; the piece in hand; bugs they reported; the agreed plan's next step; other tickets; research and tidying ahead of need. **Built**: "save" begins what is of the first four, "tight" of the first three | 4 | Texts of the hook |
| P7 | **Spare plan is shown to the owner, not to the sessions**: with two days left and over a tenth to be lost, the overview says which agreed work is ready, and they start it or not | "More" at night | The overview |

**Agreed: P1 to P6, P2 first.** P7 only if a week ever ends with much to spare: this one does not, and the next should not. Some 4 to 7 hours of a session in all [a guess], by Tool - Overview app, whose both programs are.

**Left alone**: efforts (the trial in 9), a hard stop by the hook (it would cut pieces in two and cost more to take up again), one limit an hour (work comes in bursts, and so does the owner).

**Held against** two days after: dollars a merge with code (10 to 20 before), how often the level turns a day (4 on 2026-12-26 by half past ten), and at what percent the week ends, with nobody cut off.

## Half as much from 4 January 2027

The owner, 2026-12-30: "Next week's reset will remove the x2 usage Anthropic gave for christmas, so our usage will be roughly x2 less than now", then "Build all three" of what is below. By Tool - Overview app.

- **When**: what is used counts half from 21 December 2026, 11:00, to 3 January 2027, 16:00 Pacific, which is **Monday 4 January, 01:00 here** ([Claude's help page](https://support.claude.com/en/articles/19096155-holiday-2026-usage-promotion)).
  The week starts again on Sunday 3 January at 05:00, so its first 20 hours count half too.
- **How much**: a percent has bought $48 to 64 all this week, 54 on the whole: some $27 after [a sum, not seen yet]. A week is then some $2,700, **$385 a day; this one goes at $740**.
- **How many sessions**: one at work costs $3.20 an hour, ten are at work in the same hour: $385 a day pays **about five, day and night**. Shared alike among 24, each has some $16 a day: a piece, or less.
- **What is not worth a change**: turns of one or two answers begun by a job that ended ($35 of $2,614), conversations taken in whole again after an hour ($47).

| | What | State |
|---|---|---|
| H1 | **The sums know the date** (`week.rs`, `OFFERS`): what a percent buys is learnt over two days, so Monday and Tuesday would be told at half of what they cost, some 40 % of the week gone by Tuesday morning [a sum] | **Built** |
| H2 | **The 20 hours are used**: while what is used counts half and that ends before the week does, the sessions are told to go ahead, and until when | **Built** |
| H3 | **Fewer sessions at once, in the owner's order**: the first ones go on at full care, the others finish the piece in hand and wait until there is room, then go on by themselves. In the place of P4 and P5 | **Built** |

What sessions are told of it (`scripts/workflowHook.mjs`, `scripts/planTurn.mjs`) goes to the main folder once the first release is out, before Sunday 3 January, 05:00; the hook in use until then reads the
overview's new figures as before, and tells nobody to wait.

How H3 works: [9, "By the plan's pace"](9-tokens.md#by-the-plans-pace). **To look at on Monday 4 and Tuesday 5 January**: what a percent buys then, how many wait, and whether those that wait come back.
