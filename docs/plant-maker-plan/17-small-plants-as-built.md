# 17. Small plants, as built

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). Slice 7 of [part 12](12-the-later-slices.md), built in the night of 2026-12-22, on the owner's go
for the night, relayed. What each plant is and what the research asked: [part 10](10-small-plants.md). Where it lives in the code:
rust/docs/systems/plants-made.md, a-worlds-numbers.md, where-things-stand.md, things-drawn.md.

## What there is now

- **Thirty-six forms** (forty-four since 2026-12-27: [part 27](27-many-more-flowers.md)) (`forms::flora::herbs`, one table, `RANGES`), each to be asked by name (`Herb::of`):
  - ferns and their like: vase, shuttlecock, tongue, oak fern, bracken, horsetail;
  - flowers: cup, daisy, globe, thistle, umbel, spire, bell, swords, tall herb;
  - low: creeper, rosette, moss, lichen, cushion, hummock;
  - big leaves: paddles, hearts;
  - like grass: tuft, tussock, cotton, feather;
  - in water or by it: reed, plume grass, clubs, mops, rushes, candles, pads, pencils, knees.
- **A world's own**: 22 kinds at most, by nine sorts of places (woods, meadow, dry, cold, desert, jungle, wet, salt, mangrove). Each place asks for
  **parts**, numbered as today's kinds that had them. Its first two are always there; the rest come in the world's own order. Of 24 worlds, 18 have
  land plants; of these 4 have bracken, 7 a tall herb, 4 feather grass, 18 a tussock.
- **Placed** (`herbPlaces.wgsl`): today's rules say which part a cell holds, the world's block which kind takes it on that cover.
- **Drawn** by the programs of a world's own kinds; fronds, leaves and heads one card each, cut by the kind's numbers in `herbs.wgsl`; what stands
  in closed beds by its middle level. Its flowers open and seed in their time; what falls, falls; what stands dead stands in its straw.
- **Cost**: 0.19 ms a kind to make; 1,500 triangles at most whole, 720 at the middle level. On the card: some 1 ms in a meadow ([part 22](22-what-it-costs.md)).

Counted as the game lists them, on the mean of three places a cover (before the last change to which kinds a world has, which moved some of them):

| World 3000 | A hectare | | World 66 | A hectare |
|---|---|---|---|---|
| woods: daisy, umbel, moss, oak fern | 199, 64, 60, 31 | | jungle, vase | 272 |
| meadows: daisy, umbel, creeper, bell | 371, 74, 73, 50 | | savanna, tussock | 236 |
| savanna: tussock, umbel, thistle | 238, 99, 87 | | savanna, globe | 88 |
| tundra: cushion, lichen, cotton | 90, 50, 32 | | | |
| temperate rainforest, oak fern | 263 | | | |

## What differs from part 10

- **22 at most, not 24**: they are today's 22 numbers. The things' word has six bits, one number is free, and slice 8 may need it.
- **Colours past their pictures** (250 m) are not in the ground yet, as for the bushes: a meadow in flower seen from the air is its grass.
- **Today's things' programs stay**: they still draw the stump, the driftwood, the termite mound and, on a world held to today's, all of it.
- **Not tested**: how their pictures meet the ground's paint; the kinds of eight worlds are not kept in a file.
- The Rust's own kinds move with any change of the table: nothing holds a world to the kinds it has now.

## Found on the way

- **The world's leaf tint was laid twice** over every plant of the world's own (`u_leaves`, meant for today's green models): on a red world bushes
  came out neon. Off now, near and far, the bushes' too.
- **Reed beds drawn by nothing** between 36 and 28 pixels across (BUGS.md): model and picture now meet at one number a kind.
- **Seed heads near the eye** were single flat triangles as wide as a whole panicle: slender near, their whole outline by 16 m, where their pictures
  take over (`blade_corners.wgsl` `headNear_`; a commit of its own). Since 2026-12-24 each is cut out of its triangle by its form instead
  ([part 15](15-tall-grass.md), "Heads near the eye").
- A leaf that widens along its card bends its rib at each step: a paddle is two halves along the rib.
