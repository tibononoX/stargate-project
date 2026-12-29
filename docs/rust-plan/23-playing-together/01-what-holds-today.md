# 23, part 1: what holds today, and what does not

Part of [playing together](../23-playing-together.md). The plan of 2026-12-17 named six things to keep right from the first day, so that playing together could come later without a rewrite
([the phases](../06-the-phases.md), "What it covers"). Each was looked for in the code on 2026-12-24. Marks: **[C]** read in the code that day (paths from `rust/`); **[D]** read in our docs; [M] a guess.
Nothing was built or run. **What the game has gained since, 2026-12-29: [part 13](13-the-game-since.md)**; where it changes a line below, the line says so.

## The six promises

| | Promised | Today | Where |
|---|---|---|---|
| 1 | **The fixed beat** | **Holds.** Play goes by beats of 1/120 s however long a frame took, eight a frame at the most, then time slips. What was asked, beat by beat, can be kept as bytes (139 a beat) and played again: the same asks from the same place end at the same place | `sim/src/beat.rs` (`BEAT`, `MOST`, `Beats::due`, `written`, `read`); `desk/src/beats.rs` (`Flown::held`, `keep`, `play`, `step`) [C] |
| 2 | **Asks apart from rules** | **Holds.** Keys, mouse, pads and a test's hands all become one value, `Asked` (a way to go, a pace, a jump, the jumper's six ways, its throttle, the head's turn, what is done this beat), and only that reaches the beat. The DHD's keys become the gate's own events | `sim/src/beat.rs` `Asked`; `desk/src/controls.rs`; `sim/src/dhd_use.rs` (l. 84) [C] |
| 3 | **The same ground for all, to the bit** | **Holds by its build, but for a leak found on 2026-12-24; never tried between two machines.** What a player touches is worked out by the processor alone, by the land's rules turned into Rust, with sines and powers written out (the `libm` crate and our own), never the machine's. The browser's faster sums gave 0 answers that differ ([in the browser](../17-in-the-browser.md), phase 1). The card's drawn land is 0.2 mm off on average and 6.4 mm at most, and a crater at the edge of its cell may fall to either side: one point in 100,000, 34 cm. **The leak, mended since** (`base::sums`' `atan2` there now, 2026-12-29; found by Doc - Research and plans, checking this page; it has a ticket): `rules/src/orbits.rs` takes the machine's own `atan2` in three places (`nearest`, `ahead_of_even`, `nearest_season`), not `base::sums`'. `nearest_season` gives a world's `orbit`, which its climate reads (`world/src/map/year.rs`): a desktop and a page may differ there in the last bit, and in the land after it. Smaller, and not what one stands on: `River::kept` (`world/src/worlds/ground.rs`: `exp`, `sinh`) and `bend` (`world/src/bend.rs`: `tan`) | `base/src/sums.rs`; `rules/src/orbits.rs`; `docs/MAP.md`, law 5; `docs/systems/rules-once.md`; [the architecture](../02-the-architecture.md), "What must be the same for every player" [C, D] |
| 4 | **Places with their frame** | **Half.** The tree of frames exists and is tested, and play does not use it: no line of `sim`, `desk` or `world` names a `FrameId`. A place in play is `At`: the way from the planet's middle, in its land's frame, and a height; near the ground a flat chart: the gate's own within some 2.5 km of it, the same for all there; farther, one laid anew each time the eye is 1,500 m from its middle, **each player's own**. So a place means the same to all only once told from the planet's middle, with which body it is; the chart's x and z do not | `base/src/place.rs` (`Frames`, `Pos`, `Ground`); `world/src/moment/place.rs` (`At`, `Chart`, `HOME`, `ANEW`); `sim/src/aloft.rs`, `space.rs` [C] |
| 5 | **Gates through a `GateAuthority`** | **No such trait, but one door.** The gate's machine is a pure rule, the 2D game's own carried over: a world of gates and an event in, a new world and its cues out, moments in the server's milliseconds, every part written to match the server's messages by name. One struct holds it for the program and is the only one to step it: "No server yet: the book is this program's own". Its planets are numbered by the program's own book (the world one is on is 1), not by the site's | `rules/src/gate.rs` (`step`, `GateWorld`, `GateEvent`, `Cue`); `desk/src/dialling.rs` (`Dialling::gate`, `act`, `tick`) [C] |
| 6 | **Others in the same table as oneself** | **Does not hold.** There is no table. One struct holds one walker, one jumper, one "is seated", one pair of hands, **and** the screen's format, the sight, the forest, the shadows: play and drawing together, in the program and not in `sim`. The system's own page says it: "Not yet: one state for all that plays". The card is given one person's joints | `desk/src/flown.rs` `Flown`; `desk/src/walking.rs`; `docs/systems/play.md`, "State"; `draw/src/person.rs` (`person_told`) [C] |

The crates `net` ("the messages, their packing, the connection behind a trait") and `game` were never made (`docs/MAP.md`).

## What else the code gives, that the plan of 2026-12-17 could not know

- **A person's pose is worked out from how he moves, not sent.** His body takes a mover each frame (where he is, how fast, which way) and finds its own steps, arms and head by motion matching
  (`sim/src/person/body.rs`; `docs/systems/the-person.md`: "each frame the body is given today's mover"). So another player needs only his mover sent: some 30 bytes, not 41 joints.
- **Aboard the jumper one already walks in its own frame**: its floors, ramp and door are met in the ship's own measures (`sim/src/aboard.rs`, `desk/src/boarding.rs`), and a seat is a place of the ship
  (`sim/src/seated.rs`: four in the cockpit, three on each bench, ten in all; the Tel'tak two).
- **The jumper is a pure body**: where it is, its turn, its speed and its power go in with what is asked, and come out a beat later (`sim/src/ship.rs`, "Pure"). Any machine that has its state can
  carry it on.
- **The clock is everyone's already**: a world's moment is worked out from the real date, a day on Earth a real day (`sim/src/clock.rs`, `Pace::Live`; `desk/src/clocked.rs` `now_ms`). It reads the
  computer's own clock: two computers differ by what their clocks differ.
- **The weather is to be a pure function** of the seed, the shared moment and the place, "nothing kept or sent" ([the weather's plan](../../RUST_WEATHER_PLAN.md)): nothing of it needs a message.
- **A world has one jumper**, parked by its gate (`Flown::ship`: an `Option`); since 2026-12-28 any number of ships, each by its ID ([part 13](13-the-game-since.md)). Who shares it is a question no code has had to answer. The owner, on 2026-12-24: each player his own, and a seat or
  a walk in another's (TG14 to TG18).
- **A copy can be driven by orders**, and its window named (`docs/recipes/driving-an-open-copy.md`): two of them on one machine are the test bench this plan needs.

## The 2D game already plays together

It stays untouched, a separate game; it is the pattern nearest to hand [C: `server/src/realtime/`, `packages/shared`; D: [the character's plan](../../character-plan/01-what-was-chosen.md)].

- One Node process, socket.io on the site's own address; a player is known by the site's cookie or a guest's name, and sits in the room of his planet.
- **The server runs every gate** by the same machine (`gateRuntime.ts`) and trusts nothing a page says of one; pages send what they wish to do (`gate:press`, `gate:activate`), each checked for its shape
  and held to a rate.
- **Each page moves its own character** and tells the server where he is and what he is asked to do, only when that changes (15 times a second at the most, every 0.4 s while he goes on the same way). The
  server sends what changed together every 66 ms and keeps only the present state, in memory. The other pages go on from there by the same rules and ease out what differs; with no news for a second he
  stops. 24 are drawn at the most.
- The site lets a page connect to its own address alone (`server/src/app.ts`, `connectSrc: 'self'`).

## What follows

1. **The first piece of work is in no network**: one state for all that plays, a table of those in a world with oneself first, apart from what draws. Promise 6, never kept.
2. **A place needs its sending form**: the body, a cell of the planet's cube and what is left, which `base::place::Ground` already is. Promise 4, half kept.
3. **The gate's door needs a second side**: the same three questions (`gate`, `act`, `tick`) answered by the server. Promise 5, nearly kept; and the two numberings of planets joined by seed.
4. **The land's sameness should be tried once** between a desktop and a browser: the same 100,000 points, the answers compared. Promise 3 rests on the build, not on a test.
5. **The clock needs the server's time**, asked once on joining, so that a gate's chevron and a gust are at one moment for all.
