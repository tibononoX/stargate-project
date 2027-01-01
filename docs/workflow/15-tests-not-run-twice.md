# 15. Which tests to run, and when; none twice

Part of [sessions side by side](../WORKFLOW.md). The owner, 2026-12-28, of the long tests, an hour each time: "How can we make the long tests shorter?", then, to the two answers: "Yes to both, and make
sure it's a baseline from now on, to save as much time as we can". The first is here, by Tool - Merging; the second, the slowest tests made shorter, is BT6 of
[build and test times](14-build-and-test-times.md), with Debug - Optimization.

## Which, and when, for every session

The owner, 2026-12-29, of a job on the windshields' dirt that also flew the jumper through the gate: "Sessions should only do tests on what they're working on, then they're full longer test should happen
only when handing off to make sure they didn't break anything before".

- **While you work on a piece**: only the tests of the very thing you are changing, a few named programs or one test by its name. Not what it merely touches, not a whole crate, not the long ones. For a
  change of a look alone (a colour, a mark, how strong it is), the build and the pictures are enough: no tests.
- **Once, as you hand the piece over** (the owner, 2027-01-01, who asked "Are we overly cautious with tests?": "Yes, make it the rule"): `rust-conversion` merged in, then **the piece's own tests, the quick
  ones (`quick`: the rules, the ships' sums, the interface, the small ones of `draw` and `desk`; some four minutes) and one look in the game**, some ten minutes in all. If one fails: mend it, run that one
  again, and what the mend itself changes, not the whole list.
- **Two kinds are still run as you hand over, where the piece touches them**, for a fault there costs the most: what is kept on disk (`desk:saved`, and the test of the very thing kept), and what the card holds
  (`desk:memory,card`).
- **Nothing else**: not what the piece might have broken elsewhere. Say in your note to `merging` what you ran, and what you would look at first if the night finds a fault ("the sea's edge; the card's memory not run").
- **The night's round**, by `merging` alone, from about 2:00 ([3](3-one-session-merges.md)): every test of the game and the editor (`long`), once, on all the day's pieces together, in parts. A fault found there goes to
  the session whose piece it is, with the test's name: the first thing it does next, before its own work. One that fails again by chance or for a busy computer is a ticket, not a second round.
- **A release** is best made of a commit that passed a night's round; what was merged since is said to the owner as it is proposed.
- **A run over some 10 minutes is cut in parts** (the owner, 2026-12-29, of Game - Person's hand-over in four: "splitting the tests is a very good idea! All sessions should do it when they can"): each part a job of its own,
  some 5 to 10 minutes, by subject, "1 of 4" in its `--for`; the quick ones and the likeliest to fail first. A part that fails is run again alone. Change nothing in your folder until the last part has ended: all
  of them are of one version.
- **A look and the long tests are never one job.** The look first; the tests on the version that is kept. Nothing tested is then thrown away because the picture was wrong.
- Say which in the turn's `--for`: "tests of the glass alone" or "its own tests and the quick ones, to hand it over". A rule the piece stands on (the land's sums, what is kept on disk) still has its own test run as soon as it is written.

Why, 2027-01-01: in a day, 211 jobs of tests at the hand-over, 35 hours of the 80 all jobs took, each session testing the whole game on its own piece, and the next one nearly the same again; 29 of them failed, a busy
computer and chance among them. What it costs: a fault elsewhere may show the next morning, in the shared game already. On 2026-12-29 the rule had been all that the piece may have broken, the long ones too, at each hand-over.

Before that, in the day to 2026-12-28: 397 minutes of tests that passed, `merging`'s apart, 219 of them of programs the same session had run already that day (`desk` ships six times by one, three minutes each).

## How they are run, for every session

**The Rust game's tests are run by `scripts/rustTests.mjs`**, from your own folder, in a turn, not by `cargo test`:

```
node F:/devWeb/stargate-react/scripts/turn.mjs --who=<you> --kind=tests --for="<what; how long>" -- node F:/devWeb/stargate-react/scripts/rustTests.mjs desk:rings,sea world forms:cacti desk:lib
```

A crate whole (`world`), or its test programs named (`desk:rings,sea`; `lib` for the tests in its source). `quick`: those of a hand-over. `long`: every one of the game's and the editor's, some three hours one after another, which `merging` runs by night only ([3](3-one-session-merges.md)).

- **A program nothing has changed for since it last passed is left out**, whichever session ran it and in whatever folder: so what you ran before handing a piece over is not run again by `merging`, if
  `rust-conversion` was merged in first.
- **`--list` says what would run and how long it took the last time**, in a second or two, with no turn: the turn asks it by itself, and the line and the owner's overview go by it (`scripts/turnTests.mjs`).
- **After a mend, `--again`**: what failed in your folder's last run, or had not run, and any program you name with it (`--again desk:hud`), not the whole list. It ends with "passed before the mend, not run
  since": say those in your note to `merging`, as such; they are no pass, and the night's long run holds them. One program tried alone in between does not lose the list (`stargate-build/tests-passed/last/`).
- **One test alone, by its name, or one that prints what you want to read**: `cargo test`, as before, in a turn. Its passing is not kept.
- **`--all` runs everything asked for**: before a push, once (`long --all`), and when you doubt.

## How it knows

- What a program rests on: all its crate holds, the crates that one is built from, `Cargo.lock`, the compiler; of the tests' own files, its own and the folders beside it (`common/`, `given/`). And every
  file or folder those name in quotes and that is there (`"../draw/shaders"`): too much rather than too little. Pages (`.md`) and examples not named are left out of it.
- Each file counts by what it holds, as git knows it, changed or new ones too. The pass is kept under the sum of them all, in `stargate-build/tests-passed/`, for 7 days: the driver and the system
  change too. What failed, or was changed while it ran, is never kept. Each is kept as its program ends: a run stopped half way loses only the one it was at.
- **What it cannot see**: a file read by a name put together piece by piece, or one git leaves out (`rust/cache`). Name such a file in quotes in the test, or use `--all`.
- A test that fails now and then passes when it passes: its ticket stays open.

## What it saves

The long tests took 60 minutes on 2026-12-28, beside other jobs: `world` 30, `desk` 22, `forms` 4, the editor's ground 2. A change of the drawing, the ships or the interface alone leaves out `world` and
`forms`, 34 of them; one of the land leaves out `forms` alone; one of a single test runs that one. `desk` rests on nearly all, so any change of the game runs it again.
