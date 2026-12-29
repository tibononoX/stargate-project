# 23. Playing together: two players or more in the Rust game

Part of [RUST_PLAN](../RUST_PLAN.md). **Agreed by the owner on 2026-12-24; nothing of it is in the game. Its first phase waits for a quiet week of the plans in hand, the rest for the owner to make
it a focus.** The owner, that day: "Do a high intensity research for basic multiplayer implementation, what is possible, what would limit us, what best multiplayer layout should we use (peer to
peer, server based, self hosted? etc there's probably other options). Goal is to have two players or more together, able to do everything the game offers, in sync, and shown to each players, and
optimized"; then "And it'll make a plan for it as well": parts 8 to 12; then their choices, in their words under "What the owner chose". On 2026-12-17 they had said that multiplayer "isn't a
focus for now, but the architecture will need to plan for it later on". Docs only: nothing was made or run.

| Part | What it holds |
|---|---|
| [01-what-holds-today.md](23-playing-together/01-what-holds-today.md) | The six things promised on 2026-12-17 for playing together, each looked for in the code: what holds, what does not, by file and function; what else the code gives; how the 2D game already does it |
| [02-the-layouts.md](23-playing-together/02-the-layouts.md) | Seven layouts compared for us (a relay, a server that runs the rules, a host, everyone to everyone, asks alone, anyone's server, bought): cost, work, delay, players, cheating, leaving, routers, desktop with browser; the one recommended, and what would change it |
| [03-what-carries-the-messages.md](23-playing-together/03-what-carries-the-messages.md) | WebSocket, WebTransport, WebRTC, plain UDP: where each works; what a lost packet costs; the server's side; the crate `net`; the Rust libraries looked at; what would be asked of the owner |
| [04-what-is-shared.md](23-playing-together/04-what-is-shared.md) | Every thing the game offers, one row each: who has the last word, how often it is sent, how many bytes, how it is shown smooth, what goes wrong if late; what it comes to in traffic |
| [05-the-limits.md](23-playing-together/05-the-limits.md) | The same land for all, or not; places over and between planets; players apart; how many a frame bears; the shared server and how it is kept from harm; what players learn of one another; cheating |
| [06-how-others-do-it.md](23-playing-together/06-how-others-do-it.md) | The write-ups (Gambetta, Fiedler) with their figures; No Man's Sky, Star Citizen, Kerbal's mod, Valheim, Elite, Sea of Thieves, Deep Rock; home routers; prices read; the sources, and what refused |
| [07-steps-and-choices.md](23-playing-together/07-steps-and-choices.md) | How a step is tried (two copies, a made-up poor line); the eight phases in short; the risks; what the owner was asked and what they chose; what could not be verified |
| [08-the-plan.md](23-playing-together/08-the-plan.md) | **The plan**: its eight phases and their hours; what must be put right first where the code no longer holds what was promised; where it meets the plans in hand, and in what order; the server's side apart; what the owner chose, in their words, and what is still theirs at each step |
| [09-one-state-and-seeing.md](23-playing-together/09-one-state-and-seeing.md) | The first two phases, TG1 to TG5, with no server and no dependency: several people on the card, oneself the first of a list, the crate `net` and a double of oneself, a line between two programs on one machine, the other shown well |
| [10-through-the-site.md](23-playing-together/10-through-the-site.md) | TG6 to TG10: the server's path, in a folder of its own, for signed-in admins, its limits; the program signed in by the site's page, with the ways compared; the desktop's line and the page's; one clock and the land tried across machines |
| [11-gate-and-jumper.md](23-playing-together/11-gate-and-jumper.md) | TG11 to TG19: worlds by their seed, the gates the server's, crossing together; each player's own jumper: ships a list, several by one gate, seats granted, flown by one and seen by all, riding in another's with the check that would catch one through its hull, the pilot leaving |
| [12-space-and-the-rest.md](23-playing-together/12-space-and-the-rest.md) | TG20 to TG27: a ship told by what carries it, from world to world, the star map, a jumper through the gate with all aboard; the others heard, the grass, the menu and who is here; an evening measured; what is left out on purpose |
| [13-the-game-since.md](23-playing-together/13-the-game-since.md) | **What the game has gained since, 2026-12-29**, and what it changes here: every ship by its ID, the Tel'tak, the jumper through the gate, the new body, tracks; whose ships they are; the hours; when to begin |

Marks, in every part: **[C]** read in the code that day; **[D]** in our docs; **[R]** a page read, named in part 6; **[S]** a search's summary; **[M]** a guess. Every hour, size and cost is a guess.

## In short

**As the 2D game does: each player's machine moves its own, the site's server passes it on and keeps what can only be one.** The owner: "Our own server works for me".

1. **Each machine has the last word on its own body and on the jumper it pilots**, and says where they are 20 times a second, in some 30 to 56 bytes.
2. **The server has the last word on the gates, the seats, the ramps and the doors, and on who holds each ship.** It runs the gates today for the 2D game, by the very rule the Rust game carries.
3. **The others are shown smoothly**: walkers a tenth of a second in the past; ships where they are now, carried forward by their speed; those aboard told in the ship's own frame, so that one who
   walks about in a jumper another flies is never through its hull.
4. **Nothing that can be worked out is sent**: a person's pose, the sky, the weather, the sounds, the land. So the land must be the same on every machine, which its build says (its one leak known is mended)
   and no test has shown.
5. **One road for the desktop program and the page**: a WebSocket to the site's own address. No trouble with home routers, nobody's home address shown, nothing rented.
6. **Whoever is signed in as an admin meets all the others on his world**: no groups. The page uses the site's session; the program is signed in once, by the site's page in the player's own
   browser. Alone, the game asks nothing.
7. **Nobody is without a jumper**: a gate's own ships are anyone's to take, one jumper more is put there for whoever would have none; anyone may sit or walk in a ship another flies.

## What holds of the six promises

| Promise of 2026-12-17 | Today |
|---|---|
| The fixed beat | **Holds**: 120 beats a second, kept and played again to the bit |
| Asks apart from rules | **Holds**: every hand becomes one value, `Asked` |
| The same ground for all, to the bit | **Holds by its build**, its one leak (the orbits' sums) mended since. Never tried between a desktop and a browser |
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
| The server's work | Passing bytes on and the gates it already runs; no land, no physics. Measured on a desktop's processor, with no secure line: some 1 % of one core for eight in a world, 10 % for 200 in 25 worlds; a quarter to be added ([part 5](23-playing-together/05-the-limits.md), 5) |
| A month | Nothing new, unless the server is given a machine of its own: from some $2 |
| A frame | Not known: what another person or jumper costs to draw is in no doc. The first step measures it |
| The delay | Others seen 150 to 250 ms late, of which up to 50 ms, 25 on average, waiting at the server to be gathered; hidden for walkers by nature and for ships by carrying them forward |

## What would limit us

- **Two builds are two lands**: the page is always the newest, a desktop program may not be. They are refused together.
- **A slow machine**: a browser's first visit to a world takes over a minute. Nobody waits; he arrives late.
- **A cheat** can lie about his own place. Nothing is won by it today; the day something is, the server must run the rules, which is another plan.
- **The server is shared**: the path is off unless set on, counted and capped, and can move to a machine of its own with no other change.
- **A poor line stalls** for a fifth of a second now and then on the first road. Measured before a second road is built.

## Who can play

**Only an admin** (the owner, 2026-12-24: "just needs to be admin to access it"), signed in, by either door:

- **The page** is among the tools: on the site it opens for admins and the super admin alone (`server/src/app.ts` `GALAXY_PATH`), signed in there already.
- **The desktop program**, signed in when playing together is turned on (TG7). It is given to nobody yet: it has no installer ([the finishing touches](14-finishing-the-game.md#the-finishing-touches));
  its folder is handed over.
- So **an evening with a friend needs his account made an admin by the owner**, which gives him the hub's tools too.
- **"No limit"** is who may meet whom. The server keeps its caps for its own safety (64 lines in all, 16 in one world's list, proposed), and a frame shows the nearest.

## The plan

Eight phases, 27 steps a session can take one by one, in [part 8](23-playing-together/08-the-plan.md) and the four after it: **one state for all that plays** (TG1 to TG3, no network), **two
copies see each other** (TG4, TG5, one machine), **through the site** (TG6 to TG10), **the gate together** (TG11 to TG13), **the ships together** (TG14 to TG19), **to orbit and to other worlds**
(TG20 to TG23), **all the rest** (TG24 to TG26), **measured** (TG27). **141 to 221 hours** of Claude's own, guessed now, the time between sessions not in them. The Rust plan's first phases took
28 % of their guessed hours ([06](06-the-phases.md)): at that pace, some 39 to 62. The first two phases add no dependency, need no server and hold for any layout.

## What the owner chose

On 2026-12-24, in their words; in full, with what the plan does with each: [part 8](23-playing-together/08-the-plan.md#what-the-owner-chose-2026-12-24).

1. **The layout**: "Our own server works for me".
2. **Who meets whom**: "for now no limit, just needs to be admin to access it, so it means the game will need a login (for multiplayer only, optional)".
3. **The jumper**: "Jumper will be able to go through the stargate later on so it won't be only one per world, each player can control their own jumper and share one if they want (being able to
   walk inside of a flying one, controlled by another player in sync and without clipping out, etc)".
4. **Where the server's part runs**: not chosen ("I don't understand the question"). Ours, until they say otherwise: in the site's own program, off unless set on, capped.
5. **When**: "agreed": the first phase when the plans in hand leave a quiet week; the rest when the owner makes it a focus.
6. **Who can play**: settled by 2: only an admin.

## Where it stands

- 2026-12-24: researched and written by Doc - High Intensity, for Doc - Research and plans to read first.
- 2026-12-24, later: the plan asked for by the owner added, parts 8 to 12.
- 2026-12-24, after Doc - Research and plans checked it against the code: a leak in the orbits' sums said, the server gathers moves, no speed is checked, who can play and whose the hours are said.
- 2026-12-24, the owner chose, and agreed to it. The plan brought in step: no groups, admins signed in (a new step, the program signed in); each player his own jumper, riding in another's a step of
  its own, a jumper through the gate after the game alone has it ([the backlog](../backlog/03-the-3d-game.md)); 27 steps for 24. Its row is in [RUST_PLANS](../RUST_PLANS.md). Nothing is in the game.
- 2026-12-24, later: the relay's work measured by Doc - Research and plans, in place of a guess ([part 5](23-playing-together/05-the-limits.md), 5).
- 2026-12-29: **brought up to the game of that day**, on the owner's word for every plan ([part 13](23-playing-together/13-the-game-since.md)): 141 to 221 hours for 143 to 226. Still nothing of it in the game.
