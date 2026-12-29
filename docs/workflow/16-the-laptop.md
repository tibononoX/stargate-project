# 16. The laptop, a fourth place

Part of [sessions side by side](../WORKFLOW.md).

The owner, 2026-12-29: "I have a laptop I could use, it's less powerful than this computer but do you think we could set it up on a network and use its power as a 4th slot?", "you can set up the laptop as a 4th slot".

**For you, nothing changes.** Ask for your tests as always, in a turn; where the job is one plain call of the tests' script, it may be done there, and what it says, what it keeps and how it ends are the same:

    node F:/devWeb/stargate-react/scripts/turn.mjs --who=<you> --kind=tests --for="..." -- node F:/devWeb/stargate-react/scripts/rustTests.mjs sim desk:lib world:rivers

- **What goes there**: a job that is that one call and nothing else, but for `cd`, `tail`, `grep` and the like round it (`goes`, `scripts/laptop.mjs`), of the crates that need nothing of this computer but their
  checkout: `ascended`, `base`, `cache`, `desk`, `draw`, `forms`, `packet`, `rules`, `sim`, `sound`, `ui`, `world`. Not `overview` and `tools` (git), `frames` (videos), a timing, answers kept anew (`STARGATE_KEEP`).
  Called by the main folder's script, as above: a checkout's own from before 2026-12-29 does not know the laptop, and is run here.
  **So keep your tests a job of their own**, apart from a build or pictures: that is what makes it eligible, and it was asked already ([part 15](15-tests-not-run-twice.md)).
- **When**: as soon as the laptop is free and answers, the first in line of those that may go: it is looked at before the turns here, so that these are left to the rest; busy, they run here as ever, none waits for it (the
  owner, the same day: "testing jobs should get to the laptop in priority", "they can still run on the desktop, but will prefer the laptop if a slot gets free"). It takes no place here: beside three jobs, a timing or the owner's own game too. Paused, nothing starts there either;
  nor while the owner has paused it on the laptop itself, by its own overview.
- **How**: what changed of your folder is sent (53 MB the first time, then what you changed), with files not committed yet; cargo builds and tests it there, in a folder for each checkout. The first job of a
  checkout builds all from nothing: some three minutes more.
- **What it is at** is on its card, there and here: what is sent, how much of it, the libraries it fetches, then what it builds and tests. Nothing comes back but what is said: what it built stays there.
- **It goes away in the middle** (asleep, off, the Wi-Fi): within a minute the job is back in line here with the place it had. What had passed is kept, and not run again.
- **Its graphics card is another** (an RTX 3050 beside the RTX 4060 Ti here): a test of `ascended`, `desk` or `draw` that fails there is run again here before it counts.
- **Its figures say nothing of this computer**: what it did is marked (`away`) and left out of the estimates of builds, of what a job takes, and of the places used.

## How it is set up

The laptop has a user of its own for this, `stargate`, with no rights but its folder, reached by ssh with a key, from this computer alone. How it is reached is in `laptop.json`, beside the turns, never in the
repository: `{ config, host, address, folder }`. Without that file there is no such place; `laptop-off.json` beside it is the owner's switch, in their overview: never write it.
The same file in the laptop's own `turns` is its pause there (the owner, 2026-12-29: "a button to accept or reject jobs from the laptop interface itself"); it is asked by ssh, every 15 s by the overview, every 10 s by a turn that waits.

| There, in its folder | |
|---|---|
| `there.mjs` | `scripts/laptopThere.mjs`, sent again with each job |
| `rust`, `node`, `cargo` | the same compiler as here (another version is refused), Node, the crates' sources; one missing is fetched from crates.io |
| `w/<checkout>` | its files (`src`), what is built of them (`target`), and what they were as last sent (`tree.json`). Under 40 GB free, those longest unused go |
| `turns` | the job it does and those done, kept as the turns are here, for its own small overview (`overview.exe` beside `there.mjs`; rust/docs/systems/the-overview.md) |

A new compiler here: copy its folder there again, or nothing goes there any more (each job says why). It runs under what the owner does on it.

## What was measured (2026-12-29)

The world's nine long test programs: 4 min 8 s there, alone; some 6 min here beside other jobs. From nothing 166 s of building, 11 s after a small change. The desk's library 48 s, `hud` 234, `memory` 286, `ships` 188:
here 56 to 70, 118 to 180, 243 to 300, 153 to 299. Of the turns of a day, 69 were such a call alone, 10.5 hours of work.

**One job at a time there, not two** (the owner asked, the same day): a build fills its 16 threads by itself, and `memory` of the desk takes 6 of its 16 GB. Of the 68 such jobs the turns kept, asked for as they were, one place would
have taken 48 with under 3 minutes' wait; two 58 to 60, each job then some twice as long. To be looked at again on what it really does there.
