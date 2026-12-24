# A pass

1. Its shaders: `draw/shaders/pass/<name>.wgsl`, with `@fragment fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f` (and `@vertex fn corners`, unless `pass/window` does: one triangle over all), or a compute entry. `pass/show.wgsl` is the shortest to look at.
2. Its program: a row in `draw/shaders/programs.txt`: `draw <name> pass/window pass/<name>` (a compute entry: `run <name> pass/<name>.<entry>`, as `sort` has), and `world` or `tile` after it if it is made once a kind, `a=b` if module `b` stands in `a`'s place in it alone.
3. What it reads of other passes: bound in group 3, at a place free: in `draw/shaders/bound.wgsl` if several read it, else in its own file, as `pass/show.wgsl` does; its name in `made_by_a_pass` (`draw/src/list.rs`).
4. What it makes, if new: a line in `Res`, its format in `pictures::made` and its place in `PICTURES` (`draw/src/pictures.rs`).
5. Its line in `FRAME` (`draw/src/list.rs`), where it goes: its programs, what it reads, what it draws into, begun anew or gone on with, its depth, when it runs ([the list's page](../systems/frame-list.md)). If it stands between two others, the next one now reads what yours makes: its binding's name and its line too.
   No pass blends: it reads the picture before and writes another; alike, they may share memory with one long done.
   A change to the look (darker corners, a tone) goes after `View`: what is compared with today's game stays `View`, so the pass runs `Shown`: step 8 then only says that `View` did not move; look at it in the window, where P tells its time.
6. If it draws other than a triangle over the window: an arm in `Scene::drawn` (`draw/src/frame.rs`). If it meets the depth or the marks in a way of its own: an arm in `deep` (`draw/src/programs.rs`).
7. `cargo test --release -p draw`: the list's tests say what it reads and does not tell, or reads too soon.
8. Look and time, both cards: `cargo run --release -p desk -- 1km --shot=out/1km.rgba --time=200`, then with `--vulkan`. `node tools/today/compare.mjs 1km` says how far from today's game.
9. `cargo run -p tools -- docs` makes [the list's page](../made/frame.md) again; the figure goes in [the frame list](../systems/frame-list.md), "Cost"; the pass, in MAP's "A frame" and under its system's "Owns".
