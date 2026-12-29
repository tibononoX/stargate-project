# 23, part 8: the plan

Part of [playing together](../23-playing-together.md). **Agreed by the owner on 2026-12-24; nothing of it is in the game. Its first phase waits for a quiet week of the plans in hand, the rest
for the owner to make it a focus.** The owner, that day: "And it'll make a plan for it as well", then their choices, in their words in the table at the foot. Files and functions are named as they
are on `rust-conversion` on 2026-12-24, **brought up to the game of 2026-12-29** where it had moved ([part 13](13-the-game-since.md)) (paths from `rust/` unless they begin with `server/`, `web/` or `docs/`).

## The phases

Eight phases, named; their steps are numbered TG1 to TG27 through all of them. One phase at a time, each on the owner's OK.

| Phase | Its steps | What the players have at its end | Needs | Hours |
|---|---|---|---|---|
| **One state for all that plays** | TG1 to TG3, [part 9](09-one-state-and-seeing.md) | Nothing new for a player. For who works on it: several people drawn, and a double of oneself who walks as one did a moment ago | Nothing: no network, no dependency, no server | 18 to 28 |
| **Two copies see each other** | TG4, TG5, [part 9](09-one-state-and-seeing.md) | Two programs on one machine, on one world: each sees the other walk, run, jump and crouch | The phase before | 9 to 14 |
| **Through the site** | TG6 to TG10, [part 10](10-through-the-site.md) | Whoever is signed in as an admin, in the desktop program or in the site's page, meets all the others on his world, at one moment of its day | Three asks of dependencies; the browser version's steps that change its threads merged | 33 to 50 |
| **The gate together** | TG11 to TG13, [part 11](11-gate-and-jumper.md) | One dials, all see it; all cross and meet on the other world | Through the site | 14 to 23 |
| **The ships together** | TG14 to TG19, [part 11](11-gate-and-jumper.md) | A jumper for each, and the gate's Tel'tak; anyone may sit in any, or walk about in it while another flies, never through its hull; it is handed on when its pilot leaves | The gate together | 37 to 59 |
| **To orbit and to other worlds** | TG20 to TG23, [part 12](12-space-and-the-rest.md) | A group flies up, to a moon and down, with no cover; the star map shows the others; a jumper through the gate with all aboard | The ships together | 14 to 22 |
| **All the rest** | TG24 to TG26, [part 12](12-space-and-the-rest.md) | The others heard, the grass bent under them and their prints, playing together turned on in the menu, who is here | The ships together | 12 to 19 |
| **Measured** | TG27, [part 12](12-space-and-the-rest.md) | An evening's figures from two homes, and a yes or no on a second road for the messages | All before | 4 to 6 |

**141 to 221 hours** ([what moved on 2026-12-29](13-the-game-since.md#what-it-does-to-the-hours)), of Claude's own, guessed now, the time between sessions not in them. The Rust plan's first phases took 28 % of their guessed hours ([06](../06-the-phases.md)): at that
pace these would take some 39 to 62. They were 115 to 180 before the owner chose: the sign-in from the program, each player's own jumper, riding in another's and a jumper through the gate
are what was added.

## What must be put right first

What [06](../06-the-phases.md) promised on 2026-12-17 and the code does not hold ([part 1](01-what-holds-today.md)). Each is mended by the step that first needs it, not before.

| Promised | As it is | Mended by | How |
|---|---|---|---|
| Others in the same table as oneself | One walker in `desk/src/walking.rs` `Walking`, with his camera and the map's view; one person on the card (`draw/src/person.rs`) | TG1, TG2 | A list of people, oneself the first; the card takes the list |
| The same, for the ships | **Half held since 2026-12-28**: any number of ships, each by its ID (`desk/src/berths.rs`, `fleet.rs`); but all are beaten by one's own machine, and `seated`, `power` are oneself's | TG14, TG15 | Each ship its holder and who sits in it; the views one's own |
| Places with their frame | `base/src/place.rs` is used nowhere in play; play holds the way from the planet's middle and a height (`world/src/moment/place.rs` `At`), and a chart of one's own | TG3 | **Not by moving play onto frames.** A place is sent as `At` has it, which is the same on every machine, and laid on one's own chart on arrival (`Chart::flat`). [06](../06-the-phases.md)'s line is then put right to say so |
| Gates through a `GateAuthority` | `desk/src/dialling.rs` `Dialling` is the one door, its planets numbered by their place in one's own book (`HERE = 1`) | TG11, TG12 | Planets by their seed; the door given a second side, the server's |
| The crate `net`, the connection behind a trait | Never made | TG3, TG4 | Made, with no input or output of its own |
| The same ground, to the bit | By its build; its one leak (`rules/src/orbits.rs`) is mended. Smaller: `River::kept`, `bend`. Never tried across machines | TG10 | Tried once, a desktop against a page: the map's own facts on worlds with an oval orbit, and the land's heights |

## Where it meets the plans in hand

| Plan | Where they touch | Order |
|---|---|---|
| **The clock at real time** (C1, in the game) | `desk/src/clocked.rs` `now_ms()` reads the computer's clock; together it must read the server's. Another pace, a moment picked or `later()` cannot be shared | TG10 adds the server's time. Nothing to wait for |
| **The weather** (its winds, lows and clouds from orbit in the game) | Worked out from seed, moment and place: nothing sent. One rule for who makes it: nothing drawn by chance on one machine alone, a lightning's time from the shared moment | Either first |
| **The ships** (Game - Spaceships; flying better and the Tel'tak are done) | `desk/src/piloting.rs`, `berths.rs`, `fleet.rs`, `sim/src/craft/` | The first four phases touch none of these. TG14 is best done by that session, or told to it before it begins |
| **The person made anew** (Game - Person) | `draw/src/person.rs`, `desk/src/walking.rs`, `personed.rs`, `sim/src/kit.rs`, `used.rs` | TG1 to TG3 are in the same files: between two of its steps, best before the body is dressed in parts (PE2) ([why](13-the-game-since.md#when-to-begin)) |
| **The maps made anew** (Game - UI) | One store of places, one destination; a mark shown to others, a ping (its MP14) | TG22 puts the others in that store; MP14 comes after it |
| **In the browser** (Game - Browser version) | `desk/src/web.rs`, `site/src/lib.rs`; which thread runs what in a page is being changed | TG9 after those steps are merged. A page's first visit to a world, over a minute, is what players will meet most |
| **The sound** (Game - Sound) | `desk/src/heard.rs` `steps`, `ship_heard`: one's own steps and one's own jumper | Nothing to wait for: each sound has its thing |
| **The new light** | A second lamp on the land is its "many lamps" (L3c) | L3c is there: another's torch can light the land once TG1's and TG5's figures say what it costs. Till then his lamp is seen lit, and lights nothing |
| **The ground, the mountains, the plants** | They change the land's rules: `desk/build.rs` `rules_sum()` changes, and two builds no longer meet | Free, as the owner said of the land. The page and the desktop are made from one commit when they are to meet |
| **Aboard a ship** (tickets 131 to 135, mended and merged on 2026-12-24; the Tel'tak's rooms since) | `sim/src/aboard.rs`, `desk/src/walking.rs` `carried`, `boarding.rs`: floors that hold on a slope, who sits tilted with it, who stands carried, the camera kept in the hull | **TG18, riding in another's jumper, stands on them**: what was a fault alone would be one for every rider |
| **A jumper through the gate** (in the game since 2026-12-28) | `desk/src/watered.rs`, `tripping.rs`, `fleet.rs` | Nothing to wait for: TG23. A ship's world is a line of its record, changed by one message |
| **Through the gate** (done) | `desk/src/tripping.rs` | TG13 changes what is told, not what is seen of the ride |
| **Speed** (Debug - Optimization) | The frame's cost of each other player and of each other jumper | TG1's, TG3's and TG15's figures go to it |
| **The Ascended Editor** | `desk/src/played.rs` is the frame's one door for both | The editor never joins: together is off in it |

## The server's side, apart

- All of it is in a new folder, `server/src/together/`, with one line of `server/src/index.ts` and one of `server/src/app.ts`. **`server/src/realtime/` is not changed**: its `GateRuntime` and
  `TokenBucket` are used by import, as they are. `auth/sessions.ts` and `access.ts` are used as they are; no table is added, and one column is, by an appended migration (TG7).
- It is off unless a setting turns it on (`server/src/config.ts`), and turned off again without a new image.
- **Nothing is made on the server**: GitHub makes the image as today. Who works on it tries it on his own machine (`npm.cmd run dev`); the test site has it only by a push to `rebuild`, which waits
  for the owner's word each time.
- Its limits are part of TG6 itself, with their tests: it is never on the test site without them.
- In full: [part 10](10-through-the-site.md).

## What every step holds to

- Before it: commit, `git merge rust-conversion`, settle, one build. Heavy commands take a turn; `--profile live` only (docs/WORKFLOW.md).
- **Its test is run in open copies driven by orders**, two or three where they are needed, each with its own `--who`, closed as soon as it is over. A frame's cost is timed in a turn of its own,
  with one copy.
- The orders a step adds are written in `desk/src/driven/orders.rs` `HELP` and in `rust/docs/recipes/driving-an-open-copy.md`.
- What it makes gets its line: `rust/docs/MAP.md` (the crate `net`, at TG3), a page `rust/docs/systems/playing-together.md` (made at TG3, added to by each step), this plan's own state.
- What it changes for a player gets its "?" text and, for what is sent, kept or shown to others, its line in /legal (CLAUDE.md, "In the same change").
- A step that finds its budget broken says so in its page and stops there: the next one waits for figures, not for a guess.

## What the owner chose, 2026-12-24

| The choice | Their words | What the plan does with it |
|---|---|---|
| 1. The layout | "Our own server works for me" | The site's server passes each player's word on and keeps what can only be one: gates, seats, who holds a ship. TG6 to TG9, TG12, TG16, TG19 |
| 2. Who meets whom | "for now no limit, just needs to be admin to access it, so it means the game will need a login (for multiplayer only, optional)" | No groups and no word: whoever is signed in as an admin and is on a world meets all the others there (TG6). A sign-in from the desktop program, asked only when one turns playing together on (TG7); the page uses the site's own. Read as who meets whom: the server keeps its caps for its own safety, and a frame shows the nearest |
| 3. The jumper (since 2026-12-28 ships are their gate's, by an ID: how both hold, [part 13](13-the-game-since.md#whose-ships-they-are)) | "Jumper will be able to go through the stargate later on so it won't be only one per world, each player can control their own jumper and share one if they want (being able to walk inside of a flying one, controlled by another player in sync and without clipping out, etc)" | Ships are a list from the jumper phase's first step: each player his own, anyone aboard anyone's (TG14 to TG17); riding in another's, a step of its own with a test that would catch one clipping out (TG18); a jumper through the gate, in the backlog for the game alone, then TG23 |
| 4. Where the server's part runs | Not chosen: "I don't understand the question" | Ours, until they say otherwise: in the site's own program, off unless set on, capped (TG6). On a machine of its own it would be the same folder started alone |
| 5. When | "agreed" | The first phase when the plans in hand leave a quiet week; the rest when the owner makes it a focus |
| 6. Who can play, for the first evenings | Settled by 2: only an admin can join, by the page or by the program | An admin's account made by the owner, as today |

**Still the owner's, each at its step**: a dependency, three times (TG6 `ws`, named in the server's own list; TG8 `tungstenite` and a secure line; TG9 four more parts of `web-sys`), with one more part
of the `windows` crate at TG7; a push to `rebuild` at TG9 and TG27; a look at where several jumpers stand by a gate, and that one more is put there for whoever would have none (TG15) and at the menu's page (TG26).
