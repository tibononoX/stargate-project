# 23, part 7: the steps, the risks, the owner's choices

Part of [playing together](../23-playing-together.md). **Agreed by the owner on 2026-12-24; nothing of it is in the game.** On 2026-12-17 the owner had said that playing together
"isn't a focus for now": its first phase waits for a quiet week, the rest for their word. Hours, traffic and frame costs are guesses.

## How each step is tried

**Two open copies on one machine, each driven by orders** (`rust/docs/recipes/driving-an-open-copy.md`), joined by **a made-up line** that delays and loses as told: 150 ms with 50 either way and one
message in twenty lost, the conditions Fiedler tries his own under ([part 6](06-how-others-do-it.md)). One copy walks or flies by its orders; the other is asked in words where it sees the first
(`here`), and a picture is taken from each. No timing is taken with two copies open: a step's frame cost is measured with one copy and made-up others.

## The steps, the smallest useful first

Since the owner's "And it'll make a plan for it as well", they are a plan of their own: [part 8](08-the-plan.md), eight phases cut in 27 steps, TG1 to TG27, each with what the players then see,
the files and functions it touches, its test, its budget and what is not in it.

| Phase | Smallest useful thing it gives | Steps | In |
|---|---|---|---|
| One state for all that plays | A double of oneself, shown as another player would be, with no network | TG1 to TG3 | [part 9](09-one-state-and-seeing.md) |
| Two copies see each other | Two programs on one machine, each seeing the other walk | TG4, TG5 | [part 9](09-one-state-and-seeing.md) |
| Through the site | Signed-in admins, in a desktop program or a page, from anywhere, at one moment of the world's day | TG6 to TG10 | [part 10](10-through-the-site.md) |
| The gate together | Dialled by one, seen by all, crossed together | TG11 to TG13 | [part 11](11-gate-and-jumper.md) |
| The jumper together | Each his own jumper; one flies, others sat or walking aboard, or watching | TG14 to TG19 | [part 11](11-gate-and-jumper.md) |
| To orbit and to other worlds | Up, to a moon and down together; later, through the gate by jumper | TG20 to TG23 | [part 12](12-space-and-the-rest.md) |
| All the rest | The others heard, the grass under them, who is here | TG24 to TG26 | [part 12](12-space-and-the-rest.md) |
| Measured | An evening's figures; a second road or not | TG27 | [part 12](12-space-and-the-rest.md) |

**143 to 226 hours** of Claude's own, guessed now, the time between sessions not in them. The Rust plan's first phases took 28 % of their guessed hours: at that pace, some 40 to 63. The first phase is
the dear one and is worth doing whatever comes after: it is the promise of 2026-12-17 that was not kept ([part 1](01-what-holds-today.md)), and every thing added to the one-player state since makes it
dearer.

## The risks

| Risk | What answers it |
|---|---|
| **The first phase touches the heart of the game** while other sessions add to it | Done alone, in small pieces, each merged the same day; begun only when the owner says, at a quiet moment of the other plans |
| **Stalls on poor lines**, the first road's nature | Hidden by the wait the others are shown with; measured in TG27; a second road if needed |
| **The land differs between a desktop and a browser** after all | Tried in TG10, before the gate and the jumper are built on it; a point that differs is a fault of the land's rules, mended there |
| **The page is newer than the desktop program** most days | Refused together, and told why; the program must say it is out of date |
| **The server harmed** by a wrong build or a player | Off by a setting; counted and capped; a machine of its own if the owner prefers |
| **A slow machine among fast ones**: a browser's minute to make a world | Nobody waits for another's machine; he arrives late and is seen to |
| **A jumper's pilot cut off** | The ship handed to another aboard, or left as it flew; tried in TG19 by closing the pilot's copy |
| **A rider through the hull**, or left behind, in a jumper another flies: the owner's own worry | His place changes in the ship's frame by his own steps alone, so he is inside it on every machine; TG18's check counts every beat he is out, on his machine and on the pilot's, through a hard flight over a poor line |
| **Someone sent a link to approve a program that is not his** | The page shows the code the game shows, and says so; a code lasts five minutes and serves once; tries held to a rate (TG7) |
| **Too many in one world** for a frame | TG1's, TG3's and TG15's figures set the most shown; past it, the nearest. The server's own caps apart |
| **Hours of an unknown kind**: no part of this was ever built here | The first two phases add no dependency and need no server: the cheapest way to learn what it costs |

## What it changes for other plans

- **[The weather](../../RUST_WEATHER_PLAN.md)** and the clock: nothing to send; they take the server's time when together.
- **[The sound](../21-the-sound.md)**: others are heard through the place as any sound; nothing new in its rules.
- **[The browser version](../17-in-the-browser.md)**: the same code and messages; its slow first load of a world is the limit met most often.
- **[The scenarios](../../SCENARIOS.md)**, for 3 to 6 players: the owner chose no groups for now, so a world's state is one for the whole server. A scenario's own copy of a world would be lists
  added beside these (TG6), not another build. Their own rules (who sees what) come after.
- **The interface**: playing together on or off, the sign-in, who is here, a name: new panels, by [the interface's rules](../../UI_STYLE.md).
- **/legal** and the "?" texts: with the program's sign-in (TG7), in the change that first puts it on the test site (TG9), and TG26's for its page.
- **The 2D game**: untouched.

## The owner's choices

Put to the owner on 2026-12-24, and answered that day. What the plan does with each: [part 8](08-the-plan.md#what-the-owner-chose-2026-12-24).

| | The choice | What was recommended | What the owner chose |
|---|---|---|---|
| 1 | **The layout**: the site's server passes each player's word on and keeps the gates and seats; or a player hosts; or a bought service; or a server that runs everything | The site's server, as the 2D game does | **"Our own server works for me"** |
| 2 | **Who meets whom**: everyone on a world of the site; or a group that shares a word; or accounts and friends | A group's word first, accounts later | **"for now no limit, just needs to be admin to access it, so it means the game will need a login (for multiplayer only, optional)"**: no groups; a sign-in from the program, a step of its own |
| 3 | **The jumper**: the world's one shared, or one for each player | One, shared | **"Jumper will be able to go through the stargate later on so it won't be only one per world, each player can control their own jumper and share one if they want (being able to walk inside of a flying one, controlled by another player in sync and without clipping out, etc)"** |
| 4 | **Where the server's part runs**: in the site's own program, off unless set on and capped; or on a small machine of its own | In the site's own program | **Not chosen**: "I don't understand the question". What was recommended stands as ours until they say otherwise |
| 5 | **When**: the first phase soon, as a mend of the game's own build; or all of it later | The first phase in a quiet week; the rest when the owner makes it a focus | **"agreed"** |
| 6 | **Who can play, for the first evenings** | A friend's account made an admin on the test site | **Settled by 2**: only an admin, by the page or by the program |

Not put to the owner, decided by the rules he gave: the Rust game's gates are their own, apart from the 2D game's; the 2D game is not touched; no dependency before its step asks.

**Proposed with the plan, for the owner to look at when its step comes**: where several jumpers stand by one gate, and that one's own is found by the gate one walks through, as alone today (TG15);
that anyone may board anyone's jumper and take its pilot's seat (TG16); the way the program is signed in (TG7); the server's own caps (TG6).

## What could not be verified

- **Every figure of traffic, delay and frame cost**: worked out by hand or guessed. Nothing was run.
- **That the land is the same on a desktop and in a browser**: its build says so, the one leak known in the orbits' sums mended since ([part 1](01-what-holds-today.md)); no test compares them.
- **That the Rust game reads the server's gate messages as they are**: written to, never tried.
- **What a person or a jumper costs a frame**: not in our docs.
- **The server's size, its traffic's terms, how the other site is kept apart from ours**: not in the docs, and not to be written in a public repository.
- **Whether a second listener for loose messages could pass the host's front door**: not looked at.
- **How the games nearest ours are built**, by their makers: little was reached ([part 6](06-how-others-do-it.md)). Elite's, Sea of Thieves', Deep Rock's and Valheim's ways rest on players' words or a
  wiki.
- **The libraries**: none was tried; no version or date was read.
- **The jumper's thrust**, for how far a guess of its place can be off; **how the far land's levels differ between two eyes**.
