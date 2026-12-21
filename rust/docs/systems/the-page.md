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

The page downloads 43 MB (the game 38.5 MB, 11 MB gzipped; the clips 2.3 MB). The world is made on the page's one thread before the first frame, a minute or so, the page held meanwhile.

## State

Begun 2026-12-21. Built for wasm32 by `tools/web.ps1 -Build`, checked by clippy for wasm32 and the computer alike; nothing builds it on GitHub yet. The world is drawn in Chrome by WebGPU, its land, sky and air. Left out: the live reload of files (`watch.rs`), dev mode, a lost card had again, threads, what writes files (reports, `--keep`, `--resume`).
