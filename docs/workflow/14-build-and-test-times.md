# 14. Build and test times

Part of [sessions side by side](../WORKFLOW.md). The owner, 2026-12-27: "How can we improve our build times and test times? A LOT of time is wasted on those lately, as the game's getting heavier". Looked into that morning by Doc - Research and plans. **All six steps agreed by the owner the same day ("Yes, all six")**, given to Debug - Optimization, who began the first two that day. Each step begun, done or dropped is said in its row below, with what it saved.

Marks: **[C]** read in the code, the build folders or the turns' record; **[S]** told by a search; **[sum]** worked out here; **[M]** a guess. No build was run for this page: the savings are guesses until measured.

## Where the time goes

The last 48 hours, 1,431 turns whose steps were kept (`done.jsonl`) [C]:

| | Hours | How many | A usual one |
|---|---|---|---|
| **Building** (the game, and the tests before they run) | **36.5** | 1,175 | 71 s; one in ten over 4 min |
| The game open (looks, pictures, timings) | 27.9 | 755 | 98 s |
| Tests running | 7.9 | 455 | 14 s; one in ten over 3.5 min |
| Checks alone | 1.9 | 210 | 32 s |

So **the tests are not what is slow: building them is**, over four times as long. A build that goes from `world` up to the game takes 72 s with nothing beside it and 123 s beside other jobs. Merging builds the most (7.6 h), then the ground's session (5.3 h).

## What makes it slow

**1. Every shader's text is in the program twelve times.** [C] `draw`'s list of programs is a `const` (`make/src/bound.rs` `written`: `pub const PROGRAMS`), and Rust writes a constant again for each part of the code that uses it. Its 392 texts are 14 MB; the game holds 153 MB of them, in a program of 177. So does each test program that draws: some 33 of 120 to 180 MB in one folder. The last two days made some 2,100 programs of that kind, 100 MB and more too much each. It grows with every shader added, twelve times over.

**2. The same code is compiled again, for nothing.** [C] One build folder holds **seven whole copies of `world`**, alike but for the options of a few small libraries (`bytemuck`, `syn`, `memchr`, `libm`, `windows`). Cargo gives a library the options wanted by all that is asked for at once: `cargo build -p desk` and `cargo test -p world` ask for different ones, so all our crates from `base` up are made again for each. 298 of the 689 turns that compiled a crate compiled one of them more than once, `world` 270 times too many (some of these rightly: a change between two builds).
A thing to know with it: `sim` and `forms` tested alone run with other options of `libm` than the game has.

**3. The land's rules are compiled in one piece.** [C] `world` has 39,000 lines written by hand and **129,000 made from the shaders' rules** (`places.rs` 54,600, `ground.rs` 39,000, `tile.rs` 12,900). Of its 77 s from nothing (2026-12-25), 42 are the first half of the compiler's work, which uses one thread of our sixteen. A third of those lines are functions written again, alike to the letter, in two or three of the files. 252 commits of three days touched `world`; 78 of them no rule at all.

## What to do

| | What | Hours | What it should save, of the 36.5 | Risk |
|---|---|---|---|---|
| **BT1** (done, 2026-12-27; its saving with BT2's, below) | **Each shader's text once**: `static` in place of `const` in what `make` writes (`PROGRAMS`, `TABLES`) | 0.5 to 1 | 2 to 4 h [M]; the game's program from 177 MB to some 40 [sum]; some 5 GB less in each build folder [M] | None seen: the same texts |
| **BT2** (done, 2026-12-27; with BT1, a build from `world` to the game 75 s, from 115 to 123) | **One set of options for all**: the few libraries' options named once, in a small crate `base` rests on; a check that fails when two ways of asking differ (`cargo tree`, 2 s) | 2 to 4 | 4 to 7 h [sum, from 270 needless `world`]; tests run on what the game runs on | `libm`'s options: the kept answers must stay the same to the bit |
| **BT3** (done, 2026-12-28: below) | **The land's rules apart**: three or four crates made side by side, each function once; `world` keeps what is written by hand | 4 to 8 | 3 to 6 h [M]: some 20 to 30 s off a build of `world` from nothing, more for the 78 commits with no rule in them | The rules must stay as fast: small functions called across crates marked to be written in place |
| **BT4** (tried, 2026-12-28: none kept, below) | **Three settings tried, each timed**: no last pass over each crate (`lto = "off"` in `live`), the other linker that comes with Rust (`rust-lld`), 16 parts a crate in place of 256 | 2 to 3 | Unknown: kept only if a build is a tenth shorter | The first may slow the game: its frame timed before and after |
| **BT5** | **Fewer test programs**: `world`'s 54 into some 8, `desk`'s 31 into some 6 | 3 to 5 | Only if linking still counts after BT1 | Those that count memory, or have the card to themselves, stay alone |
| **BT6** (begun, 2026-12-28: the sea's, the person's, the rings' and the outdated tests, below) | **The slowest tests looked at**: `desk` rings (5 min), memory (3), hud (2), `world` woods and saved (2 each) | 2 to 4 | 1 to 2 h of the 7.9 | They must still hold what they hold |

**What BT1 and BT2 did** (2026-12-27; sizes and counts, no build timed):

- BT1: the game from 186 MB to 44, the drawing's test program from 145 to 16. All 230 unlike texts are there once each (`draw/src/bound.rs` holds it).
- BT2: asked of Cargo's own list of units (`rust/tools/options.mjs`), `base` was made six ways, `world` five, `forms` seven, `draw` four, `ui` five; now one each. After the game, a test of `desk`
  compiles `desk` alone. The kept answers are the same to the bit. A page's own options are as they were. `make` and `overview` are left out: a second's work, and nothing rests on it.
- Each build folder makes everything whole once more at its next merge; count what is saved from the day after (the page's last part). The old copies in `target/live/deps` stay until
  the folder is cleared.
- **What they saved** (the record, 2026-12-28: the day from an hour after they were merged, against the day before) [C]: a build with `world` and the game in it 75 s
  (the middle one; one in ten over 188), from 115 (over 409; 123 over two days); a turn that builds 114 s of building on the whole, from 147; 12.8 hours of building, from 20.6, of which some
  3.7 are by the shorter builds [sum], the rest by fewer of them (404 turns, from 502). The two days' work was not the same: a measure, not a proof.
- **Tests now run longer than builds**: 22.5 hours that day, from 8.2 (merging 5.8, the rivers' session 4.9, the HUD's 3.9). So **BT6 comes before BT3**.
- **For BT6, where a slow test's time goes** (six programs run alone, 2026-12-28) [C]: **each test opens a whole world of its own, some 23 s of it**: `desk` sea, eight tests one by one 194 s;
  person, four, 92 s; hud 48 s and person_aboard 59 s, one world each; `world` pieces 32 s, 18 of them one test (`walls_hang_from_its_edges_till_all_has_come`). To do: one world opened once
  for a program's tests and gone through from place to place (`Flown::new` and `settled` in `desk/tests/sea.rs` and `person.rs`), each test leaving its clock and its eye as it found them.
- Two things to know: the record's hours by test program are not to be trusted (`world` numbers has 52 s a run there, and takes 0.8); and a `--timing` turn lifts the limit on how many
  tests run at once, so eight worlds fill the card and tests fail in the graphics library: give `-- --test-threads=1`.
- **BT6, the first two programs** (2026-12-28, timed alone) [C]: `desk` sea 40 s, from 194; person, the walk aboard with it, 49 s, from 151. One world opened once by a thread of its own
  (`desk/tests/common/shared.rs` `on_3000`), each test begun there as a run begins (`Flown::begun_as`), one after another. Then `rings`, its three tests on that one world in place of seven
  (139 s beside other work, from some 5 min). `hud` (48 s, one world) stays its own program: put with the person's it would save 20 s a run, and many pages name it. Next `memory`: looked at first, as those that count memory stay alone. `Flown::bare` leaves out the gate, the ships and the person with the trees: for water and land alone. A program run for the first time after the shaders changed is
  two to three times as long.
- **BT3, done** (2026-12-28, timed alone, twice each) [C]: the 129,000 made lines are in crates of their own (`land_given`, `land_ground`, `land_places`, `land_rest`): `world` from nothing 30 s, from 48;
  after a line of its own changed, 2.8 s, from 6.0. The functions alike in two files were left twice: each file's are of its own state, and side by side they cost no time. The rules run as fast
  (a tile of plants, a height, all of the ground), but heights by eights, 4 % dearer.
- **BT4, tried, none kept** (2026-12-28, each in a folder of its own, timed alone, twice) [C]. As it is: a line of `world` changed and the game built 8.4 s, a line of `desk` 9.0, `world`, `sim`, `ui`, `draw`
  and `desk` from nothing 58.5. No last pass over each crate: 8.0, 5.0 and 47.7, but the processor's part of a frame goes from 5.1 ms to 7.2 to 8 by world 3000's gate, from 4.4 to 6.2 to 7 at 60 m up: the
  game would pay for it. The other linker: 8.0, 8.4, 58. Sixteen parts a crate: 18.8, 15.4, 53.5. **Next: BT5**, if linking still counts: all of a changed line's 9 s, by then.

- **The owner, 2026-12-28, on the long tests of a merge** (an hour): "Yes to both, and make sure it's a baseline from now on". A test nothing has changed for is no longer run
  ([15](15-tests-not-run-twice.md)); and the slowest come next in BT6. In that hour, beside other jobs, seconds: `world` worlds 312, place 170, suns 149, bodies 135, strewn 107, saved_families 94,
  shores 76, lakes 71, herbs 65, places 64; `desk` suns 203, memory 195, whole 153, hud 135, opening 117, ball 98; `forms` cacti 143; `ascended` textures 124.
- **BT6, what was out of date** (done, 2026-12-28, by Debug - Optimization; the owner, asked "Do we have outdated tests that we run but aren't necessary anymore?", then "Yes, clean them up"), in the Rust
  tests alone [C]. The kept answers passed as they were before any was made again:
  1. **Out**: `world` place `a_place_is_drawn_as_it_was` and its answers. What it alone held: a place drawn with no finest squares, which the game never asks for (all its calls give them), on made-up
     ones and on the old game's land. The drawing itself is held by the gates' test, on today's.
  2. **On the worlds the game has**: 14 files of `world/tests` were on the old game's round orbits; all go by the game's own now, and `gate_orbit_as_today` is gone. Kept answers made again: maps' sums
     and world 107's lists, world 3000's numbers, plants, landings on bodies. What the others say of a world still holds, not a line of it changed; but `sky` no longer asks that the old look's year goes evenly.
  3. **Fewer**: `a_gate_s_place_is_drawn_by_its_seed_alone` on 8 gates in place of 48, unlike in their ground, and put there each of the four ways a gate is.
  4. **Measures, not tests**: `world` tile_lists `how_long_a_tile_takes`, rules `how_long_a_point_takes`, `desk` jumper `what_a_scene_beside_takes`: `#[ignore = "a timing"]`, run in a `--timing` turn with
     `--ignored`; the pages that name them say so.
  - Left: `rules` and `base` against the old game's answers (seconds, and they hold); the web's tests of its own 3D game, which go with its code when the owner says ([17](../rust-plan/17-in-the-browser/03-replacing-play-in-3d.md)); the old look
    itself (`--old-look`, `Facts::ranges`, `with_today_s_orbits`), the game's code.
  - **What it saved** (`place`, 2026-12-28, timed alone, once each, one test after another) [C]: **112 s, from 257**; the 48 gates were 161 of them. The next longest there: `what_a_map_tells` 32, `most_gates` 25,
    `stands_on_level_ground` 20.
- **BT6, the slowest** (under way, 2026-12-29, Debug - Optimization) [C]:
  1. **`desk` suns**: made its shader again for nearly every number it tried, some 150 times. Each program is kept by its text now, its numbers `given_` (`asked` in `desk/tests/suns.rs`): 8 of them. 22 s beside other jobs, from 203 in the merge's hour.
  2. **`desk` whole and memory**: one world each (`on_3000`), from six openings and three. whole 72 s beside other jobs, from 153; memory 149, from 195.
  3. **A world opened** (the game's own wait too): its map and its gate's place were one thread's work, 4.2 s timed alone; 2.2 now, shared out with idle threads (`Pool::asker_for`, `world/src/worlds/mod.rs`), its finest
     squares made once and ahead (`tiles/finest.rs` `all`, `ahead`). 40 gates stand where they did, by one thread or six. Nine tenths of a gate's time is its squares: 73 of them, some 36 ms each.
     A fault of it found by `world` worlds, and mended: shares nobody came to filled the jobs' line, and jobs were refused (`a_job_s_loops_leave_room_for_other_jobs`).
  4. **`world` worlds**: the same sixty worlds, their squares checked side by side (`meet`). 166 s beside other jobs, from 312.
     A trip to Chulak, before and now, timed alone: 60 frames a second before and after it, as many frames over 100 ms (ten, nine). `desk` trip failed by its clock beside other jobs, with this and without it: what its ride waits for is told now, its limit 45 s from 20.
  5. **`forms` cacti**: each kind's plants grown once for all that is asked of them; a world's low cacti looked at whole on one seed in four, as another test looks at the same maker's. 82 s beside other jobs, from 143
     in the merge's hour; alone, 10.5 s for its two longest.
  6. **`world` saved_families**: one test in place of two, a climber's tree and a family's own answer grown once. Hardly moved: 76 s alone, of which nearly all is `each_number_at_its_ends_makes_a_form_and_changes_it`,
     some thousands of forms grown on five threads. Left so: fewer forms would hold less.
  7. **`world` strewn, lakes, shores, bodies**: squares made anew for each thing that stands on them are made once (`strewn`), and the others' worked out side by side (`Crew::few`), as in `worlds`. Beside other jobs: 2 s from
     3 min, 47 s from 2 min, 43 s from 2 min, 8 s from 12. The same squares asked, the same limits.
  8. **`world` suns, places, after_bushes, bushes, herbs, stones** (2026-12-30): each world made once for all of a program's tests (`sky_of` in `world/tests/common/frame.rs`, `There::new` in `places.rs`), those whose sun never sets
     left out before their whole world is made, and the places counted side by side. The seven with night_lights: 147 s together on the laptop, from some 14 min by their last times (suns alone 20 s, from 6 min). The same worlds, places and limits.
  9. **`desk` globe, driven, trees, jumper, and four small ones; `world` place** (2026-12-31): one world 3000 for all of a program's tests (`desk/tests/common/shared.rs`, `on_3000`; the jumper's flight held to the last bit keeps its own), each begun on it as `Flown::new`
     begins there (`Flown::begun_as`); perches, ships, torch and windshield are one program, `by_the_gate`. A test that needs a world of its own keeps it, and says why. `place`: each world made and its gate placed once. Beside other jobs:
     place 56 s, from 172; driven 2 min, from 6; trees 3, from 8 (on the laptop); the jumper gained nothing (15 min, from 10, beside three other jobs): its dearest tests go to other worlds.
  10. **`desk` jumper, trees and card** (2026-12-31), each beside other jobs, their shaders made anew in some runs and not in others, so no fair measure:
      - jumper: no tree waited for where none is looked at (`Flown::bare`), and one world 107 for the two worlds beside and the card lost near its moon. Its seven tests took 9 min 20 s after the first shaders, from 10 min with them kept: `its_cabin_and_its_hull_show_in_space` waited
        108 s for its woods there, 17 s the run before.
      - trees: world 35 opened once, not twice, and the run at the bamboo ends once he is stopped: 4 min, 51 s of it shaders, from 7 min 30 s, 171 s of it shaders.
      - card: only what is drawn is waited for (`scene_soon`), not the programs left for later: 169 s with most shaders kept, some 10 min in the hand-over's run after a day's merges, from 1,128 s with every shader made anew. Still the slowest here: next, which of its texts must be made anew at all.
  11. **`desk` memory had seen nothing from 2026-12-24 to 2026-12-31**: who asks is told by the functions' names, and a test started under its steady name did not find its .pdb. The .pdb goes with it now (`rust/tools/steady.cjs`), and the test
      fails where no name is known (`none_of_ours`, `desk/tests/common/told.rs`). What it had missed is mended: a ship's wear read every ship's numbers from their files' text twice a second; a tilted ship's boxes and a trunk's post asked for a list each;
      a world's year was rounded through a text; the caves' maker was made anew each beat. Each way to an ask has its names looked for once: 336 s beside other jobs, with the names, from 2,054 s; without them it took some 5 min.
      `its_cabin_and_its_hull_show_in_space` (`desk` jumper) waits for its woods, 17 to 93 s, and is left so: with them left out its displays were hidden with them, and came back too late for its pictures (two tries, both failed).
  12. **`desk` seamless** (2027-01-01): its woods not waited for (`settled_but_woods`, `desk/tests/common/mod.rs`), and every thread at work while the other world's land is waited for: 125 s, from 360 s of which some 80 were shaders made anew, both beside other jobs.
  13. **`desk` card** (2027-01-01): the same picture drawn by a second set of programs, made anew, is not drawn again where the codes, the card, its driver, wgpu, the picture and the test are
      those of a pass (`cache/same`, a file a pass, any checkout's). 554 s with its shaders made anew, then 6 s run again at once. What a change of a shader costs it stays: the minutes of making them.
      Next: `desk` memory (5 min), not looked at for its times.
  - `desk` card keeps its own scenes: one of its tests loses the card on purpose, the other draws the same picture by two sets of programs.
  - `desk` seamless opens one world for its one test, and memory shares since this step.
  - `ascended` bounded: one view for its three tests, each setting its patch as the viewer does: 3 min, from 10. `world` lamp takes 68 s in all: left as it is.
  - `ascended` textures and `world` small_lakes, read on 2026-12-31 and left as they are: one test each beside timings, one view opened, five worlds each made once. That was the last of the list: ND3 is done.

**BT1 and BT2 first**: half a day, and together perhaps a quarter of all building [M]. Then a day of the record looked at again, and BT3. All in all some 9 to 17 hours of 36.5 in two days, by guess, and the wait for a turn falls with it, as the processor is what jobs share.

**In the meantime, what each session can do**: ask for all in one command (`cargo test -p world -p sim --test a --test b`), not one after the other; and build the game and its tests with the same `-p` list.

## Looked at and left

- **Libraries kept for all** (`sccache`): done since 2026-12-23. Our own crates can't go through it, as they are built by parts.
- **The virus scanner**: Windows' own is not watching files on this machine; nothing to gain.
- **The disk**: the build folders are on a fast one (NVMe), 86 GB free of 1,863.
- **Cargo's own setting for reason 2** (`feature-unification`): still in its trial version only [S].
- **Tests on GitHub's machines** (free for a public repository [M]): no graphics card there, and each branch would have to be pushed.
- **A processor with more cores**: the median is 79 % busy, with three jobs at once. Sixteen cores in the same socket would help builds, but the present one is the better for the game [M]. After the steps above, if ever.

## How it was measured

Steps and the compiler's programs seen are in each turn's `steps` (`scripts/turnSteps.mjs`). Copies of a crate: `.fingerprint` and `deps` of rust-conversion's build folder. The shaders' texts: each looked for whole in `desk.exe`, found 12 times. Options: `cargo tree -e normal,build,dev -f '{p} [{f}]'` for each way of asking, compared. The compiler's halves: the timings the speed pass kept on 2026-12-25 (`target/cargo-timings`).
To measure again a day after each step: the hours of building over the turns that build, and `world` to `desk` (median 124 s on the 25th and the 26th).
