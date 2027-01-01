# Jobs

## Job

Work done beside the frame, on all of the computer's threads but a few, the most needed first; and a loop shared out that the caller waits for.
**Not its job**: what is worth making ([caches](caches.md)), the card's work ([the frame list](frame-list.md)).

## Owns

- `base/src/jobs.rs`
- `base/src/late.rs`

**Door**: `Pool` (`ask`, `asker`, `asker_for`, `each`, `help`, `lend`, `rest`; `all_hands`, `hands_but`, `at_work`, `hands`; `worked`, `worked_by`; `lives`: its threads started by another, a `Life` each; `in_a_page`: how many a page's), `left` and `found` (a life handed to a thread that shares the memory and nothing else), `Worked`, `Need`, `Asked`, `State`, `Wanted`; `Hand` (`ask`, `take`, `stop`), `At`; `frames_here`; `Late` (`of`, `frame`) and its `Frame`, over as it is let go of; `NAMED` (what its threads' names begin with).

Door sum: `89e62144`

## In and out

`ask` takes a need and a function, gives an `Asked` to look in each frame (`take`: waiting, done, failed). `each` runs a loop on the pool and the calling thread together. A `Hand` does one kind of work again and again in a room of its own: told in it (`ask`), its answer taken from it (`take`), no memory asked. Where there are no threads (a page), `help` does some jobs on the caller's, `lend` so many ms of them; `rest`, a moment given to them: slept where there are threads, spent on them where there are none.

## How it is built

Four lines, one a need: `ThisFrame`, `UnderTheFeet`, `Ahead`, `Idle`. A thread free takes the first of the first. A job that asks for others has the pool's `asker`: the same threads, none ended as it is let go of. An `Asked` dropped is not wanted any more: not begun, it is skipped; begun, `Wanted::still` tells it to stop.

A job's own loops go by `asker_for` (its need): `each` of that one shares them out behind what is needed more, with half the threads at most while one plays, the rest left to the frame's own loops. It never waits for a share nobody came to: a share come to late finds its loop shut (`Door`).

As many threads always work as there are whole cores, less two. The rest, up to all that run at once on them less two, sleep but while `all_hands` is asked for: behind a loading screen, whose frames cost nothing (`Flown::new_told`, `settle_anew`, `settled`). In a page they work but for one to each shader still being compiled, which takes a thread of the computer too (`hands_but`, `opening.rs`).

A frame late by 40 ms (`Late::frame`, open while the window makes one) has the threads that go after all else go before it, till the frame ends: one kept off
the processor by another program, a lock of Windows' or ours in its hand, keeps the frame's thread waiting for seconds else.
The frame's own thread goes a step before the rest (`frames_here`).

How long its jobs took is told by where in the code each was asked (`worked_by`): what a load's table is made of ([a world's load](a-worlds-load.md)).

## What is modular

A long job asks `still` between its pieces. A new need: a line of its own, only if one truly waits for another.

## What must hold

- A job answers, or says it failed; a fault in one stops no other: `jobs_answer_or_say_they_failed`.
- One that falls is told in the log by where it was asked, each time there are twice as many, and counted (`Worked::fell`, `Pool::fell`): `jobs_answer_or_say_they_failed`.
- The most needed goes first, the unwanted not at all: `the_most_needed_first_and_the_unwanted_not_at_all`.
- A job may ask for others: `a_job_may_ask_for_others`.
- A hand works again and again, and goes on after a fault: `a_hand_works_again_and_again`.
- A job's loop is shared out too, each of its steps done once, and waits for no other job: `a_job_s_loop_is_shared_out_and_waits_for_nobody_else`.
- However many loops a job has, its shares never fill a line that other jobs are asked in: `a_job_s_loops_leave_room_for_other_jobs`.
- A loop is shared out, each of its steps done once: `a_loop_is_shared_out`.
- The other threads work while all hands are asked for, and no longer: `all_hands_work_only_while_they_are_asked_for`.
- Its threads go first while a frame is late, and after all else again once it is over: `its_threads_go_first_while_a_frame_is_late_and_last_again_after`.
- Its jobs' times are told by where they were asked: `its_jobs_times_are_told_by_where_they_were_asked`.

## Why so

Ours, some 200 lines, in place of rayon: that one has no needs and no dropping, and takes every thread. crossbeam-queue (MIT or Apache): its lines take and give without a lock. On Windows its threads go after all else on the computer, so that it stays
usable while a world is made.

## Cost

Not timed. Asking for a job asks the computer for memory (its box): done as a place loads. A frame's own work goes by `each`, which asks for none (`ThisFrame` is its need). What is made while one plays goes by a `Hand`: [something kept](../recipes/something-kept-by-place.md).

## State

Works. Programs are made on it, files read. In a page (2026-12-21, [the page](the-page.md)): none of its own threads, `for_this_computer` gives one with none; its jobs done by who waits and 6 ms a frame.
