# 3. One session merges

Part of [sessions side by side](../WORKFLOW.md).

- Each session works on a branch of its own, in its own worktree. **Nobody commits on `rust-conversion` but the merging session** (Tool - Merging, `merging`, since 2026-12-23:
  the owner wants "one more persistant one that'll handle Merging regularly so that your session is always available when I need"; Stargate Galaxy and Optimization before it): its
  worktree is `.claude/worktrees/rust-conversion`, where nobody edits. What is there is finished and builds, so it is the one the owner plays.
- A finished piece: commit it, then a note to `merging` with its commit, what it changes for the player, and what you ran. Small pieces, often. Don't wait for
  the merge: go on.
- **Name what it brings**, in the commit, in a line just above `Co-Authored-By`: `Feature: Clear ice` (two to five words, as the owner would say it: what is seen, heard or done in the game or the tool;
  several, with commas; the same words in each commit of one feature; none for docs or a test). The overview's page Game shows those words as it comes in (the owner, 2026-12-24: "This should really
  show what features are getting in"), else the first words of the commit's title. Once merged, a piece that names nothing is upkeep: under its "All work" alone, not among what came in.
- **Say it for the owner's friends**, where it names a feature of the game, in the line under it: `Friends: Ice is clear now: you see the lake's bed through it.` One or two sentences, what one sees, hears
  or does, for somebody who only plays: no file, number, ticket or word of ours. The web page the owner sends friends shows it ([FRIENDS_PAGE](../FRIENDS_PAGE.md)), with the names and the pictures.
- **Its pictures, if you have some** (the owner, 2026-12-26: "pictures (when available) would be great", "don't make sessions take pics on purpose for this, reuse final test pics IF they exist"): with the note,
  `--picture="<file>|<what it shows>"`, up to three (.png, .jpg), those of your last check that show best what the player sees. Never one taken for this, nor of a proposal. They are copied:
  clear yours away as ever. The page Game shows them, and those you sent the owner in the app while you made it.
- **Docs alone** (all of it under `docs/`) its own session merges, with no note to anyone: `node F:/devWeb/stargate-react/scripts/mergeDocs.mjs --say="<what it changes>"`, from its
  folder (since 2026-12-24, agreed by the owner: they were 50 of a day's 135 merges). It merges only a finished piece that merges by itself and makes nothing wrong in the docs; else it changes
  nothing, says why, and the piece goes to `merging` as code does. `CLAUDE.md` is not docs: it is the owner's rules;
  nor are the pages of `rust/docs/`, which the Rust tools hold to the code by a check of their own, run by `merging`.
- The merging session merges it the same hour, the overview's first (section 1), settles the conflicts with the two sessions' notes, and builds the game there. No tests again on a merge, unless both sides
  changed the same rule. What it breaks goes back to its session. It asks before it merges a commit no note called finished, and never merges one that says WIP.
- **What is run on a merge** (W8 of [where the waiting goes](11-where-the-waiting-goes.md); the owner's yes, 2026-12-27). Each time: the build, the docs' check, two pictures compared, the small tests of the
  editor, of `draw` and of the scripts, and the piece's own short tests where they are needed. **By night only, from about 2:00**, once for the day's merges (the owner, 2026-12-29:
  "Have the long test happen only during the night, like around 2am/4am"): the night's round, every test of the game and the editor (`long`), but those nothing has changed for since they passed
  ([15](15-tests-not-run-twice.md)), in parts of some ten minutes, nothing merged till the last has ended. By day a piece rests on its own tests and the quick ones, run as it was handed over (the owner, 2027-01-01). `merging` keeps the commit of the last long run that passed; when one fails, the fault is looked for in what was merged since, and goes to the session whose it is.
- **Never under the owner's feet**: a game or an editor started from that worktree is built and opened again at each merge. While one is open, the pieces wait, and are merged together once
  it is closed, unless the owner says otherwise.
- **Before each step, catch up** (the owner, 2026-12-23: "have them regularly merge with the latest build, like before starting each steps so they're always up to date with
  the game and can work out any conflicts before starting their steps"). Before each step of your plan, and before you hand a piece over: commit what you have,
  `git merge rust-conversion` on your own branch, settle the conflicts there, build the game once (a turn); only then begin. No tests again, unless both sides changed the same
  rule. Where both changed the same thing, read the other's commit, and leave its session a note if it does not say enough.
- **The docs are checked at each merge**, by themselves (the owner, 2026-12-24; 7): what is wrong goes to `doc`, which puts it right; `merging` has nothing to do for it. A piece that changes docs: run
  `node scripts/docsCheck.mjs` before you commit it, a second.
- Never in the middle of a step, and never a `rebase`: others know your commits by their hash. So the merging session has only what came in since to settle.
