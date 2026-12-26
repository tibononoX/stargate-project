# A number, a table

**One number of a rule or a ground**: a `const` in its module, changed in the running program ([a shader module](a-shader-module.md)).

**A table** (a ground's tones, its bumps): `const NAME: array<vec4f, 12> = array<vec4f, 12>(...);` outside any function, in its module. It is moved to a block by itself: its values changed are on the screen at once, no program made again. Its length changed: build again.

**A number of the world** (its radius `R_`, its kit `kit_`, its craters' rate in `craterRule_`): a field of `World_` in `world/rules/world.wgsl`. Both sides have it. It is filled in `numbers::with` ([a world's numbers](../systems/a-worlds-numbers.md)): the compiler asks for it there.
   Put it in a hole (a lone number after another lone one, before a row of four) or at the struct's end, never between: what was written from today's game is read by place. There it is 0 (`as_far`), in the views, in `world/tests/given/` and in the answers: so let 0 mean "as today", and today's tests still hold;
   `the_numbers_of_a_world_are_as_they_were` then fails till it is kept again (`STARGATE_KEEP=1`). `the_card_answers_as_the_processor` reads those same files: give it a value there, or it tries nothing.

**A number of the frame** (the eye, the sun's way, what a key or a slider sets): a field of `Frame`, told by the `Packet`, in `world/rules/made/blocks.wgsl`, filled in `draw/src/scene.rs`. That file is written by `modules.mjs`: once touched by hand, that script is not run again (phase 3 takes the block out of `made/`). Then `node tools/today/cards.mjs`, which lays every view out again.
   A key: `Running::pressed` sets a field of `Running`, given to the `Packet` in `Running::draw`, written into the block in `Scene::look`. Rust's struct is made from the shader's own: no place to count.
   **Over a whole world** (`--world`) `Scene::look` is never called: the block is filled by `Over::at` ([a moment](../systems/a-moment.md): give the number in `Under` or `Light`, `world/src/moment/`) and written by `Scene::told` (`draw/src/whole.rs`). A number changed in `scene.rs` alone shows in a view of today's and not there.

Never a world's own number in a shader's text: each world would be a program of its own.
