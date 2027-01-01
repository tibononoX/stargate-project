# Stargate React: project notes

A multiplayer Stargate SG-1 dial simulator, coded by hand. Live: https://stargate.tibuntu.fr, on a small VPS shared with Questline (CapRover).
It is being rebuilt on the branch `rebuild` (docs/REBUILD_PLAN.md). The old app stays in `legacy/` until the cutover, but that is its branch `main`: the live site
runs `dev`, which has 14 commits `main` never got.

Everything here is the owner's rule. Every session loads this page, so it holds only what every session needs: a rule for one part of the work goes in the doc of that part.

## Where things are

- **To know or research anything** (science, the show, how other games do it, how a part of ours works, a plan, a decision): docs/KNOWLEDGE.md first. It names the
  file that holds it: open that one alone, and research only what isn't there. What you find goes in the docs.
- **Anything about the show** (a fact, a line, a name, how a thing looks, when it is said): look it up, never from memory: docs/SHOW_LOOKUP.md. Every episode's lines are searched in two seconds, `node scripts/showSubs.mjs --find="<words>"`.
- **Before you change anything drawn**: docs/LOOK_RULES.md, its "Everything" and the part you are changing. The Rust game as it is now is the reference: never change
  or simplify how it looks unless the owner asked.
- **Before you make any interface** (a menu, a panel, a tool, a status page): docs/UI_STYLE.md, the gate room's computer, the baseline since 2026-12-17; the 2D game keeps its own.
- **Which file does what**: docs/LAYOUT.md, then the part you work in. In short (npm workspaces, Node >= 22, ESM): `packages/shared/` the pure rules, no IO; `server/`
  Express 5, socket.io, SQLite; `web/` React 19 + Vite 8: the game, its WebGL scene, its sound, the hub's tools; `mobile/` the Android app; `desktop/` Play in 3D in
  Electron windows; `scripts/`; `docs/`. The old app's notes are docs/LEGACY.md.
- **What waits**, planned or put off: docs/BACKLOG.md. An item leaves it when its work starts.
- **Bugs**, each with its box: docs/BUGS.md. One seen goes in that day; the commit that mends it ticks it. The Rust game's are tickets, since 2026-12-23: docs/WORKFLOW.md, 8.

## How to work

- **The old game is disregarded completely** (the owner, 2026-12-26): the Rust game is never compared with the web game or the live site, in tests, pictures, timings or tickets,
  and a difference from it is no fault. It is held to the owner's words, our docs, the show, and its own kept answers.
- **Sessions side by side** (the owner, 2026-12-23, "a baseline for every current and future sessions"): [docs/WORKFLOW.md](docs/WORKFLOW.md), before your first build.
  In short: any build, test run or run of pictures takes a turn, `node F:/devWeb/stargate-react/scripts/turn.mjs --who=<short name> -- <command>` (two at once, a third where the processor has room; `--timing`, alone),
  in the background while you write the next piece; Rust is built with `--profile live` only; each finished piece is committed on your own branch and handed to the one session
  that merges into `rust-conversion`; before each step you merge `rust-conversion` into your branch and settle the conflicts; a program is never started again to look at
  its next page.
- One phase of a plan at a time; don't start the next one without an OK. The plan you work on is always up to date (the owner, 2026-12-23): a change asked for, a step begun or done, said in it at once (docs/WORKFLOW.md, 8).
- **The worlds' land may change** while the game is in development, until the owner says otherwise: a change that moves every world's land (its heights, its rivers, where
  its gates stand) is free. Never hold one back, ask about it or count it as a drawback; make the stored copies again (`terrainStored.test.ts`) and say in the commit what moved.
- Ask before adding any dependency (those agreed are in the package.json files).
- `npm run check`, the full check, runs only when about to push to GitHub, on exactly what is pushed, and must pass then. Until then, only the tests the task needs.
  Every rule and route comes with tests.
- Report honestly what was verified and what wasn't, and which tests ran. Commands for the owner are PowerShell (`npm.cmd`).
- At the end of each day its highlights go in the journal, in plain words (how: docs/JOURNAL.md). A day left out is written first thing the next one, from the git
  history of every branch.
- A doc over some 200 lines is cut into an index and parts (how: docs/KNOWLEDGE.md, "Adding to it").
- A session that opens Stargate 3D Dev to try things in names its copy, so the owner sees whose it is: in desktop/, `npm run drive -- --who="<its session's title>"`
  (`--vulkan` for Vulkan). Close it, your own only, when done.
- **Whatever is tried or checked in the Rust game is done in an open copy driven by orders** (the owner, 2026-12-23), a piece's main thing too before it is handed over: docs/WORKFLOW.md, 5.
- **One game at a time when anything is timed** (the owner, 2026-12-15): two copies share the card and the processor, and both sets of figures come out wrong. Before you
  open one, look for others (`Get-CimInstance Win32_Process -Filter "Name='Stargate 3D Dev.exe'"`, each one's `--who`). If yours is to time something, wait until every
  other is closed; if another is timing, wait until it is closed, whatever yours is for. A copy that times says so: `--who="<its session's title>, timing"`; close it at once after.

## Compact instructions

When this conversation is summed up, name what is in hand so that it is not looked for again: each file being changed, by its path, with the functions concerned and their lines; what was found out
about them, and what was ruled out; the step of the plan one is at, and what is left of it. Name files and functions, never copy their text (docs/workflow/12-reading-less.md).

## In the same change

| You change or add | Put right with it | What fails if you forget |
|---|---|---|
| What the site keeps (on the server or in the browser), shows to other players, loads, credits or asks of players | /legal: its privacy, terms or credits (`web/src/pages/LegalPage.tsx`) | `legal.test.ts`, for what the browser keeps |
| What a setting does, what a section holds, how the game behaves | The "?" texts about it (`<HelpTip>`; `tip` on `Group` and `Pick`; the `note`s of `features/world/WeatherEditor.tsx`), their figures taken from the code | `tips.test.ts`, for a setting; for a behaviour nothing does: search the texts |
| A tool (a tuner, a tester, a bench, an explorer) | Its line on the hub, in its group, two lines of text at most (`web/src/hub/tools.ts`, `ABOUT`); a new folder of tools goes in the list of `web/toolsApart.ts` | `hub.test.ts`, for a `web/*.html` page |
| An editor of the game's numbers | "Save as new defaults" (`features/SaveDefaults.tsx`), its file in `web/src/defaults/` and its name in `EDITORS` (`web/saveDefaults.ts`) | `saveDefaults.test.ts`, if only one of the two is there |
| A file or a folder | Its line in docs/layout/ | nothing |
| A doc, or a part of one | Its row in docs/KNOWLEDGE.md, and in its own index | nothing |

## What must hold

- **The 2D game is a separate game** (the owner, 2026-12-13): what Play in 3D needs of it (a list, a look, a sound, a rule) is copied into Play in 3D's own
  code and changed there, never changed where the 2D game reads it (its biomes and looks, its art, the lists of `packages/shared` it uses).
- The SQLite file is the only copy of the data: migrations are append-only, queries use `?` parameters.
- **WebGL only for new things**: anything new in the scene is drawn with WebGL2, with no SVG fallback. The SVG and CSS drawing is being dropped (docs/GL_PLAN.md).
- **No world's own number in a shader's text**, in Play in 3D: it goes in the block every shader reads (`tuner/camera/worldGlsl.ts`) or in a uniform, or the browser compiles
  each new world's shaders again, 25 s in place of 5 (`worldPrograms.test.ts`).
- **Play in 3D runs in Chromium browsers only, for now** (the owner, 2026-12-14): Firefox and its forks get a page saying so (`tuner/camera/firefox.tsx`). Check Play in 3D in
  Chromium (Chrome, Edge, the Electron app); no new work for Firefox's sake. The 2D game still runs in Firefox.
- **What the player cannot see is not drawn**, in Play in 3D (the owner, 2026-12-13): out of the view, behind hills and thick woods (`skyline.ts`, glWoods.ts
  `hides`), or under a nearer leaf (cut-outs drawn depth first, then lit once a pixel). Anything new that is drawn is left out the same way (`culling.test.ts`).
- **Everything that moves keeps to the player's frame rate limit** (60 by default). CSS animations and transitions do on their own: App holds them to the game clock
  (`lib/frameClock.ts`). Code that animates runs on `onBeat(...)`, never on its own `requestAnimationFrame`; a one-off wait says `// Not an animation: ...` on the line
  above (`frameRate.test.ts`). Steady CSS animations of two keyframes step with `paced(...)` (`lib/pace.ts`); new layers stay boxed to what they hold (`lib/bounds.ts`).
  One exception, the player's own choice: the setting "Let the browser run the animations" (docs/rebuild-plan/05).
- **Every sound depends on its medium**: the planet's air, the sea, a cave's or a room's walls; none without air, but through one's own body; footsteps follow the ground. A
  new sound goes through the place as the rest does (`lib/ambience/engine.ts`, or the gate's path), never straight to the output.
- **The numbers the owner saved win**: `web/src/defaults/*.ts` is read over the code's own (`lib/saved.ts`). Change a number there once it is in one; never reset them; commit them with the rest.
- **Tools are for admins and the super admin only**: the hub is the site's home page, `/`, the game is at `/play`; the server sends anyone else there and gives them none of the
  tools' code (docs/rebuild-plan/06, "The hub"). A tool works under the site's CSP.

## Branches and the server

- Work goes on `rebuild`, which the owner allows pushing to GitHub. **Never touch `main` unasked**: a push there is built on the VPS to go live, and that build has taken Questline down.
- **The repository is public**: nothing private goes in it (dump data, secrets, emails).
- **The test site is built on the VPS at each push to `rebuild`** (the owner, 2026-12-30, on the new server: "so it builds each time we push on that branch, like before"): CapRover
  does it by itself, in some two minutes (docs/rebuild-plan/02, phase 8). So the full check passes before a push, for nothing checks it after. The game is never compiled there: it comes as a
  release made on the owner's computer (docs/RELEASES.md). No other Stargate app is set to build there unasked.
