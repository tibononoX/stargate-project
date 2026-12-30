# Serving it, and keeping it from breaking

Part of [17. In the browser](../17-in-the-browser.md). Begun on 2026-12-23; pushed to `rebuild` on 2026-12-24, on the owner's word.

## The first push

The test site is built by GitHub from `rebuild`, and the Rust game has never been there: 978 commits of `rust-conversion` are on the owner's computer alone (2026-12-23). So the first push sends the whole game. **The repository is public** (the owner, 2026-12-23, who had made it private for a few minutes: "I switched it back to public, since it's not really an issue"), so its code can be read by anyone from then on. Only the owner says when. Looked at that day, reading only: `rust-conversion` and `rebuild` conflict in two pages of the docs; what is to be sent is some 17 MB, its largest file 1.3 MB; a search for addresses and keys found only a file that is on GitHub already. Before it: that search made again with more care, over the history too; both full checks (`npm run check`, the Rust workspace's tests).

## At Play in 3D's address, for admins

1. **Built by GitHub**, never on the VPS: a job of its own (`.github/workflows/ci.yml`, `galaxy`) by the same script as here (`rust/tools/web.mjs --threads --compressed`), run only when something the game is made from changed, else the last page taken again; the image takes its folder (`Dockerfile`). Its first run, 2026-12-24: the game compiled there in 2 min 14, then the script stopped at the list of licences, which asks for the libraries of every crate here: GitHub's machine had the page's alone and the script forbade the others' download. Mended, tried here with only the libraries GitHub's log names; the second run, the same day, went through: the page in 3 min 44, the image in one minute more. A build that fails leaves the test site as it was.
2. **Written, its tests too.** Kept for admins by what guards the tools already (`server/src/app.ts` `guardTools`): its code under `/assets/tools/galaxy/`. Its page at Play in 3D's address, `/tools/camera`, whose place it takes at once ([part 3](03-replacing-play-in-3d.md)).
3. **Written.** What the browser is allowed there (the CSP, for its address alone, as `/tools/camera` has one of its own today): `script-src 'self' 'wasm-unsafe-eval'`, without which Chromium compiles no WebAssembly. With threads: `worker-src 'self'`, and two headers, `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp`, on the page and on its Workers' file.
   A Worker made from text (`blob:`) is refused by it: ours is a file.
4. **Compressed**: Express compresses nothing. Brotli made as the page is built (`rust/tools/web.mjs --compressed`), sent with its `Content-Encoding` (`server/src/app.ts` `serveGalaxy`): the game is 4.4 MB in place of 68.9 (measured 2026-12-23, quality 9), and its clips 2.3 beside it.
5. **Asked again at each visit, not downloaded again**: tools' code has `private, no-cache`, answered "unchanged" while it is.
6. **/legal**: what it keeps in the browser (its settings; later what it made of a world), and the libraries it ships credited (wgpu, winit, egui, cpal, gilrs, nanomp3 and theirs). `legal.test.ts` fails without the first.
7. **HTTPS**, which WebGPU and shared memory ask for: the test site has it.

## Kept from breaking by the other sessions

Between 2026-12-21 and 2026-12-23 some 670 commits went by without it. What had broken it: ten errors, none of theirs (made while merging), once the world's making on a thread was given a page's way and the clocks were web_time's again. So it drifts slowly, and mostly by three habits: std's clock, a thread, a file.

- **A test that reads the code for them**, a second long, needing nothing for wasm32 (`rust/site/tests/page.rs`, `nothing_a_page_lacks_is_asked_for_by_what_it_runs`): it names the file and the word to use instead. **Built.**
- **The compile check for wasm32** (`cargo check --target wasm32-unknown-unknown --profile live -p site`): the browser session's, each time it catches up with `rust-conversion`, at least once a day it works. Not the other sessions', nor `merging`'s: it would be one more turn in a line that is long already.
- **On GitHub**, the job that builds four crates for wasm32 already (`.github/workflows/rust.yml`, `web`) builds `site` too, from the first push on.
- **What broke it on 2026-12-26**, after some 1,200 commits: things of the card asked to go from thread to thread. In a page with threads they stay with the thread that made them: whatever makes one beside the frame goes through `desk/src/laying.rs` (`beside`, `Laying`), never `pool.ask`; and what a view calls may not stand in `desk/src/driven/`, which the site's build leaves out. The test that reads the code sees neither: only the threaded build does (`rust/tools/web.mjs --threads`), to be run before each push.
- What it finds goes to who made it by a note, with the line to change; never held against a merge.
