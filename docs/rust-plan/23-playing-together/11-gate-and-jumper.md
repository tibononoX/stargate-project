# 23, part 11: the gate together, the jumper together

Part of [playing together](../23-playing-together.md), its [plan](08-the-plan.md). **Proposed on 2026-12-24; not agreed, nothing of it is in the game or on the server.** Written for the owner's
choices 1 and 3 as recommended: the server keeps what can only be one, and a world's one jumper is shared. Paths from `rust/` unless they begin with `server/`. Budgets are ceilings proposed.

| Step | What the players then see | Leans on | Hours |
|---|---|---|---|
| TG10 | Nothing: the gate as before | TG2 | 3 to 5 |
| TG11 | One dials, every player by that gate sees each chevron, the vortex and the wormhole, and hears them | TG9, TG10 | 6 to 10 |
| TG12 | All cross and meet on the other world; who arrives is seen stepping out | TG11 | 5 to 8 |
| TG13 | Nothing: the jumper as before | TG2; flying better's steps in hand merged | 6 to 10 |
| TG14 | Others seen walking up the ramp and sitting down; a seat taken is taken; the ramp and the door move for all | TG9, TG13 | 6 to 10 |
| TG15 | One flies; those aboard see the land go by; one on the ground sees it pass, smoothly | TG14 | 8 to 12 |
| TG16 | The pilot stands up, or his line is cut: the ship flies on, and another can take it | TG15 | 3 to 5 |

## The gate together

### Worlds by their seed (TG10)

- **Touches**: `desk/src/dialling.rs`. `Dialling` numbers its planets by their place in one's own book: the world one is on is `HERE = 1`, the canon worlds follow, and `world(planet)` reads
  `worlds[planet - 1]`. Two players on two worlds have two numberings. A planet is told by its world's seed everywhere: `Dialling` (`planets`, `gate`, `press`, `activate`, `dial`, `seed_of`),
  `desk/src/dialled.rs` (`Dialled.here`, `Leads`, `there`, `pick`), `booked.rs`, `tripping.rs`, `ending.rs`, `driven/dial.rs`. The book's order, the world one is on first, becomes the screens' alone.
- **Test**: nothing may change: `dialling.rs`'s and `dialled.rs`'s own tests; one driven copy: `dial "Chulak"`, `through`, `dial` back, `through`; the book looked at by `screen`.
- **Budget**: none.
- **Not in it**: any network.

### The gates are the server's (TG11)

- **Makes**, on the server, `server/src/together/gates.ts`: for each group, one `GateRuntime` (`server/src/realtime/gateRuntime.ts`, imported as it is: it takes its planets, a listener and a
  clock), its planets told by seed: every gate with its DHD, none with an iris, as `Dialling::new` has them. An ask comes as the text the rules already read (`GateEvent`), is held to the gate
  of the world its sender is on, and stepped; each state that changed and each cue go to the lists of the worlds they belong to, with the server's time. A group with nobody left is forgotten,
  its gates with it. `server/src/together/worlds.json`: the canon worlds' seeds, addresses and points of origin, **written by a test of `rules/src/canon.rs`** and failing when it is stale:
  the server has no copy of that list today. Other worlds' addresses by `packages/shared/src/address.ts` `seededAddress`, read as it is.
- **Makes**, in the game: the second side of the one door. `Dialling` is either its own, as today, or the server's: then `act` sends the ask and changes nothing, `tick` does nothing, and `gate`
  answers from the last state received. `Dialled::beat` goes on as it is, by the server's moments. A key one presses is seen going down at once; its chevron lights on the server's word.
- **Test**: the first that reads the server's real text in Rust: the server's tests write a file of states and cues, a test of `rules/src/gate.rs` reads every one (`GateState`, `Cue`).
  Then two driven copies by one gate: one does `dial "Chulak"`; after each key the other's `here` names the same chevrons lit and the same phase; both take a shot as the vortex comes
  out, at the same moment of the server's clock; a second dial while the first is open is refused for both alike. With `line 150 50 5%`.
- **Budget**: some 30 short texts a dial, 200 to 600 bytes each, to each player by that gate. The server: one more timer a group, as the 2D game's one.
- **Not in it**: the 2D game's gates, which stay their own; an iris; hidden worlds; a gate's state kept through a restart (they are at rest again, as the 2D game's).

### Through together (TG12)

- **Touches**: `desk/src/tripping.rs` (`Flown::trip`, `rides`, `arrives`), which tells the machine `EnterWormhole` as one steps in, and `ending.rs`, which tells it with `behind` or `vortex`.
  Both go through the door, so to the server. The server takes the player out of his world's list as he steps in, and puts him in the other's **when his own machine says it has that world**.
- **What others see**: he walks into the wormhole and is gone, with the gate's sound; on the other side he steps out when he arrives, late if his machine is slow. Caught by the vortex, or gone
  in by the back: gone, and back at his start as today.
- **Test**: two driven copies: the first does `through`; the second's `others` loses him as he steps in, a shot of it; the second follows; each one's `others` has the other before the gate
  there. A third copy, opened on the far world beforehand, sees both step out. One made slow on purpose arrives last and is seen to.
- **Budget**: three short messages a crossing.
- **Not in it**: the tunnel seen together (each rides alone); the boots the 2D game leaves; the wormhole's own look and sound (W3, W4, later).

## The jumper together

### The ship and its seats, apart from who looks (TG13)

- **Touches**: `desk/src/piloting.rs`: `Piloting` holds the ship (`flying`, `up`, `chart`, `here`, `high`, `bodies`, `grounds`) with one's own view of it (`cockpit`, `motion`, `feeling`).
  `desk/src/boarding.rs`: `Boarding` holds what is the ship's (`solid`, `ramp`, `door`, its lamps) with one's own sitting down (`sitting`) and the floor under one's own feet (`ground`).
  `desk/src/flown.rs`: `seated`, `power`; `torch.rs`: `head`. `desk/src/beats.rs` `Flown::step` and `seats` read and set all of them. The ship's own goes into one value; the seat one is in goes
  to oneself in the list of people (TG2); the views stay one's own.
- **Makes**: `sim/src/shared_ship.rs`: the ship as all have it: its `sim::ship::Body`, what holds it (the land, the air high up, a body in space), its ramp and door, its power, its headlight,
  and who is in each of its ten places (`sim/src/seated.rs` `places`).
- **Test**: nothing may change: `sit "the pilot's seat"`, `engine on`, a short flight by keys, `leave` in flight and a walk to the back as it flies on, a landing; shots beside those from before.
- **Budget**: none.
- **Not in it**: any network; a second jumper (TG19).

### Seats, ramp and door: the server's word (TG14)

- **Makes**, on the server, `server/src/together/jumper.ts`: for each world of a group, the jumper's ten places, its ramp and its door. Asks: this place, up from it, the ramp, the door. A
  place is given to the first who asks and refused to the next; each change is told to the list.
- **Touches**: `desk/src/aboarding.rs` (`Flown::board`, `unboard`, `use_says`) and `Boarding::used`, `Boarding::ramp`: what F does there becomes an ask; sitting down begins on the server's
  yes (some 50 to 150 ms; the sitting itself takes 0.6 s). Its lamps, which follow who is near (`Boarding::beat`), are worked out on each machine from everyone's feet. `sim/src/aboard/power.rs`:
  its power is up while anyone is in the pilot's place.
- **Others aboard**: who walks on its floors tells his place in the ship's own frame (`sim/src/aboard.rs` `aboard_at`, `carried_aboard`), and is shown there; who sits is shown set down into
  his place (`Personed::sat`).
- **Test**: two driven copies. Both do `sit "the pilot's seat"` at once: one sits, the other is told it is taken and `here` says so; he does `sit` on another place. Each takes a shot of the
  other seated. One does `use "the ramp"`: the other's `wait "the ramp" up` ends. One walks about inside: the other's `others` puts him aboard, within 0.1 m.
- **Budget**: a few messages a boarding; aboard, a walker's 600 bytes a second as on the ground.
- **Not in it**: flying.

### Flown by one, seen by all (TG15)

- **Touches**: `desk/src/beats.rs` `Flown::step` calls `Piloting::beat` every beat, pilot or not. Only the machine that **holds** the ship does so now: its pilot's. It tells the ship 20 times
  a second, some 56 bytes: the moment, its place, how it is turned, its speed and its spin, its engine, its mode, its pods, its headlight. Every other machine sets its `Body` from that, carried
  forward to now by its speed and spin, a difference eased out in what is drawn; `Piloting::eye_from` then gives a passenger his eyes from his own place, and `chased.rs` his view from
  outside. The HUD reads the same `Body`.
- **Makes**: `net/src/told.rs` `Flies`; `net/src/shown.rs`, a ship shown where it is now.
- **Test**: three driven copies: the pilot, one behind him, one on the ground. The pilot flies a set path by keys: up, a turn, a pass over the gate at some 100 m/s, a landing. The passenger's
  shots against the pilot's at six of the server's moments: the same land in the window, within what two seats apart see. The one on the ground: `others` gives the ship's place within 1 m of the
  pilot's `here` at the same moments while it flies straight, and it never jumps in his shots. The same with `line 150 50 5%`.
- **Budget**: 1.1 kB a second more from the pilot, before the line's own; a frame: nothing new, the jumper is drawn already.
- **Not in it**: another body taking the ship (TG17); two jumpers (TG19).

### The pilot leaves, or is cut off (TG16)

- **Makes**, in `server/src/together/jumper.ts`: who holds the ship. Its pilot; with nobody in that place, whoever is aboard in the lowest place; with nobody aboard, whoever held it last
  while he is in that world; else the first of the list. Nobody there: it is kept as it was last told, and the first to come to that world takes it up from there. A holder silent for 2 s
  loses it by the same order.
- **Touches**: `Flown::step`: the machine that is given the ship goes on from the last `Body` told, with what it was left doing (in flight mode it holds its throttle, as today).
- **Test**: three driven copies as in TG15. The pilot does `leave` in flight and walks to the back: all three see the ship fly on. The pilot's copy is closed in flight: within 3 s the
  passenger's holds it, the one on the ground sees no jump of more than its speed times 2 s, and the passenger does `sit "the pilot's seat"` and lands it.
- **Budget**: two messages a change.
- **Not in it**: a ship taken from a pilot who is there.

## What the next phase needs from these

- The ship's place told by what holds it: on the land it is `At`'s way and height; high up and in space it is by a body's middle (`sim/src/aloft.rs`, `sim/src/space.rs`). TG15 does the land.
- What a jumper far off costs to draw, which TG19 measures.
