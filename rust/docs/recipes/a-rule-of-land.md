# A rule of land

A height, a slope, a share: what both the card and the processor must answer alike.

1. Write it in a module of `world/rules/`, in WGSL: plain functions, all they need in their arguments or in `world_` and `lattices`. No `sin`, `exp`, `pow`, `log` of the card's: `sin_`, `cos_`, `exp_`, `pow_`, `log_`, `atan2_`, `acos_`, `asin_` of `sums`. No `fma`, no derivative.
   Its first line names the modules it uses: `//! uses: hash, sums`.
2. If the processor is to ask for it: a function in `world/rules/land.wgsl` that takes everything told, and a line for it in `land_given/build.rs` (`Entry`: its name, and its arguments that are the same for the eight points at once).
3. Build: `cargo build -p world`. What the generator does not know, it says, with the place.
4. Hold it:
   - in `world/tests/common/mod.rs`, add it to `Answers`, `one` and `eights`; in `world/tests/card.rs`, to `ENTRY` and, with how far apart the two may be, to `APART`;
   - if it is today's, in `tools/today/answers/rules.ts` and `world/tests/today.rs`: [an answer of today](an-answer-of-today.md).
5. `cargo test --release -p world`. Then, for its speed: `cargo test --release -p world how_long -- --nocapture`.
6. Does it change what today's land is? [Leaving today's game](leaving-todays-game.md).
7. `cargo run -p tools -- docs`, then the page that owns the module put right, and its door: `docs --check` says what is missing.

A new lattice: its size and its turn after the last in `relief.wgsl` (`R_ALL_`, `SIZE_ALL_`), one more place in `Lattices`, and in what fills it.
