# 18, part 03: what was built, step by step

Part of [18. Where mountains stand](../18-where-mountains-stand.md). Each step of option A done: what it is in the code, its figures before and
after by the same script, on the same seventeen worlds.

## The measure

**A1, done on 2026-12-23.** `rust/world/examples/heights/main.rs` asks the game's own code for its worlds' maps, the first level's tiles and windows of the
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

## Low land

**A4, done on 2026-12-23.** A continent away from its belts is no longer one noise about 300 m: low platforms some 130 m high as they are made, wide swells of 260 and 520 m more
over them, and all of it lower by up to two thirds where its crust thins out, towards its coasts (`plates.rs` and `tilePlates.wgsl`, `inland`). A coast a plate dives under
keeps its mountains and has no such plain.

| The seventeen worlds, at the map's scale | First | After A3 | After A4 | Aimed at | The Earth |
|---|---|---|---|---|---|
| Low plains, the middle one | 13.7 % | 14.0 % | 22.2 % | 15 to 40, on worlds with land over two fifths of the globe | 25.9 |
| Rugged land | 9.1 % | 15.6 % | 15.5 % | 12 to 28 | 23.1 |
| Rugged land over 1,000 km from the sea | 2.3 % | 11.1 % | 11.4 % | 8 to 25 | 24.6 |

World 3000's land by how far from its sea, at 28 km, the middle height, away from high land and near it (over 1,500 m within 300 km):

| Km from the sea | 0 to 60 | 60 to 120 | 120 to 200 | 200 to 300 | 300 to 450 | 450 to 700 |
|---|---|---|---|---|---|---|
| Quiet coasts, first | 70 m | 230 | 389 | 484 | 524 | 563 |
| Quiet coasts, after A4 | 78 m | 235 | 360 | 438 | 468 | 500 |
| The Earth's | 59 m | 159 | 213 | 241 | 290 | 308 |
| By mountains, after A4 | 288 m | 713 | 990 | 1,018 | 899 | 900 |
| The Earth's | 186 m | 619 | 927 | 1,048 | 972 | 1,063 |

So its plains along quiet coasts (under 300 m) are some 150 km wide, where aimed at (50 to 300); none by mountains.

**Not reached on every world**: of the seven with land over two fifths of the globe, 3000, 1 and 10 have their 15 to 22 %; 12 has 49; 114, 14 and 7 have 10, 10 and 6. Those three are
as flat as the others (49, 79 and 57 % of their land has less than 300 m of relief within 140 km), but it stands 440 to 610 m over a sea that lies low: each world's own, by its water.

**What moved**: the land, the climate, the woods and the gate of every world of plates.

## With the four steps

**In the merged game since 2026-12-23** (4d8cc378), tried there.

- **A world's making**: 142 ms before the four steps, 155 after (seventeen worlds, eight threads, four rounds turn about): 13 ms more, nearly all of them A2's.
- **Its land's squares**: the whole first level of world 3000's, each with its second level worked out for it, 88.4 s before and 98.5 after (eight threads, three rounds turn about):
  11 % more. What that adds to a world's opening was not timed.
- **The gates** (ticket 115): the rule that places them had not been told of ranges, spurs and gullies, so world 3000's stood on 11 degrees and its jumper's ramp hung in the air. On twelve
  worlds the ground as drawn is 0.9 degrees at most within 20 m now ([the gate's place](../../../rust/docs/systems/the-gates-place.md)).
- **The narrow trenches** (ticket 111): a river's banks climb back to the mountains' height over up to 2.3 km, not 800 m. Trenches over 600 m deep on world 3000's highest 80 km: 3.0 to
  0.1 km². (That wide a climb is gone again with A5, whose valleys are their streams' own.)

## Ridges from the streams

**A5, done on 2026-12-24.** The owner agreed that it changes the layer of ranges chosen on 21 December ("Yes, change it").

**What it is.** In mountains the land of the map's squares stands over the nearest stream's bed by how far it is, up to the slope its rock holds, up to the summit its map tells of
(`map/valleys.rs`): a ridge is where the sides of two streams meet. The relief laid on it draws no ridge of its own any more: its lattices of 25.6, 9, 5.2, 3.7 and 2.1 km are not read there,
the finer ones roughen the slopes, the more of it the higher the place stands over its stream's bed (`overBeds.wgsl`). A square tells it two things more: the way up its slope and how high it
stands over that bed, in metres and as a share of its side. In the code: [the map's tiles](../../../rust/docs/systems/tiles-of-the-map.md), [relief](../../../rust/docs/systems/relief.md).

| Windows of 600 km, 2 km a cell | World 3000 before | after | World 114 before | after | Six real ranges |
|---|---|---|---|---|---|
| Land in hollows with no way out | 23.9 % | 11.0 % | 26.0 % | 13.1 % | 4 to 16 % |
| so deep | 193 m | 73 m | 330 m | 126 m | 25 to 82 m |
| The same, each cell the mean of nine points, as the Earth's cells are means | | 9.3 %, 57 m | | 8.7 %, 93 m | |
| Slopes one way, in 25 km | 0.25 | 0.33 | 0.18 | 0.27 | 0.31 to 0.59 |
| Peaks 100 m over their saddle, a 1,000 km² | 3.7 | 1.7 | 9.3 | 3.3 | 0.6 to 2.6 |

On 200 m cells, 84 km of world 3000 and of world 114: 5 % and 1 % of the land in hollows (19 to 36 % in [2.16](../../terrain/2.16-our-mountains-measured.md); 3 aimed at).

**What the tries taught.**
- **The map was read too far aside.** So that no cell's edge runs straight, a place's map is read a little off it, by a noise of 260 km: up to 114 km off. Whole valleys were squashed to a
  third of their width and drawn out side by side, as the teeth of a comb. It is 38 km now (`WARP`), and every world's coasts and ranges are bent less.
- **A square held to its parent's mean** moved a valley's floor by a hundred metres where it falls some metres a km: hollows all along it. In mountains a parent is only near it (350 m).
- **Streams that joined only their own cell's rivers** left divides along the cells' rows: one near its cell's edge may join a nearer river over it.
- **A third size of stream**, 1.6 km apart, stood in teeth on cells of 407 m: the side valleys that size are the relief's own (`spursOf`), down the squares' slopes.
- **Side valleys as deep on a small stream's sides as on a great valley's** stood as knobs in a row along a gorge's rim, and set two worlds' gates on 2 to 6 degrees. They are cut into the side now,
  none standing over it, by seven tenths of what it climbs there; and a gate's place is judged by the slope its squares tell too, not by its own 20 m alone.
- **Small crests on level heights** stood as curled lines and as rows of cones: they are on slopes alone.

**Its cost.** Before and after turn about, alone on the machine (2026-12-23): a world is made in 146 to 153 ms as before (1 to 2 % more); a square of 400 m cells takes 4 % longer on world 3000 and 10 % on world 114, one of 1.6 km cells 20 % and 30 %, where a fifth at most was aimed at.

**What moved**: the land of every world with mountains, its gates' places, its rivers, climate and woods; by the map read less far aside, every world's coasts.

## Valleys along their range

**A6, done on 2026-12-24.**

**What it is.** Each cell of a world's map knows which way its mountains lie: the way its heights change the most over some 300 km round it (`rust/world/src/map/grain.rs`), whatever raised
them. The streams between the map's rivers, which shape the ridges since A5, take a length across a range for more than it is and one along it for less, where they look for their way down and
for the river they join. So long valleys and the ridges between them lie with their range and bend with it. The map's own rivers do not: they cross it, through gaps.

**Not by the plates' edges, as [part 02](02-the-steps.md) had it.** A place's two lengths along and across its edge jump where three plates meet, and an old belt has no edge any more. The
map's heights have neither fault: where belts meet they change every way, and the streams go as they did.

| Windows of 600 km, 2 km a cell | World 3000, A5 | A6 | World 114, A5 | A6 | Six real ranges |
|---|---|---|---|---|---|
| Slopes one way, in 25 km | 0.33 | 0.33 | 0.27 | 0.35 | 0.31 to 0.59 |
| Each cell the mean of nine points | 0.36 | 0.37 | 0.30 | 0.39 | the same |
| Land in hollows with no way out, so | 9.3 % | 9.3 % | 8.7 % | 9.2 % | 4 to 16 % |

**On the finer grid** (28 km a cell, windows of 550 km, where the land is rugged) world 3000's slopes go one way by **0.52**: 0.28 before step 1, 0.60 on the Earth, 0.45 to 0.7 aimed at. The middle
of seventeen worlds at 111 km: 0.71, 0.87 before, 0.61 on the Earth.

**What the tries taught.**
- **Valleys lay along the cells' rows** as much as down their slopes: a stream stood 0.3 of a cell at most off its cell's middle. It is 0.42 now.
- **Blocks along gorges.** In the highest mountains a square was held within 350 m of its parent's height, and what was over was taken by the few cells a gorge left free: they stood in steps of
  407 m along both its sides. Such a square is its own now; on world 3000's highest range, the worst of four worlds
  measured, one cell in twenty of the third level is over 500 m off its parent, one 1,464 m; on the others half are under 113 m, nineteen in twenty under 320; at the finest level under 60 m everywhere.
- **Three gates of twelve stood on slopes of 2 to 4°**: their places were judged by half of what their squares said of the slope. A place that passes is now judged as it is drawn
  ([the gate's place](../../../rust/docs/systems/the-gates-place.md)): 1° at most on all twelve.

**What moved**: the mountains of every world, their gates' places, the woods on them; no coast.
