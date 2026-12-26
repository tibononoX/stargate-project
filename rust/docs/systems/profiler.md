# Profiler

## Job

What took time, where and when: always kept, told when a frame is late or on a key; and what a run's frames took all along it, left in a log of its own.
**Not its job**: the card's passes, which tell their own times ([the frame list](frame-list.md)); benches ([benches and pictures](benches-and-pictures.md)).

## Owns

- `base/src/profile.rs`
- `base/src/aside.rs`
- `desk/src/telemetry.rs`

**Door**: `base::profile`: `Profiler` (`span`, `note`, `told`, `since`, `turn`), `Lane`, `Span`; `desk::telemetry`: `Telemetry` (`open`, `frame`, `late`, `said`, `told`, `here`: where one is, as `--resume` keeps it, with a mark of the player's; `run`: its log's name and when it began), `Place`, `works`, `waits`.

Door sum: `9de617fe`

## In and out

`span` opens a stretch, closed as it goes out of use; `note` takes one measured elsewhere. `told`: a late frame's, the longest first. Any thread writes, none waits.

**A run's telemetry** (the owner, 2026-12-23: "fed directly by the game logs if possible, showing performances details"): `logs/runs/<ms>.jsonl`, in the reports' folder ([crash reports](crash-reports.md)), a line of JSON for each thing, `t` its second. First what the run is (`facts`: its build, world, settings, card, driver; `size`; `who`); `first`, its first picture of the world; then every two seconds its `frames`, `for` how long, the `longest`, how many of them took each time (`times`: `[ms, frames]`, a tenth of a ms apart up to 100 ms, a ms up to 2 s: what an average hides is in the slowest of them), how many were on the screen for one of its refreshes, for two, up to eight and more (`seen`: the same number for all is a smooth picture; [in step](window-and-devices.md)), where one is (`world`, `high`, `foot`), each pass of the `card` and each stretch of the processor's (`cpu`; with how far a frame's is from its mean, as a rule) in the mean frame, ms, what the processor works and waits in it (`work`, `wait`), the memory held of how much, bytes (`ram`, `vram`); as they happen, a `late` frame and what ran in it, a card lost (`said`); in a development build, twice a second, `here`: all that `--resume` keeps of where one is, its clock and the jumper's place with it, for `--from-run=<run>:<second>` to start there; with it a `mark` of the player's (F12) and its `spot`; `end`, where it ends well. The last twenty are kept. It stays on the player's computer. The owner's overview shows them ([the overview](the-overview.md)). Of the window's runs alone. The card's times in it are not what its work costs: a card kept waiting by the player's limit, or by the processor, slows its own clock (the same place 17 to 19 ms in a run held at 45 frames a second by the processor, 7 to 8 at 60, 2026-12-25); what a pass costs is told by `--time`.

## How it is built

A ring of so many, each entry four words written apart; a reader may see one half written, never a wrong name (a name is one word). Off, a span costs a look at a flag. The telemetry sums what the profiler and the card tell each half second, where the title is told; each frame's time is counted in a table kept from the start; its lines are written by a thread of its own, which asks Windows for the memory held: no frame waits for the disk.

**What a run prints as it plays is printed by a thread of its own** (`aside.rs`: `said`, `all_said` as it ends): the console may keep a line waiting for tens of ms, and the frame after each late frame waited for that one's own report, late in its turn (2026-12-25: 99 ms in a mean of 21 such, 9 in the others).

## What is modular

A stretch to time: one line, its name written in place; the telemetry has it by itself.

## What must hold

- What is said is printed in its order, all of it before the run ends: `a_frame_never_waits_for_the_console`.
- The last things are kept, and off it keeps nothing: `the_last_things_are_kept_and_off_costs_nothing`.
- A run leaves what its frames took, the oldest runs going: `a_run_leaves_what_its_frames_took`.

## Why so

Ours, 100 lines, in place of Tracy: no program apart to open, and it ships. web-time (MIT or Apache) is the standard clock, that also runs in a page.

## Cost

Some 50 ns a stretch, on. The telemetry: a line of some 1.5 KB every two seconds.

## State

Works, on the console: a frame over 100 ms tells what ran in it; P the last 20 ms, and the card's times of the last frame it answered for. Its stretches today: another card, files and programs, the screen's picture, drawn. Jobs are not told yet.
