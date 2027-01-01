# One release: the page and a launcher, both from the site

Part of [17. In the browser](../17-in-the-browser.md). **Agreed on 2026-12-29 ("Yes, start", to its first step), in hand by "Tool - Distribution".** The owner, that day: "Can we have both the browser version AND a way to download the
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

**What the next steps need to know**: the first start compiles every shader (some two minutes there, beside other work), kept after that in the player's folder, 97 MB of it after one world; a computer whose processor has no AVX2 is to be told so by the launcher, for the game itself stops before a word; the first start is at the hour it is on its world, which may be the middle of the night.

**Each player begins on a world of their own** (the owner, 2026-12-30: "each player should have a random seed assigned to their install, so that each player starts somewhere different"; then "make it tied to the player's save, that they should be able to erase to generate
a new one on next start"). **Built** the same day (`desk/src/away.rs` `first_world`): a seed under a million drawn at the first start and kept in the save, `save/world.txt`. **The save** is a folder among the player's own files, one for Live, one for Dev: where they are, their
ships, their places, their tracks, that world; not the settings, nor the logs. It outlives an update, and the game taken off and installed again. "Your save", in the launcher's settings, erases it, asked twice; it is erased whole or not at all. Respawn goes back to the same world. A
world that stops the game before it was ever open is drawn anew, or it would keep its player out for good. The page still begins on 3000.

**Which worlds**: any biome, "as long as it's breathable and survivable" (the owner, the same day; the few hostile ones, a change of their environment in the show, "for a first start those shouldn't be chosen"): `rules/src/limits.rs` `livable`, by the game's own list of what
kills (`survival`). Of 4,000 seeds, every forest, jungle, plain, shore, swamp, savanna, taiga, tundra, heath and strange living world passes; of deserts, ice, salt, rock, crystal and volcanoes, those with an air to breathe. Left out besides: undersea and caverns, whose land is
not made yet, and the show's own worlds. **And its gate is looked at where it does stand** (`away.rs` `mild`), its year's mean there from -15 to 36 °C: a world's own mean says little of it. Of 140 gates on worlds that pass (2026-12-30), one stood at -63 °C, where one dies, and a third or more out of
these bounds; a jungle world's gate may stand on its ice. Eight at the most are looked at, 1 to 10 s each beside other work, at a player's first start alone. **Behind the loading screen** (the same day): they were looked at before there
was a window, two minutes and a half with nothing on the screen in a try; now the world being made is itself looked at once its gate stands, and another is made in its place where it is not fit (`away::First`, `Flown::new_told`).

For RL4: what the launcher asks of the site and what it checks is [RELEASES](../../RELEASES.md) (`now.json`, `files/<sum>`; the key's public half, `releases.pub`, built in); `server/test/releaseMade.ts` makes small
releases to try it on, `node scripts/release.mjs send --to=<a server here>` a true one. For RL5, done on 2026-12-30: the page open to all at `/galaxy/play` has no developer's panel (`given`, `desk/src/web.rs`), and its Quit leads to `/galaxy`, the download's page (`server/src/download.ts`), which names what Windows will say. The job `galaxy` of `ci.yml` and the page in the
image go once the first release is out, not before: until then the site gives that one; /legal links to the licences at the image's address.

## The steps

Hours are guesses.

| Step | What it brings | Done when | Hours |
|---|---|---|---|
| RL1 | **The game runs away from the repository**: the table above. **Begun**, 2026-12-29: `node tools/away.mjs` (from `rust/`) puts it together in one folder; `desk/src/away.rs` is what the game does otherwise there. Tried the same day on this computer, from a folder elsewhere, the Windows SDK and our repository out of its reach: opened twice, walked, its sounds told, two pictures. 72 MB, 89 sounds. **Left: a Windows that never had our tools**, and a player's own first start by a double click | It starts and plays from an empty folder, and on a Windows without our tools | 1 to 3 |
| RL2 | **The site takes and gives releases**, and serves its page from the current one: [RELEASES](../../RELEASES.md). **Built** on 2026-12-30 (`server/src/releases.ts`) and tried on this computer with the real game: 45 MB sent (the page 12, the game 33), the page opened from it, the game's 96 files taken back whole. Two releases are kept, the current one and the one before (the owner, that day). On no server yet: it needs a push, and the key RL3 makes | Tests of its routes: a wrong key, a cut upload, a wrong sum, the change of release, going back | 2 to 4 |
| RL3 | **One command to release**, one to go back: `scripts/release.mjs` ([its commands](../../RELEASES.md#the-commands)). **Built** on 2026-12-30, the key made the same day. Tried whole: a release of that day's game built, each half opened, sent to a test server here (110 files, 42 MB), the page opened from it, the game's 96 files taken back whole, a second one sent, gone back from. A cave's mouth on world 3000 looks the same in the page as in the desktop game. **Left**: to the real site, which waits for the owner's push | A release made and sent to a test server here, the page and the game both from it | done |
| RL4 | **The launcher**, in the gate room's look ([UI_STYLE](../../UI_STYLE.md)): its version, what is new (the words of the friends' page), a bar while it downloads, Play; installed for the player alone, with no administrator's rights. **Done** on 2026-12-30, tried whole from a site on this computer: [the launcher](../../../rust/docs/systems/the-launcher.md); left for RL5: a computer without our tools. Added by the owner that day: **the player chooses where the game goes and where their own files are kept** ("The user should be able to choose where to install the game, and where its "saved files"/"Documents" are stored too"), as it installs, and in its settings after; what is only kept to load faster (the compiled shaders, some 100 MB) stays with the game, never among the player's files | It installs, brings the game up to date, refuses a file changed on the way, plays with no network | 3 to 6 |
| RL4b | **Versions, and a `live` branch**: [below](#versions). **Built** on 2026-12-30, [as it is](../../RELEASES.md#the-versions); the overview's page Game and the friends' page tell them since 2026-12-31: a green line where the live one ends, a thin one where each before it did. Before RL5, so that no launcher given has to learn a new form of list | The numbers' sums hold by their tests; the launcher, the pause menu, a crash report and a run's log say the version; a build of ours says its next number, `-dev`, its commit | 3 to 5 |
| RL5 | **The download's page and the first release**, the privacy page with it. **0.1.0 is out** since 2026-12-30, 20:30, on the owner's word (its commit `5775cc0c9`); a friend's install from the site has played since. **0.2.1 is out** since 2026-12-31, 17:14 (`1e619cc66`): 0.2.0 and the mend of the 731 alone, on the owner's yes. **0.2.0 is out** since 2026-12-31, 13:20, asked by the owner (`e6a641ded`): the launcher brought a 0.1.0 to it and its save went on; no long test was run on it, and its page was built, not opened. How it came: both pages built, players' runs on both sides, the save; the whole tried with the real launcher and the site's own code, on this computer, but for one press of "Delete" lost in the last of three tries (15 of 15 heard in a try of it alone: to be watched in the next); handed over; the page's picture taken. 0.1.0 built from `72cb6fa60` and tried whole: "Delete" heard, all well but for one who left the game in a ship in orbit: put outside it over 169 km, and a loading screen of up to 2 minutes. Both mended. Left: 0.1.0 built again with that and tried whole, then sent on the owner's word | A friend installs it and plays | 1 to 2 |
| RL6, parts 1 to 4 of 5 built | **Players' runs come back to us**, from those who say yes, a nickname with them if they give one: [its own page](07-players-runs.md), agreed | A friend's run is in the overview, whole, once they have closed the game, after a crash too; one who said no sends nothing | 12 to 20, by that page |

**The site is built on the new server since 2026-12-30** (the owner: "Just set it up on our server now, let's not wait on github"; [how](../../rebuild-plan/02-3-phases.md), phase 8). It holds no
page of the game any more: that one comes with the release, which 0.1.0 brought. Left: `ci.yml`'s jobs `galaxy`, `docker` and `deploy` may go: the overview reads what
is live from the releases' own tags (`rust/overview/src/read/released.rs`).

## Versions

The owner, 2026-12-30, to the main session: "I think we'll need to start Versioning our builds, what's the best way to do that? / We'd have two branches: the live one and the dev one", then "Yes, add it" to what follows, and "Versioning needs to be automatic".

- **Two branches**: dev is `rust-conversion`, its name kept (the old site runs from a branch called `dev`: left alone); `live`, new, holds exactly what the friends have. Nobody works on it, but for an urgent fix, merged back into dev after. It is made by the first release, not before.
- **An `a` before each version** (the owner, 2027-01-01, to Tool - Merging, as it tells it: "You'll add "a" before each versions, so we can count versions to more than 1.0.0 / current one would be "a0.2.1", "a0.3.0", "a1.2.7" etc, to differ it from actua 1.0.0"): done 2027-01-01, from a0.2.2 on; those out before are told with it, nothing signed again. How: [the versions](../../RELEASES.md#the-versions).
- **The number is worked out, never typed**, by `scripts/release.mjs` from the last version's tag: of `rust-conversion`, the middle one goes up (0.1.0, 0.2.0); of a fix made on `live`, the last one (0.2.1). 1.0.0 alone is asked for, by the owner, when the game is finished.
- **The same command does the rest**: builds and sends, then, only once the site says the release is whole and current, lays the tag and moves `live`. A sending that failed uses up no number; a number once out is never another build's; going back keeps the number of the one gone back to.
- **What shows it reads it from the signed list**: the launcher, the friends' page. The game is told its own as it is built: its pause menu, its crash reports, the first line of a run (`build`, 0.1.0 today whatever the release). No file is edited for a number, no commit made for one.
- **Our own builds** say the next number, `-dev`, and their commit, read from git: in the outermost program alone, or given to it from outside. In a crate the others rest on, each commit would build everything again and make every test look changed.
- **The counting number** (1, 2, 3) stays behind the scenes: which is newer, going back.
- **The player picks the branch in the launcher** (the owner, 2026-12-30: "Below the install button should [be] a dropdown [to] choose which branch (each will have their own files and folder)"): Live or Dev, a dropdown under Install, and under Play after. One launcher and the places chosen once, for both (the owner, the same day: "The location of where it's saved (chosen by the user) is the same tho, they just get two separate instances at the same place"): in each place a folder `Live` and a folder `Dev`, each with its own game and its own saved files; one shortcut, one line among Windows' apps; both may be there. Its menu drawn in the launcher's own look, centred, no "?" (the owner, the same day: "that dropdown looks bad, not even centered, no need for ? next to it"). So the site keeps two lines of releases, each with its current one and the one before; the branch is signed in the list and in the order, so that one can never be given as the other. `scripts/release.mjs --dev` sends a dev build: `0.3.0-dev`, no tag, `live` not moved. On the owner's word, as the other. The page for whoever has the link stays Live's.
- **An update waits for the player** (the owner, 2027-01-01: "when there's an update, let the launcher tell the player, but let the player choose if he wants to update or not, he'll need to click an "update" button alongside the play one"): begun 2027-01-01, [as it is](../../../rust/docs/systems/the-launcher.md); in players' hands with the release after 0.2.1, whose launcher is the last to take anything by itself.
- **A seed can be forced in the launcher** (the owner, 2026-12-30: "a little option to force a seed on the launcher? So it starts the game there at its gate (not loading the save at all so that when the option isn't used you have your normal save?)"): in its settings, a toggle "Save" / "Custom Seed" ("more discreet, not in plain view"), built the same day and put in 0.1.0 ([how](../../../rust/docs/systems/the-launcher.md)).
- **What is released** is a dev build that passed the night's long tests and that the owner has tried, on their word each time.
- **Git alone holds them**: an annotated tag a release, `game-va0.3.0`, on its commit, dated the day it went out; `live` at the current one, moved back too when a release is gone back from. `scripts/version.mjs`, no network asked: `current()`, `all()`, `ours(commit)`. For the overview and the friends' page, which read it there and keep no list of their own.
- Tests of the sums: the first release, one from dev, a fix, a fix after going back, a sending that failed. Those of the overview and the friends' page: `rust/overview/tests/released.rs`, `scripts/progress.test.mjs`.

## 0.2.2

The owner, 2027-01-01, to the main session, as it tells it: "0.2.2 will be the next run of bugfixes we have tonight / Let the sessions finish their curent work". What goes in is `merging`'s to gather; this is how it goes out (Tool - Distribution).

| Step | Who | State |
|---|---|---|
| The last mends merged: 307, 308, the loading fixes | `merging`, and who has each | going on |
| **Ready-made shaders in the release** (the owner, 2027-01-01, to Debug - Optimization: "Yes, that'd be really great!"; then to Tool - Distribution: "Plan it for 0.2.2 ass well"): the code DirectX 12 runs, compiled as the release is opened here, laid in the game's folder before it is packed; the game reads it there where the player has none | `optimization`, after its loading piece | done, 2027-01-01 (`desk --shaders`, `scripts/release.mjs`): 250 shaders in 443 files, 28.0 MB, 19.9 to download the first time, some 4 minutes more to make a release. Two new players' first starts, on world 3000 and on its airless third moon, compiled none |
| **The console**, with `dev on` ([36](../36-the-console.md); the owner, 2027-01-01, to Tool - Ascended Editor: "That'll make it into 0.2.2"). The privacy page then says: which commands of the console one uses, never what one types | Tool - Ascended Editor, then `merging` | done, 2027-01-01, handed to `merging` |
| The launcher's "Update" and changelog, back in front after a game; Vulkan by itself (292) | `browser` | merged |
| The commit chosen: built once, looked at shortly | `merging` | to do |
| **The site pushed first**: it refuses a list with a changelog, and a version with its `a`, until then, and its privacy page is to say what a run has now; the full check before | `browser`, on the owner's word | to do |
| Made: `node scripts/release.mjs make --fix --of=<commit>`, which calls it a0.2.2 though it comes from dev: without `--fix` it would be a0.3.0 | `browser` | to do |
| The ready-made shaders looked at in what was made: how many, how much more to download, a first start that compiles none of them | `browser`, `optimization` | to do |
| Sent | `browser`, on the owner's word | to do |

## Players' runs

**Agreed on 2026-12-30** ("Yes, with nicknames"), and planned in a page of its own: [Players' runs](07-players-runs.md), its parts 1 to 4, then its part 5, the button "Something is wrong here", in the
**bottom left corner of the pause menu**, after all the rest (the owner, the same day: "Yes, add the "Something is wrong here", bottom left corner of the pause menu after the rest"). The order beside the steps above
(the owner, 2026-12-30: "Launcher first"): RL4, the launcher; then its part 1 (the game says more), its parts 2 and 3 (the launcher asks and sends, the site keeps, /legal); RL5, so that the first game
given to friends has it all. "Players" in the overview is Tool - Overview app's, once the form is there.

**Not live** (the owner, later that day, to the overview's session: "Well actually it doesn't have to be live, but the full session report should land in the overviewer when the player's session is finished").
So, as settled with that session: the launcher sends a run whole, gzipped, once the game has closed, after a crash too, its report with it; no launcher left open or no network, at its next opening. Known by its
number, a run sent twice counts once. The site gives a list (each run's number, when it came by the site's own clock, its size, its release) and one run whole; the overview asks for the list once a minute.
**The form** is today's (`rust/overview/src/read/runs.rs` reads it), with a form's number, the release and its commit in the first line (`build` says 0.1.0 whatever the release), each setting by its name, the
crash report's name in the run. No new kind of line may have a key `facts`, `first`, `late`, `said`, `end` or `frames`.

## Linux

Asked by the owner on 2026-12-31 ("Do you think we can compile it for linux as well?"), and settled the same day: **Proton first**, the Windows game as it is in Steam's own Wine; a version of Linux's own waits for what that gives.

- **What is known.** In plain Wine on Fedora the launcher installs itself, starts the game and sends its run; the game stops at once, for that Wine offers no DirectX 12 card (ticket 292). Proton brings its own.
- **In Proton it runs** (2026-12-31, 0.2.0, an RTX 2070): stopped once as it loaded by "OS error 731", opened at the second try in 113 s, played 14 minutes with a gate ride and the jumper, no fault; slow (some 25 frames a second: ticket 295), its controller dear to read (296).
- **The 731** was most likely Wine's answer to the reading of the shader compiler's words through a pipe: read from a file since 0.2.1, asked again where it can't be run, then done by wgpu's own (`desk/src/kept.rs`). Not tried on Linux yet.
- **The way round**: the game by Vulkan, its own setting "Graphics API", which is out of reach for one who never sees the menu: `{"graphics":{"api":"Vulkan"}}` in `settings.json`, in the player's folder (`player/Live`). 0.2.0 as players have it was opened once so on this computer (`--vulkan`): the same picture as by DirectX 12, but its ships' and its sky's programs took a minute each to be compiled the first time. Not tried in Wine.
- **Spared since 2026-12-31** (ticket 292), in the release after 0.2.1: the way asked for finding no card, the other is tried (`Card::made`); none by either, the player is told in plain words what to do. A run lists the cards Windows has, and says when Windows is Wine (`computer.rs`): the site's privacy page says so, and is to be **pushed before that release goes out**. Tried here by `--without=directx`, `--without=cards`. By Vulkan the first loading took 2 min 26 s on a busy computer.
- **A Linux version of its own** would need: the game built there, Vulkan alone (`desk/src/card.rs` asks for DirectX 12 by default; most of what is Windows' has its other side already); the launcher's downloads, sums, signature, marks and folders without Windows (`launcher/src/site.rs`, `sums.rs`, `marks.rs`, `home.rs`); a release that carries both games; Linux's tools here, asked of the owner first; a Linux computer with a graphics card to try it on.

## For the owner to say

Told to the owner with the plan, as what is done unless they say otherwise.

- **Who may have it.** The page is for admins alone today. Proposed: whoever has the link, as for the friends' page, for the launcher and the page alike, no account asked; playing together, later, keeps its own rule (admins, signed in). The hub's tools stay the admins'.
- **When a release goes out**: on the owner's word, as each push. Or each night by itself, once it has been steady for a while.
- **Windows' warning**: a program signed by nobody Windows knows is stopped at its first start by a blue window ("More info", then "Run anyway"), and some antiviruses may complain. Only a paid certificate lessens it: its price and whether a private person in France can have one are not looked up. Proposed: without, for friends.
