# 12. The trees: one place each, however far

Part of [the land up close plan](../LAND_UP_CLOSE_PLAN.md): part 10's phases 3 and 4 (R3, R4), built 2026-12-12 ("alright, start the work on the trees").

Before (part 10, what is wrong, 4): the woods near one drawn at random in pieces of 40 m, those past 225 m in tiles of 300 m, elsewhere and fewer (169 trees
a hectare near, 22 far, in one wood), each piece thinned alone (1,365 pairs grown into each other within 220 m); nothing past 2.1 km.

## Where each stands (phase 3)

`web/src/tuner/camera/treePlaces.ts` is the rule, pure, worked out by the graphics card (`treePlacesGlsl.ts`) and, for the tests and the check, by the
processor: a change to one is a change to the other.

- **The lattice.** Each face of the planet's cube is cut into cells of equal angles, 5.6 m a side at their widest, 4 at their narrowest, as many as the
  planet is big. A cell may grow one tree; its place in it, its size, its shape, its kind, its chances and its order come from the cell's own number
  (salts.ts `trees`). Nothing goes by the chart or by who looks.
- **Where one grows.** By its woods' pattern (land.ts `woodIn`, two to one at their edges as the near woods had it), over the sea, and by its cover there
  (`woodedAt`: the same climate, shape, slope and choosing field as the ground's colours): as many and as big as its woods have grown there (`THIN`).
- **Which kind.** Firs alone in the taiga, none in the jungle and the savanna. In the woods as many as it is cold (cover.ts `FIRS`): all where the year's
  warmth is -3 °C, none, or hardly, at 9, so more as one climbs; more or fewer over hundreds of metres and grove by grove, ever mixed. (First by groves
  of one size alone: from 3 km up, a camouflage of dark blobs, the owner's "no marbled effects".)
- **Which stay.** Two whose crowns would reach more than half into each other (`APART`): the first in their order stays. Judged among those that really grow,
  so that woods near their limit are not thinned twice.
- **Measured** (trees a wooded hectare): woods 163 to 182, taiga 216, jungle 150, 55 to 82 % of the ground under crowns; none nearer than half their crowns'
  reach, from tile to tile and block to block. Only across an edge of the cube are two not kept apart.

`glWoods.ts` (over `glLattice.ts` since part 13) has the card work out a block at a time (256 by 256 cells, 1.4 km): what grows in each cell, then which stay; the result read back two beats later
without waiting. Three numbers a tree: its place; its foot, size, kind and whose leaves it has; how its ground lies and how thick its wood is. Keyed by the
planet: when the chart moves, twelve numbers a block change. The same list is the trees drawn at any distance, their shadows, the trunks one bumps into, and
what rocks and bushes keep clear of (part 13).

Checked in the page (`compareTrees`): of 21,839 of the card's trees in a block, the processor has all and one more; feet a tenth of a millimetre apart on
the whole, 2 at worst (2 and 12 before: a tile's land is read in small steps from its middle, as a piece's is, by the same function, glTerrain.ts `landFrom`:
[small steps alone](../planet-terrain-plan/06-small-steps-alone.md)).

## Each at its size on the screen

`forest.ts`: in full, at its middle level, as its impostor (pictures of it from every side), then as a **dot** (one picture, one point of the card's), by how
big it is seen: 30, 70 and 400 m for a tree of its own size seen at 900 pixels a metre a metre away, each giving way to the next by a dither; twice as far
when it is twice as big, through a glass, or on a screen twice as fine. The models grow in four workers (2 s, 7 before) and the loading screen waits for them.
After a jump the page waits for what stands within 100 m of it; from higher than the trees are drawn none is asked for, so none is waited for (`thereRound`,
glTrial.ts): until 2026-12-12 a jump from above 10 km never ended.

- **The dots** (phase 4) carry the trees to 10 km: five million held, up to a million drawn. Their light and the air before them worked out once a tree, then
  eight whole numbers handed to their pixels: what a point hands over is most of its cost (28 numbers: 3.0 ms; eight: 1.4).
- **The slider**, Graphics > "Trees, how far" (detail.ts `trees`): 6.5 km by default (High), 3 km in Low, 5 in Medium, 8 in Ultra (the owner's choice, 2026-12-13,
  for performance; 10, 3, 6 and 15 before: at 10 km a tree is about a pixel high at 1080p, at 6.5 under two). Held in memory: 64 MB on the card and as much beside it at 10 km.
- **What hills hide is not drawn** (`skyline.ts`): on foot, half to three in four of the tiles of trees in view are behind a hill or a nearer wood; a third from
  120 m up, none from 1 km. On the safe side by as much as a crest may be drawn off, between two of the land's points (quadtree.ts `apartOf`); checked pixel by
  pixel against everything drawn, at High and at Low.
- **Nor what the player cannot see otherwise** (the owner's rule, 2026-12-13, CLAUDE.md): the near trees out of the view are not drawn (forest.ts `gather`: 182 of
  260 through his eyes in the woods), nor the near rocks and plants out of it or behind thick woods (glThings.ts `models`: 561 of 705), nor the far ones and the far
  grass behind thick woods (glWoods.ts `hides`, the skyline asked once it is all in: `behind`). The near trees are drawn twice: their depth alone, then lit where
  theirs is the nearest, each pixel once: their cut-out leaves had the card light every leaf behind the nearest, most of a frame in the woods.
- **They fall away with the planet's round**, as the land does: 8 m at 10 km.
- **They stand on the land as it is drawn** (`drawnLand.ts`), not as it is: 8 km off it has a point every 77 to 154 m, so its crests are drawn tens of metres too
  low and its valleys' floors too high, and their trees hung in the air over the far ridges or lay buried. Each beat the terrain writes which of its pieces is
  drawn where, in a small map round the eye (one for each face of the cube near it, up to three by a corner); a tree reads its ground from that very piece,
  turned into its parent's as the land is: wholly from where the first piece so coarse may be drawn, from half as far on (1.2 km and 0.6; nearer in Low and Medium,
  and by the edges of the planet's map, where the land is drawn in detail less far: quadtree.ts `nearer`). Nearer, the land drawn is the land as it is. No
  cost that can be measured.
  What else will stand far off (rocks, phase 5) has only to ask it.

## The woods past them (R4)

`canopy.ts`. Past where trees are drawn one by one, and under them, their woods are painted in **their own colour**: the mean of the impostors' pictures, read once
they are painted, the firs' and the others' apart, from four heights of the eye; as many firs as stand there; in the same light, by one function.

- **Their leaves** are their world's and their season's (`leavesNow`): the covers' canopy tones, over those the models were painted for (a star like the Sun,
  summer). Reddish round a red dwarf; gold in autumn, brown in winter, half a year apart north and south; a fir keeps its own all year. Trees had been one
  green everywhere, all year, the painted woods behind them already turned.
- **The shade trees throw on one another**, past the sun's maps (some 400 m): the lower the sun over the ground they stand on, the less of each crown it reaches
  (`SHADE`; as light goes down into any wood). Each tree its own, by how thick its wood is; the paint, what they add up to: fitted to it within 0.05 on the
  whole. A wooded hill keeps its form, lit by its slope; before, at sunset, the far woods stood flat yellow behind the near ones' shade.
- **Measured**, the same view with its trees and with the paint alone, in bands down the picture: within 3 parts in 255 at noon, 6 in the morning, 7 at sunset
  from 1 km up; within 3 from 3 km up at any hour; 6 on a wooded mountainside; 5 in autumn and winter. No edge seen where the trees end.

## What it costs

The owner's card, Direct3D, 1584 by 835, High, in a thick wood, ms a frame:

| From | The trees | The whole frame before | after |
|---|---|---|---|
| on foot | 2.9 (2.2 of it the 70 nearest, as before) | 6.6 | 7.3 to 8.6 |
| 120 m up | 1.2 (1.8 in Ultra) | 4.1 | 4.5 to 5.2 |
| 1 km up | 1.7 (3.2 in Ultra) | 6.4 | 9.0 |
| 6 km up | 1.4 (2.6 in Ultra) | 3.2 (now, without them) | 4.4 to 5.2 |

The processor: 0.4 ms a beat to find which are seen, 0.2 to write which piece of land is where, 0.5 for each block made. The land's own paint costs 0.4 more from 1 km up. The trees' share of a frame was
the owner's to set (G6): the slider is there for it.

Looked at: the woods from the ground to 1,500 km up, dawn to night, in autumn and winter; a jungle, mountainsides; with Vulkan too (the same picture, no error).

## Not done, not checked

- **Snow on the trees**: the painted woods whiten in the cold season, the trees do not yet (with part 06's snow).
- From some 300 km up the planet's own map colours take over (globeGlsl.ts); they kept summer all year, a disc of the season's colours round one: in its season since 2026-12-13 (cover.ts `turnedNow`).
- Firefox; the look at 1440p and 4K, where the levels reach farther and cost more; a weak card.
- ?terrain=old has the planet's trees now, no longer the gate's own; its far land had gaps before this.
