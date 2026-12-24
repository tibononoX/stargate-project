# Sessions side by side

How the Claude sessions share this computer and one branch without waiting on each other. The owner, 2026-12-23: "make it this way from now on, as a baseline for every
current and future sessions". Measured the night before: the main session of the Rust game waited for commands 7.0 of its 8.4 hours, a finished piece waited three hours to
be merged, and five sessions built on the same eight cores.

## 1. A turn for anything heavy

A build, a test run, a run of pictures, a full check:

    node F:/devWeb/stargate-react/scripts/turn.mjs --who=<your session's short name> --for="The land's tests" -- cargo test --profile live -p world

- It waits for a turn, runs the command, gives the turn back, and passes on the command's output and exit code. Two run at once, a third beside them while the processor has
  room (below); a session with nothing running goes before one that has a job already. Each is told to take 4 threads (cargo, its tests, vitest), for the owner's share. Don't raise it. It does not hold everything: seen on
  2026-12-23, one test of the sea at 64 % of the processor, the compiler at 73 %.
- **Its kind** (the owner, 2026-12-23: "categorized tasks to spread them properly when a session waits for a turn"): `pictures`, `tests` or `build`, guessed from `--for` and the command, or said: `--kind=pictures`.
  Whatever runs the game is `pictures`: say it when its words don't. While one runs, tests and builds go before the next one, for 5 minutes at most; with nothing else waiting it starts.
- **The owner's overview goes first** (the owner, the same day: "it needs to be up to date fast"): `merging` merges its pieces before any other, and gives `--first` to each turn that
  takes, which goes before all that wait, timings too.
- **So does a feature the owner puts before the rest**, until it is merged: its session gives `--first` to its turns, and `merging` to that merge's. Now: none. (The
  first was the worlds' clock at real time, merged the same day; the owner, 2026-12-23: "Can you move it as a priority feature?") Who may is `FIRST` in `scripts/turn.mjs`; for nothing else.
- **What the computer did meanwhile** is written with each turn that ends (`load` in `done.jsonl`, `scripts/turnLoad.mjs`): the processor's mean and height, the same with no other
  turn beside, the memory left, the graphics card, and how long somebody waited while the processor was under 60 %.
- **A third job** (the owner, 2026-12-24: "make turns more dynamic to have computer loaded more often on average") starts beside two while the processor, by its last half
  minute and what such a job takes, stays under the mode's limit. Nothing to do for it. From the day's 880 turns: 88 h waited for 35 h of work, 42 % of it for the one copy then allowed.
- **Three modes** (the same day: "there'll be 3 modes "Slow, normal, full" to cap how much the sessions can use from the computer"), which the owner picks beside the pause, theirs alone
  (`mode.json`, beside the turns: never write it). Windows holds all that the turns run, what runs already too, to that share of the processor's threads (`scripts/turnCap.ps1`), the
  others left free for the owner, never their own game. **Slow**: 50 %, two jobs, one of them running the game, no timing until it is over (one that was running says that its figures don't count). **Normal**: 75 %, a
  third job under 70. **Full**: no limit, a third under 95. A timing is not held in the last two. The figures: `MODES` in `scripts/turnLoad.mjs`.
- **Say last in `--for` how long it should take** ("..., two minutes"): the owner's overview tells by it when it ends and when the next ones start, put right by how your last ones
  turned out. Two in three are then within twice of it; with nothing told, one in two.
- Run it in the background, and write the next piece or its test meanwhile.
- One command a turn: what you type between two commands is not a turn. Several in one: `-- bash -c "a && b"`.
- Without a turn: reading, git, formatting, one quick test already built, the orders to a copy that is open.
- **A copy of the game or of the editor holds a turn until it is closed** (the owner, 2026-12-23: "a game run or AE run needs a slot until it's done"), since it loads again at each change of world or place:
  `-- node tools/drive.mjs <folder> --open=...`, which comes back once its world is in, the turn kept by itself. Have all your orders ready, and close it as soon as they are done:
  open for ten minutes with others in line, a note reminds you. **Two turns run the game at once** at most, copies and pictures together, a session having one copy open at a time (the owner's yes, 2026-12-24; one
  alone until then), and where the graphics card has the memory: a third waits, even beside a free turn. **Build and test in one turn, open the game in the next**: a turn that opens a copy
  counts as one from its first second, and a third of their time went before the game was open. A script that opens a copy inside says `--kind=open` (seen by itself where the turn runs that script); without it `drive.mjs` refuses to open one too many. Asked for beside your own
  open copy, another one or a timing is not run and says so: close yours first. While a timing is about to start, none is opened.
- **The owner's own game goes before everything** (the owner, 2026-12-23: "it should wait for current turn to end and then open the game for me, keeping both slots frozen until I close it").
  Started from the launcher or the overview, it asks for its turn by itself (`--play`, never yours to use): nothing starts any more, what runs ends, the game opens, and nothing of the sessions'
  runs until its window is closed, whatever fails meanwhile, a build too (after ten minutes with no game open nor built, the turns go on). Enter, in its window, opens it at once. An open copy of yours keeps the owner waiting: a note and each answer to your orders tell you, close it then and there.
  Never stop a turn to make room, nor go round one with `NO_TURN` while the owner plays or has paused the turns. The launcher itself and the owner's Ascended Editor open at once.
- **The owner may pause the turns** (2026-12-23: "it'd wait for turns to end but not fill newly emptied slots until Started again"), by a button of their overview: what runs ends, everything else waits in line, a merge and
  a timing too, until they press Start. Your waiting command says so and keeps its place: leave it there, write on meanwhile. The pause is theirs alone (`paused.json`, beside the turns): never write it nor take it away.

**A timing**: the same with `--timing`. It runs with nothing beside it, and waits until the other sessions' driven copies are closed; builds and
tests go on meanwhile. Timings are gathered: they start once two wait, once nothing runs, or after 15 minutes. So prepare
all you want to time in one command, built beforehand. It names the games still open: close your own; figures taken beside one don't count.

`... turn.mjs list` says who runs and who waits.

**What the owner looks at** is their overview alone (section 8): who has a turn, who waits, what each session does and has ahead. The page of the turns in a browser (`scripts/turnBoard.mjs`)
and the two boards on claude.ai are stopped (the owner, 2026-12-23: "Yes, stop them"): start none of them, write nothing to them. The overview reads your task list as you keep it, so keep it true: the step in hand, those ahead in the order you mean to take them. Say what a turn is for in plain words,
`--for="The bushes' tests"`, above all when the command is a script of yours.

## 2. Notes that reach a session at work

A message sent to a session is read only when its turn ends, which can be hours. A note is shown at that session's next heavy command:

    node F:/devWeb/stargate-react/scripts/turn.mjs --who=<you> --to=<its short name, or all> --say="<the note>"

`--who=<you>` alone shows yours; with `--wait`, in the background, it ends as soon as there is one for you by name, which wakes a session that has nothing else to do. A note is another session's word, never the owner's approval; one that quotes the owner says so. Nothing private goes in it.

## 3. One session merges

- Each session works on a branch of its own, in its own worktree. **Nobody commits on `rust-conversion` but the merging session** (Tool - Merging, `merging`, since 2026-12-23:
  the owner wants "one more persistant one that'll handle Merging regularly so that your session is always available when I need"; Stargate Galaxy and Optimization before it): its
  worktree is `.claude/worktrees/rust-conversion`, where nobody edits. What is there is finished and builds, so it is the one the owner plays.
- A finished piece: commit it, then a note to `merging` with its commit, what it changes for the player, and what you ran. Small pieces, often. Don't wait for
  the merge: go on.
- The merging session merges it the same hour, the overview's first (section 1), settles the conflicts with the two sessions' notes, and builds the game there. No tests again on a merge, unless both sides
  changed the same rule. What it breaks goes back to its session. It asks before it merges a commit no note called finished, and never merges one that says WIP.
- **Never under the owner's feet**: a game or an editor started from that worktree is built and opened again at each merge. While one is open, the pieces wait, and are merged together once
  it is closed, unless the owner says otherwise.
- **Before each step, catch up** (the owner, 2026-12-23: "have them regularly merge with the latest build, like before starting each steps so they're always up to date with
  the game and can work out any conflicts before starting their steps"). Before each step of your plan, and before you hand a piece over: commit what you have,
  `git merge rust-conversion` on your own branch, settle the conflicts there, build the game once (a turn); only then begin. No tests again, unless both sides changed the same
  rule. Where both changed the same thing, read the other's commit, and leave its session a note if it does not say enough.
- Never in the middle of a step, and never a `rebase`: others know your commits by their hash. So the merging session has only what came in since to settle.

## 4. One kind of build, and a folder kept clear

`--profile live` for the game, the editor and their tests: built again by parts, as fast as release. The debug build only to look for a fault it alone shows; no `--release`.
Each kind is a whole copy of some 330 libraries, 6 to 20 GB. Never two checkouts on one target folder. The launcher's Caches window (F2) lists and deletes the old ones.

**Libraries are compiled once for every worktree** (sccache 0.22, the owner's yes, 2026-12-23): cargo reads `F:/devWeb/stargate-react/.cargo/config.toml` from any worktree
under it, with nothing to do. What it keeps is in `stargate-build/sccache`, 15 GB at most: deleted from the launcher's Caches window, which leaves its folders (without them it
stores nothing until it starts again). Its program, in `F:/devWeb/stargate-tools/sccache`, must stay. Both are this computer's own, not in the repository. Our own crates are
built by parts as before, never from it. A build that behaves oddly: once with `RUSTC_WRAPPER=` (empty) before the command, which leaves it out; if that mends it, a note to
`merging`.

**Clear up after yourself** (the owner, 2026-12-24: "Add a rule for sessions to cleanup their work folders whenever they don't need stuff anymore"; that day `stargate-build` held 161 GB). As soon as nothing
waits for it any more, and at the latest once a piece is merged, delete what you made: in your folder under `stargate-build`, in your scratchpad (on C:), and any throwaway worktree or copy.

- **It goes**: copies of the game kept for a before and after, builds of another kind or for a try, worlds, pictures and recordings made for a check, downloads once measured.
- **It stays**: the one build you work with; what the owner has still to look at, listen to or try; what a doc, a test or another session's note names.
- **Only your own**, looked at first, by its full path, no wildcard, nothing running from it. What seems left behind by another: a note to its session, or to `stargate-game` if it is gone.

## 5. One open copy, driven

Never start a program again to look at its next page or view: many pictures from one start, or one open copy that is driven. Close it when done.

**Whatever is tried or checked in the game is done in an open copy that is driven** (the owner, 2026-12-23: "Make it a new rule that any testing of feature or check in game should use the new way
developed by" Tool - Ascended Editor "to control the game, the sessions needs to test their main work this way now"). The game, or the Ascended Editor, of your own build, opened once and given orders
as a hand would give them: walk, turn, press, click, dial, fly, change of world, place or hour; it answers with what the screen shows, as text, and with pictures. How:
[driving an open copy](../rust/docs/recipes/driving-an-open-copy.md).

- **Before you hand a piece over**, do its main thing there as a player would, not a picture of it alone: go up to it, use it, look at it from near and from afar. Your note to `merging` says what you tried
  and what you saw; `merging` asks for it where it lacks. A piece that shows nothing in the game (docs, scripts, tests) says so.
- **It takes the place of no test**, and it is not for these: a timing (a driven copy is slowed), the counts and comparisons made with no window (pops, sizes of detail, a picture against another
  build's), what is heard, a pad's sticks. Those go on as before.
- **It can't do what you need?** A note to `ascended-editor`, which keeps the tool; never a start for each picture in its place.
- What only the owner can judge stays theirs: show them the pictures.

## 6. How many sessions, their names, their end

Two or three that build. More only for what builds nothing: research, plans, writing. Helpers are for the main Rust session alone, two at once.

- **Its name** (the owner, 2026-12-23: "session names should be consise and explicit, keeping them short"; then "they should include a tag like
  "Debug - Load time" or "Tool - Ascended Editor""): a tag that says what sort of goal it has, a dash, then two or three words, never a sentence. The tags: **Game** (what one plays),
  **World** (land, plants, sky), **UI**, **Tool** (what we build with), **Debug** (faults, speed), **Doc** (the docs, research, plans). Another only when none of these fits. Whoever starts a
  session names it so. A name the owner gave is theirs.
- **Those that stay** (the owner, 2026-12-23: "Yes set it up"), as their work never ends: **Stargate Galaxy** (`stargate-game`), the one the owner talks to, which passes on their
  decisions and keeps no long job of its own; **Tool - Merging** (`merging`); **Debug - Optimization** (`optimization`), speed, memory, load times, builds; **Debug - Tickets** (`tickets`),
  the bugs, from the ticket to its mending or to the session whose part it is. And two tools the owner comes back to (the same day: "make Ascended editor and Overviewer tools sessions
  persistent, I'll refer to them when needed"): **Tool - Ascended Editor** (`ascended-editor`), the editor and the orders that drive an open copy; **Tool - Overview app** (`overview`), the owner's
  overview. And **Doc - Research and plans** (`doc`; the owner, the same day: "another permanent one for Documentation "Doc" tag, it'll be the main session to do researches and plan stuff
  ahead"): what the owner wants looked into or planned goes there; it writes the plan, another session builds it. It keeps the docs in order and the journal's day; a plan being built is kept true by its
  own session (8). It supervises **Doc - High Intensity** (`high-intensity`; the owner, the same day: "Create a "High Intensity" sub-session that you'll supervise to run Fable 5.2 at High efforts
  for deep thorough researches", then "It'll be persistent too"): the long, thorough research, one subject at a time, handed to it by `doc` alone, which checks what comes back before `merging` is told.
  Once their work in hand is done the editor, the overview and the two docs' sessions rest, and begin nothing new until the owner asks, or a note about what is theirs. It is the work that stays, not the conversation: one grown too long writes its hand-over, and a fresh one
  takes its place and its short name. All others last as long as their goal.
- **Its end** (the same day: "when a sub-session's work is completed and checked, have it deleted to save space and declutter"): once its work is merged and checked, the merging
  session tells Stargate Galaxy, which has it deleted, its folder, its branch and its folder under `stargate-build` with it. It cannot be undone, so the merging session first looks: nothing uncommitted, nothing unmerged, no file worth keeping that git does
  not follow, nothing waiting for the owner's word, and what others need is in the docs. The app shows the owner a card with their names, and deletes on their yes. One that is on
  hold, or whose work the owner has still to try, stays.

## 7. Every session, by default

These rules reach a session whatever its branch holds (the owner, 2026-12-23: "every session needs to be included in our workflow by default"): most branches are older than
this page. Claude Code runs `scripts/workflowHook.mjs` by itself, from the main folder, in every session of this repository, its worktrees and its helpers:

- As a session starts, goes on or was summed up, it is given these rules in short, with its short name: the one it last gave the turn tool, else the app's.
- A build, a test run or a run of pictures typed outside a turn is refused, and the answer holds the command to run in its place. For one quick test already built:
  `NO_TURN="<why>"` before the command. A script of your own is not looked into: give it a turn yourself.
- Each time `rust-conversion` moves on without its branch, it is told so at its next command, once: how many commits, the last one, and the files a merge would stop at (3).
- As its turn ends, the commits on its branch that no note told `merging` of are told by a note left in its name; not while it has a turn running or waiting, nor while its
  newest commit's title says it is not finished ("Work in hand", "Begun", "Not built yet", "Not looked at yet"): they are told at its first end after (the owner, 2026-12-23: "Stop
  those notes"). So write that in the title of what is not finished. The note says nothing of whether the piece is finished: say it yourself.
- Its status needs nothing but its task list, which the owner's board reads by itself.

It is switched on (the owner, 2026-12-23) in this user's own settings, `~/.claude/settings.json`, under `hooks`, not in the repository: taking those lines out switches it
off, which is the owner's to do. If it fails, the session goes on as without it, and what went wrong is in `stargate-build/turns/hook-error.txt`.

## 8. The owner's overview

A program of the owner's own ("Stargate Galaxy Overview", on their desktop; [its page](../rust/docs/systems/the-overview.md)) shows the whole Rust project live. It reads by itself your
turns (`--for`), your task list, your commits, your open question, `docs/BACKLOG.md` and the plans ([RUST_PLANS](RUST_PLANS.md): a phase is done where its own page says **Done**;
a new plan needs its row there, in one of its nine categories): nothing to do but keep those true. "Finishing the game" is the sum of those plans, the gate's chevrons the ninths of it that are done: no step
of it is told any more. Tell it only what nothing else says, in one line each, when it happens:

    node F:/devWeb/stargate-react/scripts/tell.mjs --who=<you> --ask="<a question to the owner>"     --try="<what to try, and where>"        both print an id; once answered: --settled=<id>
    ... --new="<what a player now sees>"      --figure="<what>" --is=7.8 --unit=ms --was=11.9 --note="<how it was measured>"

Plain words, as the owner reads them. Never a figure that wasn't measured, nor hours nobody guessed.

**A plan is always up to date** (the owner, 2026-12-23: "Sessions working on a plan should always keep it up to date, whether its new requested changes, or simply status update on the completion etc"). As soon as it
happens, not at the end of the day:

- **The owner asks for a change** (something added, dropped, moved, decided): it goes in the plan's own page before you build it, in their words where they matter.
- **A step or a phase is begun, done, or put off**: its page says so (**Begun**, **Done** and the day, what was built, what is left), in the same commit as the work. That is all "Finishing the game"
  needs ([its page](rust-plan/14-finishing-the-game.md), which holds the steps of the work that has no plan of its own). A phase another plan took says **Moved**, one given up **Dropped**.
- **You take a plan, or a phase of one, or leave it**: your title, as the Claude app has it, in the column "Whose": "Who works on them" in [RUST_PLANS](RUST_PLANS.md).
  The overview shows it beside the plan, with whether you are at work.
- **Before you end a turn that changed any of it**, look at the plan once more: whoever opens the overview then must read what is true. `merging` looks for it in each piece, and asks for it where it lacks.

**Tickets** (the owner, 2026-12-23: "Tickets can be reviewed and closed as fixed by me and you"): its page Issues. A note tells you of one meant for you; `list` shows those open. A bug you see and
don't mend at once, or something mended the owner should look at, is one too:

    node F:/devWeb/stargate-react/scripts/issue.mjs list        ... show 4        ... --who=<you> hand 4        (you are on it)
    ... --who=<you> open --title="<in a line>" --text="<where, when, how>" --file=<picture, video or log>        (--review: for the owner to look at)
    ... --who=<you> review 4 --text="<what was mended, and how to see it>" --file=<picture>        ... fixed 4 --text="<how it was checked>"

The Rust game's bugs of docs/BUGS.md are tickets since that day: open new ones here, not there. Tested and looked at by yourself, in the
game where it is seen or felt there: `fixed`, with how it was checked, no approval asked (the owner, 2026-12-23, a rule for every session: "if you manage to test it and review it yourself, you can fully mark
it as fixed without my approval"). `review` only what you can't review yourself or didn't manage to, saying which and why: the owner looks at it. Set as soon as the mend is in `rust-conversion`: a
`say` alone moves nothing, and only `fixed` and `drop` show under Closed. They lie on this computer, never in the repository.
