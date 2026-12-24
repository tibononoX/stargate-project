# 23, part 8: the plan

Part of [playing together](../23-playing-together.md). **Proposed on 2026-12-24; not agreed by the owner, nothing of it is in the game.** The owner, that day: "And it'll make a plan for it as well". It
is written for the layout recommended in [part 2](02-the-layouts.md) and for the recommended answer to each of [the owner's choices](07-steps-and-choices.md#the-owners-choices); where a step hangs on
one, the table at the foot says which. Files and functions are named as they are on `rust-conversion` on 2026-12-24 (paths from `rust/` unless they begin with `server/`, `web/` or `docs/`).

## The phases

Eight phases, named; their steps are numbered TG1 to TG24 through all of them. One phase at a time, each on the owner's OK. Hours are guesses.

| Phase | Its steps | What the players have at its end | Needs | Hours |
|---|---|---|---|---|
| **One state for all that plays** | TG1 to TG3, [part 9](09-one-state-and-seeing.md) | Nothing new for a player. For who builds: several people drawn, and a double of oneself who walks as one did a moment ago | Nothing: no network, no dependency, no server | 18 to 28 |
| **Two copies see each other** | TG4, TG5, [part 9](09-one-state-and-seeing.md) | Two programs on one machine, on one world: each sees the other walk, run, jump and crouch | The phase before | 9 to 14 |
| **Through the site** | TG6 to TG9, [part 10](10-through-the-site.md) | A desktop program and a page of the test site, anywhere, in one group on one world, at one moment of its day | Three asks of dependencies; the browser version's steps in hand merged | 23 to 34 |
| **The gate together** | TG10 to TG12, [part 11](11-gate-and-jumper.md) | One dials, all see it; all cross and meet on the other world | Through the site | 14 to 23 |
| **The jumper together** | TG13 to TG16, [part 11](11-gate-and-jumper.md) | One flies, others sit behind him or watch from the ground; the ship is handed on when its pilot leaves | The gate together; flying better's steps in hand merged | 23 to 37 |
| **To orbit and to other worlds** | TG17 to TG20, [part 12](12-space-and-the-rest.md) | A group flies up, to a moon and down, with no cover; two jumpers meet; the star map shows the others | The jumper together | 14 to 22 |
| **All the rest** | TG21 to TG23, [part 12](12-space-and-the-rest.md) | The others heard, the grass bent under them, who is here on a panel, the group's word typed in the game | The sound's steps on steps and the jumper merged | 10 to 16 |
| **Measured** | TG24, [part 12](12-space-and-the-rest.md) | An evening's figures from two homes, and a yes or no on a second road for the messages | All before | 4 to 6 |

**115 to 180 hours.** Part 7 said 88 to 142 for eight steps: cut finer, the server's side and each of the two lines counted on their own, it comes to more. They are hours of Claude's own, guessed now,
the time between sessions not in them. The Rust plan's first phases took 28 % of their guessed hours ([06](../06-the-phases.md)): at that pace these would take some 32 to 50.

## What must be put right first

What [06](../06-the-phases.md) promised on 2026-12-17 and the code does not hold ([part 1](01-what-holds-today.md)). Each is mended by the step that first needs it, not before.

| Promised | As it is | Mended by | How |
|---|---|---|---|
| Others in the same table as oneself | One walker in `desk/src/walking.rs` `Walking`, with his camera and the map's view; one person on the card (`draw/src/person.rs`) | TG1, TG2 | A list of people, oneself the first; the card takes the list |
| The same, for the jumper | `desk/src/piloting.rs` `Piloting` holds the ship with one's own view of it; `desk/src/boarding.rs` `Boarding` its ramp and door with one's own sitting down; `Flown.seated`, `Flown.power` | TG13 | The ship and its seats apart from who looks |
| Places with their frame | `base/src/place.rs` is used nowhere in play; play holds the way from the planet's middle and a height (`world/src/moment/place.rs` `At`), and a chart of one's own | TG3 | **Not by moving play onto frames.** A place is sent as `At` has it, which is the same on every machine, and laid on one's own chart on arrival (`Chart::flat`). [06](../06-the-phases.md)'s line is then put right to say so |
| Gates through a `GateAuthority` | `desk/src/dialling.rs` `Dialling` is the one door, its planets numbered by their place in one's own book (`HERE = 1`) | TG10, TG11 | Planets by their seed; the door given a second side, the server's |
| The crate `net`, the connection behind a trait | Never made | TG3, TG4 | Made, with no input or output of its own |
| The same ground, to the bit | By its build, with one leak: `rules/src/orbits.rs` takes the machine's own `atan2` (`nearest`, `ahead_of_even`, `nearest_season`), and a world's climate reads what comes of it. Smaller: `River::kept`, `bend`. Never tried across machines | Its own ticket, before TG9; then TG9 | The leak mended by its ticket. Then tried once, a desktop against a page: the map's own facts on worlds with an oval orbit, and the land's heights |

## Where it meets the plans in hand

| Plan | Where they touch | Order |
|---|---|---|
| **The clock at real time** (C1, in the game) | `desk/src/clocked.rs` `now_ms()` reads the computer's clock; together it must read the server's. Another pace, a moment picked or `later()` cannot be shared | TG9 adds the server's time. Nothing to wait for |
| **The weather** (nothing built) | Worked out from seed, moment and place: nothing sent. One rule for who builds it: nothing drawn by chance on one machine alone, a lightning's time from the shared moment | Either first |
| **Flying better** (in hand, UI - Jumper HUD) | `desk/src/piloting.rs`, `chased.rs`, `sped.rs`, `displays.rs`, `hud*.rs` | The first four phases touch none of these. **The jumper together waits** until its steps in hand are merged, then TG13 cuts `Piloting` in one go |
| **In the browser** (in hand, Game - Browser version) | `desk/src/web.rs`, `site/src/lib.rs`; which thread runs what in a page is being changed | TG8 after its steps in hand are merged. A page's first visit to a world, over a minute, is what players will meet most |
| **The sound** (in hand, Game - Sound) | `desk/src/heard.rs` `steps`, `ship_heard`: one's own steps and one's own jumper | TG21 after the sound's steps that give each sound its thing |
| **The new light** | A second lamp on the land is its "many lamps" (L3c) | Another's torch lights the land only after L3c. Before it, his lamp is seen lit, and lights nothing |
| **The ground, the mountains, the plants** | They change the land's rules: `desk/build.rs` `rules_sum()` changes, and two builds no longer meet | Free, as the owner said of the land. The page and the desktop are built from one commit when they are to meet |
| **Through the gate** (W3, W4 later) | `desk/src/tripping.rs` | TG12 changes what is told, not what is seen of the ride |
| **Speed** (Debug - Optimization) | The frame's cost of each other player | TG1's and TG19's figures go to it |
| **The Ascended Editor** | `desk/src/played.rs` is the frame's one door for both | The editor never joins: together is off in it |

## The server's side, apart

- All of it is in a new folder, `server/src/together/`, and one line of `server/src/index.ts`. **`server/src/realtime/` is not changed**: its `GateRuntime` and `TokenBucket` are used by import, as
  they are.
- It is off unless a setting turns it on (`server/src/config.ts`), and turned off again without a build.
- **Nothing is built on the server**: GitHub builds the image as today. A builder tries it on his own machine (`npm.cmd run dev`); the test site has it only by a push to `rebuild`, which waits for the
  owner's word each time.
- Its limits are part of TG6 itself, with their tests: it is never on the test site without them.
- In full: [part 10](10-through-the-site.md).

## What every step holds to

- Before it: commit, `git merge rust-conversion`, settle, build once. Heavy commands take a turn; `--profile live` only (docs/WORKFLOW.md).
- **Its test is run in open copies driven by orders**, two where two are needed, each with its own `--who`, closed as soon as it is over. A frame's cost is timed in a turn of its own, with one copy.
- The orders a step adds are written in `desk/src/driven/orders.rs` `HELP` and in `rust/docs/recipes/driving-an-open-copy.md`.
- What it makes gets its line: `rust/docs/MAP.md` (the crate `net`, at TG3), a page `rust/docs/systems/playing-together.md` (made at TG3, added to by each step), this plan's own state.
- What it changes for a player gets its "?" text and, for what is sent or shown to others, its line in /legal (CLAUDE.md, "In the same change").
- A step that finds its budget broken says so in its page and stops there: the next one is not begun on a guess.

## The steps that hang on a choice of the owner's

| The choice | Written for | Steps that would change with another answer |
|---|---|---|
| 1. The layout | The site's server as relay and keeper of gates and seats | TG6 to TG8 wholly; TG11, TG14, TG16 in who decides. TG1 to TG5 hold for any layout |
| 2. Who meets whom | A group that shares a word | TG6 (how a list is found), TG23 (where the word is typed). With accounts: a way to sign in from the desktop program first |
| 3. The jumper | The world's one, shared | TG14 to TG16. One for each player: TG19 comes before them, and nobody needs a seat granted |
| 4. Where the server's part runs | In the site's own program | TG6's last line. On a machine of its own: the same folder started alone, and the address given to the game |
| 5. When | The first phase in a quiet week; the rest when it becomes a focus | The order only |
| A dependency, each time | Asked at TG6 (`ws`, named in the server's own list), TG7 (`tungstenite` and a secure line), TG8 (four more parts of `web-sys`) | Each of those three steps waits for its yes |
| 6. Who can play, for the first evenings | A friend's account made an admin on the test site, by the owner | TG8's evening and TG24's. Until one of the page or the program is opened to him, only the owner and the admins can meet |
| A push to `rebuild` | Asked at TG8 and at TG24 | The test site has nothing of it before |
