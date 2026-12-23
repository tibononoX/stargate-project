# Serving it, and keeping it from breaking

Part of [17. In the browser](../17-in-the-browser.md). Begun on 2026-12-23; the push waits for the owner's word.

## The first push

The test site is built by GitHub from `rebuild`, and the Rust game has never been there: 978 commits of `rust-conversion` are on the owner's computer alone (2026-12-23). So the first push sends the whole game. **The repository is private since that day** (the owner), and the test site goes on working with it: its app on the VPS reads it by a key of its own. What a private one changes:

- **The image GitHub makes of the site can still be downloaded by anyone**, without signing in (tried that day): the built game would be in it, not its sources. Made private too, the VPS needs a name and a key to download it: the owner's to do, in GitHub and in CapRover.
- **GitHub's machines are counted by the minute** for a private one, Windows' twice: the Rust game's checks on Windows no longer run at each push (`.github/workflows/rust.yml`), and its page is built again only when `rust/` changed.
- **The live site's app** (`main`) has no key of its own among the repository's: whether it can still read it is to be seen before its next update.

Only the owner says when. Looked at that day, reading only: `rust-conversion` and `rebuild` conflict in two pages of the docs; what is to be sent is some 17 MB, its largest file 1.3 MB; a search for addresses and keys found only a file that is on GitHub already. Before it: that search made again with more care, over the history too; both full checks (`npm run check`, the Rust workspace's tests).

## At Play in 3D's address, for admins

1. **Built by GitHub**, never on the VPS: a Rust stage in the site's Dockerfile that does what `rust/tools/web.ps1 -Build` does, its folder copied into the image beside `web/dist`. The same versions as here (Rust, wasm32, wasm-bindgen 0.2.130); with threads, the pinned nightly for this stage alone.
2. **Kept for admins** by what guards the tools already (`server/src/app.ts` `guardTools`): its code under `/assets/tools/galaxy/`. Its page at Play in 3D's address, `/tools/camera`, whose place it takes at once ([part 3](03-replacing-play-in-3d.md)).
3. **What the browser is allowed there** (the CSP, for its address alone, as `/tools/camera` has one of its own today): `script-src 'self' 'wasm-unsafe-eval'`, without which Chromium compiles no WebAssembly. With threads: `worker-src 'self'`, and two headers, `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp`, on the page and on its Workers' file.
   A Worker made from text (`blob:`) is refused by it: ours is a file.
4. **Compressed**: Express compresses nothing. Brotli made as the image is built, sent with its `Content-Encoding`: sizes in [part 1](01-where-it-stands.md).
5. **Asked again at each visit, not downloaded again**: tools' code has `private, no-cache`, answered "unchanged" while it is.
6. **/legal**: what it keeps in the browser (its settings; later what it made of a world), and the libraries it ships credited (wgpu, winit, egui, cpal, gilrs, nanomp3 and theirs). `legal.test.ts` fails without the first.
7. **HTTPS**, which WebGPU and shared memory ask for: the test site has it.

## Kept from breaking by the other sessions

Between 2026-12-21 and 2026-12-23 some 670 commits went by without it. What had broken it: ten errors, none of theirs (made while merging), once the world's making on a thread was given a page's way and the clocks were web_time's again. So it drifts slowly, and mostly by three habits: std's clock, a thread, a file.

- **A test that reads the code for them**, a second long, needing nothing for wasm32 (`rust/site/tests/page.rs`, `nothing_a_page_lacks_is_asked_for_by_what_it_runs`): it names the file and the word to use instead. **Built.**
- **The compile check for wasm32** (`cargo check --target wasm32-unknown-unknown --profile live -p site`): the browser session's, each time it catches up with `rust-conversion`, at least once a day it works. Not the other sessions', nor `merging`'s: it would be one more turn in a line that is long already.
- **On GitHub**, the job that builds four crates for wasm32 already (`.github/workflows/rust.yml`, `web`) builds `site` too, from the first push on.
- What it finds goes to who made it by a note, with the line to change; never held against a merge.
