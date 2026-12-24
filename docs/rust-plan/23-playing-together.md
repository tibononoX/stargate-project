# 23. Playing together: two players or more in the Rust game

Part of [RUST_PLAN](../RUST_PLAN.md). **Researched and proposed on 2026-12-24; not agreed by the owner, nothing begun, no row among the plans yet.** The owner, that day: "Do a high intensity research
for basic multiplayer implementation, what is possible, what would limit us, what best multiplayer layout should we use (peer to peer, server based, self hosted? etc there's probably other options).
Goal is to have two players or more together, able to do everything the game offers, in sync, and shown to each players, and optimized". It is a research and a proposal, not a go to build: on
2026-12-17 the owner said that multiplayer "isn't a focus for now, but the architecture will need to plan for it later on". Later on 2026-12-24, the owner again: "And it'll make a plan for it
as well": parts 8 to 12. Docs only: nothing was built or run.

| Part | What it holds |
|---|---|
| [01-what-holds-today.md](23-playing-together/01-what-holds-today.md) | The six things promised on 2026-12-17 for playing together, each looked for in the code: what holds, what does not, by file and function; what else the code gives; how the 2D game already does it |
| [02-the-layouts.md](23-playing-together/02-the-layouts.md) | Seven layouts compared for us (a relay, a server that runs the rules, a host, everyone to everyone, asks alone, anyone's server, bought): cost, work, delay, players, cheating, leaving, routers, desktop with browser; the one recommended, and what would change it |
| [03-what-carries-the-messages.md](23-playing-together/03-what-carries-the-messages.md) | WebSocket, WebTransport, WebRTC, plain UDP: where each works; what a lost packet costs; the server's side; the crate `net`; the Rust libraries looked at; what would be asked of the owner |
| [04-what-is-shared.md](23-playing-together/04-what-is-shared.md) | Every thing the game offers, one row each: who has the last word, how often it is sent, how many bytes, how it is shown smooth, what goes wrong if late; what it comes to in traffic |
| [05-the-limits.md](23-playing-together/05-the-limits.md) | The same land for all, or not; places over and between planets; players apart; how many a frame bears; the shared server and how it is kept from harm; what players learn of one another; cheating |
| [06-how-others-do-it.md](23-playing-together/06-how-others-do-it.md) | The write-ups (Gambetta, Fiedler) with their figures; No Man's Sky, Star Citizen, Kerbal's mod, Valheim, Elite, Sea of Thieves, Deep Rock; home routers; prices read; the sources, and what refused |
| [07-steps-and-choices.md](23-playing-together/07-steps-and-choices.md) | How a step is tried (two copies, a made-up poor line); the eight phases in short; the risks; the owner's six choices; what could not be verified |
| [08-the-plan.md](23-playing-together/08-the-plan.md) | **The plan**: its eight phases and their hours; what must be put right first where the code no longer holds what was promised; where it meets the plans in hand, and in what order; the server's side apart; which steps hang on which of the owner's choices |
| [09-one-state-and-seeing.md](23-playing-together/09-one-state-and-seeing.md) | The first two phases, TG1 to TG5, with no server and no dependency: several people on the card, oneself the first of a list, the crate `net` and a double of oneself, a line between two programs on one machine, the other shown well |
| [10-through-the-site.md](23-playing-together/10-through-the-site.md) | TG6 to TG9: the server's path, in a folder of its own, its limits and its privacy; the desktop's line and the page's; one clock and the land tried across machines |
| [11-gate-and-jumper.md](23-playing-together/11-gate-and-jumper.md) | TG10 to TG16: worlds by their seed, the gates the server's, crossing together; the ship and its seats apart from who looks, seats granted, flown by one and seen by all, the pilot leaving |
| [12-space-and-the-rest.md](23-playing-together/12-space-and-the-rest.md) | TG17 to TG24: a ship told by what holds it, from world to world, two jumpers, the star map; the others heard, the grass, who is here; an evening measured; what is left out on purpose |

Marks, in every part: **[C]** read in the code that day; **[D]** in our docs; **[R]** a page read, named in part 6; **[S]** a search's summary; **[M]** a guess. Every hour, size and cost is a guess.

## In short

**Do as the 2D game does: each player's machine moves its own, the site's server passes it on and keeps what can only be one.**

1. **Each machine has the last word on its own body and on the jumper it pilots**, and says where they are 20 times a second, in some 30 to 56 bytes.
2. **The server has the last word on the gates, the seats, the ramp and the door.** It runs the gates today for the 2D game, by the very rule the Rust game carries.
3. **The others are shown smoothly**: walkers a tenth of a second in the past; ships where they are now, carried forward by their speed; those aboard told in the ship's own frame.
4. **Nothing that can be worked out is sent**: a person's pose, the sky, the weather, the sounds, the land. So the land must be the same on every machine, which its build says but for one leak known,
  and no test has shown.
5. **One road for the desktop program and the page**: a WebSocket to the site's own address. No trouble with home routers, nobody's home address shown, nothing rented.

## What holds of the six promises

| Promise of 2026-12-17 | Today |
|---|---|
| The fixed beat | **Holds**: 120 beats a second, kept and played again to the bit |
| Asks apart from rules | **Holds**: every hand becomes one value, `Asked` |
| The same ground for all, to the bit | **Holds by its build, but for a leak**: the orbits' sums take the machine's own `atan2`, and the climate reads what comes of it (a ticket). Never tried between a desktop and a browser |
| Places with their frame | **Half**: the frames exist and play does not use them; away from the gate each player walks on a chart of his own |
| Gates through a `GateAuthority` | **Nearly**: no trait, but one struct alone steps the gate, by the server's own rule |
| Others in the same table as oneself | **Does not hold**: one player's state, mixed with what draws, in the program; one person given to the card |

So **the first piece of work is in no network**: one state for all that plays. In full: [part 1](23-playing-together/01-what-holds-today.md).

## What it would cost

| | A guess |
|---|---|
| A player's line, up | 2 kB a second |
| Out of the server, four together | 13 kB a second: some 3 GB a month at two hours a day |
| Out of the server, sixteen in one world | 168 kB a second |
| The server's work | Passing bytes on and the gates it already runs; no land, no physics |
| A month | Nothing new, unless the server is given a machine of its own: from some $2 |
| A frame | Not known: what another person or jumper costs to draw is in no doc. The first step measures it |
| The delay | Others seen 150 to 250 ms late, of which up to 50 ms, 25 on average, waiting at the server to be gathered; hidden for walkers by nature and for ships by carrying them forward |

## What would limit us

- **Two builds are two lands**: the page is always the newest, a desktop program may not be. They are refused together.
- **A slow machine**: a browser's first visit to a world takes over a minute. Nobody waits; he arrives late.
- **A cheat** can lie about his own place. Nothing is won by it today; the day something is, the server must run the rules, which is another plan.
- **The server is shared**: the path is off unless set on, counted and capped, and can move to a machine of its own with no other change.
- **A poor line stalls** for a fifth of a second now and then on the first road. Measured before a second road is built.

## Who could play, today

- **The page** is among the tools: on the site it opens for admins and the super admin alone (`server/src/app.ts` `GALAXY_PATH`).
- **The desktop program** is given to nobody yet: it has no installer ([the finishing touches](14-finishing-the-game.md#the-finishing-touches)).
- So **an evening with a friend needs one of the two opened to him, by the owner, before the first evening on the test site** (TG8; all before it is tried at home, by driven copies). His account
  made an admin there, which exists today and gives him the hub's tools too; or the page opened to players, which is the browser version's to plan; or the program's folder handed over.

## The plan

Eight phases, 24 steps a building session can take one by one, in [part 8](23-playing-together/08-the-plan.md) and the four after it: **one state for all that plays** (TG1 to TG3, no network), **two
copies see each other** (TG4, TG5, one machine), **through the site** (TG6 to TG9), **the gate together** (TG10 to TG12), **the jumper together** (TG13 to TG16), **to orbit and to other worlds** (TG17
to TG20), **all the rest** (TG21 to TG23), **measured** (TG24). **115 to 180 hours** of Claude's own, guessed now, the time between sessions not in them. The Rust plan's first phases took 28 % of
their guessed hours ([06](06-the-phases.md)): at that pace, some 32 to 50. The first two phases add no dependency, need no server and hold for any layout.

## The owner's choices

1. **The layout.** Recommended: the site's server as relay and keeper of gates and seats.
2. **Who meets whom.** Recommended: a group that shares a word; accounts later.
3. **The jumper.** Recommended: the world's one, shared, ten seats.
4. **Where the server's part runs.** Recommended: in the site's own program, off unless set on; moved if figures or caution say so.
5. **When.** Recommended: the first phase in a quiet week, as a mend of the game's own build; the rest when it becomes a focus.
6. **Who can play, for the first evenings.** Recommended: a friend's account made an admin on the test site, by the owner.

## Where it stands

- 2026-12-24: researched and written by Doc - High Intensity, for Doc - Research and plans to read first.
- 2026-12-24, later: the plan asked for by the owner added, parts 8 to 12. Still a proposal: nothing is built.
- 2026-12-24, after Doc - Research and plans checked it against the code: a leak in the orbits' sums said, the server gathers moves, no speed is checked, who can play and whose the hours are said. No
  row in [RUST_PLANS](../RUST_PLANS.md): the owner has not agreed to it.
