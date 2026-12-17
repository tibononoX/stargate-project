# Profiler

## Job

What took time, where and when: always kept, told when a frame is late or on a key.
**Not its job**: the card's passes, which tell their own times ([the frame list](frame-list.md)); benches ([benches and pictures](benches-and-pictures.md)).

## Owns

- `base/src/profile.rs`

**Door**: `Profiler` (`span`, `note`, `told`, `since`, `turn`), `Lane`, `Span`.

Door sum: `652eb984`

## In and out

`span` opens a stretch, closed as it goes out of use; `note` takes one measured elsewhere. `told`: a late frame's, the longest first. Any thread writes, none waits.

## How it is built

A ring of so many, each entry four words written apart; a reader may see one half written, never a wrong name (a name is one word). Off, a span costs a look at a flag.

## What is modular

A stretch to time: one line, its name written in place.

## What must hold

- The last things are kept, and off it keeps nothing: `the_last_things_are_kept_and_off_costs_nothing`.

## Why so

Ours, 100 lines, in place of Tracy: no program apart to open, and it ships. web-time (MIT or Apache) is the standard clock, that also runs in a page.

## Cost

Some 50 ns a stretch, on.

## State

Works, on the console: a frame over 100 ms tells what ran in it; P the last 20 ms, and the card's times of the last frame it answered for. Its stretches today: another card, files and programs, the screen's picture, drawn. Jobs are not told yet.
