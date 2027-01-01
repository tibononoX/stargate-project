# 16. The laptop, a fourth place

Part of [sessions side by side](../WORKFLOW.md).

The owner, 2026-12-29: "I have a laptop I could use, it's less powerful than this computer but do you think we could set it up on a network and use its power as a 4th slot?", "you can set up the laptop as a 4th slot".

**For you, nothing changes.** Ask for your tests as always, in a turn; where all that is heavy in the job is tests, or a search with no window, it may be done there, and what it says, what it keeps and how it ends are the same:

    node F:/devWeb/stargate-react/scripts/turn.mjs --who=<you> --kind=tests --for="..." -- node F:/devWeb/stargate-react/scripts/rustTests.mjs sim desk:lib world:rivers
    node F:/devWeb/stargate-react/scripts/turn.mjs --who=<you> --kind=tests --for="..." -- bash <a script of yours: several calls of it, or the two below>
    cd <your folder>/rust; node F:/devWeb/stargate-react/scripts/turn.mjs --who=<you> --kind=open --for="..." -- node tools/drive.mjs <folder> --build --world=3000 --who="<you>" --do=<file of orders>
    cargo test --profile live -p world --test mere -- --nocapture          cargo run --profile live -p world --example gates_to_test -- 4 300

- **What goes there** (`goes`, `scripts/laptop.mjs`): calls of the tests' script, `cargo test -p`, `cargo check` and `clippy` of any crate or all (not `--fix`), the docs' tool (`cargo run -p tools -- docs`, `--check`; its made pages come back), and `cargo run -p ... --example` or `--bin` of a crate that opens no window (`RUNS`: `base`, `forms`, `packet`, `rules`, `sim`, `world`).
  A script may say more round them: its own functions and loops, what git tells (`show`, `log`), `grep`, `cut`, `cp`, the docs' check; the tests' script under a name (`R="node .../rustTests.mjs"`), a hand-over in parts (`case $1 in`). Of the crates that need nothing of this computer but their
  checkout: `ascended`, `base`, `cache`, `desk`, `draw`, `forms`, `launcher`, `make`, `packet`, `painted`, `rules`, `sim`, `sound`, `tailor`, `today`, `tools`, `ui`, `world`; not `overview` (git), `frames` (videos).
- **The game looked at, too** (the owner, 2026-12-30: "The laptop is not being used enough": of ten hours of that night nine went to copies opened here, and the laptop stood empty for six and a half): one command that builds the game, opens it, does your
  list and closes it, `drive.mjs <folder> --build --do=<file>` ([how](../../rust/docs/recipes/driving-an-open-copy.md)). Its pictures and its words come back in `<folder>`. There is no screen there: the game draws into a picture of its own (`--unseen`). Beside it, in the same
  script, only what is light. **Prefer it to a `cargo build` and an `--open=`**, which stay here, as do `--before=`, `--keep=`, the editor (`--build=ascended`) and a run from a log. Where the copy falls there (its card has 4 GB), all of it is done again here.
- **What keeps a job here**: the desk's `jumper`, whole `desk` too (its flight to a moon does not fit in the card's 4 GB, even alone: 2026-12-29), a build whose program is wanted here, the game opened another way, a timing, any `.exe` by its name, Python, answers kept anew (`STARGATE_KEEP`), another script of Node's, a folder of this computer among cargo's words.
  **Long tests are a job of their own** (the owner, 2027-01-01, "split some jobs into sub-jobs so that the laptop can take them more easily", "Build it"): one such thing beside them, a build of the docs' tool at the end of 52 minutes, `desk:jumper` in a list of others, and all of it
  stays; in 36 hours 32 jobs held five and a half hours of tests here so. Over 5 minutes of them, the turn tells it as the job is asked for, what keeps it, and the two to ask for instead (`scripts/laptopAdvice.mjs`, `split`). It cuts nothing itself: you alone know whether one part needs what the other makes. Shorter ones are not worth another wait.
  So **a search is asked for by `cargo run`**, not by `cargo build` and its `.exe`; and a tests' script called is the main folder's: a checkout's own from before 2026-12-29 does not know the laptop.
- **How a script's own cargo gets there** (`scripts/laptopCargo.mjs`): the script runs here, and finds a stand-in where it looks for `cargo`: the checkout as it is at that moment is sent, the run is done there, its words and its end come back, and so does
  what it wrote in the checkout (up to 50 MB; never over a file changed here meanwhile, nor what git leaves out, but for `out/`). Cut off, all of the job is done again here, from its beginning.
- **Two at once** (the owner, the same day: "you can give it a 2nd slot, the laptop"); a second job of one checkout has a folder of its own there (its first build is from nothing: three minutes more). **Of two that draw** (an open copy, the tests of `desk`, `draw`, `ui` and `ascended` but for their `lib`), both only where its card holds them together (the editor's
  grounds beside the desk's rings, 2026-12-30: twenty minutes lost; the same day a copy of the game beside the desk's tests, both out of memory): what each test program takes is measured there as it runs, with no other that draws beside it, and kept in `laptop-card.jsonl` beside the turns;
  the most of its last five times and a tenth over, the two jobs' together 3,000 MB at most (`scripts/laptopCard.mjs`; the owner, 2027-01-01, "I find the laptop often not being used that much lately", "Build all three": for seven of 36 hours one that draws was there and all that waited drew too).
  One never measured, one that failed there beside another, and an open copy are alone. So a hand-over goes faster cut by that too: the world's in one job, the desk's in another. Nothing goes beside a job with the desk's `memory` (6 of its 16 GB) or `opening` (it fills
  the card's 4 GB: it failed twice on 2026-12-29 beside another that draws, never alone), nor beside a merge's `long` tests or a search, which take all the threads (the owner: "Even if it means taking both slots like a timing would?", "Yes, all three"). That lasts no longer than it must
  (the owner, 2026-12-30: "It looks like the laptop is being underused"; 25 minutes at a fifth of its processor): the tests' script runs those programs first there, then those that draw, and the turn says anew what is left
  takes (`lots`, `needs`). In a script with calls of cargo of its own beside, it holds to the end: ask `rustTests.mjs` for them.
  One that takes both for over 15 min lets the short ones that wait go first, but where the owner put it first.
  Beside another each asks for half of its threads.
- **When**: as soon as a place is free there and it answers, the first in line of those that may go: it is looked at before the turns here, so that these are left to the rest; busy, they run here as ever, none waits for it (the
  owner, the same day: "testing jobs should get to the laptop in priority", "they can still run on the desktop, but will prefer the laptop if a slot gets free"). It takes no place here: beside three jobs, a timing or the owner's own game too. Paused, nothing starts there either;
  nor while it has under 4 GB of memory free: it says so, and none is sent. One that comes back for its memory alone may go there again five minutes later, or begin here; any other that comes back stays here (the owner, 2027-01-01: "Laptop's idle again");
  nor while the owner has paused it on the laptop itself, by its own overview.
- **Only while its own overview is open** (the owner: "it shouldn't connect or do jobs if the overviewer is not running"): closed, what it does is stopped within some 15 s and comes back in line here.
- **How**: what changed of your folder is sent (53 MB the first time, then what you changed), with files not committed yet; cargo builds and tests it there, in a folder for each checkout. The first job of a
  checkout builds all from nothing: some three minutes more.
- **What it is at** is on its card, there and here: what is sent, how much of it, the libraries it fetches, then what it builds and tests. Nothing comes back but what is said: what it built stays there.
- **It goes away in the middle** (asleep, off, the Wi-Fi): within a minute the job is back in line here with the place it had. What had passed is kept, and not run again. It is written in `laptop-back.jsonl`, for the overview's list of what finished: no turn that
  failed, and no guess goes by it. The first (2026-12-29): the desk's `opening`, its card's 4 GB full.
- **What fails there by the clock or the card is run again here before it counts**: its graphics card is another (an RTX 3050 beside the RTX 4060 Ti here), and it is slower (a test of the land's with a time of its own ran out of it, 2026-12-29).
  So are all that fail of `desk`, `draw`, `ui` and `ascended`. A sum that comes out wrong in the others counts at once: you are told in a minute, not after a second wait. **Never begin a command with `STARGATE_HERE=1` for good**, nor say it in a script: it keeps
  here, for once, a job that draws, or any for an hour after one of your folder failed there; for the others it is not heeded, and says so; `STARGATE_THERE=1`, a trial of the laptop itself, is done there alone: what it does not do ends (2027-01-01: in 36 hours up to five hours of jobs were kept here so, small sums among them, `stays`).
- **Its figures say nothing of this computer**: what it did is marked (`away`) and left out of the estimates of builds, of what a job takes, and of the places used. Its own jobs go by its own times (`usually`, `scripts/rustTests.mjs`).

## How it is set up

The laptop has a user of its own for this, `stargate`, with no rights but its folder, reached by ssh with a key, from this computer alone. How it is reached is in `laptop.json`, beside the turns, never in the
repository: `{ config, host, address, folder }`. Without that file there is no such place; `laptop-off.json` beside it is the owner's switch, in their overview: never write it.
In the laptop's own `turns`, written by its overview alone: `laptop-off.json`, its pause (the owner, 2026-12-29: "a button to accept or reject jobs from the laptop interface itself"); `mode.json`, how much of its
processor the jobs may take ("add the same "Slower, Slow, Normal" modes on the laptop too"): half, and one job at a time; three quarters; all. In both overviews a place that can take nothing has its padlock and why. What runs is held to it at once, by the `turnCap.ps1` of the turns here;
`overview-open.json`, written every four seconds while it is open: older than 15 s, it is closed; `desktop-called.json`, written there at each call from here: older than 90 s, its header says "Not connected"; `desktop-says.json`, the jobs spoken of in those calls, every 20 s while one runs:
one not spoken of for three minutes is stopped (a power cut here, 2026-12-29: two went on for nobody, their results lost). `names.json`, here, the sessions' titles, by the overview: its cards there say the same as here. 

**What its processor, its graphics card and their memories are at** comes over that same line (the owner, 2027-01-01: "live laptop stats display on the desktop"): its own overview writes `overview-live.json` there every second or two,
even with its window put away, `joined` sends each once, and the overview here keeps it in `laptop-live.json` (`rust/overview/src/read/far.rs`); more than ten seconds old, no figure is shown.

**One line is held open** between the two overviews (the owner, 2026-12-31: "right now it's showing 2 jobs on the laptop and only one in desktop [...] I think it could be almost real-time at very little cost"):
`there.mjs joined`, by ssh, from the overview here (`rust/overview/src/read/joined.rs`). A line each way as anything changes, and every five seconds: the jobs it has there and whether the turns are paused; whether it takes one.
Measured that day over the Wi-Fi: 11 to 39 ms there and back, 90 to 250 for a pause pressed there; no processor time to speak of, 40 MB there. **This computer's list is the truth**: `desktop-joined.json` there holds it, its overview shows those jobs alone, and
one that neither the list nor its own turn has spoken of for 45 s is ended and put away. `laptop-says.json` here holds what the laptop said, which a turn that waits goes by (`heard`). Without a word for a quarter of a minute the line is lost, and tried again every 15 s; meanwhile, or with the
overview here closed, all is asked by calls (`there.mjs open`), every 15 s by the overview, every 10 s by a turn that waits. What a job runs that cannot be ended is let go of after half a minute: that day a test of the graphics card hung in its driver at 17:26, and the
script that waited for it wrote its job anew for two hours, put away thirty times, while each other job there took half of the threads as if beside it.

| There, in its folder | |
|---|---|
| `there.mjs`, `there-<version>.mjs`, `turnCap.ps1` | `scripts/laptopThere.mjs` and the turns' own, sent again with each job; a job is done by the one of its own version: another session's older scripts would else take its place as it runs. A version unused for a week goes |
| its user's `AppData\Local\NVIDIA\DXCache` | what its card's driver keeps of the programs it compiled: 16 GB on 2026-12-30, on its owner's small disk. Each job, as it begins, takes the oldest away down to 3 GB (`faded`) |
| `rust`, `node`, `cargo` | the same compiler as here (another version is refused), Node, the crates' sources; one missing is fetched from crates.io |
| `w/<checkout>` | its files (`src`), what is built of them (`target`), and what they were as last sent (`tree.json`). Under 40 GB free, those longest unused go |
| `turns` | the job it does and those done, kept as the turns are here, for its own small overview (`overview.exe` beside `there.mjs`; rust/docs/systems/the-overview.md) |

A new compiler here: copy its folder there again, or nothing goes there any more (each job says why). It runs under what the owner does on it.

## What was measured (2026-12-29)

The world's nine long test programs: 4 min 8 s there, alone; some 6 min here beside other jobs. From nothing 166 s of building, 11 s after a small change. The desk's library 48 s, `hud` 234, `memory` 286, `ships` 188:
here 56 to 70, 118 to 180, 243 to 300, 153 to 299. Of the turns of a day, 69 were such a call alone, 10.5 hours of work.

One place or two: of the 68 such jobs the turns kept, asked for as they were, one place would have taken 48 with under 3 minutes' wait, two 58 to 60, each job then slower as a build fills its 16 threads by itself.
A job building and testing the desk left 8.3 of its 15.4 GB free. To be looked at again on what it really does there.
