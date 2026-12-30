# One release: the page and a launcher, both from the site

Part of [17. In the browser](../17-in-the-browser.md). **Agreed on 2026-12-29 ("Yes, start", to its first step), in hand by "Game - Browser version".** The owner, that day: "Can we have both the browser version AND a way to download the
standalone game, from the VPS itself? Ideally we'd have a proper Stargate Galaxy launcher that'd fetch the VPS for updated builds, so I can distribute it to my friends / The browser version would follow the uploaded build too".
It does the installer's work too (F5 of [the finishing touches](../14-finishing-the-game.md#the-finishing-touches)). The launcher of our own builds (`rust/tools/launcher.ps1`) is another thing: it stays the sessions' and the owner's.

## How it goes

1. **On the owner's computer, one command makes a release**: from one commit, the Windows game and the page, both built and opened once, then packed with a small list: its number, each file's size and sum, what is new. The list is signed
   with a key that stays on that computer.
2. **It is sent to the site**, which keeps it beside its database (`/app/data`), as the friends' page is already (`server/src/friends.ts`): file by file,
   only those it lacks. The key that signs the list is what lets it in: the site knows its public half alone (since 2026-12-30; a second key, the sender's, was planned and is not needed). The VPS builds nothing.
3. **It is made the current one only once whole and checked**, for the page and the launcher at the same moment. The one before is kept: a bad release is undone by one order, and a page open during the change still finds its files.
4. **The launcher** asks the site for the list as it opens, downloads what changed, checks the signature and the sums, and starts the game. With no network it starts the one it has. It brings itself up to date the same way.
5. **The page** is served from the current release, no more from the site's image.

What it changes for us: a new version of the game goes out **without a push to GitHub**, so without its page's build there (the job `galaxy` goes). A push is for the site's own code. One is needed first, for the site to take releases.
And the page and the desktop game are always the same build, which [playing together](../23-playing-together.md) asks for ("Two builds are two lands").

## What the game lacked to run at a friend's

**All of it built on 2026-12-29** but the last row. As it was that morning, read in the code and in one build of 2026-12-29 (`better-land/live/desk.exe`, 50 MB; 19 MB by gzip, 12 by xz); not tried on another computer.

| | Then | Since |
|---|---|---|
| **Its folder** | It stops at once where the repository's `rust/draw/shaders` is not found (`desk/src/files.rs` `root`, `main.rs`), and keeps its settings, logs and cache there | A folder of the player's own, when it is no checkout |
| **Microsoft's C++ library** | Asks for `VCRUNTIME140.dll`, which not every Windows has | Built in (`+crt-static`) |
| **The shader compiler** | Looked for in the Windows SDK alone (`files.rs` `dxc`); without it, Windows' old one, not tried with the shaders of today | `dxcompiler.dll` sent with the game, its licence with it |
| **Our tools** | The file sessions run holds the orders, the shaders' reloading and the rest (`watch`) | Built without them (`--no-default-features`) |
| **The owner's folders** | The Windows user's name is in it 798 times, in the paths errors are told by | Taken out as it is built (`--remap-path-prefix`) |
| **Older computers** | Needs a processor with AVX2 and a DirectX 12 card; quality levels for weaker cards are F3, not done | Said on the download's page, and by the launcher |

**No new dependency is foreseen**: Windows itself downloads (WinHTTP) and checks sums and signatures (CNG), by `windows-sys`, which the game has; `flate2`, in our lock file already, unpacks.

**What the next steps need to know**: the first start compiles every shader (some two minutes there, beside other work), kept after that in the player's folder, 97 MB of it after one world; a computer whose processor has no AVX2 is to be told so by the launcher, for the game itself stops before a word; the world of a first start is 3000 at the hour it is there, which may be the middle of the night.

For RL3: what a release is and how it goes out is [RELEASES](../../RELEASES.md); the tests' `server/test/releaseMade.ts` makes and signs one; the page is packed by `br` but `index.html`, the game by `gzip`,
sounds and letters as they are; `node rust/tools/page.mjs http://.../galaxy/play <out> ...` opens the page a site gives. Its key pair is to be made on the owner's computer, the public half committed as
`releases.pub`. The site refuses a number that is not above the last and says which that was. For RL5: the page is open to all at `/galaxy/play`, with the developer's panel on its F keys as the admins' has
(`DEV`, `desk/src/window.rs`), to be left out there; `/galaxy` itself has nothing yet; Quit leads to the site's first page, which sends a friend to the 2D game; the job `galaxy` of `ci.yml` and the page in the
image go once the first release is out, not before: until then the site gives that one; /legal links to the licences at the image's address.

## The steps

Hours are guesses.

| Step | What it brings | Done when | Hours |
|---|---|---|---|
| RL1 | **The game runs away from the repository**: the table above. **Begun**, 2026-12-29: `node tools/away.mjs` (from `rust/`) puts it together in one folder; `desk/src/away.rs` is what the game does otherwise there. Tried the same day on this computer, from a folder elsewhere, the Windows SDK and our repository out of its reach: opened twice, walked, its sounds told, two pictures. 72 MB, 89 sounds. **Left: a Windows that never had our tools**, and a player's own first start by a double click | It starts and plays from an empty folder, and on a Windows without our tools | 1 to 3 |
| RL2 | **The site takes and gives releases**, and serves its page from the current one: [RELEASES](../../RELEASES.md). **Built** on 2026-12-30 (`server/src/releases.ts`) and tried on this computer with the real game: 45 MB sent (the page 12, the game 33), the page opened from it, the game's 96 files taken back whole. Two releases are kept, the current one and the one before (the owner, that day). On no server yet: it needs a push, and the key RL3 makes | Tests of its routes: a wrong key, a cut upload, a wrong sum, the change of release, going back | 2 to 4 |
| RL3 | **One command to release**, one to go back | A release made and sent to a test server here, the page and the game both from it | 1 to 3 |
| RL4 | **The launcher**, in the gate room's look ([UI_STYLE](../../UI_STYLE.md)): its version, what is new (the words of the friends' page), a bar while it downloads, Play; installed for the player alone, with no administrator's rights | It installs, brings the game up to date, refuses a file changed on the way, plays with no network | 3 to 6 |
| RL5 | **The download's page and the first release**, [/legal](../../../web/src/pages/LegalPage.tsx) with it | A friend installs it and plays | 1 to 2 |
| RL6 | **Players' runs come back to us**, from those who say yes: below | A friend's run is in the overview, whole, once they have closed the game, after a crash too; one who said no sends nothing | to be told once the research is in |

## Players' runs

The owner, 2026-12-30: "in the distributed game via the launcher, can we have a telemetry option, asked to them once and toggleable later on in launcher's settings, so we recover data from player's runs so we can
use it for fixing and dev?" Three sessions:

- **Doc - Research and plans**: "look into what kind of "debug"/telemetry we lack and what we would need to get a full session information from a player". What is there already: each run's `logs/runs/`, a line
  every two seconds (`rust/desk/src/telemetry.rs`), and the crash reports ([crash reports](../../../rust/docs/systems/crash-reports.md)), nobody's name in them; nothing is sent anywhere today.
- **Game - Browser version** (this plan): the question, asked once by the launcher, and its setting (RL4 has room for both); the sending; the site's taking and keeping; /legal.
- **Tool - Overview app**: "display it in a dedicated section of the telemetry tab too "Players"". Not live (the owner, later that day, to that session: "Well actually it doesn't have
  to be live, but the full session report should land in the overviewer when the player's session is finished").

**How it goes**, settled with the overview's session: the run is written on the player's computer as today, and sent whole, gzipped, once the game has closed, by the launcher and not the game: so a crash's
comes too, its report with it. No launcher left open, or no network: at its next start. Known by its number, a run sent twice counts once. A no said meanwhile: what still waits on the disk is not sent. The
site gives a list (each run's number, when it came by the site's own clock, its size, its release) and one run whole; the overview asks for the list once a minute and keeps its own copy, so the site needs a
few days alone; full, it lets the oldest go whole. A key for reading alone, in a header, the site knowing its sum. An hour of play is some 7.5 MB today, 1 MB gzipped (34 of our own runs, by that session).
**The form** is today's (`rust/overview/src/read/runs.rs` reads it), with: a form's number, the release and its commit in the first line (`build` says 0.1.0 whatever the release), each setting by its name, the
crash report's name in the run; names and folders cleaned from the run's words before it is sent, as they are from a report. No new kind of line may have a key `facts`, `first`, `late`, `said`, `end` or `frames`.

What holds whatever the research says: nothing is sent before a yes, and nothing any more after a no; the question says what is sent and to whom, in plain words; no name, no folder's name, no address kept; a run
is known by a number made for it, not by who plays; what is kept at the site is bounded in size and in days, beside a database that must never lack room; who may read it is the owner alone.

## For the owner to say

Told to the owner with the plan, as what is done unless they say otherwise.

- **Who may have it.** The page is for admins alone today. Proposed: whoever has the link, as for the friends' page, for the launcher and the page alike, no account asked; playing together, later, keeps its own rule (admins, signed in). The hub's tools stay the admins'.
- **When a release goes out**: on the owner's word, as each push. Or each night by itself, once it has been steady for a while.
- **Windows' warning**: a program signed by nobody Windows knows is stopped at its first start by a blue window ("More info", then "Run anyway"), and some antiviruses may complain. Only a paid certificate lessens it: its price and whether a private person in France can have one are not looked up. Proposed: without, for friends.
