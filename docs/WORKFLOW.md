# Sessions side by side

How the Claude sessions share this computer and one branch without waiting on each other. The owner, 2026-12-23: "make it this way from now on, as a baseline for every
current and future sessions". Measured the night before: the main session of the Rust game waited for commands 7.0 of its 8.4 hours, a finished piece waited three hours to
be merged, and five sessions built on the same eight cores.

**You were given the short rules as you started** (7). Here is each one's gist, by its number; open its part only when you are about to do that thing.

| | About to... | The gist | In full |
|---|---|---|---|
| 1 | **Build, test, take pictures, time something, open the game** | Never outside a turn, and in the background: `node F:/devWeb/stargate-react/scripts/turn.mjs --who=<short name> --for="<what, in plain words, how long>" -- <command>`. A timing: `--timing`, alone, at any hour; any run whose frame rate or times you will tell, compare or write down is a timing, whatever else it checks. One command a turn. An open copy holds its turn until it is closed. The owner's own game, their pause and their mode go before all: never go round them | [A turn](workflow/1-a-turn.md) |
| 2 | **Tell another session something** | `... turn.mjs --who=<you> --to=<name or all> --say="<note>"`: a message waits for its turn's end, a note does not. It is never the owner's approval | [Notes](workflow/2-notes.md) |
| 3 | **Begin a step, or hand a piece over** | Commit, `git merge rust-conversion` into your branch, settle, build once; never a rebase, never in the middle of a step. A finished piece: its commit, what it changes for the player and what you ran, in a note to `merging`, which alone commits on `rust-conversion`; docs alone, you merge them: `scripts/mergeDocs.mjs` | [Merging](workflow/3-one-session-merges.md) |
| 4 | **Build Rust, or leave files behind** | `--profile live` only, a target folder of your own. What nothing waits for any more is deleted, your own only | [Builds, and clearing up](workflow/4-builds-and-clearing-up.md) |
| 5 | **Look at or try something in the game** | One copy, opened once, driven by orders; a piece's main thing done there as a player would, before it is handed over | [One open copy](workflow/5-one-open-copy.md) |
| 6 | **Name, start or end a session** | A tag, a dash, two or three words. Those that stay, and what is looked at before one is deleted, are there | [Names and end](workflow/6-names-and-end.md) |
| 7 | **Know how these rules reach you** | A hook gives them, refuses heavy work outside a turn, and tells `merging` of your commits | [By default](workflow/7-by-default.md) |
| 8 | **Change a plan, see a bug, ask the owner something** | The plan's own page says it in the same commit (**Begun**, **Done**, **Moved**, **Dropped**). A bug of the Rust game is a ticket: `scripts/issue.mjs`; mended and checked by yourself, you close it | [Overview, plans, tickets](workflow/8-overview-plans-tickets.md) |
| 9 | **Look something up, or wonder what a session costs** | Each answer reads the whole conversation again: ask for all you need in one answer, print only the lines you need, write what the next piece needs in the plan's page | [Tokens](workflow/9-tokens.md) |
| 10 | **Work from a reference: a picture or a video the owner sent, anything of the show** | Look first in the owner's folder of them, and keep there, tagged, each one you get, videos whole: `node F:/devWeb/stargate-react/scripts/showRef.mjs`. Never only in your own folder, never in the repository | [Show references](workflow/10-show-references.md) |
| 11 | **Wonder why jobs wait** | Measured on 2026-12-25: 120 hours waited for 47 of work in a day; two changes to the line agreed by the owner, live since that day, 06:29; what they did, and two more, on 2026-12-26; looked at again on 2026-12-27, two more agreed; timings stay alone | [Where the waiting goes](workflow/11-where-the-waiting-goes.md) |
| 12 | **Read much code, or wonder why reading costs most** | It is code read to find one's way, a third of it right after a summing up, not the docs; an outline of a file in its place: `scripts/piece.mjs` | [Reading less](workflow/12-reading-less.md) |
| 13 | **Wonder about the pace you are told** | It works when it slows, not when it says "more"; six changes agreed on 2026-12-26 | [The plan's pace](workflow/13-the-plans-pace.md) |
| 14 | **Wonder why builds take long** | Measured on 2026-12-27: building takes over four times as long as the tests themselves; three causes found, six steps agreed by the owner that day | [Build and test times](workflow/14-build-and-test-times.md) |
| 15 | **Run the Rust game's tests** | By `node F:/devWeb/stargate-react/scripts/rustTests.mjs <crate>:<program>,...`, in a turn: what nothing has changed for since it passed, in any session, is left out; `--list` first says how long | [Tests not run twice](workflow/15-tests-not-run-twice.md) |
