# The overview

## Job

The owner's own window on the whole Rust project (the owner, 2026-12-23: "an actual dashboard app to track all this [...] must be very cheap to run. It'll be made for me to oversee and overview the whole project and what's going on right now, what's planned ahead"): a calm first page with what waits for them, a line a session at work, the plan as the gate and four figures; then a page each for the sessions with all they have ahead, the turns with the computer live beside them, every plan with its phases, and what is new for a player, the branches as the tree they are, the issues and the game's telemetry, from its own logs, with the figures measured beside it. One plan, the one the owner pins, or the one followed now, is on the first page. The issues are tickets the owner and the sessions open, answer, review and close, with their pictures, videos and game logs, and the bugs of the docs that are none yet. From its heading, three icons open the newest finished game, the newest Ascended Editor and the launcher.
**Not its job**: anything of the web version or the 2D game; doing anything to a session, a branch or a file of the project: it reads, writes the owner's tickets, leaves their session a note, and its three icons start what the launcher starts.

## Owns

- `overview/src/main.rs`
- `overview/src/lib.rs`
- `overview/src/window.rs`
- `overview/src/edges.rs`
- `overview/src/icon.rs`
- `overview/src/clock.rs`
- `overview/src/reader.rs`
- `overview/src/view.rs`
- `overview/src/view/*`
- `overview/src/opens.rs`
- `overview/src/live.rs`
- `overview/src/handed.rs`
- `overview/src/renew.rs`
- `overview/src/pictures.rs`
- `overview/src/paint.rs`
- `overview/src/parts.rs`
- `overview/src/gate.rs`
- `overview/src/read/*`
- `overview/src/pages/*`
- `overview/tests/*`

**Door**: `overview`, the window. `tools/overview.ps1`, from `rust/`: builds it in a turn and copies it to `stargate-build/overview`, beside the repository, where it is opened from; `-Shortcut` puts its shortcut on the desktop, `-Open` opens it, `-Built` copies the one built last without a build. `--shot=<file.ppm>` with `--page=sessions|turns|plans|branches|issues|telemetry`, `--size=`, `--all`, `--plan=<name, _ for a space>`, `--phase=<its place>`, `--menu=n`, `--ticket=n`, `--new`, `--branch=<name or commit>`, `--run=<part of its file's way>`, `--span=<its place in the menu>`, `--point=x,y`: one page in a picture, no window opened. `--time`: how long a look and a picture take, in `overview-time.txt`. `--tickets --who=<short name>`: the bugs of the docs that are none yet, made tickets; one that is already is left as it is. `--repo=<folder>`: another repository. What nothing else says is told by [scripts/tell.mjs](../../../scripts/tell.mjs), and a session's tickets are written by [scripts/issue.mjs](../../../scripts/issue.mjs) ([WORKFLOW](../../../docs/WORKFLOW.md), 8).

Door sum: `31a5983c`

## In and out

In, all of it kept already by others: the turns, those done with what the computer did meanwhile, the notes' names and what each session calls itself there (`stargate-build/turns`); the Claude app's list of sessions, each one's title, folder, dates and state; the end of each session's record, for its task list and an unanswered question; the notes left to the session that merges, for what was handed over; git, for the branch `rust-conversion`, what each merge brought it, the other branches of the Rust game and, while they are shown, the files being written in their folders; the docs as that branch has them ([BUGS](../../../docs/BUGS.md), [BACKLOG](../../../docs/BACKLOG.md), the plan's budgets, [the plans](../../../docs/RUST_PLANS.md) and the pages they link); the logs the games left in each worktree's `rust/logs` ([crash reports](crash-reports.md)), by name, date and first line, and, while they are shown, what each run's frames took ([profiler](profiler.md)); Windows, for the disks, the programs open and what they take; the graphics card's driver, for its load, memory, heat and watts. And from `stargate-build/overview`: `plan.json`, the two boards of before brought in once, and `told.jsonl`, a line each thing told since, and `issues/`, the tickets.
Out: the window; and there, `away.json`, what the owner took off the list of what waits, `pinned.json`, the plan on the first page, `runs.jsonl`, the game's runs that are over, and the owner's lines in the tickets. A ticket is a folder, `issues/<number>/`: `ticket.jsonl`, a line for each thing that happened to it (opened, said, a file added, a state given: open, in hand, to review, fixed, dropped), only ever added to, and a copy of each file. The number is whose folder could be made, so the window and a session never take the same. A picture pasted waits in `pasted/` until its ticket is written. The session a ticket is given to, or who has it in hand, is left a note by the turns' own script; one for nobody in particular goes to `tickets`, the session that looks after them. Nothing private is in the repository: titles, records, tickets and the plan stay on this computer.

## How it is built

**The processor draws it** (`paint.rs`). egui lays the page out with the game's own look (`ui::look`), and its triangles are filled here, a line at a time, into the window's own pixels (softbuffer). The graphics card is never opened: it is the game's and the timings'. A list that goes on past its place fades there into what is behind it (`parts::scrolled`, `Fade`): `a_list_fades_where_it_goes_on`.

**It draws only what changed** (`window.rs`). A thread (`reader.rs`) looks by slow beats: the turns every 2 s, the sessions 4, git 6, the computer 30, all of it once a minute when the window is put away or wholly covered (`machine::seen`). Another (`live.rs`) samples the computer: once a second while the turns' page is shown, every other second, without the programs, while another is, so that the last two minutes are there when it opens; not at all with the window unseen, the card's driver then let go. It sends what is shown only when its words differ. The window lays them out, and paints only if the shapes differ from those on the screen: a mouse that crosses it lays out, a millisecond, and paints nothing. Nothing moves by itself but the live figures, nothing fades, the letters' cursor doesn't blink; a tip is there at once. Its cut corners are clear pixels of a window made transparent. They were a region first: a window that has one is no longer framed by the compositor, and Windows drew its old grey title bar and frame over the page at a new title or a change of the focus (the owner, 2026-12-23: "Overviewer sometimes has weird old windows outlines").

**A look costs little** (`read/`). A file is read again only when its date or its size moved (`read::mark`); the dates come with the folder's listing. A session's record, tens of MB, is read from its end to its last task list, then only what is added to it; one idle ten minutes is looked at once a minute. git is asked only when its own files moved, or a merge begun. The files being written alone are asked of it without that: it looks at every file for it, some 0.3 s of one thread a folder, so only while the branches' page is shown, a folder a look, each once a minute, after everything else that runs.

**Where a branch stands** (`view/branches.rs`): merged whole, none of its commits are missing from `rust-conversion`; handed over, a note to the session that merges, or to one that did before it, names its last commit (docs/WORKFLOW.md, 3); being merged, git says so in that session's folder. Its line begins at the trunk's commit it last met, the lines ordered so that none crosses another.

**Where a plan stands** (`read/plans.rs`): a row of [RUST_PLANS](../../../docs/RUST_PLANS.md) names it and links the sections that list its phases (a table's rows, headings, or a numbered list). A phase is done or in hand as its own row or heading says in bold, or a sentence of those pages ("Step 3, done"); else it is ahead. Its hours are those its row guesses. The plan followed now is the one told step by step. Whose each is (the owner, 2026-12-23: "plans should show somewhere which sessions are currently contributing to it") is what the docs say, in a table with a column "Whose": that page's own, a plan a row, or the one it links, a phase a row. A name is found by its exact title among the sessions, never guessed from what they do: the commits of a branch, the pages a session read and who tells the steps each named the wrong ones when tried. Whether it is at work, on hold or stopped is the session's own state. All of it is read again only when a branch has moved.

**What a run took** (`read/runs.rs`): each run of the game leaves a log of its own, a line every two seconds; only what was added to it is read, every 2 s, and only while the page is shown, so that a game that runs is followed as it plays. Its frames are told three ways (the owner, 2026-12-23: "average fps/1% low/0.1% low [...] so I can get quick view of stutters"), `read/paces.rs`: the average; the rate the slowest hundredth of its frames make; the slowest thousandth, one frame at least. Green from 60, lime from 45, amber from 30, red under. A run that did not write how long each frame took has the average alone. **All of them together** (`view/runs.rs`, `pages/together.rs`; the owner, the same day: "statistics for all runs combined with a timeframe I can choose"): the runs of the time picked in the menu made one, each weighing the frames it drew, world by world and session by session too. A checkout goes with its session and its logs with it, so a run that is over is kept in `runs.jsonl` (`read/kept.rs`), a line with all the page shows of it: each time the page looks, else every half hour. The last thousand are. A run from before those logs is told from its report's last lines: its frames and the land alone. One that says nothing for 12 s and never said it ended was stopped from outside. A curve is cut at a quarter over what most of it is, so that one spike does not flatten the rest; what is over is amber.

**What is said** (`view.rs`) is made from what was read by plain functions, with the hour given: the same reading always says the same. What waits is in the order that matters: a question that stops a session's work, other questions, things to try, sessions stopped with steps left.
**The turns looked back on** (`view/past.rs`, `pages/past.rs`; the owner, 2026-12-23: "scroll down on the whole page to see turns statistics below"): a month of turns is kept by its figures alone, only what is added to the file being read. The time picked is cut in 40 stretches at most, each turn laid over those it lasted; a timing counts for both turns, a time before the first one kept is not counted. By kind of job, a turn that names more than one kind of work counts as "Several in one" (`turns::several`), those from before too, or a build's time would seem the pictures' (the owner's yes, the same day). The page is one sheet: no list on its left scrolls by itself, or it would keep the wheel; those done that don't fit stand at its end.

**The sessions' cards stay where they are** (`pages/sessions.rs`) for as long as their page is shown (the owner, 2026-12-23: "I often am reading one card just for it to move away from my view"): each keeps its column, its rank and the height it had, one whose session has stopped keeps its place, a new one goes under the shortest column. They are laid out anew, those at work first, when the page is opened again or the window put away and back. A card's bar has a piece a step.

**It renews itself while it is open** (`renew.rs`; the owner, 2026-12-23): its own file looked at every 2 s, a new version opens where it stands, at the same page, hidden till it has something to show; only then does the old one close, so one that falls takes nothing away. It waits while something is being written, and while the window is partly covered without the keys, or it would come over what is in front: `a_new_version_is_told_of_once_it_is_whole`, `the_new_one_shows_what_the_old_one_did_where_it_was`, `nothing_being_written_is_lost`.

**What it is handed** (`handed.rs`): files dropped or copied, a picture copied (a screenshot), a file chosen in Windows' own window. They go to the ticket being written, else to the one opened, else begin a new one. A ticket is written, its files copied and its pictures read small (`pictures.rs`) in threads beside: a long video never holds the window. What was being written stays until it is on the disk.

**What it opens** (`opens.rs`): the game and the Ascended Editor of `rust-conversion`, where every finished piece goes, by that branch's own `tools/dev.ps1`, as the launcher does and under the same names, so each knows what the other opened. The game asks for its turn first, as from the launcher (the owner, 2026-12-23: "keeping both slots frozen until I close it"): the sessions' jobs that run end, then none starts until that window is closed ([WORKFLOW](../../../docs/WORKFLOW.md), 1): `the_owner_s_own_game_is_told_as_theirs`. It builds again first what is behind. One open already comes to the front.

## What is modular

- **A page**: a file in `pages/`, a name in `PAGES`.
- **Something read**: a file in `read/`, with its own `Reading` that keeps the marks of its files; its beat in `reader.rs`; its words in `view.rs`.
- **Something told**: an option in [scripts/tell.mjs](../../../scripts/tell.mjs), its line read in `read/told.rs`.
- **Something a ticket can be**: `State` and `Kind` in `read/issues.rs`, the same names in [scripts/issue.mjs](../../../scripts/issue.mjs), the buttons in `pages/issues.rs`.
- **Something opened**: a line of `opens::ALL`, its icon in `pages/openers.rs`.

## What must hold

- A rule of the turns is the turns' script's own: `the_rules_of_the_turns_are_the_scripts_own`; the line is in the order it will start: `the_line_is_in_the_order_it_is_to_start`; how long one usually takes comes from those before it, or is not told: `how_long_a_turn_usually_takes_comes_from_those_before_it_or_is_not_told`; a turn kept for an open copy says so, reckoned from others kept; the bar fills up to the time as it is written, all of it only once that is reached (`clock::near`); a command is said in plain words: `a_command_is_told_in_plain_words_the_sessions_own_first`.
- A session's list is followed as it changes, from its own calls alone: `a_task_list_follows_the_calls_that_change_it`, `only_a_sessions_own_calls_count_not_the_same_words_elsewhere`; a long record is read from its end: `a_long_record_is_read_from_its_end_to_its_last_list`; a question stands until the owner speaks: `a_record_is_followed_as_it_grows_and_a_question_stands_till_the_owner_speaks`.
- Bugs, branches and commits are the Rust game's alone: `the_bugs_are_the_rust_games_own_with_where_each_stands`, `git_tells_the_commits_and_the_branches_of_the_rust_game_alone`; what was put off and what is aimed at come from their pages: `what_was_put_off_and_what_is_aimed_at_are_read_from_their_pages`.
- A branch stands by what was committed, handed over and merged: `a_branch_stands_by_what_was_committed_handed_over_and_merged`, `a_piece_is_handed_over_to_the_session_that_merges_or_did_before`; what a merge brought is told of it alone: `what_each_merge_brought_is_told_of_it_alone`; folders and files as git says them: `the_folder_of_each_branch_and_the_files_written_there_are_gits_own`; no line crosses another: `no_branch_crosses_another_on_its_way_to_the_trunk`.
- A plan is what its pages say, phase by phase: `a_plan_is_read_from_the_pages_its_row_links_each_phase_as_they_say_it_stands`; each one named has its phases on the page it links: `every_plan_named_in_the_docs_has_its_phases`; whose it is comes from them too, and from nothing else: `whose_a_plan_is_comes_from_the_docs_alone`, `a_plan_names_the_sessions_it_is_given_to_those_at_work_first`; a session outside the Rust game's folders is known once it is named: `a_session_elsewhere_is_told_of_once_it_is_named`; `files_asked_of_git_together_come_apart_by_their_lengths`.
- The "?" says what concerns the page shown, short enough to hold in a tip: `what_a_page_says_of_itself_is_short`.
- A run is read as it is written, a line cut short waiting for its end: `a_run_of_the_game_is_read_from_its_log_as_it_is_written`; one goes on until it says nothing more: `a_run_goes_on_until_it_says_nothing_more`; a late frame is told by the part that made it: `a_late_frame_is_told_by_the_part_that_made_it`; a pass added to the game's frame needs its words here: `every_pass_of_a_frame_has_plain_words`.
- The stutters are told by the slowest frames, and what is not known is not told: `the_slowest_frames_tell_of_the_stutters`; runs together weigh the frames each drew: `the_runs_of_a_time_are_told_together`; a rate has the owner's own colours: `a_rate_has_its_colour`; another time picked is told at once: `what_is_asked_for_is_said_at_the_next_look`. A run outlives its checkout: `a_run_of_the_game_is_read_from_its_log_as_it_is_written`.
- One plan is pinned at a time: `one_plan_is_pinned_at_a_time`; the first page shows it, else the one followed: `the_first_page_shows_the_plan_pinned_else_the_one_followed`.
- What is told changes the plan as it was brought: `what_is_told_changes_the_plan_as_brought`.
- What stops a session waits first: `what_stops_a_session_waits_first_then_questions_then_things_to_try_then_the_stopped`; a session is at work, in line or quiet by what it does: `a_session_is_at_work_in_line_or_quiet_by_what_it_does`; a turn is told of the session that calls itself so, never of the one whose folder it was asked from: `a_turn_is_told_of_the_session_that_calls_itself_so`; the line's order is the script's own: `the_line_is_in_the_order_it_is_to_start`, `pictures_are_spread_and_the_overview_s_merge_goes_first`; how long a turn takes is reckoned from those like it before, and from that how long is left before those in line start ("~2 min left"): `how_long_a_turn_usually_takes_comes_from_those_before_it_or_is_not_told`, `those_in_line_should_start_as_those_before_them_end`; what a timing in line means for the others is said: `a_timing_that_waits_says_whether_others_still_start`, `a_timing_waits_for_the_open_copies_and_the_others_go_on`, `a_second_copy_waits_for_the_first_to_be_closed`; what the computer did while a turn ran is told where it was kept: `a_finished_turn_tells_what_the_computer_did_meanwhile`, `a_finished_turn_says_what_the_computer_did_meanwhile`; its card stays in its place while the page is shown: `a_session_s_card_stays_where_it_is_while_its_page_is_shown`.
- Nothing done, nothing changes on the screen within a minute: `nothing_changes_within_a_minute_when_nothing_was_done`. What it opens is the newest finished one, by its own runner, and known when open: `what_is_opened_is_the_newest_finished_one_by_its_own_runner_and_known_when_open`. The turns looked back on add up: `the_turns_looked_back_on_add_up`, `the_turns_of_a_month_are_kept_as_they_are_added`; their page goes down as one: `the_turns_page_goes_down_as_one`.
- A ticket keeps all that was said and handed, whoever writes it, and no number is given twice: `a_ticket_is_opened_with_its_files_answered_and_closed`, `numbers_go_up_and_what_cannot_be_copied_is_told`, `a_session_s_lines_are_read_as_ours`; those of the docs become some once, as they stand: `the_bugs_of_the_docs_become_tickets_once_each_as_it_stands`; one to review waits for the owner, many in one line, and stands for the bug it was made from: `a_ticket_to_review_waits_for_the_owner_and_stands_for_the_bug_it_was_made_from`; its session is told what the owner did: `a_session_is_told_what_the_owner_did`, `what_the_owner_does_is_told_to_whom_it_concerns`.
- What is handed reaches the right ticket, whole: `what_is_dropped_goes_to_the_ticket_written_or_opened_else_begins_one`, `the_files_copied_are_read_as_windows_lists_them`, `a_picture_copied_becomes_a_file_with_its_colours`; the games' logs are listed by their checkout: `the_games_logs_are_listed_the_newest_first_each_by_its_checkout`.
- What takes the most of the computer is told by program: `what_takes_the_most_is_told_by_program_the_busiest_first`.
- Each page is drawn full or empty: `every_page_is_drawn_with_everything_or_with_nothing_to_show`; its tab opens it from every other, in a window and over the whole screen: `each_page_is_opened_by_its_tab_from_every_other`; a rectangle fills its own pixels: `a_rectangle_fills_its_own_pixels_and_no_other`. Texts are cut where their details begin: `a_long_text_is_cut_where_its_details_begin_never_inside_a_bracket`, `a_title_and_a_report_are_cut_to_plain_words`; hours are said as here: `a_time_is_said_as_it_is_here`, `how_long_is_said_by_the_minute`.
- Its edges size it: `the_edges_and_the_cut_corners_size_the_window_and_its_middle_does_not`; its corners are clear pixels, never a region: `the_cut_corners_are_clear_and_the_window_is_never_given_a_region`. Its shortcut's file holds each size: `the_file_says_where_each_size_is`.

## Why so

The page it takes after, [scripts/turnBoard.mjs](../../../scripts/turnBoard.mjs) in a window of Edge's, was measured first, on the same screen: 8 to 16 processes, 431 to 564 MB of their own, 10 s of processor in its first 12 s and as much again in the next 30, and 101 MB more for its server. So a program of its own, in the Rust that is there already, with the game's own look and letters.
winsafe (MIT) asks Windows what `std` has no word for, with no unsafe code of ours; softbuffer (MIT or Apache) shows the pixels; memchr (MIT or Unlicense) finds the lines that matter in a record; sysinfo (MIT) tells what each program takes, nvml-wrapper (MIT or Apache) asks the graphics card's driver, image (MIT or Apache) reads a ticket's pictures. They are in no program that ships.
Tickets are files, not lines of [BUGS](../../../docs/BUGS.md): that page is in the repository, which is public, and a picture, a video or a log of the owner's is not to be. Those of that page became tickets on 2026-12-23 (the owner: "have current bug issues converted to tickets (rust only)"), each under its heading, mended ones to review; one written there since, by a branch from before, is shown beside them till it is one too.

## Cost

Set first, then measured on the owner's computer (16 threads, 2560 by 1440), 2026-12-23, sessions at work and a game open beside it:

| | Aimed at | Measured |
|---|---|---|
| put away, or covered | under 0.01 % of the processor | 0.004 % (31 ms in 55 s) |
| seen, at rest | under 0.05 % | 0.03 to 0.04 %, by the page; the first version, without the computer watched, 0.01 % |
| the turns' page, the computer live on it | under 0.3 % | 0.18 % |
| the telemetry's page | under 0.1 % | 0.05 % |
| the mouse moved over it without a stop | not set | 0.5 %, 8 % of one thread |
| memory of its own | under 60 MB | 32 MB put away, 39 to 45 seen |
| on the graphics card | none | none |
| one picture, 2560 by 1440 | under 30 ms | 19 ms, the first 38 |
| from its start to all there is to know on the screen | under 1 s | 0.8 s |
| its program | under 10 MB | 8.1 MB |

A look: 0.7 ms the turns, 3.4 with the sessions, 15 with all. git is a program started by it, counted apart, only once its own files moved. For Claude: nothing is written to keep it current but the lines of what nothing else says.

## State

Works on Windows, opened by its shortcut. The page in a browser and the two boards kept on claude.ai are stopped (the owner, 2026-12-23: "Yes, stop them"), kept as they were; there is no page for a phone ("no phone version to do").
