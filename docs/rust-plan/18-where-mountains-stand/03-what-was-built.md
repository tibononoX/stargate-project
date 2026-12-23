# 18, part 03: what was built, step by step

Part of [18. Where mountains stand](../18-where-mountains-stand.md). Each step of option A done: what it is in the code, its figures before and
after by the same script, on the same seventeen worlds.

## The measure

**A1, done on 2026-12-23.** `rust/world/examples/heights.rs` asks the game's own code for its worlds' maps, the first level's tiles and windows of the
ground, and writes them down, no game opened; `scripts/mountains/` measures them beside the Earth's (its heights brought by `scripts/earth/fetch.mjs`) and
prints the tables of [2.16](../../terrain/2.16-our-mountains-measured.md). From `rust/`, in a turn (docs/WORKFLOW.md):

```
cargo build --profile live -p world --example heights
node ../scripts/mountains/measure.mjs --program=<its heights.exe> --out=<a folder>
```

2 min 54 s for the seventeen worlds and the four windows of ground (a busy machine). It gives the research's figures again, but for one: at 28 km
[2.16](../../terrain/2.16-our-mountains-measured.md) had read world 3000 through a wider window (182 km) than the Earth (139 km). Through the same
one its rugged land there is 10.0 %, not 18.5, its low plains 9.2 %, not 6.
