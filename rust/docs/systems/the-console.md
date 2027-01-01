# The console

## Job

A line at the bottom of the screen where the player types a command (the owner, 2027-01-01: "Can we have an in-game "console" to input commands", then "those commands could tie up well with the DG we have for testing purposes"): another world, the hour, the gate dialled, dev mode on or off. Its commands are read and done here alone, for it and for [a copy driven](a-copy-driven.md).
**Not its job**: what needs a hand or a file (the driving tool's orders, in our own builds alone); what each command changes (its own system's). Its plan: [the console](../../../docs/rust-plan/36-the-console.md).

## Owns

- `ui/src/console.rs`
- `desk/src/commands/mod.rs`
- `desk/src/commands/words.rs`
- `desk/src/commands/done.rs`
- `desk/src/commands/fits.rs`
- `desk/src/commands/named.rs`
- `desk/src/commands/be.rs`, `desk/src/commands/skies.rs`, `desk/src/commands/dial.rs`
- `desk/src/window/commanding.rs`
- `desk/src/driven/typed.rs`

**Door**: `desk::commands` (`Command`, `line`, `read`, `Doer`, `lands`, `TOLD`, `fits`; `be::sat_at_once`); `ui::console` (`Console`: `is_open`, `wants`, `told`, `answered`, `shut`; `Fit`); `Asked::typed`; `driven::Typed`.

Door sum: `96884384`

## In and out

In: the keys and what they type, while it is open (`Console::keys`); the world one is on. Out: a line given (`Asked::typed`); the world changed; an answer, over the line.

## How it is built

**The line** (`ui/src/console.rs`) knows no command. Its key (`controls::CONSOLE`, the key left of 1 at first, by its place) opens it over play alone; open, it takes every key, and play hears none (`Screens::holds`). Each time the line changes it asks what fits (`wants`), and is told (`told`). Tab writes what is certain of it (`completes`), then goes through those left (`takes`, `moves`: `wants` is silent meanwhile, or the list would be lost); the rest is told in grey (`rest`), the arrows bring back the lines given before that begin so (`goes`), what was answered stays over it, and a few seconds more once it is shut.

**A command** (`commands`) is a line read whole (`line`), then asked each frame till it is done (`Doer::does`): a world opened, a gate that dials take many. It fakes no key and touches no file, so a player's build has them all. What fits (`fits`) is only what can be done where one is: no `dial` without a gate, no `land` on foot; after the word, the names that are there: the address book's worlds, the seats, the bodies of the sky, each with what the game says of it. Compared bare (`ui::console::bare`), by the name, its words, then its code (`named::code`: P4X-636 is Velona), then anywhere in it. Where the driving tool is built its orders are offered too (`driven::offered`, read from its help).

**One set for both** (`driven/orders.rs`): what is no order of the driving tool's own is read as a command (`Order::Does`). `dial "Chulak"` and `land` are done by hand there, as a player would; with `at once` after them, by the command. And where the driving tool is built, a line that is no command is read as one of its orders (`driven/typed.rs`, `App::ordered`): the console shuts, and the order presses its keys beside its player's own hands.

**Dev mode** (`Running::dev_turned`): the developer's panel (F3) and the keys that are its own (F2, F4, F7 to F10, F12, PageUp, PageDown) do nothing until `ui.dev.1` is set: always in our builds and on the admins' page, else by `dev on`, kept in the settings (`Interface::dev`).

## What is modular

- **A command**: its case in `Command`, in `read`, in `Doer::does`, its line in `TOLD`; what may come after it, in `fits::after`; whether it can be done where one is, in `fits::there`.

## What must hold

- Each command read as it is typed, each told: `a_line_typed_is_read_as_it_is_written`, `each_command_is_told_as_it_is_typed`; one that is none says why: `what_is_no_command_says_why`.
- Its key types nothing, and open, play hears no key: `its_key_opens_and_shuts_it_and_types_nothing`, `while_one_types_in_the_console_play_hears_nothing`.
- The lines given come back: `the_lines_given_come_back_by_the_arrows`; the likeliest first: `what_begins_as_it_is_typed_comes_first`, a world by its code: `a_worlds_code_finds_it`.
- Tab: `tab_writes_what_is_certain`, `tab_goes_through_those_that_are_left`, `tab_waits_for_what_fits_the_line_as_it_is`, `a_long_list_follows_the_one_gone_to`; the grey: `the_rest_in_grey_is_taken_by_the_right_arrow`.
- A gate dialled by itself opens where it was asked: `what_is_told_next_opens_the_gate_there`.
- Dev mode kept, and not a player's until they ask: `dev_mode_is_kept_once_it_is_turned_on`.

## Why so

In a run's log, a command by its name alone, never what was typed (`Commanding::reads`). Where one is goes there as often as the build has it, never as dev mode has it (`telling.rs` `logged`): a player who turns it on tells no more than another.

Before any playing together it is to be locked there: one player's `hour` would be everybody's ([playing together](../../../docs/rust-plan/23-playing-together.md)).

## Cost

Nothing while it is shut. Open, what fits is looked for only as the line changes.

## State

Works in the game, the page the same. Not in the Ascended Editor, which has the commands by its orders alone.
