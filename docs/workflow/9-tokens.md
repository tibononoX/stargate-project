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

## Already right: leave it

- **What is kept lasts an hour**, not five minutes. It costs more to keep ($330), but waits of 5 to 60 minutes would else cost some $760. Anthropic advises the same for long commands.
- **A conversation is summed up at some 370,000 tokens.** By a sum, 250,000 or 500,000 would cost some 5 % more an answer: sooner sums up too often, later reads too much again.
- **Pictures**: 2,360 of them, only 3 %. **Helpers**: 4 %. **Coming back after more than an hour**: under 1 %. **The workflow's own hook and notes**: about 1 %.

## What would save, by what it brings

Proposed to the owner on 2026-12-24; none is a rule until they say so. The shares are estimates from the figures above, and overlap: some 15 to 20 % in all, not their sum.

| | What | Brings | Risk |
|---|---|---|---|
| T1 | **`medium` effort where the work allows.** Anthropic's advice for Opus 5.6 is to start there. A trial first: Tool - Overview app, Debug - Tickets and Game - Browser version, a day, each against its own day before: cost a merged piece, and what comes back to be mended | up to 8 %, if all but the hardest work can | Weaker work: why it is a trial |
| T2 | **Off for this project: the connectors, plugins and skills it does not use** (how: below) | up to 5 % | None to the work; one needed later is switched on again |
| T3 | **Look at all one needs in one go**: several commands in one answer, or one command for several files, whenever none waits for another's result | some 4 % | None |
| T4 | **Look narrowly**: `grep -n` first, then the lines round it; `cut -c1-200` where lines are long; over some 16,000 characters, to a file and searched there | some 3 % | Too narrow a look is made twice: in code, read the whole of what one is about to change |
| T5 | **Docs merged by a script** when nothing conflicts and `docsCheck` finds nothing new; `merging` is asked only for the rest | 2 to 3 % | Small; what goes wrong is undone by a merge |
| T6 | **End a piece before the summing up, and write in its plan's page what the next one needs** (which files, which lines): less is looked for again after it | some 2 % | None |

T3, T4 and T6 would go in the short rules each session is given as it starts (7).

T2 is done in `.claude/settings.json` of the repository, which every worktree has once it has merged it: `disableClaudeAiConnectors`, `enabledPlugins` (a plugin set to `false`),
`skillOverrides` (a skill set to `"off"`). What the desktop app itself brings (its sessions, its browser) is not turned off there, so how much of the 22,000 goes is seen only by trying: one
session first, its `/context` before and after. The overview, the tickets and the turns need none of them.

## Measuring it again

By session, against itself: **cost a merged piece** (its cost over its branch's merges in the same time). Never one session against another: a page of docs and a renderer are not the
same piece. The records are `~/.claude/projects/<folder>/<session>.jsonl`: each answer's line has `message.usage` (`cache_read_input_tokens`; `cache_creation` in an hour's and five
minutes' parts; `output_tokens`), repeated on each of its lines, so count an answer's `message.id` once. List prices a million tokens, in / read again / out: Opus 5.6 $4 / 0.20 / 20, Fable
5.2 $8 / 0.20 / 40, Sonnet 5.6 $2 / 0.10 / 10; kept an hour, twice "in". A token is counted here as 3.3 characters.

Sources: the records; Claude Code's [settings](https://code.claude.com/docs/en/settings-reference) and [costs](https://code.claude.com/docs/en/costs) pages; Anthropic's [prompting Claude Opus 5.6](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5-6) (effort, small results,
the hour's cache), read 2026-12-24.
