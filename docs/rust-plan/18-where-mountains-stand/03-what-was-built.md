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

## Belts, each its own

**A2, done on 2026-12-23.** `rust/world/src/map/belts.rs` (what a belt is, its numbers), `edges.rs` (what an edge makes of a place), and the same on the
card, `rust/world/rules/tileBelts.wgsl`. How it works: [plates and sea](../../../rust/docs/systems/plates-and-sea.md).

- **Its numbers**: each pair of plates draws an age, a height, a width, how flat and how wide the high land behind it is, and which plate rides over. They
  are drawn again, plate by plate, until no two belts of the world are alike (as wide and as high, to a tenth) and there are a young one, a worn one, a
  wide plateau and a narrow one.
- **Across it**: a plain bent down before it, foothills, the crest, ranges and basins behind, the rim of its high land.
- **Along it**: knots and saddles by how far one is along the edge, never by a noise's level line, so nothing closes into a ring.
- **Where three plates meet**, each two of them make so much of the land, with no step where one edge takes over.
- **A world's highest** is now 0.8 of what its gravity lets stand on every world of plates; a worn world's was 0.35, all its belts worn with it.

| The seventeen worlds, at the map's scale | Before | After | Aimed at | The Earth |
|---|---|---|---|---|
| Rugged land, the middle one | 9.1 % | 12.7 % | 12 to 28 | 23.1 |
| Slopes one way, the middle one | 0.87 | 0.70 | 0.5 to 0.75 | 0.61 |
| Rugged land over 1,000 km from the sea | 2.3 % | 9.2 % | (A3's) | 24.6 |
| Low plains | 13.7 % | 14.6 % | (A4's) | 25.9 |
| Land over 1,500 m | 4.6 % | 5.6 % | | 10.1 |
| Alike belts, on the five worlds tried | - | none | none | |

**Not reached on every world**: eight of the seventeen are still under 12 % (3000 and 1 have 9.6, 15 has 9.2, 14 has 2.9; 8, 12, 53 and 16 have 11 to 12). A3's old belts add
to them. The map's land and the squares' are the same to 0.1 m on three worlds (6,000 places each).

**Left as it was**: how fast rivers wear rock and how steep they run still take a whole world as young or worn (`wear_of`, `ks_of`), not each belt; step A5 redoes both.

**What moved**: the land, the climate, the woods and the gate of every world of plates. A world without plates has the same map to the bit.

## Old belts

**A3, done on 2026-12-23.** In place of a noise's level lines (`worn`), a second, older set of plates (`Belts::olds`, `edges::Place::old`; the seeds' stream 2025):
some eleven on a world as big as the Earth. Where two of them had come together, two times in three, a low worn belt is left across the continents, broken along
its length, cut off at today's coasts. Behind a live collision, 350 to 2,700 km from it and roughly along it, an old belt is raised again, basins beside it.

| The seventeen worlds, at the map's scale | First | After A2 | After A3 | Aimed at | The Earth |
|---|---|---|---|---|---|
| Rugged land, the middle one | 9.1 % | 12.7 % | 15.6 % | 12 to 28 | 23.1 |
| Rugged land over 1,000 km from the sea | 2.3 % | 9.2 % | 11.1 % | 8 to 25 | 24.6 |
| Slopes one way | 0.87 | 0.70 | 0.71 | 0.5 to 0.75 | 0.61 |
| Low plains | 13.7 % | 14.6 % | 14.0 % | (A4's) | 25.9 |
| Peaks 500 m over their saddle, a million km² | 0.17 | 0.30 | 0.36 | | 0.55 |

The old belts themselves, on the sketch the rule was drawn from (the same numbers): 81 on the seventeen worlds, none closed on itself; 65 are 1,000 km long and more
(the rest are cut short by coasts), 57 three times as long as wide and more.

**Not reached on every world**: world 14 has 3.2 % of rugged land, 15 has 9.3, 16 has 11.9. Worlds 3000, 114 and 1 have more of it far from the sea than aimed at (29 to
38 %): their continents are the largest. World 14 is the coldest
(-10 °C at its sea, its land's mean): its glaciers wear its ranges down to their snow line (`stands::ice_cap`), so they stand some 800 m high.

**What moved**: the land, the climate, the woods and the gate of every world of plates, once more. Everything else has the same map to the bit.
