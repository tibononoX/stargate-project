# 7. Every session, by default

Part of [sessions side by side](../WORKFLOW.md).

These rules reach a session whatever its branch holds (the owner, 2026-12-23: "every session needs to be included in our workflow by default"): most branches are older than
this page. Claude Code runs `scripts/workflowHook.mjs` by itself, from the main folder, in every session of this repository, its worktrees and its helpers:

- As a session starts, goes on or was summed up, it is given these rules in short, with its short name: the one it last gave the turn tool, else the app's.
- A build, a test run or a run of pictures typed outside a turn is refused, and the answer holds the command to run in its place. For one quick test already built:
  `NO_TURN="<why>"` before the command. A script of your own is not looked into: give it a turn yourself.
- Each time `rust-conversion` moves on without its branch, it is told so at its next command, once: how many commits, the last one, and the files a merge would stop at (3).
- As it commits, or gives the turn tool a job or a note, it is told what is too long in its [list of what is in the game](../IN_THE_GAME.md), if its branch changed that list: a name over 40 letters, an area
  over seven lines (the owner, 2026-12-25). Found after the merge, it failed the overview's tests in another session's hands.
- When it reads over 250 lines of one file of code at once, it is told, once a file between two summings up, that `scripts/piece.mjs` gives its outline; nothing is refused, and what is about to be
  changed is still read whole. With its first command after a summing up it gets back, in 8,000 characters at most, the outlines of the files it was changing, by git: not yet committed, or in its
  commits of the last six hours, the last changed first. Not in the main folder, which several share ([12](12-reading-less.md)).
- As its turn ends, the commits on its branch that no note told `merging` of are told by a note left in its name; not while it has a turn running or waiting, nor while its
  newest commit's title says it is not finished ("Work in hand", "Begun", "Not built yet", "Not looked at yet"): they are told at its first end after (the owner, 2026-12-23: "Stop
  those notes"). So write that in the title of what is not finished. The note says nothing of whether the piece is finished: say it yourself.
- As any session's turn ends, if `rust-conversion` has moved since, its docs are held against `scripts/docsCheck.mjs`, once: links that lead nowhere, pages no link leads to, pages too long to be read, a
  past day with no journal, a feature list too long. What is wrong is a note to `doc`, not said again until something else is wrong.
- Its status needs nothing but its task list, which the owner's board reads by itself.

It is switched on (the owner, 2026-12-23) in this user's own settings, `~/.claude/settings.json`, under `hooks`, not in the repository: taking those lines out switches it
off, which is the owner's to do. If it fails, the session goes on as without it, and what went wrong is in `stargate-build/turns/hook-error.txt`.
