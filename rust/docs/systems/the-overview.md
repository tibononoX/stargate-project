# The overview

## Job

The owner's own window on the whole Rust project (the owner, 2026-12-23: "an actual dashboard app to track all this [...] must be very cheap to run. It'll be made for me to oversee and overview the whole project and what's going on right now, what's planned ahead"): what waits for them, first; what each session does and has ahead; who has a turn at the computer, who waits, what just finished; the plan's phases as the gate's chevrons; what came in, and what lies finished on a branch; the Rust game's bugs and what was put off; what was measured; the disks, the games open. From its heading, three icons open the newest finished game, the newest Ascended Editor and the launcher.
**Not its job**: anything of the web version or the 2D game; doing anything to a session, a branch or a file: it reads, and its three icons start what the launcher starts.

## Owns

- `overview/src/main.rs`
- `overview/src/lib.rs`
- `overview/src/window.rs`
- `overview/src/edges.rs`
- `overview/src/icon.rs`
- `overview/src/clock.rs`
- `overview/src/reader.rs`
- `overview/src/view.rs`
- `overview/src/opens.rs`
- `overview/src/paint.rs`
- `overview/src/parts.rs`
- `overview/src/gate.rs`
- `overview/src/read/*`
- `overview/src/pages/*`
- `overview/tests/reading.rs`
- `overview/tests/shown.rs`

**Door**: `overview`, the window. `tools/overview.ps1`, from `rust/`: builds it in a turn and copies it to `stargate-build/overview`, beside the repository, where it is opened from; `-Shortcut` puts its shortcut on the desktop, `-Open` opens it. `--shot=<file.ppm>` with `--page=now|plan|came|bugs|figures`, `--size=`, `--all`, `--dial=1`, `--menu=n`, `--point=x,y`: one page in a picture, no window opened. `--time`: how long a look and a picture take, in `overview-time.txt`. `--repo=<folder>`: another repository. What nothing else says is told by [scripts/tell.mjs](../../../scripts/tell.mjs) ([WORKFLOW](../../../docs/WORKFLOW.md), 7).

Door sum: `914c0ea3`

## In and out

In, all of it kept already by others: the turns, those done and the notes' names (`stargate-build/turns`); the Claude app's list of sessions, each one's title, folder, dates and state; the end of each session's record, for its task list and an unanswered question; git, for the branch `rust-conversion` and those not merged into it; the docs as that branch has them ([BUGS](../../../docs/BUGS.md), [BACKLOG](../../../docs/BACKLOG.md), the plan's budgets); Windows, for the disks and the programs open. And from `stargate-build/overview`: `plan.json`, the two boards of before brought in once, and `told.jsonl`, a line each thing told since.
Out: the window. The one file it writes is `away.json` there: what the owner took off the list of what waits. Nothing private is in the repository: titles, records and the plan stay on this computer.

## How it is built

**The processor draws it** (`paint.rs`). egui lays the page out with the game's own look (`ui::look`), and its triangles are filled here, a line at a time, into the window's own pixels (softbuffer). The graphics card is never opened: it is the game's and the timings'.

**It draws only what changed** (`window.rs`). A thread (`reader.rs`) looks by slow beats: the turns every 2 s, the sessions 4, git 6, the computer 30, all of it once a minute when the window is put away or wholly covered (`machine::seen`). It sends what is shown only when its words differ. The window lays them out, and paints only if the shapes differ from those on the screen: a mouse that crosses it lays out, a millisecond, and paints nothing. Nothing moves by itself, nothing fades; a tip is there at once.

**A look costs little** (`read/`). A file is read again only when its date or its size moved (`read::mark`); the dates come with the folder's listing. A session's record, tens of MB, is read from its end to its last task list, then only what is added to it; one idle ten minutes is looked at once a minute. git is asked only when its own files moved.

**What is said** (`view.rs`) is made from what was read by plain functions, with the hour given: the same reading always says the same. What waits is in the order that matters: a question that stops a session's work, other questions, things to try, sessions stopped with steps left.

**What it opens** (`opens.rs`): the game and the Ascended Editor of `rust-conversion`, where every finished piece goes, by that branch's own `tools/dev.ps1`, as the launcher does and under the same names, so each knows what the other opened. It builds again first what is behind. One open already comes to the front.

## What is modular

- **A page**: a file in `pages/`, a name in `PAGES`.
- **Something read**: a file in `read/`, with its own `Reading` that keeps the marks of its files; its beat in `reader.rs`; its words in `view.rs`.
- **Something told**: an option in [scripts/tell.mjs](../../../scripts/tell.mjs), its line read in `read/told.rs`.
- **Something opened**: a line of `opens::ALL`, its icon in `pages/openers.rs`.

## What must hold

- A rule of the turns is the turns' script's own: `the_rules_of_the_turns_are_the_scripts_own`; the line is in the order it will start: `the_line_is_in_the_order_it_is_to_start`; how long one usually takes comes from those before it, or is not told: `how_long_a_turn_usually_takes_comes_from_those_before_it_or_is_not_told`; a command is said in plain words: `a_command_is_told_in_plain_words_the_sessions_own_first`.
- A session's list is followed as it changes, from its own calls alone: `a_task_list_follows_the_calls_that_change_it`, `only_a_sessions_own_calls_count_not_the_same_words_elsewhere`; a long record is read from its end: `a_long_record_is_read_from_its_end_to_its_last_list`; a question stands until the owner speaks: `a_record_is_followed_as_it_grows_and_a_question_stands_till_the_owner_speaks`.
- Bugs, branches and commits are the Rust game's alone: `the_bugs_are_the_rust_games_own_with_where_each_stands`, `git_tells_the_commits_and_the_branches_of_the_rust_game_alone`; what was put off and what is aimed at come from their pages: `what_was_put_off_and_what_is_aimed_at_are_read_from_their_pages`.
- What is told changes the plan as it was brought: `what_is_told_changes_the_plan_as_brought`.
- What stops a session waits first: `what_stops_a_session_waits_first_then_questions_then_things_to_try_then_the_stopped`; a session is at work, in line or quiet by what it does: `a_session_is_at_work_in_line_or_quiet_by_what_it_does`.
- Nothing done, nothing changes on the screen within a minute: `nothing_changes_within_a_minute_when_nothing_was_done`.
- What it opens is the newest finished one, by its own runner, and known when open: `what_is_opened_is_the_newest_finished_one_by_its_own_runner_and_known_when_open`.
- Each page is drawn full or empty: `every_page_is_drawn_with_everything_or_with_nothing_to_show`; a rectangle fills its own pixels: `a_rectangle_fills_its_own_pixels_and_no_other`.
- Texts are cut where their details begin: `a_long_text_is_cut_where_its_details_begin_never_inside_a_bracket`, `a_title_and_a_report_are_cut_to_plain_words`; hours are said as here: `a_time_is_said_as_it_is_here`, `how_long_is_said_by_the_minute`.
- Its edges size it: `the_edges_and_the_cut_corners_size_the_window_and_its_middle_does_not`. Its shortcut's file holds each size: `the_file_says_where_each_size_is`.

## Why so

The page it takes after, [scripts/turnBoard.mjs](../../../scripts/turnBoard.mjs) in a window of Edge's, was measured first, on the same screen: 8 to 16 processes, 431 to 564 MB of their own, 10 s of processor in its first 12 s and as much again in the next 30, and 101 MB more for its server. So a program of its own, in the Rust that is there already, with the game's own look and letters.
winsafe (MIT) asks Windows what `std` has no word for, with no unsafe code of ours; softbuffer (MIT or Apache) shows the pixels; memchr (MIT or Unlicense) finds the lines that matter in a record. They are in no program that ships.

## Cost

Set first, then measured on the owner's computer (16 threads, 2560 by 1440), 2026-12-23, sessions at work and a game open beside it:

| | Aimed at | Measured |
|---|---|---|
| put away, or covered | under 0.01 % of the processor | 0.004 % (63 ms in 90 s) |
| seen, at rest | under 0.05 % | 0.008 to 0.013 % |
| the mouse moved over it without a stop | not set | 0.5 %, 8 % of one thread |
| memory of its own | under 60 MB | 13 to 20 MB; 27 at the whole screen |
| on the graphics card | none | none |
| one picture, 2560 by 1440 | under 30 ms | 19 ms, the first 38 |
| from its start to all there is to know on the screen | under 1 s | 0.8 s |
| its program | under 10 MB | 6 MB |

A look: 0.7 ms the turns, 3.4 with the sessions, 15 with all. git is a program started by it, counted apart, only once its own files moved. For Claude: nothing is written to keep it current but the lines of what nothing else says.

## State

Works on Windows, opened by its shortcut. The page in a browser and the two boards kept on claude.ai are left as they were, until the owner says which to stop: those can be opened from a phone, this can't.
