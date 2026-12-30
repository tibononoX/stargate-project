# 9. What the sessions' tokens go to

Part of [sessions side by side](../WORKFLOW.md). The owner, 2026-12-24: "find ways to make token usage more efficient, so gain as much as possible from the token used".
Measured that day by Doc - Research and plans on the sessions' own records of the last 48 hours; the overview's tokens tab is to show the same from then on.

**Costs here are at Anthropic's list prices**, only to add unlike things up (an answer's own words cost a hundred times a word read again). The plan is not billed by them, and how it
weighs each kind is not known to us. On 2026-12-24, 4 days into its week, the plan stood at 43 %: nothing runs out, so what is saved is more work in the same week.

## Where they go

48 hours, some 20,500 answers, $2,517; the last 24 hours, some $1,180 for 135 merges into `rust-conversion`, $8.70 a merge.

| | Share | What it is |
|---|---|---|
| Read again | 42 % | Every answer reads the whole conversation again, 250,000 tokens on average: some 5 cents an answer before it does anything |
| New to the model | 37 % | What commands print, what one wrote, what is given anew after a conversation is summed up |
| Written | 20 % | About a third of it commands and words, the rest thinking |

So a thing brought into a conversation costs about twice: once as it comes in, then as much again by the sixty-odd answers that read it before the next summing up. And **the number of
answers** is what costs most of all.

What stands out:

- **Answers that only look, one after another.** 7,250 answers did nothing but look at files; 3,770 of them came right after another such: $200 of reading again.
- **Looking wide.** `sed`, `cat` and `grep` print two thirds of all that commands bring in: some $300. 1,720 results were over 16,000 characters: a third of all that came in.
- **Summing up.** 313 times, about every 65 answers: $233 to take in what follows it (some 90,000 tokens: half the summary and the last messages, half the lists below), and then a third of
  the files looked at are ones the session had already read before it (some $140).
- **Lists nobody here uses.** Each session is given the tools, the instructions and the skills of every connector and plugin: about 22,000 tokens in every answer ($90), and about as
  much again after each summing up (some $150).
- **How hard they think.** The sessions at `xhigh` are three quarters of the day's cost. An answer writes as much at `high` as at `xhigh` (1,270 tokens), a third of it at `medium` (400);
  but only Tool - Merging works at `medium`, on simpler things, so this alone proves nothing.
- **Merging.** $86 a day; 50 of its 135 merges touch nothing but docs.

**Looked at again on 2026-12-25**, the 21.6 hours since the changes against the 21.6 before:

- **Looking one after another fell by a quarter** (1,647 answers to 1,254), results over 16,000 characters by 17 % (803 to 666): T3 and T4 are kept to.
- **T2 did not reach what the app hands over**: the claude.ai skills it names are still listed and the connector Claude Docs still there. The app counts 21,700 tokens of connectors' tools and
  6,700 of skills in each answer: some 7 % of all cost, part of it tools in use. What is left to switch off is about 1 %, and only in the owner's own settings.
- **A long skill stays for good.** Once called, its text is given again after each summing up: `update-config` and `claude-api` some 18,000 tokens each, `workflow-authoring` 5,000. Some $12 a day.
  Call those in a helper, which ends with them.

## Looked at again, over the plan's week (2026-12-25)

The owner: "a more thorough analysis of what uses tokens the most during development, and have statistics based on that so we can highlight which sessions or categories uses the most". By Tool -
Overview app: 449 records, 59,400 answers, $6,680; the last 48 hours of it, $3,050. Each thing is followed from when it comes in to the last answer that reads it again, so its share is all it costs;
99 % is told. The overview's tokens tab tells it from now on by category, by session and by what was done (`rust/overview/src/read/acts.rs`).

| What it goes to, 48 hours | Share | |
|---|---|---|
| What commands and files gave | 32 % | Files read and searched are 17 of it, git 4.5, builds and tests 1 |
| Thinking | 25 % | 14 to write it, the rest to keep it and read it again |
| Summing up, and what is taken in after | 16 % | 460 times in 48 hours: some $1 each |
| Its own commands, code and words | 13 % | What it says to the owner is half a percent |
| Given by the app and the project: tools, skills, rules | 12 % | T2 above; most of it is again after each summing up |
| Messages, the owner's and the sessions' | 1 % | |

- **By what an answer was at** (a week / 48 hours): reading files 37 / 27 %, builds and tests 14 / 12, writing 12 / 13, git and merging 12 / 19, notes and other sessions 10 / 17. So reading has gone
  down with T3 and T4 (answers that only look, one after another: $761 in the week, $120 of it in the last 48 hours), while **git, notes and other sessions have grown to over a third**: that is what working side by side costs,
  and the next place to look.
- **By category**, the week: Game 34 %, World 22, Tool 12, Debug 8, UI 8, Doc 4, before the names had one 12. **By session**: Game - Rust conversion 28 %, World - Plant generator 17, UI - Jumper HUD
  8, Tool - Ascended Editor 7, Debug - Optimization 5: two sessions are 45 %.
- **Helpers were a quarter of the week, 8 % of its last 48 hours.**
- An answer costs 11 to 15 cents whatever it does, for it reads 250,000 tokens again: fewer answers is still what saves the most.

## Already right: leave it

- **What is kept lasts an hour**, not five minutes. It costs more to keep ($330), but waits of 5 to 60 minutes would else cost some $760. Anthropic advises the same for long commands.
- **A conversation is summed up at some 370,000 tokens.** By a sum, 250,000 or 500,000 would cost some 5 % more an answer: sooner sums up too often, later reads too much again.
- **Pictures**: 2,360 of them, only 3 %. **Helpers**: 4 %. **Coming back after more than an hour**: under 1 %. **The workflow's own hook and notes**: about 1 %.

## What saves, by what it brings

The owner, 2026-12-24, of the six ways proposed: "Can sessions automatically adjust their effort level from medium to extra when they need? Else I agree with the rest". The shares are
estimates from the figures above, and overlap.

| | What | Brings | State |
|---|---|---|---|
| T1 | **`medium` effort where the work allows, higher by itself where it is needed** (how: below). A trial first, a day: Tool - Overview app, Debug - Tickets and Game - Browser version, each against its own day before: cost a merged piece, and what comes back to be mended | up to 8 % | The trial is over (2026-12-25): **no clear saving**, no clear harm (its result, below). **Not kept**: the owner, 2026-12-25, "Put them back". `think-hard` stays |
| T2 | **Off for this project: what its sessions do not use** (how: below) | some 1 to 3 %, not the 5 first said | **In place** since 2026-12-24, 08:37; little seen so far (below) |
| T3 | **Look at all one needs in one go**: the commands and the files none of which waits for another's result go in one answer | some 4 % | Agreed; in the short rules (7) |
| T4 | **Look narrowly**: `grep -n` first, then the lines round it; `cut -c1-200` where lines are long; a long result to a file and searched there. In code, read the whole of what one is about to change | some 3 % | Agreed; in the short rules |
| T5 | **Docs alone merged by a script**, `scripts/mergeDocs.mjs`, by the session that wrote them ([3](3-one-session-merges.md)) | 2 to 3 % | **Built**, its tests pass |
| T6 | **As a piece ends, write in its plan's page what the next one needs**, by file and function: less is looked for again after a summing up | some 2 % | Agreed; in the short rules |

**Effort that goes up by itself** (T1). Claude Code never raises it alone, but three things can, by its docs:

- **A skill that carries its own effort**: `effort: xhigh` in its first lines holds for the rest of the turn it is called in, then the session's own is back. A session may call it itself. The
  way chosen: a skill `think-hard`, called before a cause not found at the first try, a design with several ways, or sums the rest stands on.
- A helper asked at a higher effort, for a hard question that stands alone. The app's own tool for a session's effort also works, but lasts until it is put back, and may ask the owner.
- The word `ultrathink` in the owner's own message: that turn alone.

`think-hard` is in the main folder since 2026-12-24, 08:37 (the owner: "Yes, add both"). Tried at 08:48 in Doc - Research and plans: the answers after the call are recorded at `xhigh`, the ones
before at `high`. A session sees it from the first turn it begins after that. Nothing calls it but the session's own judgment.

A change of effort costs nothing by itself: in the records 17 of them, none made the conversation be taken in anew (true of Opus 5.5 and later, by the docs too).

**The trial** (T1; the owner, 2026-12-24: "Yes, start it"). A day, to 2026-12-25 about 08:35, on three sessions, at `medium`; every other stays as it was. Their day before, 08:20 to 08:20:

| | Effort then | Cost | Answers | Written an answer | Merges | A merge | Lines changed |
|---|---|---|---|---|---|---|---|
| Tool - Overview app | `high` | $104 | 771 | 1,650 | 23 | $4.50 | 10,800 |
| Debug - Tickets | `high` | $73 | 600 | 1,130 | 7 | $10.40 | 1,200 |
| Game - Browser version | `xhigh` | $91 | 799 | 1,250 | 11 | $8.30 | 4,900 |
| Left as it is: Tool - Ascended Editor | `xhigh` | $138 | 994 | 1,520 | 10 | $13.80 | 17,000 |
| Left as it is: Debug - Optimization | `xhigh` | $125 | 984 | 1,260 | 11 | $11.40 | 1,900 |

At its end: the same figures; how often `think-hard` was called and for what; and what was given back: pieces refused at the merge, tickets opened again, mends of a mend. A day is one day's work,
so a merge's cost alone settles nothing: it is kept if the three cost clearly less while the two left alone do not, and nothing more came back. Any of the three may ask for its effort back
at once.

**Its result** (read on 2026-12-25, 08:45). Both days counted again from 08:35 to 08:35, records of the same title together and the merges of `rust-conversion` into a branch left out, so the day
before differs a little from the table above (Overview app had 16 merges, not 23):

| | Effort | Cost | Answers | Written an answer | Merges | A merge |
|---|---|---|---|---|---|---|
| Tool - Overview app | `high` → `medium` | $118 → $78 | 876 → 623 | 1,613 → 1,330 (-18 %) | 16 → 20 | $7.40 → $3.90 |
| Debug - Tickets | `high` → `medium` | $78 → $80 | 628 → 669 | 1,193 → 1,100 (-8 %) | 7 → 11 | $11.10 → $7.20 |
| Game - Browser version | `xhigh` → `medium` | $90 → $4 | 803 → 56 | hardly worked: says nothing | 13 → 3 | - |
| Left as it is: Tool - Ascended Editor | `xhigh` | $147 → $53 | 1,043 → 429 | 1,549 → 1,232 (-20 %) | 11 → 8 | $13.40 → $6.70 |
| Left as it is: Debug - Optimization | `xhigh` | $125 → $95 | 982 → 746 | 1,257 → 1,116 (-11 %) | 11 → 4 | $11.40 → $23.70 |

- **No saving to be seen.** The two at `medium` wrote 18 and 8 % less an answer; the two left alone wrote 20 and 11 % less with nothing changed. A merge's cost halved in one of each pair and
  doubled in the other left alone: it follows the day's work, not the effort. The rule set beforehand (the three clearly less, the two not) is not met.
- **Why it could not be much**: without the `think-hard` turns the two wrote 26 and 16 % less, but writing is a fifth of the cost; what an answer reads again stayed at 250,000 tokens. Beyond what
  the two others show, a percent or two at best [a sum], which one day cannot tell from chance.
- **`think-hard` works by itself**: called three times in some 1,350 answers, none asked for. Tickets twice, for the lakes with straight shores and cliffs (tickets 42 and 148: 72 answers, then 5);
  Overview app once, to rethink three of its pages (22). Each time `xhigh` to the end of that turn, then `medium` again. Those 99 answers cost $20 of the two's $158.
- **What came back: about as much as the day before.** No ticket opened again on either day (38 fixed by Tickets, 64 the day before). Tickets: one piece refused at the merge, for its pages; the
  lakes took five merges to be right, where three mends of the day before (97, 99, 105) had also needed a second. Overview app put right three of its own pieces of the day: the watch that stops
  hung jobs stopped working ones (mended twice), the plan's pace told 17 % for 29, the line's times. The day before: every timing failed at once, and two tests that came and went.
- **What it cannot say**: one day, two sessions that worked, other work each day. It shows no harm; it does not prove there is none.

**Settled**: the owner, 2026-12-25, "Put them back": each has what it had (`high`, `high`, `xhigh`) since that morning, from its next turn on. "Save" does not mean `medium`. The gain is too small to see, and quality comes first. `think-hard` stays, for all. What
saves is fewer answers and less read (T3, T4, T6).

**What is switched off, and where** (T2). The app reads a worktree session's settings and skills from the main folder's `.claude/` alone, which git does not keep; tried in a worktree's own, the
skill was not seen (2026-12-24). There: `disableClaudeAiConnectors`, and `skillOverrides` for the skills never called here (in all the records, eight were: dataviz, built-in-browser,
workflow-authoring, plugin-authoring, deep-research, update-config, claude-api, code-review). Whether they reach what the app itself hands over (the claude.ai skills, the artifacts' tools) its docs do
not say: seen by a session's context before and after. On 2026-12-24, before: 24,300 tokens of connectors' tools, 6,800 of skills. A minute after, in sessions already open: skills 6,580, the
connectors' tools the same; the claude.ai skills are still listed. To be looked at again in a session begun or summed up since. If they do not, the skills are the owner's to turn off
in claude.ai, for all their projects at once.

## By the plan's pace

What it did in its first two days, why it was changed on 2026-12-26 and what is held against it: [13](13-the-plans-pace.md).

The owner, 2026-12-24: "can you tie this up so sessions becomes more inclined to used tokens (use workers etc) when we're short of where we should be to hit the target, and slow down a bit when
we're ahead? Some kind of automatic throttling of each sessions". Agreed between Tool - Overview app and Doc - Research and plans the same day.

The overview reckons a level by what a day may take to reach the owner's goal over what goes now: the last two days, a quarter of it the last six hours (`rust/overview/src/view/week.rs`; the level, its
turning and the amounts, `pace.rs`). Between two readings of the Claude app it goes by what the sessions cost, a percent for as many dollars as the readings of the last two days show, not the week as a whole
(on 2026-12-25 the week said 8 % a thousand dollars and those hours 16, and 29 % a day was told as 17). It writes the level in `pace.json` beside the turns while it is open.
`scripts/workflowHook.mjs` tells it to each session as it starts and each time it changes; one older than 3 hours counts for nothing.

| Level | When | What a session does |
|---|---|---|
| **More** | A day may take over 1.15 times as much | The next step of what the owner agreed may begin at once, inside the phase agreed: no more than that (it asked for helpers and for looking ahead until 2026-12-26: twice the cost a piece) |
| **As usual** | Between | Nothing changes |
| **Save** | Under 0.9 times | Who goes on and who waits, by the owner's order (below) |
| **Tight** | Under 0.65 times | The same |
| **Landing** (2026-12-26) | From 97 % used, or with under three hours left of the pace of the day before; back past five | The piece in hand finished, committed, handed over; nothing begun; what the owner asks is done, once they are told how little is left. At 100 all stop where they stand |

- **Waste goes at every level**: all asked for in one answer, few lines printed, nothing read twice, what stands alone to a helper, so that it never fills the main conversation.
- **What goes first**: what the owner asked today; the piece in hand; bugs they reported; the agreed plan's next step; other tickets; research and tidying ahead of need.
- **Which sessions go on** (the owner, 2026-12-30, of fewer at once in their order: "Build all three"; [13](13-the-plans-pace.md)), under "save" and "tight", and until nobody waits any more. The order is theirs,
  dragged in the overview's Sessions tab, "Your order" (`order.json` beside their goal; until they touch it, those that cost the most in the seven days before it was first made). From the first down, each that has
  something to do takes six hours of what it takes a day, out of what of today's plan may have gone six hours from now; **once there is no more room the rest wait** (`view/order.rs`). They are told so as that changes:
  - *Goes on*: all its care, the next step of what is agreed too. The levels' own words are not told then.
  - *Waits*: ends the piece in hand, hands it over, begins nothing, but what the owner asks of it. With an agreed step left it starts `scripts/planTurn.mjs` in the background and ends its turn; that ends
    once there is room, which wakes it. It costs nothing meanwhile.
  - The first always goes on, and so do Tool - Merging and Stargate Galaxy, through which the others' work passes. One that waited goes on once all it takes has room, so that none comes and goes.
- **An offer of Claude's** (`OFFERS` in `week.rs`, a line each, from its help page): what is used counts less for a time, and all sums know from when until when. Where that ends before the week does, all are told to go ahead.
- **Quality never gives**, at any level (the owner, 2026-12-25: "I want to maintain quality that's very important, it's okay if some work take a bit more time"): the same thought, tests, checks and
  looks in the open copy, and a helper where it makes the piece better. What gives is how much is begun, and what is wasted.
- **The landing goes by what the sessions told of the plan alone** (`landing`, `told.jsonl`), so it is told with the overview closed too; what the overview reckons since counts where it is newer. The plan is
  asked for once an hour, every 20 minutes in the week's last 24 hours. Once the week starts again, each is told to go on.
- A level holds an hour at least, goes back only past a margin (1.05, 1.0, 0.75), and turns only when two of the Claude app's figures ask for it one after the other; a tight one and the landing begin at once.
- The percent is of the whole account, other projects too, so the level is one for all. Fable's own limit is left out of it.
- **Nobody's effort setting is touched.** The trial above showed no saving at `medium`, and it was not kept: "save" does not mean `medium`.
- It wakes no session that rests or waits for the owner: one that waits for room asked to be, itself.

## Measuring it again

By session, against itself: **cost a merged piece** (its cost over its branch's merges in the same time). Never one session against another: a page of docs and a renderer are not the
same piece. The records are `~/.claude/projects/<folder>/<session>.jsonl`: each answer's line has `message.usage` (`cache_read_input_tokens`; `cache_creation` in an hour's and five
minutes' parts; `output_tokens`), repeated on each of its lines, so count an answer's `message.id` once. List prices a million tokens, in / read again / out: Opus 5.6 $4 / 0.20 / 20, Fable
5.2 $8 / 0.20 / 40, Sonnet 5.6 $2 / 0.10 / 10; kept an hour, twice "in". A token is counted here as 3.3 characters.

Sources: the records; Claude Code's pages on [settings](https://code.claude.com/docs/en/settings-reference), [skills](https://code.claude.com/docs/en/skills), [worktrees](https://code.claude.com/docs/en/worktrees),
[what is kept](https://code.claude.com/docs/en/prompt-caching) and [costs](https://code.claude.com/docs/en/costs); Anthropic's [prompting Claude Opus 5.6](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5-6) (effort, small results,
the hour's cache), read 2026-12-24.
