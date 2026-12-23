# 16, part 6: displays as quick as Elite's, step by step

Part of [16. Flying better](../16-flying-better.md), its phase 4, after [the arrival](05-speed-read-and-the-arrival.md). Not begun. The ideas: [part 2](02-the-ideas.md#the-displays). Every figure is a first guess.

## What there is to build on

- `rust/desk/src/hud_display.rs`: three displays (`Shown`: the orbit, the system, the land), each mode's own list (`calls`), brought in turn by H (`call`), out in three steps (`STEPS`: 0.25 s the edge, 0.5 s the spine, then the rows), put
  away after 10 s; a row lit by the cursor and kept as the target (`Kept`).
- `rust/desk/src/hud_rows.rs`: what the rows say; six places at most (`PICKS`). `hud_land.rs`: the ground's own rows.
- The edge has both pillars and the sill; the displays use the near pillar alone. The docks (`hud_dock.rs`) keep out of a display's place (one of the nine mends).
- F held frees the cursor; nothing moves the camera then. The words' box of each row is known, so the cursor's row is too.

## The steps

| | Step | What it does | Ends when | Time |
|---|---|---|---|---|
| 1 | **Quick, and never waited for** | Called by hand: the words first, read in 0.2 s, the light along the edge with them. Pressed again half way, it turns back from where it is; another called, it slides over it. One value from 0 to 1 per display that eases to where it is asked, in place of a time since it began. What comes by itself keeps its slow way | H pressed five times in a second: no jump, no display stuck | 1 h |
| 2 | **A place each** | The near pillar: **where to go**. The far one: **the jumper** (its power, lamps, pods, ramp, what is wrong). The sill: **the ground under it**. The orbit's goes with where to go, in space. Two may be out at once, one a side | each always at its place, from both front seats; the middle of the glass clear | 1 to 2 h |
| 3 | **The jumper's own display** | New rows: what is on, what is open, and what stops it ("RAMP OPEN"), each a switch where the key already does it | each row true against the jumper seen from outside | 1 h |
| 4 | **One list** | Where to go, in one list, nearest first: gates, worlds, places; three bare icons over it to keep one kind only, the name as one points. It scrolls, fading at its ends, the row in hand in its middle | 60 rows scrolled without a hitch, no row cut through | 1 h |
| 5 | **Keys alone, and one gesture** | With a display out: up, down, enter, left and right for the other side; the mouse as now with F held. Picking a row is all: the way, the time and the bracket are there, the display goes | a gate picked in under two seconds, by the keys alone, then by the mouse alone | 1 h |
| 6 | **H held: a small ring** | Past 0.25 s, bare icons round the middle of the glass, one a display; pushed towards with the mouse or the stick, let go to open. H tapped brings the last one back | the right one opened without looking, three times in a row | 1 h |

In all some 6 to 7 h. The arrows, enter and the wheel fly nothing as the keys are set at first (`rust/sim/src/binds.rs`): they are the list's while a display is out, unless the player has bound them to the flight. From outside the wheel is the
camera's. **The mouse flies the jumper**: while the ring is out it is the ring's, as it is the cursor's with F held, and the jumper holds the turn it had come back to the middle.

## What must hold

- **The owner's rules**: panels never touch the camera nor the movement; the names of icons on hover alone, icons in no squares; lists fade at their ends; key hints at the bottom right; less clutter. One flies on while a display is out.
- **The orbit's warning** still comes by itself, amber first, where the path meets the ground, over whatever else is out on that side.
- **Everything that says H** is put right with it: the hints (`hud_call`'s), the controls' page and its "?", the driven orders by name.
- **The pad**: the cross down and sideways are free; up is the lamps'. While a display is out the cross is the list's, the lamps then in the jumper's own display.
- **Its cost**: the HUD laid in under 1 ms with two displays out (0.27 to 0.6 today); its rows made once, no memory asked a frame.
- The tests of today's turn by turn (`the_key_brings_each_display_in_turn`) are written anew for the new way, not taken away.

## How it is tried

By orders, one open copy: each display called, turned back half way, two at once, in the three modes; a gate picked by keys and by the cursor, its time taken from the order's answer. Then the owner's hand: speed is felt, not read.
