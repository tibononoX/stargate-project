# 8. The owner's overview

Part of [sessions side by side](../WORKFLOW.md).

A program of the owner's own ("Stargate Galaxy Overview", on their desktop; [its page](../../rust/docs/systems/the-overview.md)) shows the whole Rust project live. It reads by itself your
turns (`--for`), your task list, your commits, your open question, `docs/BACKLOG.md` and the plans ([RUST_PLANS](../RUST_PLANS.md): a phase is done where its own page says **Done**;
a new plan needs its row there, in one of its nine categories): nothing to do but keep those true. "Finishing the game" is the sum of those plans, the gate's chevrons the ninths of it that are done: no step
of it is told any more. Tell it only what nothing else says, in one line each, when it happens:

    node F:/devWeb/stargate-react/scripts/tell.mjs --who=<you> --ask="<a question to the owner>"     --try="<what to try, and where>"        both print an id; once answered: --settled=<id>
    ... --new="<what a player now sees>"      --figure="<what>" --is=7.8 --unit=ms --was=11.9 --note="<how it was measured>"
    ... --alert="<a few words>" --text="<one line>" --open=<an https link, or a folder> --until=<45m, 2h, 18:30 or a date>

**A notice** (`--alert`; the owner, 2026-12-24: "it needs to catch my attention no matter which tab I'm on") stands over every page and flashes on the taskbar until they put it away. Rare: only what
they must act on soon, or asked to be told; the rest is `--ask` or `--try`. The same words again are the same notice; taken back with `--settled=<id>`; the overview may be closed. What it says is
kept beside the repository, never in it.

Plain words, as the owner reads them. Never a figure that wasn't measured, nor hours nobody guessed.

**A plan is always up to date** (the owner, 2026-12-23: "Sessions working on a plan should always keep it up to date, whether its new requested changes, or simply status update on the completion etc"). As soon as it
happens, not at the end of the day:

- **The owner asks for a change** (something added, dropped, moved, decided): it goes in the plan's own page before you build it, in their words where they matter.
- **A step or a phase is begun, done, or put off**: its page says so (**Begun**, **Done** and the day, what was built, what is left), in the same commit as the work. That is all "Finishing the game"
  needs ([its page](../rust-plan/14-finishing-the-game.md), which holds the steps of the work that has no plan of its own). A phase another plan took says **Moved**, one given up **Dropped**.
- **You take a plan, or a phase of one, or leave it**: your title, as the Claude app has it, in the column "Whose": "Who works on them" in [RUST_PLANS](../RUST_PLANS.md).
  The overview shows it beside the plan, with whether you are at work.
- **Your piece gives the player something new, or takes it away**: its line in [IN_THE_GAME](../IN_THE_GAME.md), in the same commit (the owner, 2026-12-24: "a quick overview of the features present
in the rust-conversion branch"), clear by itself to who never read the rest; what it brings leaves the area's "To come". The overview's page Game is read from it, and marks what is new since the owner last played. Something made better changes nothing there.
- **Before you end a turn that changed any of it**, look at the plan once more: whoever opens the overview then must read what is true. `merging` looks for it in each piece, and asks for it where it lacks.

**Tickets** (the owner, 2026-12-23: "Tickets can be reviewed and closed as fixed by me and you"): its page Issues. A note tells you of one meant for you; `list` shows those open. A bug you see and
don't mend at once, or something mended the owner should look at, is one too:

    node F:/devWeb/stargate-react/scripts/issue.mjs list        ... show 4        ... --who=<you> hand 4        (you are on it)
    ... --who=<you> open --title="<in a line>" --text="<where, when, how>" --file=<picture, video or log>        (--review: for the owner to look at)
    ... --who=<you> review 4 --text="<what was mended, and how to see it>" --file=<picture>        ... fixed 4 --text="<how it was checked>"

From a video the owner recorded: [a ticket from a video](../../rust/docs/recipes/a-ticket-from-a-video.md): any frame with the developer's panel (F3) on it leads to the same place, look and moment.
The Rust game's bugs are tickets since that day, those written before too ([the record](../bugs/the-rust-game-till-2026-12-23.md)): open new ones here, not in docs/BUGS.md. Tested and looked at by yourself, in the
game where it is seen or felt there: `fixed`, with how it was checked, no approval asked (the owner, 2026-12-23, a rule for every session: "if you manage to test it and review it yourself, you can fully mark
it as fixed without my approval"). `review` only what you can't review yourself or didn't manage to, saying which and why: the owner looks at it. Set as soon as the mend is in `rust-conversion`: a
`say` alone moves nothing, and only `fixed` and `drop` show under Closed. They lie on this computer, never in the repository.
