# Moving a rule of today's to Rust

The TypeScript at `COMMIT` (`tools/today/answers/main.ts`) is the truth. It is moved as it is, not bettered: a difference would hide a fault.

**Where**: `packages/shared/src/<file>.ts` goes to `rules/src/<file>.rs`; `web/src/tuner/camera/<file>.ts`, the processor's 64-bit part, to `world/src/<file>.rs` (the map's in `world/src/map/`). What the card works out too is a rule in WGSL:
[a rule of land](a-rule-of-land.md). A file over 800 lines is cut in a folder of its own name. Not moved: words for people, checks of what a form sends (zod), what only the 2D game, the site or an editor reads: look for who uses it.

**Names**, so that two who work apart fit together: a function's is its own in snake_case (`gateTemperature` is gate_temperature, of the module environment), its arguments in their order, what is not a plain number by reference. A type keeps its name, its fields in snake_case.
A union of words is an `enum`; what may be missing an `Option`; a long list of numbers a `Vec` of the same width (`Float32Array`: `Vec<f32>`, and what is stored in one is rounded to 32 bits at that very moment, `as f32`).
Every type that answers tell derives `Serialize`, with `#[serde(rename_all = "camelCase")]`, its enums renamed to today's words: the tests compare by name.

**Sums**: 64 bits throughout. `base::sums` for every sine, exponential, logarithm; `sums::power` for `Math.pow` and `**`, `sums::length` for `Math.hypot` (`pow` and `hypot` there are libm's, a last place off in many: enough where nothing is rounded after); `sums::round`, `fixed`, `precise` for `Math.round`, `toFixed`, `toPrecision`. `x ** 2` is `power(x, 2.0)`. Never `f64::sin` nor `mul_add`. The order of sums and products is kept as written: another order is another last bit.
`Math.imul`, `>>>`, `| 0`: wrapping whole numbers. `Array.sort` is stable, as `sort_by` with `total_cmp`; `Math.max` of nothing is minus infinity. Draws are taken in the same order, those thrown away too (`Stream`).

**Not as today's**: no global, no cache in a module (what was kept there is an argument, or worked out by who calls); no closure handed back where a struct with a method does; no text built to be a key.

**Held**: a test beside (`rules/tests/`, `world/tests/`), that reads `rust/answers/` by the crate `today` (`today::lines`, `differs`, `list`, `lists`), says the first names that differ, and passes with a word where the answers are not there. `LAST_PLACES` first. Where a sum's last place
is blown up by what follows, find where, and give that name its own tolerance with the reason beside it. An answer missing: [one more](an-answer-of-today.md).
A few seeds are kept in git under `tests/given/` so that GitHub holds it too.

**Kept to**: 800 lines a file, 100 a function (cut a long one by its steps, state in a struct), 8 arguments; a line of why only where a number would look like a mistake: today's long comments stay in the TypeScript and in its docs. Then its page, its row in MAP.
