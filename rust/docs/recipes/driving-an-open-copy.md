# Driving an open copy

One copy of the game or of the Ascended Editor, opened once and given orders: its pages turned, its world walked, pictures of each step, with no new start between them. What it is made of: [a copy driven](../systems/a-copy-driven.md). It is how every check in the game is made (the owner, 2026-12-23; [the workflow](../../../docs/WORKFLOW.md), 5).

1. Build it, in a turn (docs/WORKFLOW.md): `cargo build --profile live -p desk` (or `-p ascended`), in your own `CARGO_TARGET_DIR`.
2. Open it, in a turn, from `rust/`: `node ../scripts/turn.mjs --who=<short name> --for="<what for>" -- node tools/drive.mjs <folder> --open=<its .exe> --world=3000 --who="<your session>"`, any of its options after. It comes back once its world is in; the copy stays open, and keeps the turn until it is closed. The folder is yours, one a copy; what the copy prints is in its `log.txt`. It opens none while another session times something. Its window stands behind the others and hears no hand but yours: the owner goes on working.
3. Give it orders, each in quotes, done in turn: `node tools/drive.mjs <folder> 'wait settled' screen 'shot a.png'`. The answer tells each one, how long it took, what it says and what it changed (`the ramp: going down`): read it before you take a picture to find out. The first that cannot be done stops the rest: the answer then says why and where one is, and a picture of it is in `wrong.png`. Many at once, a line each: `node tools/drive.mjs <folder> < orders.txt`.
4. Close it as soon as you have done with it: `node tools/drive.mjs <folder> close`. Until then one session less can build; soon when an answer ends with "in line for a turn" or "waits to time something", at once when with "has begun a timing": two programs open and both sets of figures are wrong. Orders to an open copy take no turn.

The orders, all of them: `--help` of either program ends with them (`desk/src/driven/orders.rs`, `HELP`).

- **By goal first, by keys only for what has no order of its own.** From wherever one stands: `sit "the pilot's seat"` lowers the ramp, opens the door, goes aboard and sits; `use "the ramp"` (`"the door"`, a seat, `"the DHD"`, whose book it opens) goes there if it is not in reach, makes sure F acts on that very thing, presses, waits till it is done; `walk "the DHD"` (`"the ramp"`, `"the gate"`) goes round what stands in the way; `power on`, `leave`. Each is done when its effect is there, or says why not and what is in the way. To the pilot's seat, powered, lifted off and seen, one command: `node tools/drive.mjs <folder> "sit \"the pilot's seat\"" 'power on' 'key Space 3' 'shot up.png'`. (The jumper boarded by keys: only to try the walk, the ramp or the seats themselves.)
- **Ask in words, not by pictures**: `here` tells where one is, what F would do now (or how far off what one looks at is), the seat one is in, the jumper's ramp, door and power, how far the gate, its DHD and the jumper are and how much to turn to face them. `here all` adds the frames' figures, the clock, the speeds. No `grep` is needed: `screen "Saved"` gives the lines with that word alone.
- **Look first**: `screen` tells the same, what is still waited for, each control by its name, its value and where it is, then the words. Name a control as it is told there: `click "Page"`; the second of two, `click "Seed" 2`; by its row, `click "Seed ›"`. The name as written comes before one that differs by its capitals. One out of sight is scrolled to.
- **A dropdown**: `pick "Page" "Cacti"`. **A bar**: `set "Height" 2.5` (its figure, a length in m) or `set "Height" 40%`. **A box**: `click`.
- **Wait for what you need, not for seconds**: `wait settled` (all is in round the eye), `wait "Saved"`, `wait "the ramp" down` (any state `here` or an answer names).
- **In the world**: the view is clicked by itself when the mouse is to turn it, no menu open; `turn 40 -5` right and up, degrees, exact; `key W 3` three seconds forward; `face "DHD"` turns to it ("gate", "jumper", "the ramp", a seat as well).
- **Dialling**: `use "the DHD"` walks to it and opens its address book; a world picked there (`click "Alaris"`) lights the next key to press. Then `hold F` (the mouse freed, the view leaning after it: the pointer is kept on what it was sent to), `click "next"` once a sign, `click "DHD dome"`, `release F`. Any key by its sign: `click "DHD a"`, `click "DHD A"`.
- **Pictures**: `shot a.png`, or `shot a.png view` for the view alone, in the folder. Several: after the last, `sheet all.png` lays those taken since the last sheet side by side, small, each with its name: look at that one.
- **In the editor**: a tab first, from the menu it is in (`click "Families"`, `wait 0.4`, `click "Nature Viewer"`), then what is on it (`pick "Page" "Cacti"`, `pick "Form" "Cholla"`): a control of a tab behind another is not on the screen. A name's beginning is enough where only one thing begins so.
- **A thing Saved**, or a file under `rust/saved/`, while it is open: `wait settled` waits for the world made again from it.

A driven copy is silent, always (the owner, 2026-12-23: "Sound should be disabled in a driven copy"): nothing turns its sound on.

Not for a timing: a driven copy rests at ten frames a second between orders (`frames 5` counts them while an order runs), and what goes by the clock, a load, takes longer in it than in the game played. What it cannot do yet, a note to `ascended-editor`:

- a controller: neither its sticks nor its buttons are read;
- the editor's tabs taken out of its window;
- `--resume`: it starts over the gate of `--world`, or where `--at` says; from there `go`, `face`, the keys.
