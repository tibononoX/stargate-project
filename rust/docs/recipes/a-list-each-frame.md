# Numbers that change each frame

**One or a few** (a light's way, a time): a field of `Frame` ([a number](a-number.md)); `Scene::look` writes that block whole when the eye moves (a view of today's); over a whole world `Scene::told` does, from the `Moment` ([a moment](../systems/a-moment.md)). What tells it comes in the `Packet`.

**A list** (2,000 floats, trunks, lights), as the pieces are done:

1. Who knows it? The game: a field of `Packet`, a slice of plain values that lives in its own arena. The renderer alone can work it out from the packet: in `moved` (`draw/src/scene.rs`).
2. On the processor: `arena.list(n, |k| ...)`. Long sums: `Pool::each`, on the frame's own thread and the pool's. Never `Pool::ask` for it: that asks for memory, and answers later.
3. In the shader: `@group(3) @binding(<free>) var<storage, read> things: array<vec4f>;` in `draw/shaders/bound.wgsl`: group 3 is a program's own, and a program that does not read it does not bind it. Groups 0 to 2 only for what nearly all read.
4. On the card: a buffer made once, as long as it can ever be, in `Data::new` under the shader's name (`buffers`). Its length in use goes in a field of `Frame`.
5. Each frame: `queue.put` (`draw::writes`: never `write_buffer`, a test says so) in `Scene::look` (and in `Scene::told`, for a whole world), from the arena's list, only when it changed. `look` returns at once when the eye has not moved: a list that changes by itself is to be written before that line. It empties the arena as it starts.
6. `cargo test --release -p desk --test memory`: the frame still asks for no memory.

Not: a list made anew each frame with `vec!`, a fifth group, a static.
