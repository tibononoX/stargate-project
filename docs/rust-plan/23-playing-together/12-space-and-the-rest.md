# 23, part 12: to orbit and to other worlds, all the rest, measured

Part of [playing together](../23-playing-together.md), its [plan](08-the-plan.md). **Agreed by the owner on 2026-12-24; nothing of it is in the game or on the server.** The last three phases.
Paths from `rust/` unless they start with `server/`. Budgets are ceilings proposed, not figures measured.

## Its steps

| Step | Its name, and what the players then see | Leans on | Hours |
|---|---|---|---|
| TG20 | **A ship told by what carries it.** A group flies up out of the air and round its planet; one on the ground sees them go | TG19 | 5 to 8 |
| TG21 | **From world to world, each on his own machine.** They cross to a moon and land, with no cover and no wait, each on his own machine | TG20 | 3 to 5 |
| TG22 | **The star map shows the others.** The star map shows where each of the others is, and each jumper | TG10, TG15 | 2 to 3 |
| TG23 | **A jumper through the gate, with all aboard.** A jumper flown through the gate with all aboard: all arrive together in it | TG21; the game alone has it since 2026-12-28 | 4 to 6 |
| TG24 | **The others heard.** The others' steps and their jumpers heard, where they are | TG5, TG17; the sound's steps on the same file merged | 3 to 5 |
| TG25 | **The ground answers them.** The grass bends under the others too, and their prints stay | TG5 | 3 to 4 |
| TG26 | **Playing together in the menu, and who is here.** Playing together turned on in the menu, with its sign-in; who is here; a name by each player | TG10; a mockup the owner agreed to | 6 to 10 |
| TG27 | **Measured.** Figures of an evening from two homes; a yes or no on a second road | All before; a push to `rebuild` | 4 to 6 |

## To orbit and to other worlds

### A ship told by what carries it (TG20)

- **Touches**: `sim/src/flying.rs`: `Flying` holds the ship on the land, high up from its planet's middle (`aloft`), far off (`far`) and in space by a body (`space`, `carry`).
  `net/src/told.rs` `Flies` says which, and gives the place in that frame. Every other machine carries the ship forward **in the frame it was told in**: one that hangs still above a planet moves
  with the planet's turn, and carried by its speed alone it would drift from where its pilot has it. `desk/src/piloting.rs` (`rechart`, `told_again`) lays it on one's own chart as today.
- **Test**: three driven copies: the pilot, one aboard, one on the ground. A climb by keys until the air is left, half a turn round the planet, and down to the gate. The passenger's shots
  against the pilot's at six of the server's moments, the horizon and the sun at the same place in both. The one on the ground sees it leave and come back, and his `others` gives its height
  within what its speed allows in 0.2 s. With `line 150 50 5%`. TG18's check of a rider runs all through: no beat out.
- **Budget**: the same 56 bytes, 20 times a second. At 3,000 m/s a ship is carried forward some 500 m between what was told and now: its place holds, a turn made since is 0.2 s late.
- **Not in it**: another body taking the ship.

### From world to world, each on his own machine (TG21)

- **Touches**: `desk/src/switching.rs` (`Others`: the worlds of its system made ahead as the jumper nears them), `ahead.rs`, `beside.rs`, and `Piloting::over_to`, by which another body takes
  the ship. The pilot's machine says so once; the server changes the ship's world, and with it the list of all aboard. **A passenger's machine makes the next world from the same `Body`**, so it
  should by itself: this step is where that is seen to be so, or mended.
- **Test**: two driven copies, pilot and passenger, from the gate of world 3000 to one of its moons and down (`world`'s way of naming a body). Shots of both at six moments: the same world
  ahead, the same moment it takes them. Then the passenger's copy made slow on purpose: he sees the moon coarser for a while, and nothing waits for him. The moon's gate has its own ships,
  and the one flown in.
- **Budget**: one message as a body takes the ship. A frame: making a world ahead costs each machine what it costs alone today.
- **Not in it**: a gate gone through by ship (TG23).

### The star map shows the others (TG22)

- **Touches**: `desk/src/whereabouts.rs`, which tells the screens where one is, and `ui/src/map/`. The server already tells who is on which world, and each ship's; the map marks them, and on
  one's own world where they are, as places of its one store ([the maps](../31-the-maps.md), MP1), so that one can be set as where one goes (MP2).
- **Test**: two driven copies on two worlds: `screen` of the map names the other and his world; both on one world, 3 km apart: his mark is where his `here` says.
- **Budget**: none more.
- **Not in it**: a mark shown to the others, a ping: the maps' MP14.

### A jumper through the gate, with all aboard (TG23)

The owner, 2026-12-24: "Jumper will be able to go through the stargate later on". **The game alone has it since 2026-12-28** ("Yes, it went through!"): flown in hover mode, its pods in, nose first; the wormhole takes it once its tail is
through; it is carried out of the gate there, then its pilot's again (`sim/src/flown_through.rs`, `desk/src/watered.rs`). The Tel'tak is wider than the ring and does not go.

- **Touches**: `desk/src/watered.rs` (`wets`, `flown_out`), `tripping.rs`, `Flown::ships_left` (`berths.rs`); `server/src/together/ships.ts`, `gates.ts`.
- **What**: the pilot's machine tells the gate's door that the ship goes in. The server takes the ship and all aboard out of that world's list, **together**, and puts them in the other's when
  the machine that holds the ship says it has that world. Each rider's machine makes the far world as the wormhole opens, as alone. One whose machine is slower rides on in the ship as the
  others have it, and sees the far world come in round him as his machine has it: nobody waits, and nobody is left in the wormhole or on the first world.
- **Test**: three driven copies in one jumper, one made slow on purpose: through the gate and out. All three `others` have all three aboard on the far world; TG18's check of a rider: no beat
  out, through the ride and the arrival; a fourth copy on the far world sees the ship come out nose first.
- **Budget**: a few messages a crossing.
- **Not in it**: the gate dialled from inside the jumper, which is the game alone's, for later ([the backlog](../../backlog/03-the-3d-game.md)).

## All the rest

### The others heard (TG24)

- **Touches**: `desk/src/heard.rs`. `steps` makes one's own steps by `sound::events::body`, whose `at` is "none for one's own": **it takes another's place already**. Each other on foot within
  earshot makes his steps there, on his own ground; each ship one is not in is heard from outside, where it is and by its own craft's sounds, late by its distance and with its rip past the speed of sound (`desk/src/heard/ship.rs`), which who flies it does not hear. All through the place, as every sound. The gate's sounds come by
  its cues (TG12).
- **Test**: a driven copy is silent: what is heard is asked in words (the hearing's own list of what sounds, where and how loud; an order for it in the game if the editor's `sound` does not
  serve). The other walks round one at 5 m on gravel, then on grass: his steps are told on the right side, of the right ground. A jumper passes at 100 m.
- **Budget**: no bytes: worked out from what is told already.
- **Not in it**: voices; anything the sound's own plan has not made.

### The ground answers them (TG25)

- **Touches**: `world/src/moment/trodden.rs`: `Trail` keeps 16 places (`TRAIL`) of one walker, and `Flown.trail` is told to the card by `Scene::grass_trodden`. The others near enough to be seen
  in the grass get theirs, the card told the nearest places of all. `sim/src/tracks.rs`: each other shown leaves his prints as oneself does (`desk/src/personed.rs` `treads`), and each ship its marks (`tracked.rs` `hull_lies`), in
  one's own list of that world; a page keeps none past its visit, as alone.
- **Test**: two driven copies in tall grass: a shot of the other walking through it, and of the way he left. The same on snow: his prints lie where he walked, on both machines within 0.1 m.
- **Budget**: no bytes. A frame: the same block, filled from more feet; the ground painted again for each print, at the most two boxes a frame as today.
- **Not in it**: the grass's way, and the prints of who walked there before one came.

### Playing together in the menu, and who is here (TG26)

- **First**: a mockup for the owner, by [the interface's rules](../../UI_STYLE.md): the page, the list, a name by a player. What is made follows it closely.
- **Touches**: `ui/src/menu.rs`, `pages.rs`, `settings.rs`, `stored.rs`, `toast.rs`, `help.rs`; `desk/src/screened.rs`, `hinted.rs`. A page to play together: on or off; signed in as whom,
  the code to compare while TG7's page is waited for, signing out; who is here and on which world; a word when one comes or leaves. Its "?" texts. **Off, nothing is asked and no line is
  opened**: the game alone is as it is today.
- **Test**: two driven copies: turned on by `click`; `screen` shows the code, then the account's name, then lists the other; the other closed: the list says so; turned off: `others` is empty
  and the server's list has lost one.
- **Budget**: none.
- **Not in it**: friends; speech or written chat; anyone who is no admin.

## Measured (TG27)

- **Makes**: the server counts, for each list, bytes in and out and messages thinned, a line in its log each minute while anyone is there: no name, no address. The game counts how often
  another's news is older than 250 ms, told by `here all`.
- **Test**: on the owner's word, a push to `rebuild`. An evening on the test site: two homes at least, one of them on a poor line, a desktop program and a page among them, an hour of walking,
  dialling, flying and riding together.
- **Decides**: a second road for loose messages ([part 3](03-what-carries-the-messages.md)) only if news older than 250 ms is met more than once a minute on an ordinary line. It would be a plan
  of its own: two more dependencies, and a listener the host's front door must let through.
- **Budget**: what is measured is held against [part 4](04-what-is-shared.md)'s sums: 2 kB a second up a player, 13 kB a second out of the server for four.

## Left out on purpose

- **A server that runs the rules**, against cheats: the day something can be won ([part 2](02-the-layouts.md), layout B).
- **Anyone who is no admin**; friends; **speech**; **written chat**.
- **A ship locked to its player.**
- **Things handed over or put down, stones or plants moved**: what one carries is one's own ([the kit](../30-the-person.md)); the game has none to move today. The day it has, each is its mover's until let go ([part 6](06-how-others-do-it.md), Fiedler's rule).
- **Another's lamp lighting the land**: the new light's many lamps are there since 2026-12-24 (L3c); what one more costs is looked at with TG5.
- **The 2D game**: untouched, its gates its own.
