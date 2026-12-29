# 23, part 9: one state for all that plays, and two copies that see each other

Part of [playing together](../23-playing-together.md), its [plan](08-the-plan.md). **Agreed by the owner on 2026-12-24; nothing of it is in the game.** These two phases need no server, no
dependency and no sign-in: they hold for any layout. Paths from `rust/`, as on `rust-conversion` that day. Every budget is a ceiling proposed, not a figure measured.

## Its steps

| Step | Its name, and what the players then see | Leans on | Hours |
|---|---|---|---|
| TG1 | **Several people on the card.** Nothing. Who builds: eight copies of oneself standing in a row, and what each costs a frame | Nothing | 4 to 6 |
| TG2 | **Oneself, the first of a list.** Nothing: the game as before | TG1 | 6 to 10 |
| TG3 | **A double of oneself, through a poor line.** Nothing. Who builds: a double who walks, runs and jumps as one did a moment ago, three paces to one's right | TG2 | 8 to 12 |
| TG4 | **A line between two programs on one machine.** Two programs on one machine, on one world: in each, the other's person, where he is | TG3 | 5 to 8 |
| TG5 | **The other shown well.** The other seen well from 2 m to 2 km, through a poor line, and gone when he leaves | TG4 | 4 to 6 |

## One state for all that plays

### Several people on the card (TG1)

- **Touches**: `draw/src/person.rs`. Today `Person` holds one block, `prs` (72 joints of 12 numbers), one `here` and `shown`, one group for his shadow; `Scene::person_told(queue, now, seen)` takes
  one person (`Shows`: whole, or as his own eyes see him) and `person_cast` casts one. The corners of each body, a man's and a woman's, stay laid once (`person_put`); each person shown gets a block and a group of his own, as each of the jumper's draw calls has (`draw/src/ship.rs`
  `ship_drawn`); `person_told` and `person_cast` go by a person's number. `desk/src/personed.rs` `Personed::beat`, which tells `u_bones`, passes its number.
- **Makes**: an order, `doubles 8` (`desk/src/driven/orders.rs`): so many more of oneself drawn in a row, 1.5 m apart, each with one's own bones moved aside. For who builds alone.
- **Test**: one driven copy: `be "the gate"`, the view from behind, `doubles 8`, `shot`. Then, alone in a turn of its own, `frames 5` with 0, 1, 4, 8 and 16 of them, in the view and behind one's back.
  The figures go in this page and in `rust/docs/systems/the-person.md`.
- **Budget**: no bytes. A frame: 1 ms at the most for eight in view, drawing and shadows together; the card, 3,456 bytes a person. **This step is what measures it**: no such figure is in our docs.
- **Others are always whole**: `Shows` is for oneself alone, since one sees one's own body through one's eyes (2026-12-29).
- **Not in it**: a body of their own (each has one's own pose); anything of a network.

### Oneself, the first of a list (TG2)

- **Touches**: `desk/src/walking.rs`. `Walking` holds his mover (`walker`) and his body (`person`) beside what is one's own alone: the camera (`rig`, `view`, `drawn`, `bob`), the map's view (`map`,
  `pan`), what he bumps into (`met`, `joined`). The mover and the body leave it for the list; `Walking` keeps the rest and reads and writes oneself there. Who reads `walking.person` today, and then
  reads the list: `flown.rs` `seen_beat` (his body told to the card), `torch.rs` `torch_beat` (his chest, for the lamp), `aboarding.rs` (sitting down), `ascended/src/models/facts.rs`.
  What he carries (`Flown::kit`, `sim/src/kit.rs`, his flashlight in it) goes with him; the ship's headlight (`desk/src/torch.rs` `Torch::head`) is the ship's. His prints (`Walking::prints`) are told as his.
- **Makes**: `sim/src/people.rs`: `Someone` (his `sim::foot::Mover`, his body `sim::person::body::Walker`, which body it is, his `sim::kit::Kit`, the seat he is in) and `People`, the list, oneself first; pure, no card, no
  key. `desk/src/people.rs`: what the card is told for each, with the model and the recorded motion read once for all (`Personed::new` reads them for one today, some 0.6 s).
- **Test**: nothing may change. The tests of `desk` that walk and sit; then one driven copy: `sit "the pilot's seat"`, `leave`, `dial "Chulak"`, `through`, a shot at each, laid on one sheet beside
  the same shots taken before the step. A run kept by `--resume` is read as before (`resume.rs`).
- **Budget**: nothing more in a frame, read once by `frames 5`.
- **Not in it**: the jumper and its seats (TG14); the gate (TG11).

### A double of oneself, through a poor line (TG3)

- **Makes**: the crate `net`, which may use `base` and `sim`, with no input or output, no thread and no clock of its own (`rust/docs/MAP.md`, law 1, and its row among the crates):
  - `net/src/place.rs`: a place as it is told. The world's body; the way from its middle as a face of the planet's cube, a cell and millimetres within it (`base/src/place.rs` `Ground::of` and
    `face_of`, used in play for the first time); a height in millimetres. 12 bytes. And back.
  - `net/src/told.rs`: the messages, written and read by hand as `sim/src/beat.rs` `written` and `read` are. First `Walks`, some 30 bytes: the moment, his place, his speed, the way he faces, where
    he looks, one byte for the move he is in (on the ground, crouched, leaping, and those [the person's plan](../30-the-person.md) adds: climbing, swimming), one for what he carries that is on.
  - `net/src/shown.rs`: for each other, the last eight moments told, and where he is shown at a moment given: between two of them, by a curve that uses their speeds, 100 to 150 ms behind as his
    line asks; still after 1 s without news, as the 2D game has it; gone after 5.
  - `net/src/line.rs`: the trait `Line`, to send bytes and to take those come, and `Poor`: a line that gives back what it was sent, late, unevenly, some of it lost, by a seeded sum.
- **Touches**: `desk/src/flown.rs` `Flown::beat`. After its beats, what one tells is made from `self.at` (`up`, `y`, `yaw`, `pitch`) and `walking.stands()` (the mover's speeds, facing and flags),
  20 times a second and at once when a flag changes. `desk/src/people.rs`: another's `Mover` made from where he is shown, laid on one's own chart (`Chart::flat`), his body walked after it by
  `Personed::walk` over one's own land under him, told to the card where the eye sees him (`sight.rs` `shows`).
- **Orders**: `double 150 50 5%`: a double of oneself 1.5 m to one's right, his news through `Poor` (late by so many ms, uneven by so many, so much lost); `double off`. `here` tells him.
- **Test**: one driven copy. `double 150 50 5%`, then `key W 3`, a sprint, a jump, a crouch, `turn 90 0`, a shot at each. `here` says how far behind he is, in metres and in seconds, and once
  one stands still he is 1.5 m aside within 0.05 m. With `double 0 0 0%` he is behind by the wait alone. The crate's own tests: a place written and read is the same within 1 mm, at the gate and
  on the far side of a world of 6,400 km; `Poor` with one seed loses the same messages; a place shown between two told lies between them.
- **Budget**: 600 bytes a second, before a line's own. A frame: 0.3 ms at the most for another with his body, measured here; if it is more, the far ones' bodies are worked out every other frame.
- **Not in it**: a second program; a server; the jumper.

## Two copies see each other

### A line between two programs on one machine (TG4)

- **Makes**: `desk/src/together/local.rs`, for a computer only and only in the build for who works on the game (the feature `driven`: no player's program opens a port). The standard library's
  own `TcpListener` and `TcpStream` on `127.0.0.1`, two bytes of length before each message, a thread that reads into a channel the frame empties and never waits for; behind `net`'s `Line`.
  Options, with the program's others: `--together=listen:47100` and `--together=127.0.0.1:47100`.
- **The first message**, `Hello`: the game's version, the sum of the land's rules (`RULES_SUM`, made by `desk/build.rs` `rules_sum()` and used today by `stood.rs` alone), the world's seed and body,
  a name (a driven copy's `--who`). Two that differ in version or in sum are not put together: said on the screen and by `here`.
- **Orders**: `others`: each one's name, how far he is and how much to turn to face him, what he does, how old his last news; `line 150 50 5%` puts `Poor` in the way; `wait "others" 1`.
- **Test**: two driven copies on world 3000, each with its `--who`. The first walks to the DHD (`walk "the DHD"`); the second's `others` puts him within 0.3 m of where his own `here` says he is,
  both told from the DHD. The second faces him and takes a shot. The same with `line 150 50 5%` on both. The first is closed: the second's `others` is empty within 6 s. The second opens another
  world (`world 3001`): neither lists the other. A sum changed in a test: refused.
- **Budget**: 2 kB a second each with the line's own bytes, counted in `local.rs` and told by `here all`.
- **Not in it**: more than two (the listener takes one caller: lists are the server's, TG6); a page; anything beyond one machine.

### The other shown well (TG5)

- **Touches**: `desk/src/people.rs`, `net/src/shown.rs`, `draw/src/person.rs`.
- **What**: the nearest eight shown, by TG1's and TG3's figures (the 2D game shows 24); his shadow within some 30 m only; where he says he is on the ground, his feet are put on one's own land
  under him, so that a far land drawn coarser never leaves him in the air or in it ([part 5](05-the-limits.md), 1); his news late or lost for a while, he goes on then is eased to where he is, over
  a third of a second, never through a wall of the ship.
- **Orders**: `line cut 3`: nothing passes for so many seconds.
- **Test**: two driven copies. Shots of the other from 2 m, 20 m, 200 m and 2 km (`go`), on a slope and by the DHD; he jumps off a stone; `line cut 3` while he runs, a shot each half second
  after it; behind a hill, `frames 5` shows he costs nothing.
- **Budget**: TG1's and TG3's ceilings held with eight; no more bytes.
- **Not in it**: his name over him (TG26); his lamp lighting the land (the new light's many lamps would take it, L3c: a step's end if TG1's figures leave room; until then it is seen lit and lights nothing); his head turned to where he looks, which
  one's own body does not do today either; speech.

## What the next phase needs from these

- The bytes of each message, in `net/src/told.rs`, and a file of them written by its tests, which the server's tests read (TG6).
- `Line` with nothing in it that a page cannot do: no thread and no waiting in the trait itself.
- What one more person costs a frame, written in this page. It sets how many a list may hold.
