# 23, part 7: the steps, the risks, the owner's choices

Part of [playing together](../23-playing-together.md). **Proposed on 2026-12-24; not agreed, nothing begun.** A research and a proposal, not a go to build: the owner said on 2026-12-17 that playing
together "isn't a focus for now". Hours, traffic and frame costs are guesses.

## How each step is tried

**Two open copies on one machine, each driven by orders** (`rust/docs/recipes/driving-an-open-copy.md`), joined by **a made-up line** that delays and loses as told: 150 ms with 50 either way and one
message in twenty lost, the conditions Fiedler tries his own under ([part 6](06-how-others-do-it.md)). One copy walks or flies by its orders; the other is asked in words where it sees the first
(`here`), and a picture is taken from each. No timing is taken with two copies open: a step's frame cost is measured with one copy and made-up others.

## The steps, the smallest useful first

Since the owner's "And it'll make a plan for it as well", they are a plan of their own: [part 8](08-the-plan.md), eight phases cut in 24 steps, TG1 to TG24, each with what the players then see,
the files and functions it touches, its test, its budget and what is not in it.

| Phase | Smallest useful thing it gives | Steps | In |
|---|---|---|---|
| One state for all that plays | A double of oneself, shown as another player would be, with no network | TG1 to TG3 | [part 9](09-one-state-and-seeing.md) |
| Two copies see each other | Two programs on one machine, each seeing the other walk | TG4, TG5 | [part 9](09-one-state-and-seeing.md) |
| Through the site | A desktop program and a page, from anywhere, at one moment of the world's day | TG6 to TG9 | [part 10](10-through-the-site.md) |
| The gate together | Dialled by one, seen by all, crossed together | TG10 to TG12 | [part 11](11-gate-and-jumper.md) |
| The jumper together | One flies, others aboard or watching | TG13 to TG16 | [part 11](11-gate-and-jumper.md) |
| To orbit and to other worlds | Up, to a moon and down together | TG17 to TG20 | [part 12](12-space-and-the-rest.md) |
| All the rest | The others heard, the grass under them, who is here | TG21 to TG23 | [part 12](12-space-and-the-rest.md) |
| Measured | An evening's figures; a second road or not | TG24 | [part 12](12-space-and-the-rest.md) |

**115 to 180 hours** of Claude's own, guessed now, the time between sessions not in them. The Rust plan's first phases took 28 % of their guessed hours: at that pace, some 32 to 50. The first phase is
the dear one and is worth doing whatever comes after: it is the promise of 2026-12-17 that was not kept ([part 1](01-what-holds-today.md)), and every thing added to the one-player state since makes it
dearer.

## The risks

| Risk | What answers it |
|---|---|
| **The first phase touches the heart of the game** while other sessions add to it | Done alone, in small pieces, each merged the same day; begun only when the owner says, at a quiet moment of the other plans |
| **Stalls on poor lines**, the first road's nature | Hidden by the wait the others are shown with; measured in TG24; a second road if needed |
| **The land differs between a desktop and a browser** after all | Tried in TG9, before the gate and the jumper are built on it; a point that differs is a fault of the land's rules, mended there |
| **The page is newer than the desktop program** most days | Refused together, and told why; the program must say it is out of date |
| **The server harmed** by a wrong build or a player | Off by a setting; counted and capped; a machine of its own if the owner prefers |
| **A slow machine among fast ones**: a browser's minute to make a world | Nobody waits for another's machine; he arrives late and is seen to |
| **A jumper's pilot cut off** | The ship handed to another aboard, or left as it flew; tried in TG16 by closing the pilot's copy |
| **Too many in one world** for a frame | TG1's and TG3's figures set the most shown; past it, the nearest |
| **Hours of an unknown kind**: no part of this was ever built here | The first two phases add no dependency and need no server: the cheapest way to learn what it costs |

## What it changes for other plans

- **[The weather](../../RUST_WEATHER_PLAN.md)** and the clock: nothing to send; they take the server's time when together.
- **[The sound](../21-the-sound.md)**: others are heard through the place as any sound; nothing new in its rules.
- **[The browser version](../17-in-the-browser.md)**: the same code and messages; its slow first load of a world is the limit met most often.
- **[The scenarios](../../SCENARIOS.md)**, for 3 to 6 players: a group's word is their own copy of a world's state. Their own rules (who sees what) come after.
- **The interface**: who is here, a group's word, a name: new panels, by [the interface's rules](../../UI_STYLE.md).
- **/legal** and the "?" texts: in the change that first puts it on the test site (TG8), and TG23's for its page.
- **The 2D game**: untouched.

## The owner's choices

| | The choice | Recommended |
|---|---|---|
| 1 | **The layout**: the site's server passes each player's word on and keeps the gates and seats; or a player hosts; or a bought service; or a server that runs everything | **The site's server**, as the 2D game does. The one road a desktop and a browser share; no router trouble; nobody's home address shown. It does not stop a cheat, which matters only once something can be won |
| 2 | **Who meets whom**: everyone on a world of the site; or a group that shares a word; or accounts and friends | **A group's word** first: it needs no account in the desktop program, and it is what the scenarios ask. Accounts later, with signing in from the program |
| 3 | **The jumper**: the world's one shared by the group, or one for each player | **One, shared**, its ten seats for the group. More than one is a later choice, not a different build |
| 4 | **Where the server's part runs**: in the site's own program, off unless set on and capped; or on a small machine of its own | **In the site's own program**, since the traffic is small; moved if an evening's figures or the owner's caution say so |
| 5 | **When**: the first phase soon, as a mend of the game's own build; or all of it later | **The first phase when the plans in hand leave a quiet week; the rest when the owner makes it a focus** |
| 6 | **Who can play, for the first evenings**: the page is for admins only today, and the desktop program is given to nobody yet (no installer). A friend's account made an admin on the test site; or the page opened to players; or the program's folder handed over | **The friend's account made an admin on the test site**, the owner's hand, before TG8's evening: it exists today, and gives him the hub's tools too. The page opened to players is the browser version's to plan |

Not put to the owner, decided by the rules he gave: the Rust game's gates are their own, apart from the 2D game's; the 2D game is not touched; no dependency before its step asks.

## What could not be verified

- **Every figure of traffic, delay and frame cost**: worked out by hand or guessed. Nothing was run.
- **That the land is the same on a desktop and in a browser**: its build says so but for one leak known in the orbits' sums ([part 1](01-what-holds-today.md)); no test compares them.
- **That the Rust game reads the server's gate messages as they are**: written to, never tried.
- **What a person or a jumper costs a frame**: not in our docs.
- **The server's size, its traffic's terms, how the other site is kept apart from ours**: not in the docs, and not to be written in a public repository.
- **Whether a second listener for loose messages could pass the host's front door**: not looked at.
- **How the games nearest ours are built**, by their makers: little was reached ([part 6](06-how-others-do-it.md)). Elite's, Sea of Thieves', Deep Rock's and Valheim's ways rest on players' words or a
  wiki.
- **The libraries**: none was tried; no version or date was read.
- **The jumper's thrust**, for how far a guess of its place can be off; **how the far land's levels differ between two eyes**.
