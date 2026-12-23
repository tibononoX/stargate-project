# 16, part 6: displays as quick as Elite's, step by step

Part of [16. Flying better](../16-flying-better.md), its phase 4, after [the arrival](05-speed-read-and-the-arrival.md). Its layout is drawn, 2026-12-23 (the owner: "Start planning and doing mockups of how you'll organize the new displays while you wait"), and liked, with more asked of it the same day: "I like the new layouts you came up with, but I want you to keep improving it, visually, and in functionalities". Its second round is drawn and waits for the owner's look; nothing of it is built. The ideas: [part 2](02-the-ideas.md#the-displays). Every figure is a first guess.

## What there is to build on

- `rust/desk/src/hud_display.rs`: three displays (`Shown`: the orbit, the system, the land), each mode's own list (`calls`), brought in turn by H (`call`), out in three steps (`STEPS`: 0.25 s the edge, 0.5 s the spine, then the rows), put
  away after 10 s; a row lit by the cursor and kept as the target (`Kept`).
- `rust/desk/src/hud_rows.rs`: what the rows say; six places at most (`PICKS`). `hud_land.rs`: the ground's own rows.
- The edge has both pillars and the sill; the displays use the near pillar alone. The docks (`hud_dock.rs`) keep out of a display's place (one of the nine mends).
- F held frees the cursor; nothing moves the camera then. The words' box of each row is known, so the cursor's row is too.

## How they are organised (the second round, 2026-12-23, for the owner's look)

[The mockup](displays/mockup.html), to try with its keys and the mouse (H tapped, H held and an arrow, the arrows, enter, the wheel; U, T, K and X as in the game; over it, "something is wrong"); its pictures: [where to go](displays/pictures/go.jpg),
[picked](displays/pictures/picked.jpg), [the jumper](displays/pictures/ship.jpg), [under it in flight](displays/pictures/under.jpg), [too low](displays/pictures/low.jpg), [a trunk in the way](displays/pictures/hover.jpg), [in space](displays/pictures/space.jpg),
[the ring](displays/pictures/ring.jpg), [what is wrong](displays/pictures/wrong.jpg). The jumper in it is the game's own model; places, distances, the land and the path are samples.

**Three questions, a place each, the same in every mode**; two out at most, a third puts the oldest away. Nothing called, the glass is bare: no path in space, no line on the ground (taken off, 2026-12-23).

| | Where | What it holds |
|---|---|---|
| **Where to go** | the near pillar, as today | One list: the Stargate, one's own marks, then the nearest. The row in hand is large, its fact and its time there; beside it the place itself in small (its land, the gate, the planet), slowly turning; a dashed line from it to its place on the glass, or its arrow at the edge lit |
| **The jumper** | the right end of the sill, up a line that mirrors the pillar | The jumper in light, turned as it is, its pods, ramp and lamps moving as they do; under it power, lights, ramp, each with its key, the one in hand pointed at on the jumper |
| **What is under it** | over the sill's middle, under the way ahead | A piece of the world in light. Hovering: the ground, its trunks, the gate, green where it may land, and if it may not, the nearest place that will do and how far. In flight: the land ahead, its way across it, "clears it all by 777 m" or, in red, where and when it meets the ground and how much to climb. In space: the world, its path round it to scale, where it comes down and when |
| 7 | **What is under it, in light** | The land ahead from the heights the HUD already asks for, the world as a ball from its own far map, its path from the orbit's sums; the ground under a hover as now, with the nearest place that will do; three steps of how far | the ground's time and place told true against a flight into it (one copy, by orders); under 1 ms of the card | 3 h |

**What the second round adds**, beyond the look:

- **A preview**: H held and pushed towards a display brings it out at once; let go, it stays; back to the middle, it goes again.
- **One's own marks**: enter in *What is under it* marks the spot; it joins the list, first after the Stargate, with its own icon there.
- **How far**: up, down or the wheel take *What is under it* nearer or farther: 14, 25 or 60 m; 5, 20 or 60 km; the whole world, nearer, or the path alone.
- **What is wrong says so**: the ramp open in flight, the ground or the world's air ahead: that display's icon in red with a word or two, at its place on the rail, and H then brings that display first.
- **Which places**: all, this world's, the sky's, one's own, as bare icons over the list, left and right; the name as one points.
- **The list holds still**: rows of one height, none moving under the cursor; the list opens on the target, where enter lets it go.

What differs from the steps as first written, and why:

- **The jumper's is not on the far pillar**: that one is 59° to the right of the pilot, and the view ends at 46°. It could only be seen by looking round.
- **The orbit's goes under the way ahead, not with where to go**: it says what the path does over the world, as the land ahead does over the ground.
- **Left and right are the display's own**, not the way to the other side: the ring is.
- **THE LAND and SYSTEM are gone as displays**: their places and bodies are the one list, the land's own words what is under it.
- **Less on the glass than today**: no arrow and line on every row, only the one in hand; a mark under a display that is out gives way to it; four hints at most.

## The steps

| | Step | What it does | Ends when | Time |
|---|---|---|---|---|
| 1 | **Quick, and never waited for** | Called by hand: the words first, read in 0.2 s, the light along the edge with them. Pressed again half way, it turns back from where it is; another called, it slides over it. One value from 0 to 1 per display that eases to where it is asked, in place of a time since it began. What comes by itself keeps its slow way | H pressed five times in a second: no jump, no display stuck | 1 h |
| 2 | **A place each** | As drawn above: the near pillar, the sill's right end (its left one from the co-pilot's seat), over the sill's middle. Two out at most. What is wrong, at its display's place | each always at its place, from both front seats; the middle of the glass clear | 1 to 2 h |
| 3 | **The jumper's own display** | The jumper's own far model drawn in light, turned as it is, its parts moving as they do; power, lights and ramp under it, each a switch where the key already does it; red where the ramp is open as it flies | each row true against the jumper seen from outside | 2 h |
| 4 | **One list** | Where to go, in one list; the bare icons over it; the place in hand in small, from the relief the HUD already takes of a target; one's own marks, kept with the player's game. Eight rows, scrolled, fading at the end where there is more | 60 rows scrolled without a hitch, no row cut through; a mark found again after a restart | 2 to 3 h |
| 5 | **Keys alone, and one gesture** | With a display out: up, down, enter, left and right for its icons; the mouse as now with F held, its wheel for the list or how far. Picking a row is all: the way, the time and the bracket are there, the display goes | a gate picked in under two seconds, by the keys alone, then by the mouse alone | 1 h |
| 6 | **H held: a small ring** | Past 0.2 s, three bare icons round the middle of the glass, each on the side its display comes on (left, right, down); pushed towards with the mouse or the stick, it comes out at once; let go to keep it, back to the middle to leave it; one that is out is put away. H tapped puts all away, or brings the last back | the right one opened without looking, three times in a row | 1 h |

In all some 11 to 13 h (6 to 7 as first drawn). The arrows, enter and the wheel fly nothing as the keys are set at first (`rust/sim/src/binds.rs`): they are the list's while a display is out, unless the player has bound them to the flight. From outside the wheel is the
camera's. **The mouse flies the jumper**: while the ring is out it is the ring's, as it is the cursor's with F held, and the jumper holds the turn it had come back to the middle.

## What must hold

- **The owner's rules**: panels never touch the camera nor the movement; the names of icons on hover alone, icons in no squares; lists fade at their ends; key hints at the bottom right; less clutter. One flies on while a display is out.
- **A warning** comes by itself, at its display's place, and never opens the display: H does.
- **Everything that says H** is put right with it: the hints (`hud_call`'s), the controls' page and its "?", the driven orders by name.
- **The pad**: the cross down and sideways are free; up is the lamps'. While a display is out the cross is the list's, the lamps then in the jumper's own display.
- **Its cost**: the HUD laid in under 1 ms with two displays out (0.27 to 0.6 today); its rows made once, no memory asked a frame.
- The tests of today's turn by turn (`the_key_brings_each_display_in_turn`) are written anew for the new way, not taken away.

## How it is tried

By orders, one open copy: each display called, turned back half way, two at once, in the three modes; a gate picked by keys and by the cursor, its time taken from the order's answer. Then the owner's hand: speed is felt, not read.
