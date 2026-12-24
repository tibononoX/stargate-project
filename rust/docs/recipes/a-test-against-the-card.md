# A test against the card

For a rule: `world/tests/card.rs` has the whole way: the text joined, a compute entry that reads points and writes answers, both cards, the same points asked of the processor, how far apart on average and at most. Add the rule to it: [a rule of land](a-rule-of-land.md), step 4.

For a picture: `desk/tests/card.rs`. `common::view()` gives a view of today's if one is written out, else a bare slope; `common::card(vulkan)` a card, or none; `bench::picture` the picture. Compare it with another, never with a kept one: cards differ in the last bit.

1. Without a card, say so and pass: GitHub's machines have none worth testing.
2. Tell the mean and the most, and fail on both; let a few points in 10,000 pass if they lie at a cell's edge, and say why.
3. `cargo test --release`, or it is slow.
4. By `cargo test`, never its `.exe` by hand: cargo starts it under a name that stays (`tools/steady.cjs`), so that the graphics driver keeps its shaders once, not once a build.
