# 23, part 11: the gate together, the jumper together

Part of [playing together](../23-playing-together.md), its [plan](08-the-plan.md). **Agreed by the owner on 2026-12-24; nothing of it is in the game or on the server.** The owner, of the jumper:
"Jumper will be able to go through the stargate later on so it won't be only one per world, each player can control their own jumper and share one if they want (being able to walk inside of a
flying one, controlled by another player in sync and without clipping out, etc)". Paths from `rust/` unless they start with `server/`. Budgets are ceilings proposed, not figures measured.

## Its steps

| Step | Its name, and what the players then see | Leans on | Hours |
|---|---|---|---|
| TG11 | **Worlds by their seed.** Nothing: the gate as before | TG2 | 3 to 5 |
| TG12 | **The gates are the server's.** One dials, every player by that gate sees each chevron, the vortex and the wormhole, and hears them | TG10, TG11 | 6 to 10 |
| TG13 | **Through together.** All cross and meet on the other world; who arrives is seen stepping out | TG12 | 5 to 8 |
| TG14 | **Ships, a list.** Nothing: one's own jumper as before | TG2; flying better's steps on the same files merged | 8 to 12 |
| TG15 | **Each player's jumper by the gate.** Each player's jumper stands by the gate, each in its place, seen by all | TG10, TG14 | 6 to 10 |
| TG16 | **Seats, ramp and door: the server's word.** Others seen walking up a ramp and sitting down, in anyone's jumper; a seat taken is taken; a ramp or a door moves for all | TG15 | 6 to 10 |
| TG17 | **Flown by one, seen by all.** One flies; those sat aboard see the land go by; one on the ground sees it pass, smoothly | TG16 | 8 to 12 |
| TG18 | **Riding in another's jumper.** One walks about inside a jumper another flies, through turns, climbs and jolts, and is never through its hull or left behind | TG17; tickets 131 to 135 | 8 to 14 |
| TG19 | **The pilot leaves, or is cut off.** The pilot stands up, or his line is cut: the ship flies on, and another can take it | TG17 | 3 to 5 |

## The gate together

### Worlds by their seed (TG11)

- **Touches**: `desk/src/dialling.rs`. `Dialling` numbers its planets by their place in one's own book: the world one is on is `HERE = 1`, the canon worlds follow, and `world(planet)` reads
  `worlds[planet - 1]`. Two players on two worlds have two numberings. A planet is told by its world's seed everywhere: `Dialling` (`planets`, `gate`, `press`, `activate`, `dial`, `seed_of`),
  `desk/src/dialled.rs` (`Dialled.here`, `Leads`, `there`, `pick`), `booked.rs`, `tripping.rs`, `ending.rs`, `driven/dial.rs`. The book's order, the world one is on first, becomes the screens' alone.
- **Test**: nothing may change: `dialling.rs`'s and `dialled.rs`'s own tests; one driven copy: `dial "Chulak"`, `through`, `dial` back, `through`; the book looked at by `screen`.
- **Budget**: none.
- **Not in it**: any network.

### The gates are the server's (TG12)

- **Makes**, on the server, `server/src/together/gates.ts`: **one** `GateRuntime` for the 3D game, for the whole server (`server/src/realtime/gateRuntime.ts`, imported as it is: it takes its
  planets, a listener and a clock), its planets told by seed: every gate with its DHD, none with an iris, as `Dialling::new` has them. An ask comes as the text the rules already read
  (`GateEvent`), is held to the gate of the world its sender is on, and stepped; each state that changed and each cue go to the lists of the worlds they belong to, with the server's time.
  `server/src/together/worlds.json`: the canon worlds' seeds, addresses and points of origin, **written by a test of `rules/src/canon.rs`** and failing when it is stale: the server has no copy
  of that list today. Other worlds' addresses by `packages/shared/src/address.ts` `seededAddress`, read as it is.
- **Makes**, in the game: the second side of the one door. `Dialling` is either its own, as today, or the server's: then `act` sends the ask and changes nothing, `tick` does nothing, and `gate`
  answers from the last state received. `Dialled::beat` goes on as it is, by the server's moments. A key one presses is seen going down at once; its chevron lights on the server's word.
- **Test**: the first that reads the server's real text in Rust: the server's tests write a file of states and cues, a test of `rules/src/gate.rs` reads every one (`GateState`, `Cue`).
  Then two driven copies by one gate: one does `dial "Chulak"`; after each key the other's `here` names the same chevrons lit and the same phase; both take a shot as the vortex comes
  out, at the same moment of the server's clock; a second dial while the first is open is refused for both alike. With `line 150 50 5%`.
- **Budget**: some 30 short texts a dial, 200 to 600 bytes each, to each player by that gate. The server: one more timer, as the 2D game's one.
- **Not in it**: the 2D game's gates, which stay their own; an iris; hidden worlds; a gate's state kept through a restart (they are at rest again, as the 2D game's).

### Through together (TG13)

- **Touches**: `desk/src/tripping.rs` (`Flown::trip`, `rides`, `arrives`), which tells the machine `EnterWormhole` as one steps in, and `ending.rs`, which tells it with `behind` or `vortex`.
  Both go through the door, so to the server. The server takes the player out of his world's list as he steps in, and puts him in the other's **when his own machine says it has that world**.
- **What others see**: he walks into the wormhole and is gone, with the gate's sound; on the other side he steps out when he arrives, late if his machine is slow. Caught by the vortex, or gone
  in by the back: gone, and back at his start as today.
- **Test**: two driven copies: the first does `through`; the second's `others` loses him as he steps in, a shot of it; the second follows; each one's `others` has the other before the gate
  there. A third copy, opened on the far world beforehand, sees both step out. One made slow on purpose arrives last and is seen to.
- **Budget**: three short messages a crossing.
- **Not in it**: the tunnel seen together (each rides alone); the boots the 2D game leaves; the wormhole's own look and sound (W3, W4, later).

## The jumper together

**Each player has one jumper of his own, and anyone may board anyone's.** What is proposed, for the owner to look at in TG15's pictures:

| | Proposed | Why |
|---|---|---|
| Where one's own appears | Parked by the gate of the world one is on, as alone today, at the lowest free place there, given by the server | Every machine must put it at the same place |
| The places by a gate | Today's one (`desk/src/piloting.rs` `SPOT`) the first; the others in a row from it, a hull and a half apart, away from the gate's front; four a row, then a row behind. Each set down on its own ground by `Piloting::parked` | Nobody's ramp blocked. Whether the land suits at each is as unknown as it is for the one today |
| One walks through the gate | As alone today one finds one's jumper by the gate there: it is brought to a free place, if nobody is aboard it; else it comes once empty | Today's game, kept. **The one rule a jumper through the gate will replace**: a ship's world is one line of its record |
| Its player is on another world, gone in another's ship | It stays where he left it, kept by the server as last told | It is his, and he may come back to it |
| Its player leaves the game | Empty, it goes with him. With someone aboard, it stays until they are out | Nobody is dropped from the sky |
| Who may board, and take its pilot's seat | Anyone, for now | The owner: "share one if they want". A lock is a later wish |
| How many are drawn | Every one the eye sees within the things' reach, up to a most set by TG15's figures (proposed: 6); the sun's own picture for the one one is in, or the nearest | A jumper is 99,000 triangles near, 13,100 far |

### Ships, a list (TG14)

- **Touches**: `desk/src/flown.rs` holds one of each: `ship: Option<Piloting>`, `shipped`, `boarding`, `solid`, `chased`, `seated`, `power`. `desk/src/piloting.rs`: `Piloting` holds the ship
  (`flying`, `up`, `chart`, `here`, `high`, `bodies`, `grounds`) with one's own view of it (`cockpit`, `motion`, `feeling`). `desk/src/boarding.rs`: `Boarding` holds what is the ship's (`solid`,
  `ramp`, `door`, its lamps) with one's own sitting down (`sitting`) and the floor under one's own feet (`ground`). `desk/src/beats.rs` `Flown::step`, `parked` and `seats` read and set all of
  them, as do `torch.rs` (`head`), `heard.rs` `ship_heard`, `hud.rs`, `resume.rs` `Jumper` and the orders (`driven/be.rs`, `round.rs`). What is a ship's goes into a list of ships; which one
  one is near, aboard or flying, and the views, stay one's own.
- **Makes**: `sim/src/ships.rs`: `Ship`: its number, whose it is, who holds it, its `sim::ship::Body`, what carries it (the land, the air high up, a body in space), its ramp and door, its
  power, its headlight, who is in each of its ten places (`sim/src/seated.rs` `places`); and `Ships`, the list. Alone, the list has one, one's own.
- **Test**: nothing may change: `sit "the pilot's seat"`, `engine on`, a short flight by keys, `leave` in flight and a walk to the back as it flies on, a landing on a slope; shots beside those
  from before. A run kept by `--resume` is read as before.
- **Budget**: none.
- **Not in it**: any network; a second jumper drawn.

### Each player's jumper by the gate (TG15)

- **Makes**, on the server, `server/src/together/ships.ts`: a ship for each player in the game: its number (his), the world it is on, its place by that gate while it has not flown, who holds
  it, its ten places, its ramp and door, and its last news, kept unread. It comes with its player and goes with him, by the table above. Each change is told to that world's list.
- **Touches**: `desk/src/shipped.rs` and `jumpered.rs`: `Flown` holds one `Shipped` and `Flown::jumper_beat` tells one. `draw/src/ship.rs`: its meshes are laid once; each draw call has its
  block; it has a picture of its own for the sun's depth, 2,048 px a side (`SUN_PX`). One `Shipped` for each ship of the list in sight; the sun's own picture for one alone.
  `desk/src/piloting.rs` `SPOT` and `Piloting::parked`: a place by its number. `desk/src/heard.rs` `ship_heard`: each heard at its place.
- **Orders**: `others` lists the ships too: whose, where, who is aboard.
- **Test**: three driven copies come to world 3000 one after the other: three jumpers in three places, the same three in each copy's `others` and in a shot from each. One copy is closed: its
  jumper goes from the two others. **For the owner's eye**: shots of four jumpers by the gates of three worlds, one of them on a slope. Then alone, in a turn of its own: `frames 5` with one,
  two, four and six, near and at 2 km.
- **Budget**: 0.5 ms at the most for each jumper more, near, measured here: no figure of its frame cost is in our docs. The server: some hundred bytes a ship.
- **Not in it**: boarding another's (TG16); flying (TG17).

### Seats, ramp and door: the server's word (TG16)

- **Makes**, in `server/src/together/ships.ts`: asks, each of a ship by its number: this place, up from it, its ramp, its door. A place is given to the first who asks and refused to the next;
  each change is told to the list. Anyone may ask of any ship.
- **Touches**: `desk/src/aboarding.rs` (`Flown::board`, `unboard`, `use_says`) and `Boarding::used`, `Boarding::ramp`: what F does there becomes an ask; sitting down starts on the server's
  yes (some 50 to 150 ms; the sitting itself takes 0.6 s). Its lamps, which follow who is near (`Boarding::beat`), are worked out on each machine from everyone's feet. `sim/src/aboard/power.rs`:
  its power is up while anyone is in the pilot's place.
- **Others aboard**: who walks on its floors tells his place in that ship's own frame, and is shown there; who sits is shown set down into his place (`Personed::sat`).
- **Test**: two driven copies, by the first's jumper. Both do `sit "the pilot's seat"` at once: one sits, the other is told it is taken and `here` says so; he does `sit` on another place. Each
  takes a shot of the other seated. One does `use "the ramp"`: the other's `wait "the ramp" up` ends. One walks about inside: the other's `others` puts him aboard, within 0.1 m. The second
  then sits in the pilot's seat of the first's jumper while its owner stands outside: allowed.
- **Budget**: a few messages a boarding; aboard, a walker's 600 bytes a second as on the ground.
- **Not in it**: flying.

### Flown by one, seen by all (TG17)

- **Touches**: `desk/src/beats.rs` `Flown::step` calls `Piloting::beat` every beat, pilot or not. For each ship, only the machine that **holds** it does so now: its pilot's. It tells the ship
  20 times a second, some 56 bytes: the moment, its place, how it is turned, its speed and its spin, its engine, its mode, its pods, its headlight. Every other machine sets that ship's `Body`
  from it, carried forward to now by its speed and spin, a difference eased out in what is drawn; `Piloting::eye_from` then gives one sat aboard his eyes from his own place, and `chased.rs`
  his view from outside. The HUD reads the same `Body`.
- **Makes**: `net/src/told.rs` `Flies`; `net/src/shown.rs`, a ship shown where it is now.
- **Test**: three driven copies: the pilot, one sat behind him, one on the ground. The pilot flies a set path by keys: up, a turn, a pass over the gate at some 100 m/s, a landing. The
  passenger's shots against the pilot's at six of the server's moments: the same land in the window, within what two seats apart see. The one on the ground: `others` gives the ship's place
  within 1 m of the pilot's `here` at the same moments while it flies straight, and it never jumps in his shots. The same with `line 150 50 5%`. Then two pilots fly two jumpers side by side.
- **Budget**: 1.1 kB a second more from each pilot, before the line's own; a frame: TG15's.
- **Not in it**: walking about aboard (TG18); another body taking the ship (TG20).

### Riding in another's jumper (TG18)

A main thing for the owner: "being able to walk inside of a flying one, controlled by another player in sync and without clipping out".

- **Stands on**: tickets 131 to 135, mended alone and merged on 2026-12-24: its floors and walls hold on a slope, who sits tilts with it, who stands is carried, the camera from behind stays in
  the hull (`sim/src/aboard.rs`; `desk/src/walking.rs` `Walking::carried`, called by `beats.rs` `Flown::step` and by `aboarding.rs`; `desk/src/boarding.rs` `Boarding::ground`, `ship_room`).
  What they made right for a ship worked out on one's own machine, this step keeps right for a ship that is **told**.
- **The rule**: a rider's place changes in the ship's own frame only by his own steps, against its floors and walls, on his own machine. Whatever the ship as shown does there (late news, a
  difference eased out, a jolt) moves the frame he stands in, and him with it: he is never put right apart from it. He tells his place in that ship; the pilot's machine, and every other, show
  him at the ship as they have it, at that place. So on every machine he is inside it, even where two machines differ on where the ship is.
- **In and out of the frame**: by the ramp alone, the ship landed; his own machine says the moment he is aboard (`sim/src/aboard.rs` `aboard_at`) and tells it at once. Flown, its ramp is up
  (`jumpered.rs`): nobody crosses.
- **Touches**: `desk/src/walking.rs` (`Walking::carried`, `step` over `ShipGround`), `desk/src/people.rs` (another shown in a ship's frame), `net/src/told.rs` (`Walks` with the ship he is in).
- **Makes**: the check that would catch one clipping out, in the build for who works on the game: at every beat, on the rider's machine, his feet, his head and the camera's eye, in the ship's
  frame, are asked to lie within its floors and walls; on every other machine the same for him as shown there. Each counts its beats out and the farthest out; `here all` tells them.
- **Test**: three driven copies: the pilot, the rider, one sat. The pilot flies hard by keys for two minutes: a climb, banked turns both ways, nose up and down, a stop, the engine cut for
  a second and on again, a landing on a slope. All through, the rider walks the whole cabin by keys: from the ramp to behind the pilot's seat and back, down both sides, a jump, sits and gets up
  again. Three times: a clean line, `line 150 50 5%`, and `line cut 1` in the middle of a turn. **It passes with no beat out on any of the three machines.** Shots from the pilot's seat
  looking back, from the rider's eyes and from outside in a bank.
- **Budget**: a rider's 600 bytes a second, as on the ground; the check costs nothing in a player's build.
- **Not in it**: a rider thrown about by the ship's moves; walking on its hull outside; boarding a ship that hovers.

### The pilot leaves, or is cut off (TG19)

- **Makes**, in `server/src/together/ships.ts`: who holds each ship. Its pilot; with nobody in that place, whoever is aboard in the lowest place; with nobody aboard, its own player while he
  is on that world; else the first of the list. Nobody there: it is kept as it was last told, and the first to come to that world takes it up from there. A holder silent for 2 s loses it by the
  same order.
- **Touches**: `Flown::step`: the machine that is given the ship goes on from the last `Body` told, with what it was left doing (in flight mode it holds its throttle, as today).
- **Test**: three driven copies as in TG17. The pilot does `leave` in flight and walks to the back: all three see the ship fly on. The pilot's copy is closed in flight: within 3 s the
  passenger's holds it, the one on the ground sees no jump of more than its speed times 2 s, and the passenger does `sit "the pilot's seat"` and lands it.
- **Budget**: two messages a change.
- **Not in it**: a ship taken from a pilot who is there.

## What the next phase needs from these

- The ship's place told by what carries it: on the land it is `At`'s way and height; high up and in space it is by a body's middle (`sim/src/aloft.rs`, `sim/src/space.rs`). TG17 does the land.
- A ship's world as one line of its record, changed by one message: a moon reached by flying (TG21) and, later, a gate gone through (TG23) are the same change.
