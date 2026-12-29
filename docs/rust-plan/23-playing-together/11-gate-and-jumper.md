# 23, part 11: the gate together, the jumper together

Part of [playing together](../23-playing-together.md), its [plan](08-the-plan.md). **Agreed by the owner on 2026-12-24; nothing of it is in the game or on the server.** The owner, of the jumper:
"Jumper will be able to go through the stargate later on so it won't be only one per world, each player can control their own jumper and share one if they want (being able to walk inside of a
flying one, controlled by another player in sync and without clipping out, etc)". Paths from `rust/` unless they start with `server/`. Budgets are ceilings proposed, not figures measured.
**Brought up to the game of 2026-12-29**, which has ships by their ID, a second ship and a jumper that goes through the gate: [part 13](13-the-game-since.md).

## Its steps

| Step | Its name, and what the players then see | Leans on | Hours |
|---|---|---|---|
| TG11 | **Worlds by their seed.** Nothing: the gate as before | TG2 | 3 to 5 |
| TG12 | **The gates are the server's.** One dials, every player by that gate sees each chevron, the vortex and the wormhole, and hears them | TG10, TG11 | 6 to 10 |
| TG13 | **Through together.** All cross and meet on the other world; who arrives is seen stepping out | TG12 | 5 to 8 |
| TG14 | **Any ship held by anyone.** Nothing: the ships as before | TG2 | 4 to 6 |
| TG15 | **The ships by the gate, the same for all.** The gate's own jumper and Tel'tak, and a jumper more for each who would have none, each in its place | TG10, TG14 | 6 to 10 |
| TG16 | **Seats, ramps and doors: the server's word.** Others seen walking up a ramp and sitting down, in any ship; a seat taken is taken; a ramp, a hatch, a door, a light moves for all | TG15 | 7 to 11 |
| TG17 | **Flown by one, seen by all.** One flies; those sat aboard see the land go by; one on the ground sees it pass, smoothly | TG16 | 8 to 12 |
| TG18 | **Riding in a ship another flies.** One walks about inside a jumper or a Tel'tak another flies, through turns, climbs and jolts, and is never through its hull or left behind | TG17 | 9 to 15 |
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

## The ships together

**A gate's ships are its own, anyone may take one, and nobody is left without a jumper** ([the rule](13-the-game-since.md#whose-ships-they-are)). What is proposed, for the owner to look at in TG15's pictures:

| | Proposed | Why |
|---|---|---|
| What stands by a gate | Its own jumper and Tel'tak, each where it was last left, as alone; and one jumper more when a player comes and no empty one is there | The owner's two words: ships are "unique entities with an ID", and "each player can control their own jumper" |
| Where one more stands | In a row from its craft's own place (`Spec::spot`), a hull and a half apart, away from the gate's front; four a row, then a row behind. Each set down on its own ground by `sim::ship::Body::by_gate` | Nobody's ramp blocked. Whether the land suits at each is unknown |
| One walks through the gate | The ships there are those of that gate, as alone; one more if none is empty | Today's game, kept |
| A ship flown to another world | It is there from then on, by its line in the server's list, beside that gate's own | As alone since 2026-12-28 |
| A player leaves the game | The ships stay. One of those put there for want of a jumper goes, empty, once more stand there than players | No crowd of hulls; nobody dropped from the sky |
| Who may board, and take a pilot's seat | Anyone, for now | The owner: "share one if they want". A lock is a later wish |
| How many are drawn | Every one the eye sees within the things' reach, up to a most set by TG15's figures (proposed: 6); the sun's own picture for the one one is in, or the nearest | A jumper is 99,000 triangles near, 13,100 far |

### Any ship held by anyone (TG14)

- **There already**: the list. `desk/src/flown.rs` holds the ship at hand (`ship`, `boarding`), `desk/src/berths.rs` the others here, `desk/src/fleet.rs` those elsewhere, each by its `ShipId`, with what is set of it
  (`Set`) and what it wears; `shipped` draws each. The one at hand changes as one walks nearer to another (`Flown::takes`).
- **Left to make**: who holds each. Today every ship here is beaten by one's own machine (`beats.rs` `Flown::step`, `berths_beat`), and `seated`, `power` and `chased` are told of oneself alone. Each ship gets **its holder**,
  oneself or another, and who is in each of its seats (`Spec::seats`: the jumper's ten, the Tel'tak's two); its power goes by whoever sits at its controls; one that another holds is not beaten here,
  its `Body` is set from outside. What is one's own (`cockpit`, `motion`, `feeling`, `sitting`, `chased`) stays oneself's.
- **Test**: nothing may change alone: `sit "the pilot's seat"`, `engine on`, a short flight by keys, `leave` in flight and a walk to the back as it flies on, a landing on a slope, in each ship; one flown through the gate and found
  there; a run kept and opened again. Then a ship whose holder is said to be another: it moves by what it is told alone.
- **Budget**: none.
- **Not in it**: any network.

### The ships by the gate, the same for all (TG15)

- **Makes**, on the server, `server/src/together/ships.ts`: the list of ships, by the same IDs: the world each is on, where it stands or that it stands by its gate, who holds it, its seats, its doors, what is set of it, what it
  wears, and its last news, kept unread. A gate's own are written in it the first time anyone comes to that world. Each change is told to that world's list. It is kept while the server runs. One's own `ships.txt` is
  neither read nor written while together (`Fleet::keeps`).
- **Touches**: `berths.rs` (what stands here comes from the server's list), `Body::by_gate` (a place by its number in the row); `draw/src/ship.rs`: its meshes are laid once, each draw call has its block, the sun's own picture is for one
  alone; `desk/src/heard/ship.rs` `ship_heard`: each heard at its place.
- **Orders**: `others` lists the ships too: which, where, who is aboard.
- **Test**: three driven copies come to world 3000 one after the other: three jumpers and one Tel'tak, the same in each copy's `others` and in a shot from each. One copy is closed: a jumper goes from the two others. **For the
  owner's eye**: shots of four jumpers by the gates of three worlds, one of them on a slope. Then alone, in a turn of its own: `frames 5` with one, two, four and six, near and at 2 km.
- **Budget**: 0.5 ms at the most for each jumper more, near, measured here. The server: some 150 bytes a ship.
- **Not in it**: boarding with others (TG16); flying (TG17).

### Seats, ramps and doors: the server's word (TG16)

- **Makes**, in `server/src/together/ships.ts`: asks, each of a ship by its ID: this seat, up from it, its ramp or hatch, a door inside, its power, a light's level, its landing gear while it stands. A seat is given to the first who asks and
  refused to the next; each change is told to the list. Anyone may ask of any ship. The server knows seats and doors by number alone: what they are is the ship's `Spec`'s.
- **Touches**: `desk/src/aboarding.rs` (`Flown::board`, `unboard`), the entries of `Flown::to_use` (`sim/src/used.rs`: what the use key does aboard becomes an ask), `Boarding` for each craft, the Ship screen's settings; sitting down starts on
  the server's yes (some 50 to 150 ms; the sitting itself takes 0.6 s). Lamps that follow who is near, and each room's air (`sim/src/airs.rs`), are worked out on each machine from everyone's feet and the doors.
  `sim/src/aboard/power.rs`: its power is up while anyone is at its controls.
- **Respawn** (`desk/src/anew.rs`): together, it puts back oneself alone, on foot by the gate of the world one is on. No ship moves, no gate shuts.
- **Others aboard**: who walks on its floors tells his place in that ship's own frame, and is shown there; who sits is shown set down into his place (`Personed::sat`).
- **Test**: two driven copies, by a jumper. Both do `sit "the pilot's seat"` at once: one sits, the other is told it is taken and `here` says so; he does `sit` on another place. Each takes a shot of the other seated. One does
  `use "the ramp"`: the other's `wait "the ramp" up` ends. One walks about inside: the other's `others` puts him aboard, within 0.1 m. The same in the Tel'tak: its hatch, its hold's door shut between the two, its two seats.
  One respawns while the other sits aboard: the ship stays.
- **Budget**: a few messages a boarding; aboard, a walker's 600 bytes a second as on the ground.
- **Not in it**: flying.

### Flown by one, seen by all (TG17)

- **Touches**: `desk/src/beats.rs` `Flown::step` calls `Piloting::beat` every beat, pilot or not. For each ship, only the machine that **holds** it does so now: its pilot's. It tells the ship
  20 times a second, some 56 bytes: the moment, its place, how it is turned, its speed and its spin, its engine, its mode, its pods or wings, its landing gear, its headlight. Every other machine sets that ship's `Body`
  from it, carried forward to now by its speed and spin, a difference eased out in what is drawn; its flight is its own craft's (`Body::flight`). `Piloting::eye_from` then gives one sat aboard his eyes from his own place, and `chased.rs`
  his view from outside. The HUD reads the same `Body`.
- **Makes**: `net/src/told.rs` `Flies`; `net/src/shown.rs`, a ship shown where it is now.
- **Test**: three driven copies: the pilot, one sat behind him, one on the ground. The pilot flies a set path by keys: up, a turn, a pass over the gate at some 100 m/s, a landing. The
  passenger's shots against the pilot's at six of the server's moments: the same land in the window, within what two seats apart see. The one on the ground: `others` gives the ship's place
  within 1 m of the pilot's `here` at the same moments while it flies straight, and it never jumps in his shots. The same with `line 150 50 5%`. Then two pilots fly two jumpers side by side.
- **Budget**: 1.1 kB a second more from each pilot, before the line's own; a frame: TG15's.
- **Not in it**: walking about aboard (TG18); another body taking the ship (TG20).

### Riding in a ship another flies (TG18)

A main thing for the owner: "being able to walk inside of a flying one, controlled by another player in sync and without clipping out".

- **Stands on**: tickets 131 to 135, mended alone and merged on 2026-12-24: its floors and walls hold on a slope, who sits tilts with it, who stands is carried, the camera from behind stays in
  the hull (`sim/src/aboard.rs`; `desk/src/walking.rs` `Walking::carried`, called by `beats.rs` `Flown::step` and by `aboarding.rs`; `desk/src/boarding.rs` `Boarding::ground`, `ship_room`).
  What they made right for a ship worked out on one's own machine, this step keeps right for a ship that is **told**.
- **The rule**: a rider's place changes in the ship's own frame only by his own steps, against its floors and walls, on his own machine. Whatever the ship as shown does there (late news, a
  difference eased out, a jolt) moves the frame he stands in, and him with it: he is never put right apart from it. He tells his place in that ship; the pilot's machine, and every other, show
  him at the ship as they have it, at that place. So on every machine he is inside it, even where two machines differ on where the ship is.
- **In and out of the frame**: by the ramp alone, the ship landed; his own machine says the moment he is aboard (`sim/src/aboard.rs` `aboard_at`) and tells it at once. Flown, its ramp is up
  (`jumpered.rs`): nobody crosses.
- **In both ships**: the jumper's two rooms and the Tel'tak's three, by the door between them, open or shut: its floors, walls and doors are asked of its own `Rooms` (`sim/src/craft.rs`), never written for one.
- **Touches**: `desk/src/walking.rs` (`Walking::carried`, `step` over `ShipGround`), `desk/src/people.rs` (another shown in a ship's frame), `net/src/told.rs` (`Walks` with the ship he is in).
- **Makes**: the check that would catch one clipping out, in the build for who works on the game: at every beat, on the rider's machine, his feet, his head and the camera's eye, in the ship's
  frame, are asked to lie within its floors and walls; on every other machine the same for him as shown there. Each counts its beats out and the farthest out; `here all` tells them.
- **Test**: three driven copies: the pilot, the rider, one sat. The pilot flies hard by keys for two minutes: a climb, banked turns both ways, nose up and down, a stop, the engine cut for
  a second and on again, a landing on a slope. All through, the rider walks the whole cabin by keys: from the ramp to behind the pilot's seat and back, down both sides, a jump, sits and gets up
  again. The same in the Tel'tak, from its hold to its cockpit. Three times: a clean line, `line 150 50 5%`, and `line cut 1` in the middle of a turn. **It passes with no beat out on any of the three machines.** Shots from the pilot's seat
  looking back, from the rider's eyes and from outside in a bank.
- **Budget**: a rider's 600 bytes a second, as on the ground; the check costs nothing in a player's build.
- **Not in it**: a rider thrown about by the ship's moves; walking on its hull outside; boarding a ship that hovers.

### The pilot leaves, or is cut off (TG19)

- **Makes**, in `server/src/together/ships.ts`: who holds each ship. Its pilot; with nobody in that place, whoever is aboard in the lowest place; with nobody aboard, the one
  who last flew it while he is on that world; else the first of the list. Nobody there: it is kept as it was last told, and the first to come to that world takes it up from there. A holder silent for 2 s loses it by the
  same order.
- **Touches**: `Flown::step`: the machine that is given the ship goes on from the last `Body` told, with what it was left doing (in flight mode it holds its throttle, as today).
- **Test**: three driven copies as in TG17. The pilot does `leave` in flight and walks to the back: all three see the ship fly on. The pilot's copy is closed in flight: within 3 s the
  passenger's holds it, the one on the ground sees no jump of more than its speed times 2 s, and the passenger does `sit "the pilot's seat"` and lands it.
- **Budget**: two messages a change.
- **Not in it**: a ship taken from a pilot who is there.

## What the next phase needs from these

- The ship's place told by what carries it: on the land it is `At`'s way and height; high up and in space it is by a body's middle (`sim/src/aloft.rs`, `sim/src/space.rs`). TG17 does the land.
- A ship's world as one line of its record, changed by one message: a moon reached by flying (TG21) and, a gate gone through (TG23) are the same change, as `fleet.rs` has them alone.
