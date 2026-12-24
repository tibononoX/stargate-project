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
- **It stays**: the one build you work with; what the owner has still to look at, listen to or try; what a doc, a test or another session's note names.
- **Only your own**, looked at first, by its full path, no wildcard, nothing running from it. What seems left behind by another: a note to its session, or to `stargate-game` if it is gone.
