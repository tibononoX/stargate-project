# A shader module, a kind, a program

**A module**: a WGSL file in `draw/shaders/` (or in `world/rules/` if the processor runs it too). First line: `//! uses: a, b`, the modules it reads, by their path from there, its ending left out. Names are one space: a name told twice among what one program reaches
stops the build. Then add it to its system's page, under "Owns".

**A kind** (a world with no air, a tile with no sea): write the module that stands in the other's place, with the same functions, and say so in `draw/shaders/programs.txt`: `world airless made/airFar=no_air`. `every` is for all programs. No `if` on what a whole world has or
lacks where the code behind is long: a kind.

**A program**: a row of `programs.txt` ([a pass](a-pass.md)).

**What draws into the scene** asks what light falls there, never the lights' own numbers ([the light that falls](../systems/the-light-that-falls.md)), works out what it gives back and ends in `dithered(asSeen(light))`: right whichever way the light is given to the screen ([the light shown](../systems/the-light-shown.md)). Nothing is added after it.

**While working**: `cargo run --release -p desk -- 1km --vulkan`, and save: it is on the screen as soon as it is made; a fault is told with its module and line, and the picture stays. Not by itself: a new binding or a change to a block (build again).

**Slow to compile?** `--weigh=<program>` tells what each function costs. Cut by kind, or move its work to a pass of its own. Never a table in a function (`var t = array<...>(...)` read by an index): `const`, outside, which is then read from a block.

**What does a part of it cost?** Take it out and time the view, several ways from one start of the game: `--tries` ([benches and pictures](../systems/benches-and-pictures.md)). Read alone, a shader misleads.

**Held by** `cargo build -p draw` (each text checked whole), `cargo test -p make`.

**A trap**: `fract(sin(n) * 43758.5453)` can come out a hair under nought on the card, which rounds its two halves apart, and any noise made of it with it. `pow`, `sqrt` or `log` of it is then no number, and takes with it all the light it is added to (the northern lights had holes in stripes, 2026-12-31): cube it by a product, or take its `abs`.
