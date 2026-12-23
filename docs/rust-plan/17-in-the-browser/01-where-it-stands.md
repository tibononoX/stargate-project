# Where it stands

Part of [17. In the browser](../17-in-the-browser.md). How the page runs, beside the desktop game, and thing by thing what works, what waits and what a page cannot do. **Measured** on 2026-12-23 unless it says otherwise; how the page is built: `rust/docs/systems/the-page.md`.

## Measured

World 3000 by its gate, 10 h, 1600 x 900, an RTX 4060 Ti, Edge without a window, one thread, the fast sums and the shaders side by side in. **Other sessions were at work on the same computer**: loads are longer than they would be alone, the page's and the desktop's alike.

| | The page | desk.exe |
|---|---|---|
| Downloaded | 72 MB as this computer serves it, nothing compressed | |
| Ready to play, nothing kept from before | **4 min 12 s** | **14 s**: 14 threads, 174 s of work shared |
| The world drawn, behind the loading screen | 25 s | 2 s |
| Its trees, grown | 38 s | 4 s |
| Its land | 4 min 10 s; the first piece past the coarsest after some 90 s | 8 s |
| Its far trees' tiles, 1,360 | 4 min 10 s | 14 s |
| Then, frames a second | **91**; half of them under 8.3 ms, 99 in a hundred under 25, one of 50 in 8 s | 57 in the jumper above the gate, another view; it holds itself to 60 |
| The land on the card | 7.4 ms | not measured in this view |
| Memory | 1.9 GB for the page (it may have 4), 3.7 GB for the browser's graphics process, 2.8 GB of the card's | not measured |
| Faults told by the card | none (the sun was out of sight: see below) | none |

**So the page plays well once it is there; it is its load that must be mended.** All of that load but its first 25 s is work that the desktop shares between its threads, and mostly finds on disk the next time. Both are the next two phases.

**The same picture**: the page's by the gate and the desktop's show the same trees, moss, gate and DHD at the same places. Seen side by side, not compared point by point: the tilt and the hour differed.

**A frame's time** (the processor's, 8 s once loaded): it waits 22 % of it. The most goes to the woods' lists, what hides behind what in them first (some 17 %) and to two sums that WebAssembly has no instruction for and works out step by step: a product and a sum rounded once (`fma`, 11 %) and a distance (`hypot`, 7 %, which seems to be what calls the first). Plain square roots in their place in the woods' lists would spare most of that.

## With its own threads: the load

The same world and view, by the browser branch, 2026-12-23, 17:13: **one thread of 16 left free**, after all else on the computer (the owner, that day: "like leave 5% or something"), another session's work beside it, so no timing. 14 Workers, 8 shaders at a time while one is waited for.

| | First visit | Second | That morning, held to 8 threads | Without threads |
|---|---|---|---|---|
| Ready to play | **87 s** | 84 s | 3 min 8 s | 4 min 12 s |
| The world drawn, behind the loading screen | 43 s | 47 s | 2 min 20 s | 25 s (15 shaders at a time) |
| Then, frames a second | 117; half under 8.3 ms, 99 in a hundred under 17, one of 67 in 8 s | 114 | 108, some of them refused | 91 |
| Frames the card refused | none | none | those with the sun in sight | |

How busy the computer was meanwhile, all sessions together: 93 % over the first load, 100 at the most; 70 % over the second; 37 % once it plays. Memory: the page 2.4 GB, the browser's drawing 4.4, 3.1 of the card's.

- **Its own way to memory did what it was for** (`rust/base/src/memory.rs`): the jumper's solid 2.3 s in place of 30.3 (the desktop 1.2), its rocks 1.9 in place of 8.2 (1.2).
- **Keeping what was made of a world hardly shortens the second visit**: the 58 MB kept are read back, and what stands on each tile comes at once (a tile of specks 21 ms in place of 230, a square of land 68 in place of 251). But 45 s still go to the shaders, which the browser compiled again, and the far tiles of trees, not kept, are three quarters of the jobs' work: 1360 of them, 304 ms each at the first, 217 at the second (the desktop 75).
- **That evening** (21:05, world 3000, 10 h, another session's work beside it): a first visit 74 s, three more, one after the other in the same browser, 91, 96 and 91 s, of which 22 to 28 before the game begins: the browser was still letting go of the page before, whose last shaders were being compiled (the reading of the 50 MB kept takes some 40 ms). Left for 20 s before it is opened again, 66 s, 3 of them before the game. The page letting go of its threads, its card and its file as it is left: tried, nothing gained (95 and 93 s), taken out. The game's own part, 72 s then 65; the last shader is what it ends with, each time. The page before the last mends, alone on the computer: 84 s, and 72 on another try, so a difference of 10 s says little.
- **Opened again at once, some seconds into play: the game begins after 1.2 s in place of 28**, another window of the browser held 0.3 s in place of 27 (22:05, the ground's six other shaders asked for no more). A first visit, alone on the computer: 72 s, of which 67 its last shader's.
- **Two faults it showed as it became faster, both mended that evening**: the world was there before the last shader, and the loading screen lifted on black (it now stays till a frame can be drawn); and pieces of the land asked for before the shaders that make them were held as made, the ground flat and white for good, in two loads of four (now asked for once they can be made: right in four of four).
- **Two jobs were slow at the second visit alone**: the rocks 35.7 s, the jumper's solid 17.6. Why is not known.

## Thing by thing

| | Where it stands |
|---|---|
| The world: land, woods, plants, stones, sky, air, water, light | **Works**: the same code and the same shaders |
| The gate, the DHD, the jumper, on foot | **Work** (2026-12-23, by a driven copy's orders in the page: `tools/web.mjs --driven`, `page.mjs 'do …'`): from world 3000 to world 107 and back by the menu's way (12.5 and 20.5 s), the pilot's seat, power, 7.5 m up, 64 m forward at 12 m/s, 120 frames a second; then Alaris dialled on the DHD sign by sign, the gate stepped through, its trip, out on foot; no frame refused. Walked with real keys (W, V) too |
| Its saves, its settings | Kept in the browser by its name; **not tried** |
| The sound | Its mixer runs, on the page's own thread; **not heard yet**. A thread of its own once there are threads |
| The mouse caught | **Works** with a stand-in for the browser's hold of it: a click takes it, the view follows, the browser letting it go (its Esc) opens the pause, Resume takes it back. In a real window: not tried |
| A pad | The controllers turn the view in a page; their buttons: **not tried** |
| Threads for its work | **Work** ([part 2](02-threads.md)): 14 on a computer of 16 |
| Its shaders | Side by side, none holds a frame; kept by the browser once closed, though not the largest reliably: 24 to 29 s in place of 56 to 65 for all of them, prepared apart ([part 5](05-what-makes-it-fast.md), 4) |
| What was made of a world | Kept in the browser, 400 MB at most: **works**, though it is the least of a second load (above) |
| A lost card | The page says to load it again; on a computer the game asks for another. To be done |
| Its memory | 4 GB at most for a page; 1.9 used. To be watched when a world is made beside another |
| DLSS, and what else speaks to the card's own maker | **Cannot**: a browser gives no way to it |
| The keys the browser keeps for itself | To be looked at when it is played as a page; in full screen Chromium lets a page ask for them (read, not tried) |

## What was mended to come this far

- **Shaders**: compiled one at a time by the card's own thread, one of them for 35 s, all else waiting. Asked for all at once.
- **The land never came**: its squares were asked for as many at a time as there are threads, and a page has none. Eight at a time there.
- **The clock**: the ride through the gate, merged that day, asked for a clock a page lacks, which stops it dead. A test finds such things (`nothing_a_page_lacks_is_asked_for_by_what_it_runs`), run with the desktop game's.
