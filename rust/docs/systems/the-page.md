# The page

## Job

The game in a Chromium browser, built to WebAssembly: the same `desk` window, its card had through WebGPU, its canvas filling the page; what desk reads from the computer given by the page or kept in the browser.
**Not its job**: what is drawn or played (the rest of `desk`, unchanged); the site that will serve it, where it is to take the place of the web's Play in 3D: the plan, docs/rust-plan/17-in-the-browser.md at the root of the repository.

## Owns

- `site/src/lib.rs`
- `base/src/memory.rs`
- `base/src/held.rs`
- `desk/src/packed.rs`
- `desk/src/pads/paged.rs`
- `desk/src/pads/sticks.js`
- `desk/src/pads/whole.rs`
- `site/build.rs`
- `site/page/page.js`
- `site/page/hand.js`
- `site/page/kept.js`
- `site/page/serve.mjs`
- `site/tests/page.rs`
- `desk/tests/in_a_page.rs`
- `desk/tests/sticks.rs`
- `tools/page.mjs`
- `tools/web.mjs`
- `tools/beside.mjs`

Beside them: `site/page/index.html` and `page.css`; `tools/web.ps1`, which builds it by `tools/web.mjs`, as GitHub does, and serves it with `serve.mjs`. What desk has for a page is the window's ([the window and the devices](window-and-devices.md)): `desk/src/web.rs`, `Card::for_canvas`, `window::Page`, `files::text`, `files::keep`, `Heard::of`.

**Door**: `site::Starting` (`new`, `clip`; `had`, a world's pack; `hands`, its threads; `making`), `site::Making` (`to_keep`, `worlds`), `site::live`, `site::start`; `base::held::held` (a lock the frame's thread may take); `base::memory` (`Memory`, `room`); `desk::packed::Packs` (`had`, `taken`, `asked`, `keeper`); `pads::whole` (`Item`, `Layout`: a device read whole, `met` before it has sent anything; `browsers`: as a browser's gamepads have it); `Pads::models` (none told in a page).

Door sum: `21036aa2`

## In and out

**Whether it still builds**: `node tools/web.mjs --threads --check`, its types alone, a minute or two: what a computer lets a job hold and a page does not (a thing of the card's) stops it there. It asks for the
page's own compiler (`RUSTUP_HOME` = `F:\devWeb\stargate-build\browser\rustup` on the owner's computer).

**Opened and measured**: `node tools/page.mjs <built page> <out> --address="world=3000&hour=10" 'wait ready 600' 'shot a.png' 'frames 10'`, in a turn: Edge opened once, given orders, closed (its first lines tell them all). Its sound is off. **By the desktop's own orders** ([driving an open copy](../recipes/driving-an-open-copy.md)): a page built with `tools/web.mjs --driven` (never the site's), opened with `--driven`, takes them as `'do sit "the pilot'\''s seat"'`; left open by `'more'`, it is sent others by `--to=<out>`.

In: the page's address, as desk's command line (`?world=3000&hour=10` is `--world=3000 --hour=10`; no world named: 3000); the clips of `web/src/assets/sounds`, fetched by the page and handed over one by one (`Starting::clip`); the canvas. Out: the game on the canvas, its title line (frames a second, where one is) as the page's title, its settings in the browser's storage (`stargate-galaxy/settings.json`; where one's ships last stood too, `stargate-galaxy/ships.txt`: `desk/src/fleet.rs`; what crossed the ground is not kept there), a fault said over the canvas and in the console. The page's own words in its address: `?play` (started at once, its sound silent till a click), `?faults` (the card's first faults kept in `window.faults`).

## How it is built

- **One build, cut where a computer and a page part**: `#[cfg(target_arch = "wasm32")]` in a few places of desk, the rest as it is. `site` is a cdylib calling `desk::window::open`, as `desk`'s `main` does.
- **The card**: a page's is had only by waiting, which a window's start cannot do; the page asks for it first (`Card::for_canvas`, by WebGPU alone), then opens the window on that canvas with it (`Page`).
- **The events are the browser's**: the loop is handed to it (`spawn_app`) and `start` returns at once.
- **Its jobs' threads** (built by `tools/web.ps1 -Threads`, with a second compiler for the page alone; the owner, 2026-12-23): `Starting::hands` makes the pool and says where each of its threads' lives is left in the one memory they share; the page starts a Worker for each (`hand.js`), which lives it (`live`). How many: `Pool::in_a_page`. The page's own thread may never sleep, so a lock it finds taken it tries again (`base::held`); what the card is told is told by the page's thread alone (`card.rs`, `beside`). Built without them the pool has none: its jobs are done by who waits for them (`Pool::rest`) and, each frame, 6 ms of them, 200 behind a loading screen (`Pool::lend`, `HELPED`). A world's making, a thread's own on a computer, is done at once by the page's, its loading screen still meanwhile (`coming.rs`, `Hand`).
- **Memory** (`base/src/memory.rs`): the standard library's has one lock in a page, and who waits for it spins. Each thread keeps the small pieces it let go (to 32 KB) for its next, a bunch at a time to and from the others', never waited for; the large ones are the library's, copied and cleared outside its lock. 1 GB is had at once as the page opens, and 128 MB each time it must grow after: grown 64 KB at a time, as the library does, a page's memory costs a third of a millisecond each time, all who ask for a large piece waiting.
- **What it made is kept** (`desk/src/packed.rs`, `site/page/kept.js`): what stands on each tile, the coarse squares' heights, all a computer keeps in files of its own (`stood.rs`), by the same sums. A page's jobs may not wait for the browser, so each world has one pack: those last played (160 MB) are read whole while the page loads and handed over before the game starts (`Starting::had`), and given to the worlds' maker in the folder's place (`From::by`); what is made anew is taken twice a second, 8 MB at a time (`Making::to_keep`), and written at the pack's end by a Worker, the only place where a browser lets a file grow. One cut short ends at its last whole thing. 400 MB in all, the longest unplayed let go first. Read back in some 40 ms (50 MB); but in a page opened again at once the Worker that reads it starts some 27 s late when shaders were still being compiled: the browser lets go of a page only once those begun are done, on its card's one thread, and **every window of that browser stands still meanwhile** (27.3 s between two frames of another; 0.15 s, and the game begun after 0.6 s, once all were in; 2026-12-23). They were, till some 95 s after the loading screen: the ground's six others (`more`), asked for no more in a page. While it loads, they are still. That the page let go of its threads, its card and its file as it was left changed nothing.
- **Room is left on the computer** (the owner, 2026-12-23: "make sure it leave just enough room for the CPU to not be overwhelmed"): the browser would compile every shader at once, on 15 threads of 16. `draw/src/apart.js` asks for no more at a time than leave a twentieth of the computer's threads free, one at least ("like leave 5% or something"), one for the page and those of the game's jobs that always work counted; as fewer shaders are left, the game's others take the room of each that is done (`Pool::hands_but`). `tools/page.mjs` holds itself and its browser to the same, after all else, and tells how busy the computer was (`'busy'`).
- **The shaders** are given to the browser's compiler with `diagnostic(off, derivative_uniformity)`: Tint refuses a derivative after a branch on a pixel's own value, which naga and the computer's compilers take. It refuses `a && b || c` with no brackets too, which naga takes: the page stopped at the Tel'tak's cockpit (2026-12-29); `and_beside_or_is_in_brackets` reads every program for it. `tools/page.mjs` tells the line of a shader the browser refuses.
- **What the sun's disc is counted with** (`draw/src/counted.js`): our card's library leaves out, in a page, the set a pass counts into. The card refused the count and all of its frame with it: black, or still, as soon as the sun was in sight (seen 2026-12-23). The set is caught as it is made and put in its pass.
- **Files**: the shaders and the rules are in the build already; the player's settings are kept in the browser; the clips come by fetch. The time is `web_time`'s: std's has none in a page.
- **Its stack** is the desktop's main thread's, 8 MB (`site/build.rs`): the linker gives 1.
- **Its loading screen** waits up to 15 minutes, not 2 (`opening.rs`, `LONGEST`), its shaders among what it waits for (`Scene::lacks`: once its world came sooner than they did, the screen lifted on black, 2026-12-23), and what it waits for, every five seconds, then what each part of the load took, go to the console.
- **What is read back of the card** is asked for and taken once it has come (`draw::pictures::Asked`), never waited for: a page's browser gives it between two frames, so what waits finds nothing there, and nothing says so. The woods' colour from afar was read so, and never came: from 400 m up the page's far woods were greener than the desktop's (seen 2026-12-23, the two side by side). `desk/tests/in_a_page.rs` holds the game's sources to it.
- **The sound**: cpal's Web Audio (its `wasm-bindgen` feature), fed on the page's thread. Chromium starts it on the click on Play.
- **Quit** leaves for the site's first page, as Play in 3D's did (`web::left`); the options have no choice of Direct3D or Vulkan there.
- **The controllers** are read by the page itself (`desk/src/pads/paged.rs`, its script `sticks.js`), not by gilrs, which takes every device of a browser for a standard pad: the owner's Virpil did nothing right (2026-12-24). A browser's gamepads show 32 buttons and one hat of a device at most, and nothing before one of its buttons is pressed; so on the Controls page one is added ("Add a device…"), once, in the browser's own list, and read whole from what it says of itself and sends (WebHID; `desk/src/pads/whole.rs`, `Layout`), by the same numbers, so that what is bound to it stays. The browser remembers it for the site: it is there from then on as the page opens, untouched (the owner: "make it notice by default"), its axes none until its first report, never half way. **The mouse**: caught by pointer lock (winit), as on a computer. Chromium lets it go on whatever it hears of Esc, its coming up too, so it is asked for only once Esc is up (`desk/src/caught.rs`, `keyed`): before, the pause menu shut by Esc came back at once (2026-12-26). It refuses it for 1.25 s after its own Esc, and with nothing clicked or pressed for five: the next click or key asks again. **The F keys**: outside full screen Chromium keeps none for itself, and winit stops what it does with them (F3 finds, F5 loads again, F12 its tools: Ctrl+Shift+I still opens those). The developer's panel (F3) and its keys are there, the page being the admins' alone (`window.rs`, `DEV`); what a key prints goes to the browser's console (`says`). Not there: F9 (a page has no other card yet) and F10 (a browser always waits for the screen). In full screen F11 is Chromium's own: it leaves it.

## What is modular

What desk reads from a file and a page must have otherwise: `files::text`, `files::keep`. Another of the page's words: `OWN` in `page.js`.

## What must hold

- Firefox is told the game runs in Chromium browsers for now (the owner, 2026-12-14), and loads nothing; a browser without WebGPU is told it has none: `firefox_and_a_browser_without_webgpu_are_told_so`.
- The page's own words in its address are not given to the game, which would refuse them: `the_page_s_own_words_are_not_the_game_s`.
- What it runs asks for nothing a page lacks (std's clock, a thread, another program): `nothing_a_page_lacks_is_asked_for_by_what_it_runs` reads the code for it, and names the files that may (`APART`).
- The server on this computer serves the game as `application/wasm`, nothing out of its folder, to this computer alone: `the_server_serves_wasm_as_wasm_and_stays_in_its_folder`.

## Why so

- WebGPU, not WebGL2: the passes read and write what WebGL2 has not (storage buffers and pictures, compute), and Chromium has WebGPU on every desktop.
- A crate of its own for the page: a cdylib of `desk` itself would be built on every computer's build too.
- Outside crates, all MIT or Apache, all brought by wgpu, winit and cpal already: wasm-bindgen (Rust and the browser's own script call each other through it), wasm-bindgen-futures (what the browser promises, waited for: its card), web-sys (the names of the browser's things: its canvas, storage, console).
- Threads in a page need the standard library built again with atomics (a nightly compiler, for the page alone) and the page served cross-origin isolated: `serve.mjs` sends those headers, the site will have to.

## Cost

Measured 2026-12-21, world 3000 at 15 h, 60 m up, on the RTX 4060 Ti, headless Edge 1576 x 761 against desk.exe 1600 x 900 (Direct3D 12):

| | The page | desk.exe |
|---|---|---|
| Downloaded | 43 MB: the game 38.5 MB (11 MB gzipped), the clips 2.3 MB; 0.2 s from this computer | |
| Started | the card in 3 s, the first frame at 6 s; then the page held some 90 s while the far woods are made | 15 s to 60 frames a second |
| Then | 5 to 8 frames a second, now and then 20; the land 4 to 15 ms on the card | 60 (its limit); the land 4.6 ms |

Where the page's time goes (Chrome's profiler, 12 s): 91 % the pool's jobs (the far woods' and specks' tiles 46 %, the land's squares 20 %), which desk.exe spreads over its threads; a job is never cut, and one can take a whole frame. 27 of the game's 38.5 MB are the programs' WGSL, each with its own copy of the modules it joins (desk.exe holds the same).

## State

Begun 2026-12-21. Built for wasm32 by `tools/web.ps1 -Build`, checked by clippy for wasm32 and the computer alike; nothing builds it on GitHub yet. Seen in Edge by WebGPU: the world whole, its land, woods, grass and plants, sky and air; keys reach it (Space: up). Not tried: the mouse caught, a pad, the sound heard (its mixer runs), the settings kept (none changed). Left out: the live reload of files (`watch.rs`), dev mode, a lost card had again, what writes files (reports, `--keep`, `--resume`).

**Next**: threads, what is kept between visits, the test site, then Play in 3D's place: the plan's own phases, none begun without the owner's yes.
