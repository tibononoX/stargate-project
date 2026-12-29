# The Ascended Editor, part 08: an open copy driven by goals, not by keys

Part of [ASCENDED_EDITOR_PLAN](../ASCENDED_EDITOR_PLAN.md). What comes after [part 07](07-driven-while-open.md), whose orders all stay. Researched and written 2026-12-23
by Doc - Research and plans; for Tool - Ascended Editor, which keeps the tool. DG1 and DG2 are to be built now (the owner, 2026-12-23,
asked whether that session should build the first two steps: "Build them"); then DG3 (the owner, 2026-12-23, asked
whether to build dialling and going through the gate by one order: "Build it"); DG4 waits for their OK. **DG1, DG2 and DG3 done 2026-12-23.** Kept true from here on by
Tool - Ascended Editor.

## What the owner asked (2026-12-23)

"how can we optimize the driving feature recently implemented for sessions to be much more efficient at controlling the game? I just saw the jumper session walk onto the
jumper, then take a screen, analyze it, figure it it was on its side, then give orders to go around it etc, it's not fluid and I'm sure it can be optimized"

## Where the time goes today

Measured from the two sessions' own records of that morning, first command to last answer:

| | Up to a jumper, aboard, powered, just off the ground (Game - Spaceships) | To the DHD, a world dialled, through (Debug - Tickets) |
|---|---|---|
| In all | 190 s | 89 s |
| The game and its answers | 101 s | 62 s |
| The session reading, thinking, writing the next orders | 89 s | 26 s |
| Commands sent; pictures looked at | 15; 14 | 7; 6 |

The game answers an order at once. What is slow is that **a session cannot steer**: between two commands some 6 s go by while it thinks, so whatever is steered by looking
(walk a bit, look, turn, walk a bit) goes in jerks. Fewer, larger orders are the cure; a faster reply or a live picture is not. In the jumper's run:

- **Walking by dead reckoning.** `face "jumper"` then `key W 5` ends against its side: the order knows its middle, not its tail nor what is in the way. Three commands to get
  behind it. The other session walked past the DHD the same way, and took three commands to stand where it opens.
- **The use key pressed blind.** F pressed three times, from too far twice, each with a `wait 4` and a picture to find out. The game works out what F would act on
  (`sim::aboard::looked_at`) and has the words for it (`does_to`: "Lower the ramp"), but no order tells them, and **the game shows them to nobody**: no player on foot is told either.
- **The wrong seat.** It sat in a rear seat, from which the jumper isn't flown, and spent about a minute finding out why the power key did nothing: the answer says "sat in the jumper"
  and not which seat, and the game's own hint offers "Power" there too, where it does nothing.
- **Waits by guess**: `wait 4`, `wait 2`, 39 s of the 65 s of orders counted. The ramp takes 3 s; it was 4 s each time, also the two times nothing moved.
- **A picture to check each step**, for things the game could say in a line: the ramp is down, one is aboard, the seat, the power.
- **Answers cut by hand**: every session pipes them through `grep` to take out the compass's figures ("75", "105", "SE") and the lines it doesn't want.
- **Small stops**: after a `go` the mouse is free, so `turn` is refused ("click in the view first") and all after it is left undone; another session lost a whole list of orders so.

## How others do it

- **Croteam's bot, which plays The Talos Principle through**: markers in the level say where to go and what to do there, and the bot finds its own way between them, so it still works when
  the level changes. Nothing drawn, it plays the game in some 20 minutes, against 4 to 5 hours for a person. ([PlayStation Blog](https://blog.playstation.com/2015/09/25/the-talos-principle-on-ps4-designing-ai-to-test-a-game-about-ai/), read whole)
- **Playwright**, which drives web pages: each action waits by itself until its target is there, still, enabled and not covered, then acts, or fails with a time limit; no fixed waits.
  ([its docs](https://playwright.dev/docs/actionability), read whole). Our `click "name"` does this already; nothing in the world does.
- **Voyager**, a language model playing Minecraft: one action is a small program made of ready orders ("mine", "craft"), never keys; the game answers in words, with why ("I cannot … because I need: 7 more iron ingots");
  what worked is kept and used again. Without its check of each result it found 73 % fewer things. It sees no pictures at all. ([paper](https://arxiv.org/html/2305.16291), read in part)
- **Orak**, models at twelve games: with the game's state as text they do far better than from pictures alone (Stardew Valley: 81 against 0 for one, 54 against 0 for another). ([paper](https://arxiv.org/html/2506.03610v3), figures from a summary, not checked in its table; the models are of 2024 and 2025)
- The other side: some work gives models only keys and mouse, so that one way serves every game ([Game-TARS](https://arxiv.org/html/2510.23691v1), a search's summary only). We have one game, and its code: no reason to.

All agree on three things: **orders by goal, the game finding the way; each order waits for its own effect; answers in words, with why.**

## The design in short

**One order for one thing a player does**, carried out by the game over as many frames as it takes, with keys and mouse as today, so that what a player could not do it cannot either.

| Order | What it does | It is done when |
|---|---|---|
| `walk "the ramp"` | finds a way round what stands there, runs it, stops where that thing can be used | one stands there; else how near it came and what is in the way |
| `use "the ramp"` | walks there if needed, looks at it, makes sure F would act on that very thing, presses | the ramp has stopped moving; it says "down" |
| `sit "the pilot's seat"` | lowers the ramp and opens the door if they are shut, goes aboard, sits | one is seated, in that seat |
| `power on`, `leave` | their keys | the power is up; one stands |
| `dial "Alaris"` | the DHD walked to, its book, its keys, its dome | the gate is open; `through` walks into it and waits for the other side |
| `fly up 200`, `fly to 25.9,41.3 500`, `land` | the jumper flown by its own controls | it is there, and still |
| `be "in the pilot's seat"` | put there at once, powered, no walk | the next frame |

- **The way found** (`walk`). A grid of the ground round him, a square each 25 cm, 40 m wide, made when asked: shut where his body would touch what `sim::foot` stops him by (the jumper's sides,
  trunks, rocks, the gate, the DHD) or where the step is too high. The shortest way over it (A*), its corners cut straight, walked by turning the view and holding W. Not 1 m gained in 2 s: a new way
  once, then it stops and says why. Farther than that, straight on, a new grid as he goes.
- **Where one stands to use a thing** is not written by hand: of the open squares within reach, the nearest from which the game itself says F would act on it (`looked_at`; `part_at` for the DHD). A ramp moved or a
  seat added needs nothing new here.
- **Every thing has a name, a place and a state**, told by `here`, in a few lines, such as:

      on foot, 14.9 m from the jumper, by its left side; F: nothing in reach
      the jumper: ramp up, door open, power off. the ramp: 17.2 m to walk
      the gate: idle, 12.0 m. its DHD: 8.5 m

- **Only what is of use**: the compass's figures, the clock and the width of the view leave `here` and `screen` (`screen all` has them); after an order, only what changed.
- **When an order fails, all one needs is in its answer**: why, `here`, and a picture taken by itself. No second command to find out.
- **The view is caught by itself** when an order needs it and no menu is open.
- **Pictures in one sheet**: `sheet a.png` lays out all the shots since the last one, small, each with its name: one look in place of six.
- **`be` is for reaching the place where one's work begins** (the HUD, a view, a far land), and says so in its answer. Whoever changed the walk, the ramp or the seats goes there on foot: the rule of
  [WORKFLOW](../WORKFLOW.md), 5, stays, "as a player would".

**Expected**, reckoned and not measured: the jumper's run, `sit "the pilot's seat"`, `power on`, `fly up 3`, `shot`, is one command of some 15 to 20 s (18 m at a run, 5 s; the ramp, 3 s; up it and to the seat, 4 s; the
power) and one picture, where it took 190 s, 15 commands and 14 pictures. By `be`, 2 or 3 s. The owner sees one continuous move.

**Left out**: a live picture for the session, or finer keys (it would still think 6 s between two); the game run faster than life (it would save some 10 s of the 20, but the ramp, the doors, the sound and the jobs go
by several clocks: to look at again if long flights are tried often).

## The phases

Each leaves every order of today working. Hours are of a session's own work, not counting the wait for a turn to build.

### DG1. The answers

`here` and `screen` cut to what is of use; what F would do, which seat, the ramp's and the door's state; the view caught by itself; `here` and a picture with every failure; `sheet`.
**It ends when**: the jumper's old run done again with today's keys never presses F at nothing nor sits in the wrong seat unknowingly; no session needs `grep`. Tests: what F would do, told from near, from too far and from behind; each seat by its name.
A quarter to half an hour.

**Built 2026-12-23**, in `desk/src/driven/round.rs` (what stands round one and how it is) and `sheet.rs`. What the code showed better than the design above:

- **What an order changed is told by itself**: how all is (what one does, what F would do, the ramp, the door, the power, the gate, the screen open) is read before and after each
  order, and only what differs is said: `key F  ->  F: raise the ramp; the ramp: going down`.
- **F at nothing** says how far off what one looks at is, up to 12 m: `F: nothing: the ramp is too far, 2 m at the most (5.3 m)`.
- **The jumper's distance is from its hull**, 0 within it, with the side one is on ("behind it", "ahead of its nose"), not from its middle: its middle is what sent `key W 5` against its side.
- **`screen "Saved"`** gives the lines with that word alone: what `grep` was used for. `here all` and `screen all` have the rest.
- **The picture of a failure** is `wrong.png`, beside the answers, one at a time; it is not put in the next sheet.
- **`go` from 60 km up and higher** waited a minute for a ground never read from there, then stopped the rest: done now as the eye is there, and it says no ground was read.
- `here` tells how far to walk with DG2, which finds the way.

**Tried**: the jumper's old run again by today's keys, in a driven copy: from before the gate to 7 m up in five commands and some 30 s, thinking and all, steered by the words alone (190 s, 15 commands and 14
pictures before). F was never pressed at nothing, the pilot's seat told from the co-pilot's before sitting. The ramp had to be jumped onto (ticket 99, the game's own).

### DG2. Walk, use, sit

The grid and the way over it, `walk`, `use`, `sit`, `power`, `leave`, each waiting for its effect; `wait "the ramp" down` for the rest.
**It ends when**: from each of eight places round the jumper, 15 m off, `sit "the pilot's seat"` gets there with one command, on level ground and on a slope, with trees between; shut in, it says so within 10 s. Tests: a way round a wall, through a door, none at all; the
jumper boarded from its nose, with no window (as `he_walks_aboard_and_sits_down` does now, which could then use it).
Half an hour to an hour and a half. The risk is here: the jumper's floors, at a height of their own over the land, on a slope most of all.

**Built 2026-12-23**, in `desk/src/driven/`: `goals.rs` (each order, step by step), `things.rs` (what is named, and from where F acts on it), `way.rs` (the way over the squares, pure), `meets.rs` (what stands there, as the walk
itself is stopped by it), `walk.rs` (walked by the keys and the mouse). What the code and the first tries showed better than the design above:

- **The squares lie along the jumper**, down its middle: its aisle and its door are hardly wider than one, and squares laid otherwise find no way in.
- **What is too high to step up is jumped onto**, where nothing goes round it, and the answer says so: `he had to jump up 0.43 m, too high to step up`. World 3000's ramp hangs so over a dip (ticket 99, the game's own), and a
  step's edge keeps one off it by one's own width: the jump goes over up to 75 cm, only where one fits in the air, and up to 1.2 m, which a test holds to the game's own jump.
  So a ramp one cannot walk up is told, not hidden; one that hangs higher too, by how much.
- **He slides on once W is let go**, some 35 cm from a run: let go in time before a sharp turn and near the end; from a jump or a fall he stands still first, then a new way from there.
- **The ramp is waited for to the last hair**: till it rests it is walked onto nowhere.
- `use "the DHD"` waits for its book, whose state is told as the rest (`the address book: open`). `face "the ramp"`, a seat too (UI - Jumper HUD: "the jumper" is not on the ramp's line).
- `here` tells how far to walk to the ramp and to the DHD, or that there is no way.
- The driven copy hands its world to the orders (`Drives::world`): a test drives one so with no window (`desk/tests/driven.rs`).

**Tried in the open game**: world 3000, among its trees, from eight places 15 m round the jumper, its ramp up each time: eight of eight by one command, 11.7 to 14.6 s, a jump up the ramp's foot in each. On slopes, what
the ramp's foot hangs over the ground being measured each time: world 3017 (1.15 m), eight of eight in 12.3 to 27.7 s, up to three jumps to get onto it; world 3031 (0.8 m), four of four in 10 to 14.4 s; world 3010 (2.77 m) refused
in 6 s, with why: no jump gets up it (ticket 99, the game's own). The DHD's book opened by one order, 2.8 s. Shut in, no way out, said at once.

**What it takes**: the same as was measured above, from before the gate, `sit "the pilot's seat"`, `power on`, `key Space 3`, `shot up.png`:

| | Before | By goals |
|---|---|---|
| In all | 190 s | 15.6 s (12.3 to the seat, 3 of them waiting for the ramp; 0.1 the power; 3.1 up) |
| Commands; pictures looked at | 15; 14 | 1; 1 |

### DG3. Dial and be

`dial`, `through`, `be`: what the DHD's three commands and seven clicks do in one; seated at once by what `--resume` keeps already (`resume.rs`: the jumper, its power, the seat).
**It ends when**: a world dialled and gone through with one command; seated and powered with one, the HUD up. A quarter to three quarters of an hour.

**Built 2026-12-23**, in `desk/src/driven/`: `dial.rs` (which world a name means, what is to be pressed next by how the gate is, pure), `be.rs`, the rest in `goals.rs`. What the code showed better than
the design above:

- **No address book, no freed mouse**: through his own eyes the use key presses the symbol he looks at, so `dial` looks at each symbol of the address and presses it, then the dome, as one who knows the
  address does. The next symbol is looked for while the gate takes the last. He stands before the dial for it: from behind, the dome hides some ten of
  the 39 symbols; and on a slope, from ground lower than the DHD's, a symbol may hide
  another, or the dome: he goes to where he sees what he is to press, by the game's own rule; a test looks at each from every place, five heights.
- **What is to be pressed is asked of the gate each time**: symbols of another address on it are let go of by the dome, a gate open to elsewhere is shut first, a world whose gate is gone or that
  cannot be dialled from there is refused with why, before a step is taken.
- **A world by its name, its beginning, its address or its number**; the answer names it: `the gate: open, ... to Chulak (world 1700000203), ready to go through`.
- `through` waits till the wormhole is calm, walks round to the front of the gate and straight into it, and is done once one stands before the other gate, all of that world in.
- `be` takes any seat, and `"the gate"`: on foot before it, from wherever one is (after a `go` far off nothing brought one back). Its answer says `put there at once, as no player gets there`.
- One who came through cannot dial out from there: the game lets him shut no wormhole that comes in, for up to 38 minutes (ticket 114, the game's own). `dial` says so; `world` opens one anew.

**Tried in the open game**: from before world 3000's gate, `dial "Chulak"`, `through`, `here`, `shot`: one command, 34.3 s, of which the ride in the wormhole, Chulak being made meanwhile, some 20 s, and the gate's own locking and opening 5;
nothing thought between. The same took 89 s, 7 commands and 6 pictures. One dial, 11 s; open to elsewhere, the gate shut and dialled again, 11.6 s. A gone gate, a gate at rest, one that a wormhole comes in by: each refused at
once, with why. `be "the pilot's seat"`: 1.5 s, its HUD lit in the picture taken at once; from some thousands of km off too, and aboard as the jumper hangs in the air.
On the slope that the mountains' second step had put that gate on (ticket 115, mended since): the DHD found and dialled from there in 9 s, from flight or with the camera behind him; the DHD is aimed
at by its dome since, whatever the ground's lean. With the address book open `dial` is refused, and says that Esc shuts it. `use "the DHD"` before an open gate presses its dome, as F would: the gate shuts.

### DG4. Fly

**Moved** to [part 13](13-driving-better.md), as its step DG10, for both ships.

`fly up`, `fly to`, `land`, by the jumper's own stick and throttle, its own guards on. **It ends when**: from the gate to a place 20 km off and down again, with one command, nothing struck.
Half an hour to an hour and a half; the least needed, so last.

With each: the recipe ([driving an open copy](../../rust/docs/recipes/driving-an-open-copy.md)) says the goal first and the keys after, or sessions will go on by keys.

## What is the owner's to choose

1. **Whether it is built, and when.** DG1 and DG2: "Build them"; DG3: "Build it" (the owner, 2026-12-23). Still theirs: DG4, when a session needs it.
2. **`be`, going straight to the seat** (DG3). Built with DG3, with the rule above: or each check of the HUD walks to the jumper again.

## Found on the way, not part of this

- On foot, the game never tells the player what F would do ("Lower the ramp", "Sit in the pilot's seat"): the words are in `sim/src/aboard/used.rs`, used by its tests alone.
- Sat in a seat the jumper isn't flown from, the hints offer "Power", which does nothing there (`desk/src/screened.rs`, `hints`: it asks whether one is seated, not `pilots()`).
