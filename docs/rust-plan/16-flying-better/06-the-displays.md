# 16, part 6: displays as quick as Elite's, step by step

Part of [16. Flying better](../16-flying-better.md), its phase 4, after [the arrival](05-speed-read-and-the-arrival.md). Its layout is drawn, 2026-12-23 (the owner: "Start planning and doing mockups of how you'll organize the new displays while you wait"), and waits for the owner's look; nothing of it is built. The ideas: [part 2](02-the-ideas.md#the-displays). Every figure is a first guess.

## What there is to build on

- `rust/desk/src/hud_display.rs`: three displays (`Shown`: the orbit, the system, the land), each mode's own list (`calls`), brought in turn by H (`call`), out in three steps (`STEPS`: 0.25 s the edge, 0.5 s the spine, then the rows), put
  away after 10 s; a row lit by the cursor and kept as the target (`Kept`).
- `rust/desk/src/hud_rows.rs`: what the rows say; six places at most (`PICKS`). `hud_land.rs`: the ground's own rows.
- The edge has both pillars and the sill; the displays use the near pillar alone. The docks (`hud_dock.rs`) keep out of a display's place (one of the nine mends).
- F held frees the cursor; nothing moves the camera then. The words' box of each row is known, so the cursor's row is too.

## How they are organised (drawn 2026-12-23, for the owner's look)

[The mockup](displays/mockup.html), to try with its keys (H tapped, H held and an arrow, the arrows, enter, X for the next mode; the mouse too); its pictures: [where to go](displays/pictures/go.jpg), [picked](displays/pictures/picked.jpg),
[two at once](displays/pictures/hover.jpg), [under it, in flight](displays/pictures/under.jpg), [in space](displays/pictures/space.jpg), [the ring](displays/pictures/ring.jpg). Places, distances, the ground ahead and the path are samples.

**Three questions, a place each, the same in every mode**; two out at most, a third puts the oldest away. Nothing called, the glass is as it is now.

| | Where | What it holds |
|---|---|---|
| **Where to go** | the near pillar, as today | One list: the Stargate first, then the nearest. A line a row, name and distance; the row in hand alone is large, with its fact and the time there, and runs on dashed to its place on the glass, or lights its arrow at the edge |
| **The jumper** | the right end of the sill, up a line that mirrors the pillar | The jumper drawn small, its parts lit as they are (pods out, ramp down, lights on); under it what can be turned on or off: power, lights, ramp. The dot on the line is the switch: full, on |
| **What is under it** | over the sill's middle, under the way ahead | Always the same cut of the world: hovering, the ground's relief as now, with its words beside it; in flight, the next 20 km from the side, the jumper's height across it; in space, its path over the world's curve, where it meets the ground |

What differs from the steps as first written, and why:

- **The jumper's is not on the far pillar**: that one is 59° to the right of the pilot, and the view ends at 46°. It could only be seen by looking round.
- **The orbit's goes under the way ahead, not with where to go**: it says what the path does over the world, as the slice does over the ground. It comes by itself there, amber, as now.
- **Two icons over the list, not three**: this world's places, the sky's. Left keeps the first, right the second, the same again brings all back. The HUD knows of one gate a world: a list of gates would hold one row.
- **Left and right are the display's own** (the two icons, or off and on), not the way to the other side: the ring is.
- **THE LAND and SYSTEM are gone as displays**: their places and bodies are the one list, the land's own words what is under it.
- **Less on the glass than today**: no arrow and line on every row, only the one in hand; a row's mark is its kind's (ring, diamond, disc), the same as on the glass; four hints at most.

## The steps

| | Step | What it does | Ends when | Time |
|---|---|---|---|---|
| 1 | **Quick, and never waited for** | Called by hand: the words first, read in 0.2 s, the light along the edge with them. Pressed again half way, it turns back from where it is; another called, it slides over it. One value from 0 to 1 per display that eases to where it is asked, in place of a time since it began. What comes by itself keeps its slow way | H pressed five times in a second: no jump, no display stuck | 1 h |
| 2 | **A place each** | As drawn above: the near pillar, the sill's right end (its left one from the co-pilot's seat), over the sill's middle. Two out at most | each always at its place, from both front seats; the middle of the glass clear | 1 to 2 h |
| 3 | **The jumper's own display** | The jumper drawn small, its parts lit as they are; power, lights and ramp under it, each a switch where the key already does it; red where the ramp is open as it flies | each row true against the jumper seen from outside | 1 h |
| 4 | **One list** | Where to go, in one list, the Stargate then the nearest; two bare icons over it, this world's and the sky's, the name as one points. It scrolls once the fourth row is passed, fading at the end where there is more | 60 rows scrolled without a hitch, no row cut through | 1 h |
| 5 | **Keys alone, and one gesture** | With a display out: up, down, enter, left and right for its icons or its switch; the mouse as now with F held, its wheel for the list. Picking a row is all: the way, the time and the bracket are there, the display goes | a gate picked in under two seconds, by the keys alone, then by the mouse alone | 1 h |
| 6 | **H held: a small ring** | Past 0.25 s, three bare icons round the middle of the glass, each on the side its display comes on (left, right, down); pushed towards with the mouse or the stick, let go to open, again to put away. H tapped puts all away, or brings the last back | the right one opened without looking, three times in a row | 1 h |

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
