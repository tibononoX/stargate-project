# Every build tried: Stargate Galaxy Launcher (dev)

The owner, 2026-12-21: "I need the rust equivalent to our electron app for webgl, aka the ability to switch branches servers to check what each sub-session does". For the WebGL game, "Stargate 3D Dev"
(dev.js, in the repository's desktop folder) finds each session's dev server and switches one window between them. The Rust game has no server: each worktree that holds it is a build of its own. The launcher lists them and
plays any one through that worktree's own dev runner ([a change seen live](a-change-seen-live.md)), so what is played is that session's latest Rust, rebuilt as it saves.

From `rust/`, in PowerShell: `.\tools\launcher.ps1` (the window), `-List` (the same, printed), `-Shortcut` (its shortcut on the desktop, "Stargate Galaxy Launcher (dev)").

## What it shows

A row a worktree of the repository (its main folder and `.claude/worktrees/*`, as Stargate 3D Dev lists them) whose `rust/desk` is there: `rust-conversion` first, then the newest; those with no
`tools/dev.ps1` last, not playable.

- **Whose**: the branch, and the title of the Claude session working there (read from the Claude app's session files; none found, the branch alone).
- **Last commit**: its sha, how long ago, how many commits past `rust-conversion`, the files of `rust/` changed and not committed (the dev runner builds those too), its subject.
- **Build**: `target/live/desk.exe` against the newest of what `dev.ps1` builds from (its own list of crates, read from it): up to date, behind (rebuilt as it starts, from seconds to minutes),
  or never built (a first build: see below).
- **Open**: its game playing (and whose copy, `--who`), its runner waiting for the sessions' turns, building, its build failed.
- At the bottom, every copy open on the machine, the Rust game's and Stargate 3D Dev's, each with its `--who`; one whose `--who` ends in ", timing" is said, and opening another then asks first
  (CLAUDE.md: one game at a time when anything is timed).
- After them, the branches that hold the game with commits of their own but are checked out nowhere: listed, not built. Building one would need a worktree of its own and a first build: not cheap.
  Those wholly in `rust-conversion` are left out.

What is open is looked at every 3 s; git and the builds every 30 s and at F5, apart from the window (some 1.5 s), so it never waits.

## Playing one

One is on a single worktree at a time (the owner, 2026-12-22: "before being able to play on a branch, you have to switch to that branch first"), the launcher's own choice, marked lime
at its row's left and kept with its window; no branch is ever switched in a checkout. The others have Switch where it has Play: Switch (or their number, 1 to 9; Enter the one chosen; a double
click) makes it the one one is on, closing the game this window opened on the one left if "Close the one I left" is ticked. Its Play then starts that worktree's `rust/tools/dev.ps1` in a PowerShell window of its own, titled "Dev runner: <whose>", once the sessions' turns that run are over (Enter there opens it at once; none of theirs starts until it is closed: [the workflow](../../../docs/WORKFLOW.md), 1), with:

- `--who=<branch>, <session>`: the game's window title says whose build it is, its spaces no-break ones (a `dev.ps1` before this one passed `--who="a b"` as `--who=a`; it now quotes
  them). A build older than `--who` (before f70074db) would refuse it: it is left out there, and its title does not say.
- the options typed at the top right, `--world=3000` at first (a first or fresh start needs a world, else the game stops: "no view 1km"), and `-Fresh` if ticked; otherwise the game resumes
  where that worktree's last run was (`resume.txt` is the worktree's own).
- Browse, beside the options (or F1; the owner, 2026-12-22: "Add a way to browse the current available options"): those the build one is on knows, its `--help` read from its
  `desk/src/told.rs` (a worktree's file, a branch's by git), so they are that build's own and none needs building. Find narrows them by name or words; a click on a row puts one in the
  options with the value its help gives, or takes it out (Del). Its value is changed in place (the owner, 2026-12-22: "add a way to modify the values directly and true/false thing too"):
  a click on it (Enter for the one chosen) opens it, Enter keeps it, Esc leaves it, emptied it takes the option out; the help's value is shown faint while the option is not in. One with
  no value has a switch, false or true. `--who` and `--resume` are listed, not pickable: they are given at each start already.
- no `CARGO_TARGET_DIR`: the build goes to that worktree's own `rust/target`, which is where `dev.ps1` runs it from.

A worktree whose game is open is brought to the front instead; one whose runner is building is left to it. With "Close the one I left" ticked, playing another closes the one this window started
before: the game asked to close (it writes where it is), then its runner. Close (Del) does the same for a row; a copy someone else opened (a session's, by its `--who`) is asked about first.
The game closed by the player (the owner, 2026-12-22: "When clicking Quit on the main menu of the game, it should close the game and its related command shell window, and focus back on
the launcher"): its menu's Quit or its window's cross ends its runner, whose window goes with it, and the launcher comes to the front; the others are left alone. A runner given `-WithGame`
(a `dev.ps1` since this one) ends itself as its game closes; an older one is ended by the launcher, once its game is gone and is not being opened again rebuilt (5 s at most). A game that
failed (its exit code not nought) leaves its runner open, showing why. Windows gives the launcher the front when the game had it; if the owner was in another program by then, it stays there.

It never writes in another worktree, nor switches a branch (what it deletes there is their caches alone, asked first: below): it reads git with `--no-optional-locks`, reads file times and the processes running, and starts the worktree's own runner, which
builds into that worktree's `target` and `out/`.

## Its tools

The owner, 2026-12-22: "add shortcuts in the Launcher to start the tools like Frame tiles and the upcoming Ascended Editor". On a line over the keys, the tools of the worktree one is on
(Ctrl+1 to 9): the members of its workspace with a program of their own (`src/main.rs`) that draw with egui themselves, the game aside, so a tool added later shows by itself (its name in
`$ToolNames`, else its crate's): today Frame tiles (`frames`), and the Ascended Editor (`ascended`) where it is merged. Each is started from that worktree's folder, as its game: by its
`dev.ps1 -Program <crate>` where that knows the program (rebuilt on save), else by `cargo run --profile live -p <crate>`, which shares what the game's build made. Its button says when it
is building and when it is open; its window is brought to the front as it opens, the launcher's when it closes (its runner gone with it). A build that fails leaves its runner open, showing
why. Its copies are among those open at the bottom, and a copy timing is asked about first, as for the game. Frame tiles' first build in a worktree whose game was built: 2 min 37 s; after,
1 s from the button to its window.

## Its caches

The owner, 2026-12-23: "does our rust luncher or builds keep a cache? If so add an option to delete it on the launcher". Caches, at the right of the tools' line (F2), lists what the
game and its builds keep, with whose it is, when it was last written and its real size (a program cargo gives two names is weighed once), the longest unused first; two dropdowns choose
the kind and the age. Delete frees one; Delete all, those shown that can go; each is asked first, with its size, and what was freed is said after. The launcher itself keeps only its
window's place.

- **Compiled shaders**: `rust/cache` of each worktree. Made again at the game's next start there, which is then slower.
- **Builds**: `rust/target` of each worktree, and each folder of `stargate-build` beside the repository (the sessions' `CARGO_TARGET_DIR`). Made again by the next build, in full, some minutes.
- **Shared libraries**: `stargate-build\sccache`, what every session's builds take ready made (docs/WORKFLOW.md, 4; the owner, 2026-12-23: "Have it listed in the cache manager in the
  launcher"). Never in Delete all, only by its own button. Made again as the sessions build: the next build from nothing is some minutes longer, once.
- **Graphics driver**: NVIDIA's own copy of every program's compiled shaders, ours and the other games' (the owner, 2026-12-23, asked whether to offer it with that said: "Yes, add it"):
  DXCache (Direct3D, 37.5 GB that day) and GLCache (OpenGL and Vulkan, 0.8 GB), in `%LOCALAPPDATA%\NVIDIA`. Made again as each game starts, each slower once. It goes by
  the program's file name (found by the load-time session, 2026-12-23): our own cache emptied, a copy of the game under a name it has met still finds the driver's, and one under a new name
  starts cold but leaves a set more in it. It **stays on C:** (the owner, 2026-12-24: "Leave it on C:"), and is emptied here. What made it grow by 16 to 19 GB a day was names: each test
  cargo builds has one of its own, `card-3952b0001908ed79.exe`, new with each build that differs, and each session's differ. Since 2026-12-24 `cargo test` runs a test under a name that stays,
  `test-world-card.exe` (`tools/steady.cjs`, told to cargo in rust/.cargo/config.toml), and a copy of the game or the editor keeps its program's name in a folder of its own
  ([the workflow](../../../docs/workflow/4-builds-and-clearing-up.md), 4). Measured on 2026-12-24 with `world`'s two card tests: the same tests from a second build folder, and from a build of another hash, add no set under that name; run by cargo's own name, a build of another hash adds one. (Another, for programs of low rights such as browsers, is in `AppData\LocalLow\NVIDIA`: 4.3 GB, not offered.)

The rules are in `tools/caches.ps1`, and all looked at again right before a deletion:

- **Only those folders**, by full path. A link or a junction inside one is taken away itself, what it leads to never touched; none is followed on the way to it. Nothing git tracks, no git checkout.
- **Never one in use**: a program run from it or told of it (a game, a tool, a test, rustc), a lock cargo holds in it, its dev runner open. A game copy run from elsewhere may read any
  worktree's shaders: while one is open, none can go. Not seen: a dev runner started by its short path with no game open; its next build is then in full, no more.
- **The newest game's build** (`rust/target` of the worktree on `rust-conversion`) is left out of Delete all, since 2026-12-24 (ticket 127): gone, that game does not start until it is built
  again in full. Its own button still deletes it, saying so. Every other build goes, used of late or not (the owner: "Only the newest game").
- **What is not plainly cargo's or the shaders'** (pictures, copies of the game, a site built there) is told as "holds other files", left out of Delete all, and named in the question when
  it is deleted alone.
- **The shared libraries** are emptied file by file, their folders kept, at any time: a build under way compiles what it no longer finds. Tried on a throwaway cache, 2026-12-23: with the
  whole folder gone, sccache stores nothing more until it starts again; with its folders left, it fills at once.
- **`stargate-build\turns`** (who has a turn at work: docs/WORKFLOW.md) is no cache: neither listed nor deleted.
- A folder is renamed (`target.deleting-<time>`) before it is emptied: Windows refuses while a file in it is open, and a build started meanwhile makes its own. One left so by a launcher
  closed midway is listed, to be deleted.
- **The driver's**: the one place outside the project's folders, those two by their full name under this user's LocalAppData. Never in Delete all, only by its own button; never while a copy
  whose `--who` ends in ", timing" runs. It is emptied file by file, each had alone first, so what a running program holds is left and told ("freed 36.7 GB, 0.8 GB in use"); the driver's
  files go by sets (an index and what it leads to), whole or not at all. Its folder stays, with its rights; no right of administrator, no setting or service of the driver touched.

Looking and measuring go on a thread of their own, at the lowest priority: 39 folders listed in 2 s, their 257 GB measured in some 25 s (2026-12-23, beside three sessions' builds).
A change to the rules is tried by `powershell -NoProfile -File tools\caches.tests.ps1`, on folders it makes itself in a throwaway place.

## Cost

A first build of a worktree, `cargo build --profile live -p desk` from nothing: 2 min 24 s from Play to the game open on this machine (2026-12-21, the launcher's own worktree, beside other sessions' work),
and 2.2 GB of `target`. After that a change in `desk` takes about 10 s, a deeper crate longer.

## The window

The gate room's computer ([docs/UI_STYLE.md](../../../docs/UI_STYLE.md)): its colours and its two typefaces, read from `ui/src/fonts`; a PowerShell window (Windows Forms), not egui, so it needs no
build of its own, is open in 1.2 s (its list some 1.5 s after) and cannot be stale against the branch it is run from. Ours from edge to edge (the owner, 2026-12-21: "Get rid of the
normal window UI, I want our own style applied fully"): no title bar nor border of Windows', none of its scroll bars, check boxes or message boxes; moved by its heading (twice: the whole
screen), sized by its edges, its corners cut. Its list scrolls within it (the owner, 2026-12-22: "make the launcher size remembered and persitent, have the list scrollable instead of
extending the window's height"): a bar of ours at its right, dragged, or a click above or below its thumb a page, and the wheel; where it was scrolled is kept as the list is read again. Its
size and place, whether it held the whole screen, and the worktree one is on are kept in `%LOCALAPPDATA%\Stargate Galaxy Launcher\window.json` (this computer's, out of the repository),
written as it is moved, sized or switched and as it closes, read as it opens if still on a screen. The shortcut finds the launcher when clicked: that of the worktree on `rust-conversion`, else the newest
copy.
