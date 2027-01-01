# 1. A turn for anything heavy

Part of [sessions side by side](../WORKFLOW.md).

A build, a test run, a run of pictures, a full check:

    node F:/devWeb/stargate-react/scripts/turn.mjs --who=<your session's short name> --for="The land's tests" -- cargo test --profile live -p world

- It waits for a turn, runs the command, gives the turn back, and passes on the command's output and exit code. Two run at once, a third beside them while the processor has
  room (below); a session with nothing running goes before one that has a job already. **The threads each may take follow the others** (the owner, 2026-12-29: "jobs running alone [...] stay stuck to their initial allocation"; `scripts/turnShare.mjs`): alone 14 of the 16, two 7 each,
  three 4, less by the mode; 4 with under 12 GB free. A build under way takes more within seconds, and a program of tests has what there is as it starts, 8 at most, 4 where it draws (more worlds fill the
  card); vitest as the turn starts. What runs beyond
  its share once others join gives nothing back, but steps back: the others go first, it has what they leave. Set none of it yourself (`CARGO_BUILD_JOBS`, `-j`, `RUST_TEST_THREADS`): it then stays at your number. A timing has none. It does not hold everything: seen on
  2026-12-23, one test of the sea at 64 % of the processor, the compiler at 73 %.
- **Its kind** (the owner, 2026-12-23: "categorized tasks to spread them properly when a session waits for a turn"): `pictures`, `tests` or `build`, guessed from `--for` and the command, or said: `--kind=pictures`.
  Whatever runs the game is `pictures`: say it when its words don't. While one runs, tests and builds go before the next one, for 5 minutes at most; with nothing else waiting it starts.
- **The owner's overview goes first** (the owner, the same day: "it needs to be up to date fast"): `merging` merges its pieces before any other, and gives `--first` to each turn that
  takes, which goes before all that wait, timings too.
- **So does a feature the owner puts before the rest**, until it is merged: its session gives `--first` to its turns, and `merging` to that merge's. Now: none. (The
  first was the worlds' clock at real time, merged the same day; the owner, 2026-12-23: "Can you move it as a priority feature?") Who may is `FIRST` in `scripts/turn.mjs`; for nothing else.
- **What the computer did meanwhile** is written with each turn that ends (`load` in `done.jsonl`, `scripts/turnLoad.mjs`): the processor's mean and height, the same with no other
  turn beside, the memory left, the graphics card, and how long somebody waited while the processor was under 60 %.
- **How long each start of the game or the editor loaded** is written with it too (`loads` in its step, `scripts/turnSteps.mjs`; the owner, 2026-12-27): when it was over, how long it
  took and how much of that its shaders were waited for, ms, from the program's first line (the editor's: its world's) to all of it in round the eye; pictures with no window and tests that open a world too.
- **A third job** (the owner, 2026-12-24: "make turns more dynamic to have computer loaded more often on average") starts beside two while the processor, by its last half
  minute and what such a job takes, stays under the mode's limit (in Normal there is none). Nothing to do for it. From the day's 880 turns: 88 h waited for 35 h of work, 42 % of it for the one copy then allowed.
- **A fourth place, on the owner's laptop** (2026-12-29), for a job that is one plain call of `scripts/rustTests.mjs`: it goes there by itself where the laptop is free, beside all that runs here ([part 16](16-the-laptop.md)).
- **Short jobs first** (the owner's yes, 2026-12-24): one told a minute or less goes before the longer ones, until one of those has waited 15 minutes. By what you tell in `--for`, put right by
  how your last ones turned out: told a minute and taking four, they are short no more. That morning 89 turns under a minute had run 51 minutes and waited 8 hours.
- **Three modes** (the same day: "there'll be 3 modes "Slow, normal, full" to cap how much the sessions can use from the computer"), which the owner picks beside the pause, theirs alone
  (`mode.json`, beside the turns: never write it). Windows holds all that the turns run, what runs already too, to that share of the processor's threads (`scripts/turnCap.ps1`), the
  others left free for the owner, never their own game. **Slower**: 50 %, two jobs, one of them running the game, no timing until it is over (one that was running says that its figures don't count). **Slow**: 75 %, a
  third job under 120 (what Normal had until 2026-12-25; 70 before). **Normal**: no limit, a third whatever the processor does, while 12 GB of memory are free (the owner's yes, 2026-12-25: [part 11](11-where-the-waiting-goes.md), W1). A timing is not held in the last two. The figures: `MODES` in `scripts/turnLoad.mjs`, where they keep their first
  names (slow, normal, full; "Rename those in Slower, Slow, Normal", 2026-12-24).
- **Shown and heard** (the owner, 2026-12-25): by two more buttons there the owner sees the game's hidden runs in a window behind the others, and hears the open copy whose window they click (`show.json`,
  `sound.json`: never write them). Nothing to do for it: your pictures and answers are the same. A timing is seen, never heard; its window stands still while frames are timed. A branch has it once `rust-conversion` is merged in.
- **Say last in `--for` how long it should take** ("..., two minutes"): the owner's overview tells by it when it ends and when the next ones start, put right by how your last ones
  turned out. Two in three are then within twice of it; with nothing told, one in two. **Go by how long your last ones like it took**, the wait for its world and its build with it, not by what
  it should take at best (the owner, 2026-12-24: "Make sure the sessions give a more accurate estimate too"): the turn says how long it took beside what you told, and, as you ask for
  one, by how much your last eight were off (`scripts/turnTold.mjs`).
  **One that runs `scripts/rustTests.mjs` says it by itself** (the owner's yes, 2026-12-29): by what those tests took the last time, put right as each ends (`scripts/turnTests.mjs`). Write the call plainly, in one
  line with its crates; still say a time, for what else it does. Played again on 55 such turns: 93 in 100 within twice, by their sessions' words 69.
  **Since 2027-01-01** (the owner: "see if we can improve it even more"), a program of tests goes by the middle one of its last five runs in the same place, the laptop or this computer, which
  differ by half to twice, and no more by its very last one wherever that was; the builds before them too. Played again on 327 such turns of two days: within a quarter 55 in 100 (49
  before; the laptop's 63, before 54), off by 1.7 min, the middle one (2.0 before). By words, the line makes the same sum as the overview: 5 % too long, the middle one, no longer 33. Tried on 1,724 and not kept,
  for it gained next to nothing: a sum by kind, the steps to come, the same command before, the wait. What is left is how full the computer is, and shaders to compile anew or not.
- **The bar of your turn follows what it does** (the owner, 2026-12-25: "to actually show the progression of the current thing being done"): seen by the programs that run, a check, a build crate by crate, the
  programs of tests, the game open; what is to come is read from your script's words (`scripts/turnSteps.mjs`). Nothing to tell: write `cargo`, `vitest` and `drive.mjs --open` plainly in it, in the order they run.
- Run it in the background, and write the next piece or its test meanwhile.
- **A job waits for those your session asked for before it in the same folder** (the owner, 2026-12-25: "make sure runs that depends on other runs can't be pushed further up than the ones they depend on"): your
  build's pictures may be asked for with it, they start once it is over, wherever the owner puts them; put first, they take the build along. Not for a copy that is open: you go on building beside it. Whether
  the build went well is still for your command to see.
- **Its Rust code is looked at while it waits** (the owner, 2026-12-25, of slips told as "a small slip of mine": "that happens a lot throughout all sessions, how can we mitigate that"; "Build it"):
  of 1969 turns in 48 hours 214 failed, 136 within a minute, after 20 hours in line. As a job that builds Rust begins to wait, `cargo check` goes over its folder's whole workspace, half a minute, a minute after another session's (`scripts/turnCheck.mjs`), one
  at a time for all, on three threads (one under Slower) after everything else, never beside a timing or the owner's game nor while paused. Where it does not compile, your command ends at once with all the errors and "NOT RUN", and its
  place in line is kept for 15 minutes: mend them all, ask again the same way. What waits for that build waits on. Errors that are nothing to this job: `--unchecked`. It says nothing of tests, of clippy, nor of
  what you write after the look: read your change once whole before you ask, all the same.
- **A list of orders for a driven copy is read before it takes its place** (the night of 2026-12-31: five copies and more lost after half an hour in line, each to one wrong order): `drive.mjs --do=<file>`, with `--open=` or
  `--build`, is refused at once with each wrong line and why, no place taken (`scripts/turnList.mjs`). It is read by the program it opens, or by your last build: an order newer than that build, `--unchecked`. Words alone: what
  passes and fails in the game is in rust/docs/recipes/driving-an-open-copy.md. A list your script names by a variable, or writes later, is not looked at. What else every job is asked first, and the job that is described in
  place of a script of your own: [18](18-a-job-described.md).
- **The turns' own scripts change while you wait**: nothing to do. Your turn goes on by the new ones within half a minute, in the place it has (`scripts/turnRenew.mjs`; the owner, 2026-12-29:
  "laptop's not getting a 2nd job as it should", the jobs that waited having begun by the old ones).
- **After a power cut, ask again the same way**: your job has the place it had in line, for three hours from the computer's start; one that was running goes first (`scripts/turnCut.mjs`; the cut of 2027-01-01, 17:32, had
  left 14 of 15 places full of zeros). Look first at the files you wrote in the minutes before it: one may be full of zeros and still have its size.
- **A build clears its own old scraps as it starts** (the owner, 2026-12-25: "F: will need a cleanup soon"): the folders of `<target>/<profile>/incremental` nothing was written in for 8 hours, in that job's own
  build folder (`CARGO_TARGET_DIR`), not while another running job has the same, nor for a timing (`scripts/turnClear.mjs`). What it costs: that crate compiled whole once. `deps` is left: yours to clear (4).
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
- **The owner may turn the timings off** (2026-12-30: "If they're paused we'll let them accumulate until I turn it back on"), by the stopwatch beside the pause: yours waits in line and holds nobody back, until the owner lets
  go, all together, those that wait by then (the same day: "a button "start timing runs" to pause normal jobs and just focus on passing each timings"), or turns them on again. Ask for yours as ever, with a copy you
  do not build over, leave it in line, and go on with what does not need its figures. The switch is theirs alone (`untimed.json`, beside the turns): never write it nor take it away.
- **What hangs is stopped** (2026-12-24: "Prevent sessions from having hanging stuff like this, make them check on their turn"; a timing had hung for thirteen minutes, seven jobs waiting): where nothing of a turn used
  the processor for 3 minutes nor asked for it (what works on a full computer, and gets next to nothing of it, is left alone: 2026-12-29), or it goes on past four times what you told (15 minutes at least, 30 where nothing was told), all it runs is ended, and your command ends with 124 and the words "STOPPED". Find out why before
  you ask again; whatever may wait without end (a test on the card, a page to load, a loop until a file is there) gets a time limit of its own. Past the time you told, look at its log.
- **The owner may put a job in line first** (2026-12-24: "a button for me to do that manually when needed"), by the arrow on its row, or lay the line in the order they want by dragging: before a merge of the overview and the timings too; a timing put first waits
  for no other to join it; what a job waits for of its own session goes with it, just before it. `first.json`, beside the turns, is theirs alone as well. By the buttons beside "Next in line" they favour kinds of
  sessions ("UI", "Debug", by their titles' tags): those go before the others, but not before one that has waited 20 minutes (`favour.json`, the same). A job whose command waited since before this was merged does not know of it.

**A timing**: the same with `--timing`. Any run whose frame rate or times you will tell, compare or write down is a timing, whatever else it checks (the owner, 2026-12-26: "Make sure when you do work like this, you reserve a
timing slot instead of trying to run it alongside other sessions"): figures taken beside other jobs are wrong. What must not be slow and what is looked at are two runs, the look in an ordinary turn. It is held by three
things: an ordinary turn that speaks of frame rates or gives a driven copy the order `frames` is NOT RUN (`scripts/turnTimed.mjs`); the game, a driven copy and the browser's tool tell none in one (`STARGATE_TIMING`,
`rust/desk/src/bench.rs`); what a test of yours prints by itself is left to you.
It runs at any hour (the owner, 2026-12-26: "timing runs shouldn't only run during the night, it's okay"; for one day it had waited for it: [part 11](11-where-the-waiting-goes.md), W3), with nothing beside it, and waits until
the other sessions' driven copies are closed. From when it asks, a job starts only if it
should be over before the last of those that run is, by the times you all tell (the owner, 2026-12-26: "it should lock up much closer to the supposed end of long job"; and of the hour that let every job go before it: "timings
basically get stuck in the waiting list", part 11, W5; `fits`, `scripts/turnTimed.mjs`): a job with no time told waits. So prepare
all you want to time in one command, built beforehand. It names the games still open: close your own; figures taken beside one don't count.

`... turn.mjs list` says who runs and who waits.

**What the owner looks at** is their overview alone (section 8): who has a turn, who waits, what each session does and has ahead. The page of the turns in a browser (`scripts/turnBoard.mjs`)
and the two boards on claude.ai are stopped (the owner, 2026-12-23: "Yes, stop them"): start none of them, write nothing to them. The overview reads your task list as you keep it, so keep it true: the step in hand, those ahead in the order you mean to take them. Say what a turn is for in plain words,
`--for="The bushes' tests"`, above all when the command is a script of yours.
