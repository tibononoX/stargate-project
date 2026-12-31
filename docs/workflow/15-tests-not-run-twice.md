# 15. Which tests to run, and when; none twice

Part of [sessions side by side](../WORKFLOW.md). The owner, 2026-12-28, of the long tests, an hour each time: "How can we make the long tests shorter?", then, to the two answers: "Yes to both, and make
sure it's a baseline from now on, to save as much time as we can". The first is here, by Tool - Merging; the second, the slowest tests made shorter, is BT6 of
[build and test times](14-build-and-test-times.md), with Debug - Optimization.

## Which, and when, for every session

The owner, 2026-12-29, of a job on the windshields' dirt that also flew the jumper through the gate: "Sessions should only do tests on what they're working on, then they're full longer test should happen
only when handing off to make sure they didn't break anything before".

- **While you work on a piece**: only the tests of the very thing you are changing, a few named programs or one test by its name. Not what it merely touches, not a whole crate, not the long ones. For a
  change of a look alone (a colour, a mark, how strong it is), the build and the pictures are enough: no tests.
- **Once, as you hand the piece over**: `rust-conversion` merged in, then all that the piece may have broken, the long ones too, in jobs of their own. If one fails: mend it, run that one again, and what
  the mend itself changes, not the whole list.
- **A long run is cut in parts** (the owner, 2026-12-29, of Game - Person's hand-over in four: "splitting the tests is a very good idea! All sessions should do it when they can"): each part a job of its own,
  some 5 to 10 minutes, by subject (the quick ones; ships and flights; the land; what is saved), "1 of 4" in its `--for`; the quick ones and the likeliest to fail first. They run side by side as places
  free, others' jobs get in between, and a part that fails is run again alone. Change nothing in your folder until the last part has ended: all of them are of one version. Under some 8 minutes in all, one job.
- **A piece of the land alone leaves the ships' and moons' flights to the night** (the owner, 2026-12-31, asked whether "land-only work" should: "Yes, do both"): `desk` jumper, seamless and by_the_gate,
  some 25 minutes beside other jobs. Of the land alone: its heights, stones, sand, caves, plants, water or their paint, and nothing of how a ship flies or lands, how a world is made ahead, drawn beside
  another or taken over, nor what every scene is drawn through; in doubt, run them. The land's own tests, `landing`, `globe` and `ball` too, are still run as you hand over; and if the piece changes the trees or
  the ground by world 3000's gate, by_the_gate's `perches` and `places` by their names. Say in your note to `merging`: "flights left to the night". `merging` runs them that night with the long ones
  (they are in `long`); a fault found there goes back to the piece's session, the first thing it does next.
- **A look and the long tests are never one job.** The look first; the tests on the version that is kept. Nothing tested is then thrown away because the picture was wrong.
- Say which in the turn's `--for`: "tests of the glass alone" or "all its tests, to hand it over". A rule the piece stands on (the land's sums, what is kept on disk) still has its own test run as soon as it is written.

In the day before: 397 minutes of tests that passed, `merging`'s apart, 219 of them of programs the same session had run already that day (`desk` ships six times by one, three minutes each).

## How they are run, for every session

**The Rust game's tests are run by `scripts/rustTests.mjs`**, from your own folder, in a turn, not by `cargo test`:

```
node F:/devWeb/stargate-react/scripts/turn.mjs --who=<you> --kind=tests --for="<what; how long>" -- node F:/devWeb/stargate-react/scripts/rustTests.mjs desk:rings,sea world forms:cacti desk:lib
```

A crate whole (`world`), or its test programs named (`desk:rings,sea`; `lib` for the tests in its source). `long`: the long ones of a merge, which `merging` runs by night only ([3](3-one-session-merges.md)).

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
