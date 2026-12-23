# The Ascended Editor, part 07: the editor and the game driven while open

Part of [ASCENDED_EDITOR_PLAN](../ASCENDED_EDITOR_PLAN.md). One copy, opened once, given orders and asked what it shows, in the place of a start a picture.

## What the owner asked (2026-12-23, relayed by the session Optimization)

- "The ascended editor is currently checking each pages one by one by restarting the AE, which trigger a full world load EACH time, this is stupid and unoptimized, why
  can't sessions use the mouse like they use to do on the browser in claude app?"
- "Can't we build a claude "addon" to run the game inside directly, to gain bakc browser like access?", then, to a local page Claude's own browser opens: "Yes, build it"
- "WEll not just the editor I want the game to be testable by you the same way as well"
- On the page, once the orders worked: "If you can run them by order like this you might not need to make it a browser for claude then, as it already works as is".
- Told to go on, the same day: "And let the sessions pick up and finish their work".

What comes next, orders by goal in place of keys: [part 08](08-driving-by-goals.md).

## The design in short

**One door** (`desk/src/driven/`, used by the game's window and the editor's): an order is read, done over as many frames as it takes, and answered. What a hand would do
reaches the program by the functions Windows' own events go through, so a control that a hand could not reach is not reached by an order either. Off unless asked; built with the
feature `watch` alone, so in no player's build. **By files, `--drive=<folder>`**: a file of orders, a line each, done in turn and answered in a file beside it: done or what
went wrong, how long it took. A small script sends them and waits for the answer (`tools/drive.mjs`).

**What it hears**: keys tapped, held for so long, together; the pointer put somewhere or on a control by its name, its buttons, a drag, the wheel; the view turned so many
degrees while the mouse is caught; what is typed. **What it is told**: a page's state (the editor's, as `--state`), a world, a place, an hour, in place, with no new start.
**What it answers**: a picture of the window or of the view; the screen as text (each control: what it is, its name, its value, where; the words drawn; where one is, how high,
on foot, flying or in the jumper, the hour, the gate, what is still waited for).

**It stays out of the owner's way**: its window opens behind the others and never takes the focus, the mouse nor the keyboard; the controllers are not read; no sound, ever
(the owner, 2026-12-23: "Sound should be disabled in a driven copy"); with no order in hand it draws a few frames a second.

**No new library**: the controls come from AccessKit, which egui 0.38 holds already; pictures are written by `image`, already in the build for the overview.

## AD1. Driven by files

**Done** 2026-12-23. `--drive=<folder>`, for the editor and the game; how to: [driving an open copy](../../rust/docs/recipes/driving-an-open-copy.md). Tried for real, each from one start:

- **The editor**, world 3000: the Nature Viewer's six pages Bamboo, Bushes, Mushrooms, Stones, Small plants and Climbers turned and pictured by
  their names, in 18 s.
- **The game**, world 3000: walked to the DHD, the address book opened by its dome, Alaris picked, its seven keys and the dome pressed as each lit, through the gate, out on Alaris (its
  flash stayed white: a bug of the game's, ticket 89); and, from another start, up the jumper's ramp, into the pilot's seat, power, 13 m up.

What it takes of a frame when nobody drives: nothing, it is not made; driven, it is not for timings. **Tests**: every order read and refused as written; keys held as long as asked and
let go of; a control found by its name, the second of two, one out of sight by its own list; a file of orders answered line by line.

## A page for a browser (AD2): dropped

A page on this computer that Claude's own browser opens, the window's picture live in it and its controls as page elements. Built and tried on the editor 2026-12-23 (its menus,
a page picked, the view turned), then taken out before it was ever handed over (the owner, 2026-12-23: "If you can run them by order like this you might not need to make it a
browser for claude then, as it already works as is"): the orders do all that it did.
