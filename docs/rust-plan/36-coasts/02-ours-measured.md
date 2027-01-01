# 2. Ours, measured

Part of [the coasts' plan](../36-coasts.md), **a proposal, nothing built**. Measured on 2027-01-01 with the tool the mountains were measured with (`rust/world/examples/heights`, its `ground`: the land's height over the sea as a pixel so wide sees it), on the game as it was at 12:30 that day (rust-conversion at c84f1b633, before the shore's tickets 307 and 308 were mended). No game opened, nothing timed. Marks: [part 12](12-choices-risks-sources.md#marks).

## How

- **Eleven coast places on three worlds**: 3000 (radius 7,589 km, pull 1.14, 46 % land), 2 (5,159 km, 0.80, 38 %), 20 (6,711 km, 0.97, 29 %). Drawn by a seeded lot among each world's coast cells between 60° south and north, 1,500 km apart at the least: none chosen by eye.
- **Four windows a place**, each 401 points a side, each centred on the shore the wider one found: 1,000 km across at 2.5 km a point, 40 km at 100 m, 4 km at 10 m, 800 m at 2 m.
- **Measured in each**: the sea level's line and its length by rulers of 1 to 32 points (so how crooked it is, D: 1 a straight line); for each point of the shore the highest land within 5, 10 and 20 points and the steepest slope near; islets; sea shut in by land.
- **Not measured**: the sea's bed (under the sea the tool gives one flat value, not the floor); what is painted (sand or not); anything a player sees. **Eleven places are a first look, not a count of a world.**
- The scripts are outside the repository (`F:/devWeb/stargate-build/high-intensity/coasts/`); they go in as `scripts/coasts/` with step CO1, to be run again after each step.

## Place by place

Land: the highest within that far of a shore point, median and ninth tenth. Slope: the steepest within 100 m, at 10 m a point. Line: its length in the window 4 km across, islets and shut-in water left out (4 to 5.7 km is a straight line). D: by rulers of 2.5 to 80 km, then 10 to 320 m.

| World, place (lat, lon) | Land within 1 km | within 100 m | Slope | Line | D far, near | What it is |
|---|---|---|---|---|---|---|
| 3000 (-19.53, 91.86) | 29; 58 m | 5; 7 m | 8°; 16° | 5.2 km | 1.38; 1.03 | Low ground, a flat top at 2 m (the sand) |
| 3000 (26.49, 46.13) | 32; 36 | 6; 7 | 13°; 17° | 4.4 | 1.07; 1.03 | The same |
| 3000 (4.50, 18.85) | 26; 68 | 14; 16 | 11°; 12° | 4.6 | 1.34; 1.00 | An even bank, 7 m at 50 m, dead straight |
| 3000 (21.12, -89.69) | 43; 61 | 8; 12 | 20°; 28° | 4.3 | 1.39; 1.01 | Low ground, the sand's top, a steeper rise behind |
| 3000 (26.15, -148.31) | 57; 703 | 11; 21 | 30°; 46° | 11.8 | 1.02; 1.29 | Rough low rock 5 to 10 m high, inlets, mountains behind |
| 2 (0.49, -138.83) | 15; 37 | 3; 6 | 8°; 12° | 9.5 | 1.11; 1.07 | Low ground, the sand's top |
| 2 (52.47, 58.72) | 358; 397 | 15; 24 | 16°; 22° | 5.6 | 1.04; 1.08 | **A mountain's side into the sea**: 31° over its first km |
| 2 (-50.20, -173.44) | 26; 38 | 7; 15 | 20°; 36° | 10.7 | 1.05; 1.28 | A beach under 2 m with low rock behind, islets |
| 20 (-31.54, 64.30) | 32; 57 | 22; 30 | 43°; 50° | 4.5 | 1.06; 1.01 | Lumpy hills 20 to 40 m high right at the water, pits between |
| 20 (24.56, 86.81) | 4; 15 | 2; 3 | 7°; 11° | 26.3 | 1.14; 1.24 | **A plain awash**: nothing over 7 m in 4 km, 123 islets, a maze of water |
| 20 (39.17, 172.78) | 115; 242 | 20; 23 | 16°; 19° | 4.4 | 1.00; 1.01 | A hillside into the sea, dead straight |

## All eleven together

| | 50 m from the water | 100 m | 200 m | 500 m | 1 km | 2 km |
|---|---|---|---|---|---|---|
| Highest land within, median | 3.0 m | 5.7 | 7.0 | 12 | 18 | 29 |
| Ninth tenth | 17 m | 22 | 31 | 48 | 72 | 116 |

- **How crooked**, the main line, median of the places: **1.07** by rulers of 2.5 to 80 km (1.00 to 1.39), **1.07** by 100 m to 3.2 km, **1.03** by 10 to 320 m, **1.02** by 2 to 64 m. Real coasts: 1.02 (South Africa's) to 1.52 (Norway's), Great Britain's west 1.25 ([part 3](03-what-decides-a-coast.md)).
- **World 3000 is crooked from afar by water shut in**: three of its five places give 1.34 to 1.39, with 130 to 280 islets and 360 to 620 pieces of shut-in sea in a window of 1,000 km. The other two worlds: 1.00 to 1.14.
- **From a cove's size down the line is straight** at eight places in eleven (1.00 to 1.08); crooked (1.24 to 1.29) only on the rough rock and the plain awash.
- **Five places in eleven have land at 2.1 to 2.5 m at 50 m from the water**: the sand shore's flat top, as its page says of half of all coasts.

## What it says

1. **Our first idea was half wrong.** Our coasts are not one coast: the land that meets the sea is a plain awash, low ground, lumpy hills, rough rock or a mountain's side, by what the map made there. A mountain's side going into the sea at 31° is a true kind of coast, and we have it.
2. **But the sea has shaped none of them**, the sand apart. There is no wall the sea cut, no platform at its foot, no bay and headland. A steep shore is the land's own slope, as steep as the land behind it and no steeper; the straight ones are dead straight.
3. **The land is low by the water**: 6 m at 100 m and 18 m at 1 km at the median. On the Earth half of all coasts are backed by a cliff [part 3]; ours has its few high shores where mountains happen to stand, not where rock and waves would make them.
4. **Between 10 m and 1 km nothing shapes the line**: no cove, no point. That is the size of the headlands' step, CO4.

## Seen beside it, for whoever holds the shore

As the game was at 12:30; tickets 307 and 308 (teeth on steep coasts) were mended later that day and may be these. Not looked at in the game.

- **A rim or a spike at the water's edge**, 7 to 9 m high and one or two points (2 to 4 m) wide, the land behind it lower: world 2 at (-50.2051, -173.4425), where it stands before a beach's flat top; world 3000 at (26.1496, -148.3100), along most of the shore. Slopes of 60 to 72° there, on a fifth of all shore points at 2 m.
- **Pits with flat floors at 2.3 m**, the sand's own level, between lumps of hill 20 m high with sides of 45 to 56°: world 20 at (-31.5436, 64.3018).
- **A trench 6 m deep and 6 m wide** through ground 8 m high by the shore: world 3000 at (-19.5348, 91.8568). A stream's bed, by a guess.
- **Land at or under the sea's level behind the shore**, not joined to the sea: in windows of 4 km, 0 to 92 pieces (median 6).

## What it changes in the plan

- **Cliffs by the cut alone would be low on our land** [sum]: the land stands some 12 m at 500 m from the water, 25 m at 1 km, 38 m at 2 km at the median place, and about twice that at the high ones. Chalk cut back 0.6 to 1.8 km would stand 25 to 40 m; sandstone cut 180 to 600 m, 7 to 12 m. Étretat's 75 to 105 m needs more: the hills kept up to the cliff's line (today they fade toward the sea), and the years counted for each time the sea came back ([part 9](09-the-design.md)). **How high the land stands with the fading left out cannot be measured before it is tried: CO2's first day.**
- **The line's crookedness from afar is the map's and is there already** (more than enough on world 3000). CO10 is for the drowned valleys and skerries as shapes, not for the figure; it can wait.
- **The size that lacks is CO4's**, and the measure says when it is right: D by rulers of 10 to 320 m going from 1.03 to some 1.1 to 1.2 on rocky shores, staying near 1 on long beaches.
