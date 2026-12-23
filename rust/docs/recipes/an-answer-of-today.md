# An answer of today's

Before a rule is moved to Rust: what today's says, written down.

1. In `tools/today/answers/`: the facts of a seed in `facts.ts`, a map's lists in `maps.ts`, what one stands on in `samples.ts`, a rule alone in `rules.ts`. Numbers to `out.raw` (as the machine holds them), the rest to `out.lines` (a line an answer).
2. Ask with numbers as the Rust will have them: if it takes 32 bits, round the question first (`Math.fround`), so that both are asked the same thing.
3. From the root: `npx tsx --conditions=development rust/tools/today/answers/main.ts`. It refuses if the game's rules are not those of `COMMIT`.
4. A Rust test that reads `rust/answers/`, and a few kept beside it in git for where that is not (`world/tests/today.rs` does both). Its tolerance beside it, with its reason.
5. When it fails: the first point apart is told by its number. Find why before the tolerance is touched.
