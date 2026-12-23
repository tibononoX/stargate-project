# 17. In the browser: the Rust game takes Play in 3D's place on the site

Part of [RUST_PLAN](../RUST_PLAN.md). **Phases 1 to 5 agreed on 2026-12-23, in hand by "Game - Browser version".** The owner, that day: "I'd like to start looking forward to running the rurst version on browser, and see what needs to be adapted or optimized for it";
then, the aim: **"The browser version should replace completely the Play in 3D from the current rebuild branch"**.
Then, of what would make it fast ([part 5](17-in-the-browser/05-what-makes-it-fast.md)): "Adapt your plan to implement these things, and start working on it yes".

And of how it takes its place, the same day: **"The two can cohabit for a while actually, since some tools relies on Play 3D, the old webgl play 3d wouldn't be playable tho"**. So the switch is the address turned to the new game; the old one's code stays for the tools that use it, and can no longer be played.

Then, of how far it is: **"it's okay if player loses stuff. No need for test site, the rebuild branch IS the test site"**. So no address of its own beside the old game first: on `rebuild` it takes Play in 3D's address at once, and what the Rust game has not yet (clouds) holds nothing back.

So one game, two ways to play it: `desk.exe` on a computer, and the same code in a page of the site, in Chromium, by WebGPU. The web's own 3D game is no longer played once the page is as good; its code goes later, with the tools that need it. The 2D game stays, apart, as it is.

| Part | What it holds |
|---|---|
| [01-where-it-stands.md](17-in-the-browser/01-where-it-stands.md) | How it runs today, measured beside the desktop game: download, load, frames, memory; thing by thing, what works, what must change, what a page cannot do |
| [02-threads.md](17-in-the-browser/02-threads.md) | The game's other threads in a page: what they need, what the game changes for them, what to do without them |
| [03-replacing-play-in-3d.md](17-in-the-browser/03-replacing-play-in-3d.md) | What of the web's 3D game goes and what holds on to it, when the page may take its place, in which order |
| [04-serving-and-keeping-it-alive.md](17-in-the-browser/04-serving-and-keeping-it-alive.md) | The test site: its build, its headers, its download; how the other sessions keep from breaking it |
| [05-what-makes-it-fast.md](17-in-the-browser/05-what-makes-it-fast.md) | How GTA V and Unreal were made to run in a page, and what we can do, the greatest gain first |

**It leaves the computer room** (the owner, 2026-12-23, while the page was being tried: "When you run it it hangs the computer quite a lot, make sure it leave just enough room for the CPU to not be overwhelmed"): a twentieth of its threads are left free, one at least, whatever the page does, its shaders, its jobs and its frames counted together. A quarter was held back at first: too much (the owner, the same day: "Maybe your limited it a bit too drastically, I said don't take ALL the power, like leave 5% or something").
So are our own trials of it: one thread of 16 left free, after all else on the computer (`rust/tools/page.mjs`).

## The phases

The first five are what makes it fast, one after the other, the greatest gain first; hours are guesses. **Asked of the owner first all the same**: anything to install (phase 3), the push that puts it on the site (7), Play in 3D's code removed (8).

| | Phase | Ends when | Time | Where it stands |
|---|---|---|---|---|
| 1 | **The fast sums** ([part 5](17-in-the-browser/05-what-makes-it-fast.md), 2): the browser's own instructions for the rules of land | the same answers to the bit, measured faster in the browser's engine | 2 to 4 h | **Done** on 2026-12-23, to be merged: 0 answers differ, 1.8 to 2.9 times faster |
| 2 | **Shaders side by side** (part 5, 1): all asked of the browser at once, none waited for by the card's own thread | no shader holds a frame; a first load is no longer than its longest shader and its world | 3 to 5 h | **In hand**: the world is drawn some 30 s after a first visit's start, 20 to 25 s after a second's, the last shader in after about a minute (all beside other work); before, the card did nothing else for minutes. Left: what the browser keeps of them, fewer to wait for |
| 3 | **Other threads for its work** ([part 2](17-in-the-browser/02-threads.md)) | the world is made while frames go on, none held by a job | 8 to 14 h | **In hand**: the second compiler is there (the owner, 2026-12-23: "yes, install it for the browser version only"); the jobs' threads run: the first load **87 s** in place of 4 min 12, one thread in twenty left free, no frame refused. **Its first visit since: 74 s** to a world that is really drawn (2026-12-23, evening), three quarters of it the shaders'. Left: the world's making on a thread, its far trees' tiles slower than the desktop's |
| 4 | **A world made once**: what was made of it kept in the browser, or fetched ready made for the gates one starts from; the download compressed | ~~a world starts no slower than in Play in 3D~~ a longer load is fine (the owner, 2026-12-23) | 4 to 7 h | **Begun**: what was made of a world is kept in the browser's own files and read back; it shortens a second load by a few seconds only, which goes to the shaders and the far trees. The download is 4.4 MB. **A page left while shaders are being compiled holds the browser some 27 s**, all its windows with it, and the next page waits: it did for some 95 s after the loading screen lifts, the ground's six others being compiled (once all are in: 0.6 s). Those six are asked for no more in a page (the card's time the same without them). While it loads it still does: left, the longest shaders, 59 s each, made lighter. Left: that, those two, the gates one starts from ready made |
| 5 | **Its frames**: what the figures say the page pays that the desktop does not; the card's work on a thread of its own if they ask for it; quality levels for weaker machines | as many frames a second as Play in 3D in the same views | 5 to 10 h | Not begun; 117 a second by world 3000's gate once loaded, beside other work ([part 1](17-in-the-browser/01-where-it-stands.md)). First to do: the sums WebAssembly has no instruction for, some 18 % of the page's time |
| 6 | **Played as a page** (Esc and the mouse, keys the browser keeps for itself, full screen, pads, sound, a lost card) | a whole trip, gate and jumper, with nothing the browser takes away | 4 to 6 h | **Begun** on 2026-12-23: a whole trip by orders works; Esc, which a browser keeps while it holds the mouse, opens the pause, Resume takes the mouse back (tried with a stand-in for the browser's hold of it). Left: the same in a real window, full screen, pads, sound, a lost card |
| 7 | **In Play in 3D's place, on `rebuild`** ([part 4](17-in-the-browser/04-serving-and-keeping-it-alive.md), [part 3](17-in-the-browser/03-replacing-play-in-3d.md)): the address turned; the old game no longer playable, its code kept for the tools that use it (the owner, 2026-12-23) | whoever opens Play in 3D on the test site gets the new game, and the five tools still work | 3 to 6 h | **Begun** on 2026-12-23: the site's side. The push itself waits for the owner's word |
| 8 | **The old game's code removed**, with the tools that need it | nothing of the web's 3D game is left but what the owner keeps | 3 to 5 h | Later, when the owner says |

**What the page is held to** (the owner, 2026-12-23): "As long as the game loads properly and that it looks the same with no error, it's okay to have longer load times on browser". So its load is made no shorter for its own sake: what phases 2 to 4 still had to gain there is put off, and what is checked first is each view beside the desktop's, and that nothing fails.

Taking Play in 3D's place no longer waits for "Finishing the game" ([14](14-finishing-the-game.md)); until that is done the land, the plants and the light still change, so phase 5's last tuning comes late.
