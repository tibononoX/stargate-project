# 4. One kind of build, and a folder kept clear

Part of [sessions side by side](../WORKFLOW.md).

`--profile live` for the game, the editor and their tests: built again by parts, as fast as release. The debug build only to look for a fault it alone shows; no `--release`.
Each kind is a whole copy of some 330 libraries, 6 to 20 GB. Never two checkouts on one target folder. The launcher's Caches window (F2) lists and deletes the old ones.

**A copy of the game or of the editor keeps its program's name**, `desk.exe` or `ascended.exe` (`before.exe` for the one compared with), in a folder named for its session or its try; never a new
file name for each try: the graphics driver keeps its shaders apart for each name, 16 to 19 GB a day on C: (the owner's yes, 2026-12-24). Tests see to it themselves, run by `cargo test`
(`rust/tools/steady.cjs`).

**Libraries are compiled once for every worktree** (sccache 0.22, the owner's yes, 2026-12-23): cargo reads `F:/devWeb/stargate-react/.cargo/config.toml` from any worktree
under it, with nothing to do. What it keeps is in `stargate-build/sccache`, 15 GB at most: deleted from the launcher's Caches window, which leaves its folders (without them it
stores nothing until it starts again). Its program, in `F:/devWeb/stargate-tools/sccache`, must stay. Both are this computer's own, not in the repository. Our own crates are
built by parts as before, never from it. A build that behaves oddly: once with `RUSTC_WRAPPER=` (empty) before the command, which leaves it out; if that mends it, a note to
`merging`.

**Clear up after yourself** (the owner, 2026-12-24: "Add a rule for sessions to cleanup their work folders whenever they don't need stuff anymore"; that day `stargate-build` held 161 GB). As soon as nothing
waits for it any more, and at the latest once a piece is merged, delete what you made: in your folder under `stargate-build`, in your scratchpad (on C:), and any throwaway worktree or copy.

- **It goes**: copies of the game kept for a before and after, builds of another kind or for a try, worlds, pictures and recordings made for a check, downloads once measured.
- **It stays**: the one build you work with; the "before" pictures of a piece not merged yet, taken once ([5](5-one-open-copy.md)), though not the build they came from; what the owner has still to look at, listen to or try; what a doc, a test or another session's note names.
- **Only your own**, looked at first, by its full path, no wildcard, nothing running from it. What seems left behind by another: a note to its session, or to `stargate-game` if it is gone.

**The old leftovers go by themselves** (the owner, 2026-12-30: "How can we automatically delete the files that takes space automatically, so I don't have to manually tell you to deleted them when they
overfill drives?"). As a job starts, once an hour at most, a program beside it (`scripts/turnSweep.mjs`; never for a timing nor the owner's game, and it stops where one begins) takes:

- **The graphics driver's cache**, on C:, the oldest first, down to 8 GB; the owner's other games share it and make theirs again.
- **Builds under `stargate-build` nobody wrote in for 3 days**: what cargo made in the folders it marked (`CACHEDIR.TAG`, or `.rustc_info.json`: the owner, "Yes, cover them"), and nothing else there. A build stays while a job names its folder, its
  session has a job that names none, or a program runs from it. **The same in each session's checkout**, `.claude/worktrees/*/rust/target`
  (the owner, 2027-01-01, "Extend the sweep": some 60 GB stood there, second builds unused for days), and nothing else of it; not where that is a link, nor where `dev.ps1` runs the game from (`target/dev-run`), for the owner starts theirs so.
  So keep what must last out of `deps`, `build`, `examples` and `incremental`; a program copied under another name stays.
- **What our tests and scripts left in the temporary folder** over 2 days ago, by the exact names they give. A new test's folder is `stargate-<what>-`: add its name to `SIX` there.

With F: under 30 GB free (builds) or C: under 10 (the two others): 1 day, and 3 GB of the cache. One cut off while F: was low goes on with what it had found, whatever is free by then. It is no reason to leave yours behind. What it would take now, deleting nothing:
`node F:/devWeb/stargate-react/scripts/turnSweep.mjs --list`. What went is a line of `swept.jsonl` beside the turns; the overview says how much with the disks.
