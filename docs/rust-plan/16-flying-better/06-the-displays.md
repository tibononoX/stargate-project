# 16, part 6: displays as quick as Elite's, step by step

Part of [16. Flying better](../16-flying-better.md), its phase 4. **Done: the owner's OK, 2026-12-24 ("Jumper has my okay").** Its layout is drawn, 2026-12-23 (the owner: "Start planning and doing mockups of how you'll organize the new displays while you wait"), and liked, with more asked of it the same day: "I like the new layouts you came up with, but I want you to keep improving it, visually, and in functionalities". Its second round was shown the same evening: "I like this direction, keep improving I want to see how far you can push it". The third is drawn, 2026-12-23, and agreed: **"Build them in the game, and respect closely the mockups"** (the owner, the same day). **Being built since then**, step by step: [where it is](#where-it-is). The ideas: [part 2](02-the-ideas.md#the-displays). Every figure is a first guess.

## What there is to build on

(As it was before them, 2026-12-23: these files are gone since, their code in `rust/desk/src/displays/`, [their page](../../../rust/docs/systems/the-jumpers-hud-displays.md).)

- `rust/desk/src/hud_display.rs`: three displays (`Shown`: the orbit, the system, the land), each mode's own list (`calls`), brought in turn by H (`call`), out in three steps (`STEPS`: 0.25 s the edge, 0.5 s the spine, then the rows), put
  away after 10 s; a row lit by the cursor and kept as the target (`Kept`).
- `rust/desk/src/hud_rows.rs`: what the rows say; six places at most (`PICKS`). `hud_land.rs`: the ground's own rows.
- The edge has both pillars and the sill; the displays use the near pillar alone. The docks (`hud_dock.rs`) keep out of a display's place (one of the nine mends).
- F held frees the cursor; nothing moves the camera then. The words' box of each row is known, so the cursor's row is too.

## How they are organised (the third round, 2026-12-23, as they are built)

[The mockup](displays/mockup.html) flies: W, S, A, D, space and C move the jumper over a land drawn live, or slide it as it hovers, or push it along its orbit; H tapped, H held and an arrow, the arrows, enter, the
wheel and the mouse are the displays'; U, T, K and X as in the game. Over it: something wrong, the gate dialled, five times slower, and a "?" with the keys. Its pictures: [where to go](displays/pictures/go.jpg),
[the gate being dialled](displays/pictures/gate.jpg), [picked](displays/pictures/picked.jpg), [pointed at](displays/pictures/point.jpg), [the jumper](displays/pictures/ship.jpg), [banking](displays/pictures/bank.jpg),
[under it in flight](displays/pictures/under.jpg), [looking ahead](displays/pictures/ahead.jpg), [too low](displays/pictures/low.jpg), [hovering](displays/pictures/hover.jpg), [set down there](displays/pictures/guided.jpg),
[in space](displays/pictures/space.jpg), [coming down](displays/pictures/falls.jpg), [the ring](displays/pictures/ring.jpg), [what is wrong](displays/pictures/wrong.jpg).

**What is true in it and what is not**: the jumper is the game's own model; in flight and in space each figure (time, height, distance, the path) is worked out from where it is, by the same sums as what is seen outside. The land,
the world, the ground under a hover, the sky's distances and the seconds of a dialling are stand-ins; hovering's view is a still picture of the game, which the relief under it does not match.

**Three questions, a place each, the same in every mode**; two out at most, a third puts the oldest away. Nothing called, the glass is bare: no path in space, no line on the ground (taken off, 2026-12-23).

| | Where | What it holds |
|---|---|---|
| **Where to go** | the near pillar, as today | One list: the Stargate, one's own marks, then the nearest. The row in hand is large, its fact and its time there; beside it the place itself in small (its land, the gate, the planet), slowly turning; a dashed line from it to its place on the glass, or its arrow at the edge lit |
| **The jumper** | the right end of the sill, up a line that mirrors the pillar | The jumper in light, turned as it is, its pods, ramp and lamps moving as they do; under it power, lights, ramp, each with its key, the one in hand pointed at on the jumper |
| **What is under it** | over the sill's middle, under the way ahead | A piece of the world in light. Hovering: the ground, its trunks, the gate, green where it may land, and if it may not, the nearest place that will do and how far. In flight: the land ahead, its way across it, "clears it all by 777 m" or, in red, where and when it meets the ground and how much to climb. In space: the world, its path round it to scale, where it comes down and when |

**What the second round adds**, beyond the look:

- **A preview**: H held and pushed towards a display brings it out at once; let go, it stays; back to the middle, it goes again.
- **One's own marks**: enter in *What is under it* marks the spot; it joins the list, first after the Stargate, with its own icon there.
- **How far**: up, down or the wheel take *What is under it* nearer or farther: 14, 25 or 60 m; 5, 20 or 60 km; the whole world, nearer, or the path alone.
- **What is wrong says so**: the ramp open in flight, the ground or the world's air ahead: that display's icon in red with a word or two, at its place on the rail, and H then brings that display first.
- **Which places**: all, this world's, the sky's, one's own, as bare icons over the list, left and right; the name as one points.
- **The list holds still**: rows of one height, none moving under the cursor; the list opens on the target, where enter lets it go.

**What the third round adds** (2026-12-23):

- **Formed by light**: each solid is swept by a line of light, 0.45 s, the jumper from its nose to its ramp, the land from under one to the far end, the world from its pole down; the words never wait for it (0.2 s, as before). The HUD
  glows softly on itself, and a display out lights the pillar or the sill by it, never the view.
- **Level with the world**: the land in small and the jumper bank as the jumper does; both shift a little with the head.
- **The places in small are the land there**, not a drawing of their kind, and the river, the peaks and the snow of the land ahead are those outside.
- **Look ahead**: in *What is under it*, left and right run along the way to come: when, how far, how high over the ground, in the day or the night; a white jumper there on the relief or on the path.
- **Set down there**: hovering, left and right choose among the clear places within 20 m, enter takes one, and it says so many metres back, right, down, green once over it.
- **Point at the land**: with the cursor out, what it rests on is told (how far, how high, wood or rock or water), and a click marks it.
- **The jumper says why**: the air outside by the ramp, the pods' push lit by the throttle; left and right turn the model about.
- **No dialling here** (the owner, 2026-12-23: "Dialing will be manual with the DHD inside the jumper, and work the same as the current DHD basically (the 3d model isn't right yet, for later)"): no display
  dials nor lists the worlds one could; a list of them was drawn and taken out. The Stargate's row only shows the gate as it is: its chevrons as the DHD locks them, and how long it stays open.
- **Our own gate beside its row** (the owner, 2026-12-24, with a picture of the plain ring that stood there: "replace that by a simplified holo version of our 3d gate"). **Done**: made from the gate's own measures (`forms::gate::lit`): its frame, its symbol
  ring with its 39 places, which turns as the gate's own does, its nine chevrons with their V, their shoulders and their lamp, its edges as fine lines, as the jumper is drawn there; lamps lit as they lock, the open middle as it was.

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
| 7 | **What is under it, in light** | The land ahead from the heights the HUD already asks for, the world as a ball from its own far map, its path from the orbit's sums; the ground under a hover as now, with the nearest place that will do; three steps of how far | the ground's time and place told true against a flight into it (one copy, by orders); under 1 ms of the card | 3 h |
| 8 | **The third round's four gestures** | Looked ahead along the way (left and right); set down at a clear place chosen; the land pointed at with the cursor, a click marking it; the gate's row showing its chevrons as the DHD locks them. The solids formed by their line of light, level with the horizon | each tried in one open copy, by orders: a chosen place reached within a metre, a mark within 20 m of where the cursor was, the time told ahead true to 2 s | 4 to 5 h |

In all some 15 to 18 h (6 to 7 as first drawn, 11 to 13 at the second round). The arrows, enter and the wheel fly nothing as the keys are set at first (`rust/sim/src/binds.rs`): they are the list's while a display is out, unless the player has bound them to the flight. From outside the wheel is the
camera's. **The mouse flies the jumper**: while the ring is out it is the ring's, as it is the cursor's with F held, and the jumper holds the turn it had come back to the middle.

## Where it is

The mockup is what the game is held to: its places, its sizes, its words, its colours, how long each thing takes, its keys. What the game must do otherwise is said here, with why.

- **The rail follows the windshield's rim, straight** (the owner, 2026-12-23, of the small rise between its two tabs: "Make the lines follow the windshield rim straight tho, avoid weird jumps like these"): the rise before the eye
  and the two notches up the pillar are gone, in the game and in the mockup; the rail only rises over the two tabs that hold its words. A display out lights the rail's own line, straight; its light rises from there.

| | Step | State |
|---|---|---|
| 1 | Quick, and never waited for | **Built**, 2026-12-23 |
| 2 | A place each | **Built**, 2026-12-23 |
| 3 | The jumper's own display | **Built**, 2026-12-23 (its solids in light, which 4 and 7 use too) |
| 4 | One list | **Built**, 2026-12-23; one's own marks kept in `rust/marks.txt`, by world, 32 each, the oldest making room; a world's fact ran under its distance (the owner, 2026-12-24, by a picture): it is cut by its parts to the room there is, and stands alone under the name where no time is told; the key that picks one, held on it 0.7 s, takes it off |
| 5 | Keys alone | **Built**, 2026-12-23, with their bindings on the Controls page |
| 6 | The ring | **Built**, 2026-12-23 |
| 7 | What is under it | **Built**, 2026-12-23: in flight, hovering and in space; "Reference Body" since 2026-12-27, round whatever holds the jumper, a star too |
| 8 | The four gestures | **Built**, 2026-12-23 |

All of it was flown three times in an open copy the same evening, held side by side with the mockup's pictures: hovering, in flight, in space, pointing at the land, from both seats; every display comes and answers as the mockup has it.
What the first flight showed wrong is mended, and was seen so in the second: the corners of small marks shone as spikes; a volcano under the sea was listed as a place; the light on the pillar was cut askew on the glass; the panes' edges were too hard;
the trees hid the clear places; the ramp, down, hid the first of the jumper's rows. What the second showed is mended, and was seen so in the third: a moon's name at the glass's edge ran over the list; the path over the small world began in spikes; nose up, the small
jumper lay on its own rows (it is seen from farther, and higher, as it needs); what is half strong was drawn a quarter strong; far out, a height was said in bare kilometres; the ring's hints came with others.

**Tried harder, and bettered, before they are handed over** (the owner, 2026-12-23, of the pictures beside the mockup's: "Test them more and try to find ways to improved them"): **begun**, that evening. Whatever would change the look that was
approved is shown to the owner first. The first flight of it: H five times in a second leaves none stuck; a gate picked by the keys in 0.3 s; the mouse alone, the wheel, the icons; the gate dialled and open on its row; night, dawn; paused, its power off and on
with displays out; the displays' keys changed on the Controls page, then flown with; led by its words to a clear place, down 0.9 m from its middle; two places marked. What it showed wrong, mended, and seen so in the second:

- the hints named a controller's button before a key once the keys were moved ("Press X, Put away", where the key X changes the mode); the ring's named the arrows whatever was bound; the Controls page said "Up" beside "Left Arrow";
- down where it was led to, it still said "Set down, −0.0 m over the ground": it says that it is down, and the landing is over once it goes up again;
- over ground that falls away, the hologram's foot hung over the rail's words: it stays where it was, the ground rising in its place;
- from high up the clear places' numbers lay on one another; the height of the highest ahead lay on the small jumper;
- the tests now read every word on the glass and fail if two run over one another.

The second and the third, the same night: a mark of one's own taken off by the key held; led down, down, and up again; three windows (1280 by 720, 2560 by 1080, 1920 by 1200); a climb from the gate to space with a display out as the mode
changed by itself; the list and the small world in space, a mark picked from there; a moon's land by its own sun. What they showed wrong, mended, and seen so in the fourth:

- the names of marks seen one over another lay on one another: the nearest alone is told;
- nose up, the compass and the heading were drawn on the cabin, under the sill: they keep to the glass, as the mockup has it, and the heading is told between the sill's two tabs while the level is behind the sill;
- the small jumper's ramp was drawn part open when it is shut (asked for as down to a ground at the hull's own floor, not as shut);
- over a bare moon's bright dust, words of light were lost: a display's pane is darker there and over snow, as it was everywhere else; CLEAR TO LAND, NO LANDING and what follows them have a faint pane too.

Bettered: a mark or a place picked lets itself go once the jumper has come to it (60 m, 300 m), its brackets opening from it; one picked beside it stays.

The fourth: the moon again; a red world by night and by day under a bright haze, most of it from the co-pilot's seat; the ground come down to at 32 m/s. What it showed wrong, mended, and seen so in the fifth:

- from the co-pilot's seat, where the sill is higher, "The ground in 4 s" was written over the jumper's height, and the rail's light and the display's shaft were on the cabin: they keep to the sill as each seat has it;
- going slowly, the ground was said 4 s away for as long as it took to come down to it (the way was read every 118 m): where it is met is found between two places read;
- under a sky of bright haze the far side of the list was lost: its pane goes a little further.

The fifth, the same red world, from the co-pilot's seat above all: a mark come to at 32 m/s is let go at 60 m and its brackets open, as meant. What it showed wrong, mended, and seen so in the sixth, there and from a climb to space off a moon:

- from the co-pilot's seat all is laid the other way about, but not what was asked: the ring went left when pushed right, and the list's icons the same; one's head turned the small pictures the wrong way;
- from there too, the lines over the small land and over the small world (the way it goes, where it meets the ground, the gate) were laid the wrong way about over them, away from the small jumper;
- going down, it told to climb 3,960 m to clear flat land: it tells what it must climb to clear what is ahead flying level, and "level off to clear it" where that is enough.

The sixth showed two more, mended, and seen so in the seventh. The pane behind the words of what is under it went on past them, a dark patch on a bare moon's dust: it is as wide as they are. And what is marked on the land low on the glass, its name above all, ran over the figures on the sill; beside them its words ride over them, and on them it is docked as what is out of sight is. The seventh and the eighth showed the compass's N written over the height, and a tick through the mode, as the horizon comes down to the sill: the horizon is broken round both tabs, and nothing of it is over the figures; seen so in the ninth, level and banked.

A last flight on the game as it is now, 2026-12-24, before they were handed over: hovering, in flight and high up, from both front seats, all as it was approved. One thing it showed, to be mended with the next piece: an arrow pressed less than 0.2 s after H counts as H tapped.

Three ideas told to the owner on 2026-12-24, who said nothing of them: **not built**, kept here for the day they are wanted, as each would change what was approved: one's own marks given names; the land pointed at while it hovers, as it is in flight; a faint shade behind the key hints, which cannot be read over the sunlit panel (the hints are flat by the owner's own rule, 2026-12-17).

What the game does otherwise than the mockup, so far:

- **No soft glow of the whole HUD on itself**: each mark has its own light round it.
- **The displays keep to the game's own window**: the mockup's pillar was measured on the browser game's pictures, up to 20 points off the rim the game has. From the co-pilot's seat the window's edge is not the pilot's mirrored, and they bend to that one.
- **Three of a kind of place at the most in the list of all** (river mouths took nearly every row of it); "This world" lists every one.
- **The land read is the game's**: the first time, a piece of land takes a moment to come; its place is there, and its light forms once it is.
- **The key hints of a display out are alone at the bottom right** (leaving the seat, the power and the view come back as it goes): four at most, and the one for the cursor. In flight with none out, one more: hold the use key to point at the land.

## What must hold

- **The owner's rules**: panels never touch the camera nor the movement; the names of icons on hover alone, icons in no squares; lists fade at their ends; key hints at the bottom right; less clutter. One flies on while a display is out.
- **A warning** comes by itself, at its display's place, and never opens the display: H does.
- **Everything that says H** is put right with it: the hints (`hud_call`'s), the controls' page and its "?", the driven orders by name.
- **The pad**: the cross down and sideways are free; up is the lamps'. While a display is out the cross is the list's, the lamps then in the jumper's own display.
- **Bindings of their own** (the owner, 2026-12-23: "Dont forget to add proper bindings for the new functions"): each new function is on the Controls page, in a group of the displays, changed there as the flight's are, by a key, a pad's
  button or a stick's: the displays' key (tapped, or held for the ring), up, down, left, right, do it; and one for each display alone, unbound at first. Kept with the player's settings, told by the hints as they are bound; one bound
  to the flight too is told on the page, as today. H leaves the address book's own line: at the controls it is the displays'.
- **Its cost**: the HUD laid in under 1 ms with two displays out (0.27 to 0.6 before; built, timed alone: 0.20 ms in flight, 0.28 with two out, 0.43 in space with the list, 0.61 at the most, hovering high); its rows made once, no memory asked a frame.
- The tests of today's turn by turn (`the_key_brings_each_display_in_turn`) are written anew for the new way, not taken away.

## How it is tried

By orders, one open copy: each display called, turned back half way, two at once, in the three modes; a gate picked by keys and by the cursor, its time taken from the order's answer. Then the owner's hand: speed is felt, not read.
