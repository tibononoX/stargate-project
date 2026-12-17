# A number, a table

**One number of a rule or a ground**: a `const` in its module, changed in the running program ([a shader module](a-shader-module.md)).

**A table** (a ground's tones, its bumps): `const NAME: array<vec4f, 12> = array<vec4f, 12>(...);` outside any function, in its module. It is moved to a block by itself: its values changed are on the screen at once, no program made again. Its length changed: build again.

**A number of the world** (its radius `R_`, its kit `kit_`, its craters' rate in `craterRule_`): a field of `World_` in `world/rules/world.wgsl`. Both sides have it. It is filled by who makes the world; until phase 2, by what today's game gave (`World_.bin`), so a field can only be added there once that gives it.

**A number of the frame** (the eye, the sun's way, what a key or a slider sets): a field of `Frame`, told by the `Packet`, in `draw/shaders/made/blocks.wgsl`, filled in `draw/src/scene.rs`. Rust's struct is made from the shader's own: no place to count.

Never a world's own number in a shader's text: each world would be a program of its own.
