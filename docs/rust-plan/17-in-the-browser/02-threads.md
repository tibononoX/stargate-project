# Threads in a page: what they need, and what to do without them

Part of [17. In the browser](../17-in-the-browser.md). **Read** in the code and in the libraries' own text on 2026-12-23, unless it says measured ([part 1](01-where-it-stands.md)). The jobs' threads are written (below, "How it is written"), not built yet.

On a computer the game makes its world on its other threads: 6 while one plays, 14 behind a loading screen. In a page it has none: every job is done by the page's one thread, 6 ms a frame.

## What a page needs to have them

| Need | How it stands |
|---|---|
| **Rust's own library built again for shared memory** (`-Z build-std`, `+atomics`) | Only the nightly compiler does it. No date is given for the stable one |
| **A nightly compiler, pinned to a date**, beside today's 1.98.1, for the page alone | **There since 2026-12-23** (the owner: "yes, install it for the browser version only"): nightly-2026-12-20 (1.103.0), 670 MB, in a folder of its own, F:\devWeb\stargate-build\browser\rustup, found by `RUSTUP_HOME` alone. The desktop game, its tests and the other sessions keep 1.98.1: it would bring them nothing they lack, but perhaps shorter builds (not measured) |
| **One memory for all threads**, told to the linker | Since 2026 it must be asked for by name (`--shared-memory --import-memory --max-memory=…` and five exports): left out, the build passes and has no threads \[W1\]. So a check of the made file goes with the build |
| **Each thread a Worker of the browser** on that memory | `std::thread::spawn` has none to give. A short piece of our own, or one of two small libraries (`wasm_safe_thread`, MIT or Apache \[W2\]; `wasm-bindgen-spawn` \[W3\]) |
| **The page apart from all others** (two headers) | `serve.mjs` sends them already; the test site would for that one path |

## What the game must change for it

1. **The page's thread may never wait on a lock**: the browser refuses it, and the game would stop there. Ours are few and short: the pool's own (`base/src/jobs.rs`), the squares' (`world/src/tiles/`), the reports'. In a page the frame's thread tries again in place of waiting.
2. **The card belongs to one thread.** On a computer any thread may speak to it; WebGPU's objects stay with the thread that made them, and the compiler then refuses to build what sends them away. Three things do:
   - the shaders asked for in jobs (`draw/src/programs.rs`): in a page, asked for by the frame's thread, which costs it little: the browser compiles them in a process of its own;
   - a world beside made whole (`desk/src/ahead.rs`, some 400 MB of the card's asked for in a job): in a page, a little each frame;
   - the world's making (`desk/src/coming.rs`), sums and card together: its sums to a Worker, its card's part to the frame's thread.
3. **What waits by sleeping** (`open::rest`): the loading screen's frames go on in its place.
4. **The sound** then has a thread of its own as well: cpal has it for such a build alone (`audioworklet`).

**The game whole in a Worker** (its frame too, on a canvas handed over) would let it wait on locks, and a long frame would not hold the page. It costs more: the window's library (winit) knows only the page's thread, so every key and mouse move would be handed over by us.
Not first: looked at again if the first way still holds the page.

## What they bring, measured

A small page of ours, built by the second compiler, 2026-12-23, in Edge, 16 threads at once, other sessions at work beside: 256 jobs of sums and some memory, the same answer each time.

| Done by | Time | As fast as alone |
|---|---|---|
| The page's own thread | 8.2 s | 1 |
| 6 Workers | 1.6 s | 5.0 |
| 14 Workers | 1.1 s | 7.2 |

The Workers are up in some 30 ms. The page's thread was still held 265 to 306 ms once while they worked, though it had nothing to do: why is not known yet, and it is to be found before frames depend on it.

## How it is written

On the branch `claude/browser-threads`, 2026-12-23, built and run that day ([what it gave](01-where-it-stands.md)):

- **A pool whose threads another starts** (`Pool::lives`, `base/src/jobs.rs`): what each does from start to end is handed over, and lived by a Worker (`site/page/hand.js`, `site::live`). On a computer the pool starts them itself, as before.
- **Fewer than on a computer** (`Pool::in_a_page`): a twentieth of its threads left free, one at least, and one for the page, as a browser's cannot give way to all else as a computer's do; of 16, 6 at work always and 8 more as the shaders being compiled, 8 at a time, leave them the room, one for one (all 8 slept till the last shader was in, some 25 s for one or two of them: 2026-12-23) (a quarter was left free until the owner found it too much, 2026-12-23).
- **Memory of each thread's own** (`rust/site/src/memory.rs`): the standard library has one lock for all of a page's, and who waits for it spins.
- **The locks the page's own thread may take** (`base::held`): tried again and again there, waited for everywhere else. They are seven: the jobs' answers and rooms, their times told, the reports' facts, two kinds of squares of land.
- **What holds the card's things** (`desk::card::beside`): a world left let go of, a world beside made whole. In a page, done by the frame's thread at once: some 66 ms in a frame, to be spread over several.
- **Not yet**: the world's making on a thread of its own, with the loading screen drawn meanwhile (`desk/src/coming.rs`); a job that fails stops its Worker, and the game with it.

## If they are not had

- **Workers that share nothing**, by today's compiler: each makes the same world from its seed and answers tiles as plain numbers. Fits the jobs that take the most time (tiles of trees, stones and specks, the land's squares), which need the world and a place, and answer a list. Costs: the world once more in memory for each, and its making in each.
- **Work kept from one visit to the next**, with or without threads: what stands on each tile is most of a first load. On a computer it is kept on disk (`desk/src/stood.rs`), and the load's work falls from 128 s of the threads' time to 29. A browser has a place for it too (its own private files).

## Sources

- \[W1\] [Building Threaded Wasm in 2026](https://garrett-build.pages.dev/posts/silent-regressions-wasm-threads) (one author, May 2026; to be checked by our own build)
- \[W2\] [wasm_safe_thread](https://docs.rs/crate/wasm_safe_thread/0.1.1/source/README.md)
- \[W3\] [wasm-bindgen-spawn](https://docs.rs/crate/wasm-bindgen-spawn/latest)
- cpal 0.18.2's and wgpu 31.0.1's own text, as this build has them.
