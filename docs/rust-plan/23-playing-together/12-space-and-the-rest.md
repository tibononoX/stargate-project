# 23, part 12: to orbit and to other worlds, all the rest, measured

Part of [playing together](../23-playing-together.md), its [plan](08-the-plan.md). **Proposed on 2026-12-24; not agreed, nothing of it is in the game or on the server.** The last three phases.
Paths from `rust/` unless they begin with `server/`. Budgets are ceilings proposed, not figures measured.

| Step | What the players then see | Leans on | Hours |
|---|---|---|---|
| TG17 | A group flies up out of the air and round its planet; one on the ground sees them go | TG16 | 5 to 8 |
| TG18 | They cross to a moon and land, with no cover and no wait, each on his own machine | TG17 | 3 to 5 |
| TG19 | Two jumpers in one view: the one flown there and the one parked by that world's gate | TG18 | 4 to 6 |
| TG20 | The star map shows where each of the group is | TG9 | 2 to 3 |
| TG21 | The others' steps and their jumper heard, where they are | TG5, TG15; the sound's steps in hand merged | 3 to 5 |
| TG22 | The grass bends under the others too | TG5 | 2 to 3 |
| TG23 | A page of the menu to join a group; who is here; a name by each player | TG9; a mockup the owner agreed to | 5 to 8 |
| TG24 | Figures of an evening from two homes; a yes or no on a second road | All before; a push to `rebuild` | 4 to 6 |

## To orbit and to other worlds

### A ship told by what holds it (TG17)

- **Touches**: `sim/src/flying.rs`: `Flying` holds the ship on the land, high up from its planet's middle (`aloft`), far off (`far`) and in space by a body (`space`, `carry`).
  `net/src/told.rs` `Flies` says which, and gives the place in that frame. Every other machine carries the ship forward **in the frame it was told in**: one that hangs still above a planet moves
  with the planet's turn, and carried by its speed alone it would drift from where its pilot has it. `desk/src/piloting.rs` (`rechart`, `told_again`) lays it on one's own chart as today.
- **Test**: three driven copies: the pilot, one aboard, one on the ground. A climb by keys until the air is left, half a turn round the planet, and down to the gate. The passenger's shots
  against the pilot's at six of the server's moments, the horizon and the sun at the same place in both. The one on the ground sees it leave and come back, and his `others` gives its height
  within what its speed allows in 0.2 s. With `line 150 50 5%`.
- **Budget**: the same 56 bytes, 20 times a second. At 3,000 m/s a ship is carried forward some 500 m between what was told and now: its place holds, a turn begun since is 0.2 s late.
- **Not in it**: another body taking the ship.

### From world to world, each on his own machine (TG18)

- **Touches**: `desk/src/switching.rs` (`Others`: the worlds of its system made ahead as the jumper nears them), `ahead.rs`, `beside.rs`, and `Piloting::over_to`, by which another body takes
  the ship. The pilot's machine says so once; the server moves the ship and all aboard to that world's list. **A passenger's machine makes the next world from the same `Body`**, so it should by
  itself: this step is where that is seen to be so, or mended.
- **Test**: two driven copies, pilot and passenger, from the gate of world 3000 to one of its moons and down (`world`'s way of naming a body). Shots of both at six moments: the same world
  ahead, the same moment it takes them. Then the passenger's copy made slow on purpose: he sees the moon coarser for a while, and nothing waits for him.
- **Budget**: one message as a body takes the ship. A frame: making a world ahead costs each machine what it costs alone today.
- **Not in it**: the far world's own jumper (TG19).

### Two jumpers (TG19)

- **Touches**: `desk/src/shipped.rs`: `Flown` holds one `Shipped`, and `Flown::jumper_beat` (`jumpered.rs`) tells one. `draw/src/ship.rs`: its meshes are laid once; each draw call has its block;
  it has a picture of its own for the sun's depth, 2,048 px a side (`SUN_PX`). One `Shipped` for each ship in the world's list; the sun's own picture only for the ship one is in, or the nearest.
  `desk/src/heard.rs` `ship_heard`: each heard at its place. On the server, a ship belongs to the world it was parked by; in another's list it is a guest.
- **Test**: one driven copy lands by a moon's gate, beside the jumper parked there: shots of both from 5 m, 200 m and 2 km; a second copy boards the parked one. Then alone, in a turn of its
  own: `frames 5` with one and with two, near and at 2 km.
- **Budget**: 0.5 ms at the most for a second jumper near, measured here: it is 99,000 triangles close up and 13,100 far off (`rust/docs/systems/the-jumper.md`), and no figure of its frame cost is
  in our docs.
- **Not in it**: a jumper for each player.

### The star map shows the others (TG20)

- **Touches**: `desk/src/whereabouts.rs`, which tells the screens where one is, and `ui/src/map/`. The server already tells each player who of his group is on which world; the map marks them,
  and on one's own world where they are.
- **Test**: two driven copies on two worlds: `screen` of the map names the other and his world; both on one world, 3 km apart: his mark is where his `here` says.
- **Budget**: none more.
- **Not in it**: a way to go to him.

## All the rest

### The others heard (TG21)

- **Touches**: `desk/src/heard.rs`. `steps` makes one's own steps by `sound::events::body`, whose `at` is "none for one's own": **it takes another's place already**. Each other on foot within
  earshot makes his steps there, on his own ground; a jumper one is not in is heard from outside, where it is (`ship_heard`). All through the place, as every sound. The gate's sounds come by its cues (TG11).
- **Test**: a driven copy is silent: what is heard is asked in words (the hearing's own list of what sounds, where and how loud; an order for it in the game if the editor's `sound` does not
  serve). The other walks round one at 5 m on gravel, then on grass: his steps are told on the right side, of the right ground. A jumper passes at 100 m.
- **Budget**: no bytes: worked out from what is told already.
- **Not in it**: voices; anything the sound's own plan has not made.

### The grass bends under them (TG22)

- **Touches**: `world/src/moment/trodden.rs`: `Trail` keeps 16 places (`TRAIL`) of one walker, and `Flown.trail` is told to the card by `Scene::grass_trodden`. The others near enough to be seen
  in the grass get theirs, the card told the nearest places of all.
- **Test**: two driven copies in tall grass: a shot of the other walking through it, and of the way he left.
- **Budget**: a frame: the same block, filled from more feet.
- **Not in it**: a way left for those who come later.

### Who is here, and the way in (TG23)

- **First**: a mockup for the owner, by [the interface's rules](../../UI_STYLE.md): the page, the list, a name by a player. What is built follows it closely.
- **Touches**: `ui/src/menu.rs`, `pages.rs`, `settings.rs`, `stored.rs`, `toast.rs`, `help.rs`; `desk/src/screened.rs`, `hinted.rs`. A page to play together: the group's word, one's name,
  on or off; who is here and on which world; a word when one comes or leaves. Its "?" texts. What a page of the site keeps of it (the name, never the word) goes in /legal.
- **Test**: two driven copies: the word typed by `type`, `click`; `screen` lists the other; the other closed: the list says so.
- **Budget**: none.
- **Not in it**: accounts and friends; speech or written chat.

## Measured (TG24)

- **Makes**: the server counts, for each list, bytes in and out and messages thinned, a line in its log each minute while anyone is there: no name, no address. The game counts how often
  another's news is older than 250 ms, told by `here all`.
- **Test**: on the owner's word, a push to `rebuild`. An evening on the test site: two homes at least, one of them on a poor line, a desktop program and a page among them, an hour of walking,
  dialling and flying together.
- **Decides**: a second road for loose messages ([part 3](03-what-carries-the-messages.md)) only if news older than 250 ms is met more than once a minute on an ordinary line. It would be a plan
  of its own: two more dependencies, and a listener the host's front door must let through.
- **Budget**: what is measured is held against [part 4](04-what-is-shared.md)'s sums: 2 kB a second up a player, 13 kB a second out of the server for four.

## Left out on purpose

- **A server that runs the rules**, against cheats: the day something can be won ([part 2](02-the-layouts.md), layout B).
- **Accounts and friends** in the desktop program; **speech**; **written chat**.
- **More in a world than a group's most**: TG3's figure sets it.
- **Things carried, stones or plants moved**: the game has none to move today. The day it has, each is its mover's until let go ([part 6](06-how-others-do-it.md), Fiedler's rule).
- **Another's lamp lighting the land**: after the new light's many lamps.
- **The 2D game**: untouched, its gates its own.
