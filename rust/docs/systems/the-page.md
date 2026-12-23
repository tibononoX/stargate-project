# The page

## Job

The game in a Chromium browser, built to WebAssembly: the same `desk` window, its card had through WebGPU, its canvas filling the page; what desk reads from the computer given by the page or kept in the browser.
**Not its job**: what is drawn or played (the rest of `desk`, unchanged); the site that will serve it (the plan's phase 11, still to come: the hub's server, its CSP, the image GitHub builds).

## Owns

- `site/src/lib.rs`
- `site/page/page.js`
- `site/page/serve.mjs`
- `site/tests/page.rs`

Beside them: `site/page/index.html` and `page.css`; `tools/web.ps1`, which builds it and serves it with `serve.mjs`. What desk has for a page is the window's ([the window and the devices](window-and-devices.md)): `desk/src/web.rs`, `Card::for_canvas`, `open::rest`, `open::helped`, `files::text`, `files::keep`, `Heard::of`.

**Door**: `site::Starting` (`new`, `clip`), `site::start`.

Door sum: `7389a2b1`

## In and out

In: the page's address, as desk's command line (`?world=3000&hour=10` is `--world=3000 --hour=10`; no world named: 3000); the clips of `web/src/assets/sounds`, fetched by the page and handed over one by one (`Starting::clip`); the canvas. Out: the game on the canvas, its title line (frames a second, where one is) as the page's title, its settings in the browser's storage (`stargate-galaxy/settings.json`), a fault said over the canvas and in the console. The page's own words in its address: `?play` (started at once, its sound silent till a click), `?faults` (the card's first faults kept in `window.faults`).

## How it is built

- **One build, cut where a computer and a page part**: `#[cfg(target_arch = "wasm32")]` in a few places of desk, the rest as it is. `site` is a cdylib calling `desk::window::open`, as `desk`'s `main` does.
- **The card**: a page's is had only by waiting, which a window's start cannot do; the page asks for it first (`Card::for_canvas`, by WebGPU alone), then opens the window on that canvas with it (`Page`).
- **The events are the browser's**: the loop is handed to it (`spawn_app`) and `start` returns at once.
- **No threads yet**: the pool has none (`Pool::for_this_computer`), so its jobs are done by who waits for them (`open::rest`) and, while playing, 6 ms a frame (`open::helped`, `HELPED`). A job is never cut: one longer than that takes its frame with it.
- **The shaders** are given to the browser's compiler with `diagnostic(off, derivative_uniformity)`: Tint refuses a derivative after a branch on a pixel's own value, which naga and the computer's compilers take.
- **Files**: the shaders and the rules are in the build already; the player's settings are kept in the browser; the clips come by fetch. The time is `web_time`'s: std's has none in a page.
- **The sound**: cpal's Web Audio (its `wasm-bindgen` feature), fed on the page's thread. Chromium starts it on the click on Play.
- **The pads**: gilrs's own for the web (the browser's Gamepad API). **The mouse**: caught by pointer lock (winit), as on a computer.

## What is modular

What desk reads from a file and a page must have otherwise: `files::text`, `files::keep`. Another of the page's words: `OWN` in `page.js`.

## What must hold

- Firefox is told the game runs in Chromium browsers for now (the owner, 2026-12-14), and loads nothing; a browser without WebGPU is told it has none: `firefox_and_a_browser_without_webgpu_are_told_so`.
- The page's own words in its address are not given to the game, which would refuse them: `the_page_s_own_words_are_not_the_game_s`.
- The server on this computer serves the game as `application/wasm`, nothing out of its folder, to this computer alone: `the_server_serves_wasm_as_wasm_and_stays_in_its_folder`.

## Why so

- WebGPU, not WebGL2: the passes read and write what WebGL2 has not (storage buffers and pictures, compute), and Chromium has WebGPU on every desktop.
- A crate of its own for the page: a cdylib of `desk` itself would be built on every computer's build too.
- Single-threaded first: threads in a page need the standard library built again with atomics (a nightly compiler) and the page served cross-origin isolated. `serve.mjs` sends those headers already.

## Cost

Measured 2026-12-21, world 3000 at 15 h, 60 m up, on the RTX 4060 Ti, headless Edge 1576 x 761 against desk.exe 1600 x 900 (Direct3D 12):

| | The page | desk.exe |
|---|---|---|
| Downloaded | 43 MB: the game 38.5 MB (11 MB gzipped), the clips 2.3 MB; 0.2 s from this computer | |
| Started | the card in 3 s, the first frame at 6 s; then the page held some 90 s while the far woods are made | 15 s to 60 frames a second |
| Then | 5 to 8 frames a second, now and then 20; the land 4 to 15 ms on the card | 60 (its limit); the land 4.6 ms |

Where the page's time goes (Chrome's profiler, 12 s): 91 % the pool's jobs (the far woods' and specks' tiles 46 %, the land's squares 20 %), which desk.exe spreads over its threads; a job is never cut, and one can take a whole frame. 27 of the game's 38.5 MB are the programs' WGSL, each with its own copy of the modules it joins (desk.exe holds the same).

## State

Begun 2026-12-21. Built for wasm32 by `tools/web.ps1 -Build`, checked by clippy for wasm32 and the computer alike; nothing builds it on GitHub yet. Seen in Edge by WebGPU: the world whole, its land, woods, grass and plants, sky and air; keys reach it (Space: up). Not tried: the mouse caught, a pad, the sound heard (its mixer runs), the settings kept (none changed). Left out: the live reload of files (`watch.rs`), dev mode, a lost card had again, threads, what writes files (reports, `--keep`, `--resume`).

**Next, for its frame rate: threads** (put off by the owner, 2026-12-21: in docs/backlog/03, "The Rust game in a page"). A nightly compiler (the standard library built again with atomics: `-Z build-std`, `+atomics,+bulk-memory`), the pool's threads started as Workers on the same memory (`std::thread::spawn` has none in a page), the page's own thread never waiting on a lock (a page may not: `Atomics.wait` is refused there), and the page cross-origin isolated (below).

**Deploying it on the test site** (written, not done; pushing waits for the owner):
1. *Built by GitHub*: a Rust stage in the site's Dockerfile (Rust 1.98.1, wasm32, wasm-bindgen-cli 0.2.130) doing what `tools/web.ps1 -Build` does, its `target/web` copied into the image beside `web/dist`. Some minutes a build unless `rust.yml`'s cache is shared; the image 43 MB larger. The VPS still only downloads it (`rebuild-image`).
2. *Served as a tool*: under `/tools/galaxy/`, its code under `/assets/tools/galaxy/` (`TOOL_CODE`), so the server's `guardTools` gives it to admins and the super admin alone; its line on the hub (`web/src/hub/tools.ts`, `ABOUT`; `hub.test.ts`).
3. *Its CSP*: `script-src 'self' 'wasm-unsafe-eval'` for that path alone (as `WORLDS_CSP` is had for `/tools/camera`): Chromium compiles no WebAssembly without it. With threads: `Cross-Origin-Embedder-Policy: require-corp` and `Cross-Origin-Opener-Policy: same-origin` on it, `worker-src 'self'`.
4. *Its weight*: Express sends `.wasm` as `application/wasm` already, but compresses nothing; gzip or brotli made at build (`site_bg.wasm.br`, 11 MB or less) and sent with `Content-Encoding`, or `application/wasm` added to CapRover's nginx gzip. `Cache-Control` as tools' code has it (`private, no-cache`: asked again, 304 when unchanged).
5. */legal*: what it keeps in the browser (`stargate-galaxy/settings.json`, `legal.test.ts`), and the Rust libraries it ships credited (wgpu, winit, egui, cpal, gilrs, nanomp3...).
6. WebGPU needs HTTPS, which the test site has.
