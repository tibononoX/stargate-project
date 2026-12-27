# 12. Reading less, knowing as much

Part of [sessions side by side](../WORKFLOW.md); what tokens go to in general is in [9](9-tokens.md). The owner, 2026-12-25, of the overview's tokens tab, where "Reading files" is 38 % of the week:
"how can you improve and optimize that to make it more efficient and use much less tokens? Is it our doc that needs refactoring? What ways are better for AI agents like this while keeping the info
available and used".

**State**: researched on 2026-12-25; the ways R1 to R3 **agreed** by the owner the same day ("Yes, build them"), **built** by Tool - Overview app,
all three live for every session since 2026-12-25, 16:46; the summary's lines (R2) are in CLAUDE.md, "Compact instructions".

## What the reading is

Measured on the sessions' own records of 72 hours: 29,200 answers, $3,858 at list prices. "Reading files" there: 7,990 answers, $1,138, 30 %.

- **A row of the tab is whole answers, not what the files weigh.** Of those 30 %, 10 are the conversation read again, 5 what was written, 14 what was new to the model, most of it files. All that files and commands gave,
  with its being read again later, is some 17 % of all cost ([9](9-tokens.md)): that part is what reading better can lower. The rest falls only with fewer answers.
- **It is not the docs.** Of what was looked at: the game's code 48 %, its shaders 17, docs (plans, rules, research) 13, the Rust game's own pages 1, what jobs printed 4, tests 3, the rest searches, scripts and logs. The docs
  are some 2 % of all cost: made half as long, they would save 1.
- **A third of it comes right after a summing up.** 577 times in 72 hours a conversation was summed up; the ten answers after each look at some 90,000 characters, 34 % of all that is looked at; the twenty
  after, half. **28 % of the lines looked at by number are ones the session had read before a summing up.** Within one stretch only 3 % are read twice: nobody is careless, they have forgotten.
- **Most is read to find one's way, not to change.** Of the code looked at in a stretch, 72 % was in files the session did not change in it [a sum: a file is known by its name in the command].
- **It is read in wide pieces.** Pieces over 120 lines are 17 % of the looks by number, half of the lines.
- **What explains the code is hardly opened**: 47 times more code is read than pages of `rust/docs/` about it. The map and its pages say what a system does and why, not where each thing stands in its file.

## What others found

- **More written guidance does not help by itself.** A study of context files (AGENTS.md and the like) over several agents: over 20 % more cost, no better success, more files gone through; its
  advice is to keep only what is needed [R-a]. So no new layer of pages about the code.
- **A language server does not save for strong models.** Measured against `grep` in a small first study: finding a place cost Opus 6 % more and Sonnet 118 % more; it helped the weakest model, and where names are
  common [R-b]. Its figures of 95 % less elsewhere are the tools' makers' own, against reading whole files. For us it would also be one more large program a session, on a computer already full.
- **Look when needed, from light pointers**, is Anthropic's own advice: names, paths and searches first, the file only when wanted; long exploring in a helper that gives back a short account [R-c]. Its page on costs
  says the same, and to keep CLAUDE.md under 200 lines [R-d]: ours has 84.

## What is to be built

| | What | Brings | Costs |
|---|---|---|---|
| **R1** | **An outline of a file in place of the file**: `node scripts/piece.mjs <file>…` prints each function, type and constant with its line, its signature and the first sentence of its comment. `piece.mjs --of=<name>…` prints that one piece whole, and a line for each place that uses it. Made from the code each time, so never out of date, with nothing to write | An outline is **15 % of its file** (tried on all of `rust/`: `desk/src/flown.rs` 41,000 characters → 6,800). Some 3 % of all cost [a guess] | A script and its tests; a line in the short rules |
| **R2** | **What one had in hand given back after a summing up**: the hook, which speaks then already, adds the outline of the files the session was changing, 8,000 characters at most; and the summary is asked to name the functions and lines in hand, and what was found out about them | Half of the 28 % read again: some 2 % [a guess] | Some lines in the hook; three in CLAUDE.md, the owner's page |
| **R3** | **The hook reminds, once a file and stretch**, when over 250 lines are read at once: "its outline is a tenth of that". It never refuses: what one is about to change is still read whole | What makes R1 used. Counted in it | Some lines in the hook |

Together some 5 % of all cost, a sixth of the "Reading files" row [a guess: the sums above, halved where one cannot know]. Not "much less": two thirds of that row are the price of an answer, whatever it reads.

**How it is judged**: two days after, against the two before: characters looked at in the ten answers after a summing up (90,000), lines read again (28 %), pieces over 250 lines (839), and that no more comes back
to be mended. If the first two have not fallen by a third, it goes.

**Its result** (2026-12-27, the 48 hours to 20:30, against the 72 before it was built; by the same scripts): characters looked at in the ten answers after a summing up **90,000 to 72,000** (a fifth less); lines read again
**28 % to 23**; pieces over 250 lines 280 a day to 120, a quarter less for the same cost. `piece.mjs` was called 315 times. Better, but not by the third set beforehand: **whether it stays is the owner's to say**.

## Not to do

- **Rewriting the docs for this**: 2 % of the cost, cut into parts already. What a page is worth is what it says; the owner's rules and the plans stay as they are.
- **Taking comments out of the code**: a fifth of it, but they are what an outline is made of, and what spares reading the code itself.
- **Cutting files smaller**: none of the Rust code is over 800 lines, and they are read by pieces already.
- **A search index of the code**: it must be made again at every change of sixteen checkouts; `grep` finds what one can name. A search alone followed by a reading alone cost $47 in the three days.
- **Reading less before a change**: quality comes first (the owner, 2026-12-25).

## Sources

The records, read by scripts (72 hours to 2026-12-25, 12:30; what counts as reading is told as the tab tells it, `rust/overview/src/read/acts.rs`; the tab's week and these 72 hours differ).
[R-a] [Evaluating AGENTS.md](https://arxiv.org/abs/2602.11988), 2026: its abstract, by a search. [R-b] [Does a Language Server Save Tokens for Coding Agents?](https://arxiv.org/abs/2608.13568), 2026: a first study, few
tasks, Python and TypeScript, no Rust; what is kept between answers left out of its sums. [R-c] Anthropic, [Effective context engineering](https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents).
[R-d] Claude Code, [costs](https://code.claude.com/docs/en/costs).
