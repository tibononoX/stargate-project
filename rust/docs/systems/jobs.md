# Jobs

## Job

Work done beside the frame, on all of the computer's threads but a few, the most needed first; and a loop shared out that the caller waits for.
**Not its job**: what is worth making ([caches](caches.md)), the card's work ([the frame list](frame-list.md)).

## Owns

- `base/src/jobs.rs`

**Door**: `Pool` (`ask`, `each`, `help`), `Need`, `Asked`, `State`, `Wanted`; `Hand` (`ask`, `take`, `stop`), `At`.

Door sum: `781f4944`

## In and out

`ask` takes a need and a function, gives an `Asked` to look in each frame (`take`: waiting, done, failed). `each` runs a loop on the pool and the calling thread together. A `Hand` does one kind of work again and again in a room of its own: told in it (`ask`), its answer taken from it (`take`), no memory asked. Where there are no threads (a page), `help` does some jobs on the caller's.

## How it is built

Four lines, one a need: `ThisFrame`, `UnderTheFeet`, `Ahead`, `Idle`. A thread free takes the first of the first. An `Asked` dropped is not wanted any more: not begun, it is skipped; begun, `Wanted::still` tells it to stop.

## What is modular

A long job asks `still` between its pieces. A new need: a line of its own, only if one truly waits for another.

## What must hold

- A job answers, or says it failed; a fault in one stops no other: `jobs_answer_or_say_they_failed`.
- The most needed goes first, the unwanted not at all: `the_most_needed_first_and_the_unwanted_not_at_all`.
- A hand works again and again, and goes on after a fault: `a_hand_works_again_and_again`.
- A loop is shared out, each of its steps done once: `a_loop_is_shared_out`.

## Why so

Ours, some 200 lines, in place of rayon: that one has no needs and no dropping, and takes every thread. crossbeam-queue (MIT or Apache): its lines take and give without a lock. On Windows its threads go after all else on the computer, so that it stays
usable while a world is made.

## Cost

Not timed. Asking for a job asks the computer for memory (its box): done as a place loads. A frame's own work goes by `each`, which asks for none (`ThisFrame` is its need). What is made while one plays goes by a `Hand`: [something kept](../recipes/something-kept-by-place.md).

## State

Works. Programs are made on it, files read. In a page (2026-12-21, [the page](the-page.md)): none of its own threads, `for_this_computer` gives one with none; its jobs done by who waits and 6 ms a frame.
