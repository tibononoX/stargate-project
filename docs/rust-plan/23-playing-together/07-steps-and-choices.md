# 23, part 7: the steps, the risks, the owner's choices

Part of [playing together](../23-playing-together.md). **Proposed on 2026-12-24; not agreed, nothing begun.** A research and a proposal, not a go to build: the owner said on 2026-12-17 that playing
together "isn't a focus for now". Hours, traffic and frame costs are guesses.

## How each step is tried

**Two open copies on one machine, each driven by orders** (`rust/docs/recipes/driving-an-open-copy.md`), joined by **a made-up line** that delays and loses as told: 150 ms with 50 either way and one
message in twenty lost, the conditions Fiedler tries his own under ([part 6](06-how-others-do-it.md)). One copy walks or flies by its orders; the other is asked in words where it sees the first
(`here`), and a picture is taken from each. No timing is taken with two copies open: a step's frame cost is measured with one copy and made-up others.

## The steps, the smallest useful first

| Step | What it brings | What the owner sees | Its test | Traffic, frame | Hours |
|---|---|---|---|---|---|
| **TG1. One state for all that plays** | No network. The walker, the jumper and who sits where become values of `sim`, in a table of those in a world, oneself first, apart from what draws; the card takes a list of people and of jumpers. **A double**: one's own moves sent through the made-up line and shown beside one | A second person who walks as one did a moment ago, three paces to one's side; a second jumper that flies as one flew | One copy: walk, jump, sit, fly by orders, a picture of each with its double. Then timed alone: one, four, eight, sixteen doubles of a person and of a jumper in one view | None. The frame cost of each other player: **measured here**, not known before | 14 to 22 |
| **TG2. Two copies see each other walk** | The crate `net`: the messages, places told by the planet's cube, the connection behind a trait; for the test a few lines that pass messages between two programs on one machine, with nothing added to the build | Two windows on one world; in each, the other's person walks, runs, jumps, turns his head, with his torch | Two copies by orders: one walks to the DHD, the other's `here` names him there within 0.3 m; the same over the poor line; one closes, the other no longer sees him | 2 kB a second each. A frame: reading and writing some dozens of bytes | 10 to 16 |
| **TG3. Through the site, desktop and browser** | The path on the site's server, off unless set on: worlds' lists, a group's word, names, the server's time, the version and the land's sum refused when they differ; the desktop's line and the page's (**the first dependency asked for**); /legal and the "?" texts | On the test site a desktop program and a page in a browser, on one world, see each other; a third with an older build is told to update | The same orders as TG2, one copy the page. The land tried once: the same 100,000 points on a desktop and in a browser, their heights compared | 13 kB a second out of the server for four. The server's processor and memory looked at over an hour | 14 to 22 |
| **TG4. The gate together** | The gate's door gets its second side, the server's; the two numberings of planets joined by seed; crossing; who is caught by the vortex | One dials, both see each chevron and the vortex; both cross and meet on the other world, the slower one stepping out when his world is made | One copy dials by orders, the other's `here` tells the gate's state at each key; both `through`; a third arrives by the other gate | Some 30 messages a dial | 10 to 16 |
| **TG5. The jumper together** | One jumper for the group; its ramp, door, seats and power the server's; flown by who holds the pilot's seat; the others aboard told in its frame; shown where it is now; handed on when its pilot leaves | One flies; a second sits behind him and sees the land go by; a third watches it pass from the ground, with no jolt and no trail of where it was | One copy flies a set path by orders; the passenger's pictures against the pilot's at the same moments; the watcher's `here` gives its place within what its speed allows; the pilot's copy is closed in flight | 3 kB a second from the pilot | 16 to 26 |
| **TG6. To orbit and to other worlds** | Places told by the body that holds the ship; the next world made ahead on each passenger's machine; the lists changed in flight; the star map shows the others | Two fly up, leave the air, cross to a moon and land, with no cover and no wait; from the ground a third sees them go | A flight by orders from ground to a moon, passenger and pilot pictured alike at six moments; one passenger made slow on purpose | As TG5 | 10 to 16 |
| **TG7. All the rest** | The others' steps and their jumper heard through the place; grass bent under them; who is here, by the interface's rules; a pause that stops nothing; what else the game has gained by then | A group plays an evening and misses nothing it has alone | Each thing by orders in one copy, told or pictured in the other | None more | 8 to 14 |
| **TG8. Safe and measured** | The server's limits and its switch; an evening's traffic counted; two real homes, one on a poor line; then the choice of a second road, by what was seen | Figures, and a yes or no on the second road | The limits tried by a program that sends too much, too fast and wrongly: the site stays up | Measured | 6 to 10 |

**88 to 142 hours.** TG1 is the dear one and is worth doing whatever comes after: it is the promise of 2026-12-17 that was not kept ([part 1](01-what-holds-today.md)), and every thing added to the
one-player state since makes it dearer.

## The risks

| Risk | What answers it |
|---|---|
| **TG1 touches the heart of the game** while other sessions add to it | Done alone, in small pieces, each merged the same day; begun only when the owner says, at a quiet moment of the other plans |
| **Stalls on poor lines**, the first road's nature | Hidden by the wait the others are shown with; measured in TG8; a second road if needed |
| **The land differs between a desktop and a browser** after all | Tried in TG3 before anything is built on it; a point that differs is a fault of the land's rules, mended there |
| **The page is newer than the desktop program** most days | Refused together, and told why; the program must say it is out of date |
| **The server harmed** by a wrong build or a player | Off by a setting; counted and capped; a machine of its own if the owner prefers |
| **A slow machine among fast ones**: a browser's minute to make a world | Nobody waits for another's machine; he arrives late and is seen to |
| **A jumper's pilot cut off** | The ship handed to another aboard, or left as it flew; tried in TG5 by closing the pilot's copy |
| **Too many in one world** for a frame | TG1's figures set the most shown; past it, the nearest |
| **Hours of an unknown kind**: no part of this was ever built here | TG1 and TG2 add no dependency and need no server: the cheapest way to learn what it costs |

## What it changes for other plans

- **[The weather](../../RUST_WEATHER_PLAN.md)** and the clock: nothing to send; they take the server's time when together.
- **[The sound](../21-the-sound.md)**: others are heard through the place as any sound; nothing new in its rules.
- **[The browser version](../17-in-the-browser.md)**: the same code and messages; its slow first load of a world is the limit met most often.
- **[The scenarios](../../SCENARIOS.md)**, for 3 to 6 players: a group's word is their own copy of a world's state. Their own rules (who sees what) come after.
- **The interface**: who is here, a group's word, a name: new panels, by [the interface's rules](../../UI_STYLE.md).
- **/legal** and the "?" texts: in TG3's own change.
- **The 2D game**: untouched.

## The owner's choices

| | The choice | Recommended |
|---|---|---|
| 1 | **The layout**: the site's server passes each player's word on and keeps the gates and seats; or a player hosts; or a bought service; or a server that runs everything | **The site's server**, as the 2D game does. The one road a desktop and a browser share; no router trouble; nobody's home address shown. It does not stop a cheat, which matters only once something can be won |
| 2 | **Who meets whom**: everyone on a world of the site; or a group that shares a word; or accounts and friends | **A group's word** first: it needs no account in the desktop program, and it is what the scenarios ask. Accounts later, with signing in from the program |
| 3 | **The jumper**: the world's one shared by the group, or one for each player | **One, shared**, its ten seats for the group. More than one is a later choice, not a different build |
| 4 | **Where the server's part runs**: in the site's own program, off unless set on and capped; or on a small machine of its own | **In the site's own program**, since the traffic is small; moved if an evening's figures or the owner's caution say so |
| 5 | **When**: TG1 soon, as a mend of the game's own build; or all of it later | **TG1 when the plans in hand leave a quiet week; the rest when the owner makes it a focus** |

Not put to the owner, decided by the rules he gave: the Rust game's gates are their own, apart from the 2D game's; the 2D game is not touched; no dependency before its step asks.

## What could not be verified

- **Every figure of traffic, delay and frame cost**: worked out by hand or guessed. Nothing was run.
- **That the land is the same on a desktop and in a browser**: its build says so; no test compares them.
- **That the Rust game reads the server's gate messages as they are**: written to, never tried.
- **What a person or a jumper costs a frame**: not in our docs.
- **The server's size, its traffic's terms, how the other site is kept apart from ours**: not in the docs, and not to be written in a public repository.
- **Whether a second listener for loose messages could pass the host's front door**: not looked at.
- **How the games nearest ours are built**, by their makers: little was reached ([part 6](06-how-others-do-it.md)). Elite's, Sea of Thieves', Deep Rock's and Valheim's ways rest on players' words or a wiki.
- **The libraries**: none was tried; no version or date was read.
- **The jumper's thrust**, for how far a guess of its place can be off; **how the far land's levels differ between two eyes**.
