# 17. In the browser: the Rust game takes Play in 3D's place on the site

Part of [RUST_PLAN](../RUST_PLAN.md). **Being looked into since 2026-12-23 by "Game - Browser version"; no phase is agreed or begun.** The owner, that day: "I'd like to start looking forward to running the rurst version on browser, and see what needs to be adapted or optimized for it";
then, the aim: **"The browser version should replace completely the Play in 3D from the current rebuild branch"**.

So one game, two ways to play it: `desk.exe` on a computer, and the same code in a page of the site, in Chromium, by WebGPU. The web's own 3D game goes once the page is as good. The 2D game stays, apart, as it is.

| Part | What it holds |
|---|---|
| [01-where-it-stands.md](17-in-the-browser/01-where-it-stands.md) | How it runs today, measured beside the desktop game: download, load, frames, memory; thing by thing, what works, what must change, what a page cannot do |
| [02-threads.md](17-in-the-browser/02-threads.md) | The game's other threads in a page: what they need, what the game changes for them, what to do without them |
| [03-replacing-play-in-3d.md](17-in-the-browser/03-replacing-play-in-3d.md) | What of the web's 3D game goes and what holds on to it, when the page may take its place, in which order |
| [04-serving-and-keeping-it-alive.md](17-in-the-browser/04-serving-and-keeping-it-alive.md) | The test site: its build, its headers, its download; how the other sessions keep from breaking it |
| [05-what-makes-it-fast.md](17-in-the-browser/05-what-makes-it-fast.md) | How GTA V and Unreal were made to run in a page, and what we can do, the greatest gain first |

## The phases

**Proposed**, to be put in order again by part 1's figures; one at a time, each on the owner's yes. Hours are guesses.

| | Phase | Ends when | Time |
|---|---|---|---|
| 1 | **The fast sums** ([part 5](17-in-the-browser/05-what-makes-it-fast.md), 2): the browser's own instructions for the rules of land | the same answers to the bit, measured faster in Chromium | 2 to 4 h |
| 2 | **Other threads for its work** ([part 2](17-in-the-browser/02-threads.md)) | the world is made while frames go on, none held by a job | 8 to 14 h |
| 3 | **A quick start** (what was made of a world kept in the browser, or fetched ready made; shaders side by side; the download compressed) | a world starts no slower than in Play in 3D | 5 to 9 h |
| 4 | **Its frames** (what the figures say the page pays that the desktop does not; quality levels for weaker machines) | as many frames a second as Play in 3D in the same views | 5 to 10 h |
| 5 | **Played as a page** (Esc and the mouse, keys the browser keeps for itself, full screen, pads, sound, a lost card) | a whole trip, gate and jumper, with nothing the browser takes away | 4 to 6 h |
| 6 | **On the test site**, beside Play in 3D, for admins ([part 4](17-in-the-browser/04-serving-and-keeping-it-alive.md)) | the owner plays it there | 3 to 5 h |
| 7 | **In Play in 3D's place** ([part 3](17-in-the-browser/03-replacing-play-in-3d.md)): the address turned, the old game's code removed | nothing of the web's 3D game is left but what the owner keeps | 4 to 8 h |

Phase 7 waits for "Finishing the game" ([14](14-finishing-the-game.md)) as well: until then the land, the plants and the light still change. Phases 1, 2, 3 and 5 don't depend on it; phase 4's figures move with it, so its last tuning comes late.
