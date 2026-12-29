# 16. The laptop, a fourth place

Part of [sessions side by side](../WORKFLOW.md).

The owner, 2026-12-29: "I have a laptop I could use, it's less powerful than this computer but do you think we could set it up on a network and use its power as a 4th slot?", "you can set up the laptop as a 4th slot".

**For you, nothing changes.** Ask for your tests as always, in a turn; where the job is one plain call of the tests' script, it may be done there, and what it says, what it keeps and how it ends are the same:

    node F:/devWeb/stargate-react/scripts/turn.mjs --who=<you> --kind=tests --for="..." -- node F:/devWeb/stargate-react/scripts/rustTests.mjs sim desk:lib world:rivers

- **What goes there**: a job that is that one call and nothing else, but for `cd`, `tail`, `grep` and the like round it (`goes`, `scripts/laptop.mjs`), of the crates that need nothing of this computer but their
  checkout: `ascended`, `base`, `cache`, `desk`, `draw`, `forms`, `packet`, `rules`, `sim`, `sound`, `ui`, `world`. Not `overview` and `tools` (git), `frames` (videos), a timing, answers kept anew (`STARGATE_KEEP`).
  Called by the main folder's script, as above: a checkout's own from before 2026-12-29 does not know the laptop, and is run here.
  **So keep your tests a job of their own**, apart from a build or pictures: that is what makes it eligible, and it was asked already ([part 15](15-tests-not-run-twice.md)).
  Of a day's jobs, 59 could go there, and 224 more, sixteen hours, but for a script of their own round the tests: a turn that asks for such a one of over 5 min is told so (`hidden`).
- **Two at once** (the owner, the same day: "you can give it a 2nd slot, the laptop"): never two of one checkout, which has one folder there, and nothing beside a job with the desk's `memory` (6 of its 16 GB) or `opening` (it fills
  the card's 4 GB: it failed twice on 2026-12-29 beside another that draws, never alone).
  Beside another each asks for half of its threads.
- **When**: as soon as a place is free there and it answers, the first in line of those that may go: it is looked at before the turns here, so that these are left to the rest; busy, they run here as ever, none waits for it (the
  owner, the same day: "testing jobs should get to the laptop in priority", "they can still run on the desktop, but will prefer the laptop if a slot gets free"). It takes no place here: beside three jobs, a timing or the owner's own game too. Paused, nothing starts there either;
  nor while the owner has paused it on the laptop itself, by its own overview.
- **Only while its own overview is open** (the owner: "it shouldn't connect or do jobs if the overviewer is not running"): closed, what it does is stopped within some 15 s and comes back in line here.
- **How**: what changed of your folder is sent (53 MB the first time, then what you changed), with files not committed yet; cargo builds and tests it there, in a folder for each checkout. The first job of a
  checkout builds all from nothing: some three minutes more.
- **What it is at** is on its card, there and here: what is sent, how much of it, the libraries it fetches, then what it builds and tests. Nothing comes back but what is said: what it built stays there.
- **It goes away in the middle** (asleep, off, the Wi-Fi): within a minute the job is back in line here with the place it had. What had passed is kept, and not run again. It is written in `laptop-back.jsonl`, for the overview's list of what finished: no turn that
  failed, and no guess goes by it. The first (2026-12-29): the desk's `opening`, its card's 4 GB full.
- **Its graphics card is another** (an RTX 3050 beside the RTX 4060 Ti here): a test of `ascended`, `desk` or `draw` that fails there is run again here before it counts.
- **Its figures say nothing of this computer**: what it did is marked (`away`) and left out of the estimates of builds, of what a job takes, and of the places used.

## How it is set up

The laptop has a user of its own for this, `stargate`, with no rights but its folder, reached by ssh with a key, from this computer alone. How it is reached is in `laptop.json`, beside the turns, never in the
repository: `{ config, host, address, folder }`. Without that file there is no such place; `laptop-off.json` beside it is the owner's switch, in their overview: never write it.
In the laptop's own `turns`, written by its overview alone: `laptop-off.json`, its pause (the owner, 2026-12-29: "a button to accept or reject jobs from the laptop interface itself"); `mode.json`, how much of its
processor the jobs may take ("add the same "Slower, Slow, Normal" modes on the laptop too"): half, and one job at a time; three quarters; all. In both overviews a place that can take nothing has its padlock and why. What runs is held to it at once, by the `turnCap.ps1` of the turns here;
`overview-open.json`, written every four seconds while it is open: older than 15 s, it is closed; `desktop-called.json`, written there at each call from here: older than 90 s, its header says "Not connected"; `desktop-says.json`, the jobs spoken of in those calls, every 20 s while one runs:
one not spoken of for three minutes is stopped (a power cut here, 2026-12-29: two went on for nobody, their results lost). `names.json`, here, the sessions' titles, by the overview: its cards there say the same as here. All asked by ssh (`there.mjs open`), every 15 s by the overview here, every 10 s by a turn that waits.

| There, in its folder | |
|---|---|
| `there.mjs`, `turnCap.ps1` | `scripts/laptopThere.mjs` and the turns' own, sent again with each job |
| `rust`, `node`, `cargo` | the same compiler as here (another version is refused), Node, the crates' sources; one missing is fetched from crates.io |
| `w/<checkout>` | its files (`src`), what is built of them (`target`), and what they were as last sent (`tree.json`). Under 40 GB free, those longest unused go |
| `turns` | the job it does and those done, kept as the turns are here, for its own small overview (`overview.exe` beside `there.mjs`; rust/docs/systems/the-overview.md) |

A new compiler here: copy its folder there again, or nothing goes there any more (each job says why). It runs under what the owner does on it.

## What was measured (2026-12-29)

The world's nine long test programs: 4 min 8 s there, alone; some 6 min here beside other jobs. From nothing 166 s of building, 11 s after a small change. The desk's library 48 s, `hud` 234, `memory` 286, `ships` 188:
here 56 to 70, 118 to 180, 243 to 300, 153 to 299. Of the turns of a day, 69 were such a call alone, 10.5 hours of work.

One place or two: of the 68 such jobs the turns kept, asked for as they were, one place would have taken 48 with under 3 minutes' wait, two 58 to 60, each job then slower as a build fills its 16 threads by itself.
A job building and testing the desk left 8.3 of its 15.4 GB free. To be looked at again on what it really does there.
