# Crash reports

## Job

What a run knew when it failed, left in a file on the player's own computer, and the game opened again where it was. **Nothing is sent anywhere.**
**Not its job**: what took time ([profiler](profiler.md)); a lost card met and made again ([the window and the devices](window-and-devices.md)): only one that does not come back is a fault.

## Owns

- `base/src/report.rs`
- `desk/src/reports.rs`
- `desk/tests/reports.rs`

**Door**: `base::report`: `Black` (`new`, `fact`, `passes`, `was`, `pass`, `say`, `report`, `told_once`, `facts`, `ran`), `Was`, `hidden`, `said`; `desk::reports`: `Reports` (`ended_well`, whether the last run did, asked before `start`; `start`, `card`, `watch`, `at`, `plays`: how long it has been played, `write`, `failed`, `ended`, `folder`, `hide`, what is taken out of every line; `faults`, what failed since it was last asked), `read`, `Where`, `now`, `stamp`; told: `--logs`, `--from-report`, `--fault`.

Door sum: `0c9eef9a`

## In and out

In, as a run goes: a fact when it changes (`fact`: its world, its card, its settings, what one is doing); each frame where the eye is and its world's time (`was`) and the pass being drawn (`pass`, by `Scene::draw`); a line of log from any thread (`say`). Out: `logs/fault-<ms>.txt`, lines of `name: what`, then the log's last 256 lines, then, of a panic, the way the program had gone to it.
`desk --from-report=<file>` reads its world, its gate if one was said, its eye and its moment, and starts there. `--logs=<folder>` puts them elsewhere than `logs/`.

## How it is built

- **The black box** (`Black`) is filled without memory and without a lock, so that a frame may: numbers in atomics, a line of log written eight bytes a word into a ring of fixed size, cut at 120 bytes where a letter ends. A fact said asks for memory: never in a frame.
- **A panic on any thread**: a hook, set at the start, writes the report, after the one that was there has spoken. A job's panic is met by the pool and the run goes on: its report is written all the same, the first of a run alone. But not one that fails in wgpu with a card since lost, or up to 20 s after another was had: nobody waits for it, it is a line of log (`of_a_lost_card`, by `Card::lost_flag`; ticket 239).
- **An error that ends the run** once it has had a card (`failed`): a card lost that did not come back, a world never made. Before a card, it is a wrong word on the command line: no report.
- **A run that ends without a word** (the card's driver, the power): `logs/running.txt` holds what the run knows, written again every 5 s by a thread of its own, taken away at a good end. A start that finds one says so, with where its report is; if it wrote none, what it last knew becomes one (`fault-<ms>-not-ended.txt`). Played for a minute or more (its fact `played`), it is as good as ended well for the save, which is gone on with: the power, or Windows shut with it open, is no fault of the place one was in; stopped sooner, that place may be why, and one begins by one's gate (`ended_well`; ticket 244).
- **Nobody's name**: the player's, the computer's and the folders that hold them are taken out of every line (`hidden`), whatever their letters' case, the panic's own text and its trace too; a name of one or two letters where it is a word by itself. In a player's copy the folders they chose for the game and its files too.
- **The run's own log has it** ([profiler](profiler.md)): the report's whole text, and one line of each job that fails after the first, whose report alone is written (`faults`).
- The last ten are kept.

## What is modular

A fact more: `black.fact("name", …)` where it changes; it is in the report by itself. What `--from-report` takes of one: `reports::read`, `Where`.

## What must hold

- A report tells what was said, the log's last lines, the oldest first: `a_report_tells_what_was_said`.
- A long line is cut where a letter ends: `a_long_line_is_cut_where_a_letter_ends`.
- What is to be hidden is gone: `what_is_to_be_hidden_is_gone`.
- A fault made on purpose on the main thread, in a job of the pool's, and a card lost for good: the file is there, whole, with nobody's name in it; it opens the same world, eye and moment, and the same picture; the next start says a run did not end well: `a_fault_leaves_its_report`.
- What was at work with a lost card writes none, a job or a frame: `a_job_at_work_with_a_lost_card_is_no_fault`.
- Cut short after a long play, the next start goes on from the save; within its first minute, not: `a_visit_that_stops_says_nothing_of_the_save`.
- The last ten are kept: `the_oldest_reports_go`.
- A frame still asks for no memory with its passes told: `a_frame_asks_for_no_memory`.

## Why so

- The hook is the one thing every thread shares that is not handed down: it holds the reports by an `Arc`, no global of ours.
- The file of a run in progress is written by a thread and not by a job: it must go on though the pool is stuck, and a frame may ask the pool for nothing that asks for memory.
- Text, not a binary dump: a player can read what leaves their computer if they choose to send it, and nothing is needed to open it.
- The eye is kept as it is held (the way to it from the world's middle), not as `--from` has it: it reads back to the same place to the last bit.

## Cost

A frame: seven numbers stored, and one a pass. A line of log: some 20 words stored. The file of a run in progress: some 3 KB every 5 s, off the frame's thread.

## State

Works on Windows 10, by Direct3D 12 (2026-12-20). The trace names functions only where the build keeps their names. Not tried: a card lost by its driver and not on purpose; a start from a report far from the gate, where the way one looked may have turned with the land. The log has few lines yet: the window says its frames each second, a card lost, a world drawn; each system says its own as it is moved.
