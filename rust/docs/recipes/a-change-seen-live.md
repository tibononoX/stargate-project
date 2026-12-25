# A change seen live

The game rebuilt as its Rust is saved, and opened again where one was. Shaders (`draw/shaders/`) and land rules (`world/rules/`) need none of it: the running game takes them in by itself (`watch.rs`, under a second to five).

1. From `rust/`, in PowerShell: `.\tools\dev.ps1 --world=3000`, with any of the game's options after it (`--help`): they go to it at every start. It builds (`cargo build --profile live -p desk`), opens the game, and watches the Rust of the crates `desk` is built from. Told no place (no `--world`, report or view), it opens world 3000.
2. Save a file. Once nothing more is saved for 0.4 s, it builds; the game says "Rebuilding…" in a toast at its top right. Built: the game is closed, the new one opened with `--resume`, where the last one was. Not built: the game runs on, says "Build failed", the errors are in the script's window.
3. Ctrl+C stops the watching; the game stays open.

Each session's worktree, played this way from one window: [every build tried](every-build-tried.md) (`tools/launcher.ps1`, Stargate Galaxy Launcher (dev)).

(A jumper left in flight stays where it was till the world round it is there, then flies on: `beats.rs`; its throttle starts at nothing.) Kept in `resume.txt` (out of git), every 2 s and as the game closes: its world, its clock if it was put off the real moment (the developer's panel, `--hour`, `--pace`, `--now`), the eye, on foot or flying, the camera on foot, the jumper where it is and whether one sits in it, the screen open, the developer's panel. Not kept: the gate's state (dialled, open), the jumper's speed, one being in space (not tried). `-Fresh`: each start as the options say, not where the last one was; `-Slow`: the debug build. A change to how it starts the game is tried by `powershell -NoProfile -File tools\dev.tests.ps1`, with a cargo and a game that do nothing.

To open the game in given conditions, without the loop: `--world`, `--hour`, `--now`, `--pace`, `--clear`, `--from`, `--at` (a latitude and longitude, as the developer's panel tells them), `--gate`, `--walk`, `--camera=eyes`, `--open=options:sound`, `--from-report` (all in `--help`).

The `live` profile is release built by parts (`incremental`): a change in `desk` about 10 s, deeper crates longer (the figures, part of [the window and the devices](../systems/window-and-devices.md), Cost).
