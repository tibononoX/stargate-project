# 23, part 4: what must be shared, thing by thing

Part of [playing together](../23-playing-together.md), for the layout of [part 2](02-the-layouts.md): each machine has the last word on its own body and on the jumper it pilots; the server on what can
only be one. Marks: **[C]** our code; **[R]** a page read ([part 6](06-how-others-do-it.md)); [M] a guess. **Every size and rate here is a proposal worked out by hand, nothing measured.**

## The three kinds of message

| Kind | For | Sent | If one is lost or late |
|---|---|---|---|
| **Where I am** | A walker, a jumper | 20 times a second while it changes, once a second while still; the newest alone matters | Dropped: the next says more |
| **What I wish** | A DHD's key, a seat, a ramp, a door, the jumper's power | Once, when done; the server answers | Sent again until answered |
| **What is so** | A gate's state, who holds which seat, a door on its way, who is in the world | By the server, when it changes, to all in that world; whole to whoever arrives | Must arrive: on the line that keeps order |

A place is told as **the body it is on, a cell of that planet's cube, and what is left in millimetres** (`base::place::Ground` is that already), so that it means the same on every machine whatever
chart each walks on ([part 1](01-what-holds-today.md), promise 4). The cell is told again only when it changes.

## Thing by thing

| What the game offers | Who has the last word | How often | Bytes | How it is shown smooth | What goes wrong if late |
|---|---|---|---|---|---|
| **Walking**: where he is, how fast, which way he faces and looks, his pace, a jump, a crouch | His own machine | 20 a second moving, 1 still | 30: who 2, when 4, place 12, speed 6, turn and look 3, what he does 3 | Shown 100 to 150 ms in the past, between the last two told, bent by their speeds; no news for a quarter second: carried on as he went; for a second: he stops, as in the 2D game | He is seen a little behind where he is. Nothing breaks |
| **His pose**: steps, arms, head, breath, pack | **Nobody: worked out on each machine** from his moving, by the same body rules [C] | Never | 0 | By the rules themselves | His left foot may be forward on one screen and his right on another. Not seen unless two players compare |
| **Who he is**: his body, a man's or a woman's, what he wears, what he carries | His own machine | Once, on arriving, and when it changes; what is on or in hand, one bit each with his walking | Some 130 at the most, his face with them once there is a creator ([the person](../30-the-person/09-a-creator.md)) | | He is seen in the plain body for a moment |
| **The torch**, his and the jumper's lamp | His own machine | With his walking: one bit, and where he looks | 0 more | With his head | A light on a moment late |
| **The jumper flown**, near the ground, in the air, in orbit, between worlds | The machine of whoever holds the pilot's seat | 20 a second; 30 near the ground at speed | 56: place 24 (whole numbers of a millimetre from the body's middle), speed 12, turn 6, turning 6, throttle, mode, pods or wings, landing gear and lamps 2, when 4, which 2 | **Shown where it is now, not where it was**: carried forward from its last word by its speed and turning to the shared clock's moment, the difference eased out over a few frames. A ship turns slowly beside its speed, so the guess is good [R: Gambetta, of cars and ships] | Shown in the past, at 3,000 m/s it would be 450 to 750 m behind: two flying side by side would each see himself ahead. Carried forward, the error is what it sped up by in that time: metres at the most [M: its thrust was not read] |
| **The ships**: each by its ID, where it stands, who is aboard, what is set of it and what it wears | **The server**: a list of ships, each its gate's ([part 13](13-the-game-since.md#whose-ships-they-are)), with who holds it | As it changes | Some 150 a ship, on joining a world | Parked ones stand in the places the server gave, the same on every machine | A jumper seen a moment after its player came |
| **Those aboard**, sat or walking in the cabin, in one's own jumper or another's | Each his own machine, **told in the ship's own frame**: a seat's number, or a place on its floor | A seat: once. Walking in it: as walking | 2, or 30 | As walking, inside the ship. The ship carries them: a passenger is never told to the world | Nothing jolts between ship and passenger whatever the delay: the delay moves them together. It is how Star Citizen holds a crew in a ship [R]. One who walks changes his place in the ship by his own steps alone, on his own machine, against its floors and walls: so he is inside it on every machine (TG18) |
| **What a passenger sees outside** | The pilot's machine, by the jumper's messages | As the jumper | 0 more | The ship is his own frame; the land goes by as the ship's messages say, eased | He sees the world some 100 to 200 ms late. He steers nothing: not felt [M] |
| **Boarding**: the ramp or the hatch, the doors, a seat taken or left, the power, pods or wings, landing gear, lamps. A room's air follows its doors, worked out by each | **The server**: one ramp, one seat for one | Once | 4 | Each machine plays the ramp's or the door's own motion from the moment the server gave | Two ask for the pilot's seat in the same tenth of a second: the server gives it to one, the other stays standing |
| **The pilot leaves or is cut off** in flight | The server says who is next: another aboard; nobody aboard: its own player if he is on that world, else another there | Once | 4 | The new machine goes on from the last word. With no hand on it the game already has it hold its throttle, or fall as it was going [C: `sim/src/ship.rs`] | A jolt of what was not yet told: a tenth of a second of flight |
| **The gate dialled**: each key, the ring, the chevrons, the dome, the vortex, its closing | **The server**, as today for the 2D game, by the same machine [C] | When its state changes: some 30 times a dial | 200 to 400 as the text it sends today | One's own key lights at once, by one's own copy of the machine; the server's state then stands. Moments are the server's, so the ring turns alike for all | A key pressed by another is seen a tenth of a second after he pressed |
| **The DHD**: his hands on it, its book | Hands: his machine (what he does). Keys: the gate's | With his walking | 0 more | | |
| **Crossed**: into the horizon, out on the other world; caught by the vortex or from behind | The server: it knows the wormhole is open, and what kills | Once | 8 | He walks in and is gone from the first world's list; on the other he steps out **when his machine has that world made**, not before | His world takes long to make (over a minute on a first visit in a browser [D]): those who went ahead wait for him, and see him step out late. Nobody stands in a world he cannot see |
| **Day, sky, seasons, weather** | **Nobody: worked out** from the real date and the seed [C, D] | Never; the server's time once on joining, then now and then | 8 | | Two computers' clocks a few seconds apart would show one gust at two moments: hence the server's time |
| **What is heard of others**: steps, a jumper's drive, the gate | Nobody: each machine makes them from what it shows, through the place as any sound (the owner's rule) | Never | 0 | | A step heard as late as it is seen: they stay together |
| **Grass pushed aside, prints left** where one walks | Nobody: each machine bends it and marks the ground under every walker it shows [C: one trail and one list of tracks today, the player's own] | Never | 0 | | |
| **Plants or stones moved, things carried** | Nothing of the kind is in the game today [C: as far as read] | | | | The day one is: a thing in hand is its holder's, and his alone until put down [R: Fiedler, 2018] |
| **Menus, settings, the pause** | One's own. The world does not stop for a pause | One bit with his walking | 0 more | He stands | |
| **The star map** | One's own; it may show where the others are | Who is on which world: by the server when it changes; a place a second for those far off | 16 a player | | |
| **Who is here, their names** | The server | On arriving and leaving | 40 a player | | |

## What it comes to

- **Up, from one player**: 30 bytes 20 times a second, 56 when he pilots; with what the line adds to each message (some 75 bytes [M]) about **2 kB a second, 17 kbit/s**.
- **Down, to one player among N in one world**: the others' latest moves gathered into one message every 50 ms by the server (TG6): a move waits there up to 50 ms, 25 on average. Four together: 3.3 kB
  a second each. Eight: 5.7 kB. Sixteen: 10.5 kB.
- **Out of the server, in all**: four together 13 kB a second; eight 46; sixteen 168 (1.3 Mbit/s). Measured since, by a relay as TG6 plans it: 8, 37 and 156 at 16 rounds a second for the 20
  asked, so some 10, 46 and 195 at 20; with its limits in [part 5](05-the-limits.md), 5.
- **In a frame**: reading and writing a few dozen bytes; what costs is drawing and moving each other body ([part 5](05-the-limits.md)).

Gathering, numbers packed to what they need and sending only what changed could take it to a third [R: Fiedler's figures]; at these sizes it is not worth its work before sixteen play together.

## Three rules that follow

1. **Whatever is told is told in the frame of what carries it**: a passenger in the ship, the ship round its world, a walker on his planet's cube. Never across two.
2. **What moves fast and turns slowly is shown now; what turns on the spot is shown a little late.** Ships the first, walkers the second.
3. **What can be worked out is never sent**: poses, sounds, light, weather, the gate's ring between two states.
