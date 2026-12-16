# 05. What they may cost

Part of [the seeded trees plan](../SEEDED_TREES_PLAN.md). The owner, 2026-12-16: "trees are mostly seen from ground, so their bottom part can be more details than their top ... We might
need a poly limit for each tree too, just in case the generation decides to grow super complex ones (add performance plan to the plan)".

## Today

- **A frame**: the forest took 1.75 to 1.8 ms of some 7 at the gate of world 3000 (1600 by 900, the owner's card); of it, on foot, the 70 nearest trees three quarters. Near trees are the cost.
- **Loading**: 93 models, 0.2 s each on one thread, up to 4 workers.
- **Memory**: 6.3 MB of pictures a tree near, 1.6 far; 32 near ones at a time.

The grown ones must come under each of these, tree for tree, before they replace the others.

## The rules

**1. No tree goes over its limit.** In its making, not by a check after (`grownMesh.ts` `LIMITS`):

| Triangles at most | In full (to 18 m) | Middle (to 60 m) | Today's, hand-made |
|---|---|---|---|
| Young | 3,600 | 1,300 | to 4,500 and 2,500 |
| Half-grown | 7,200 | 2,500 | None |
| Grown | 12,000 | 4,000 | to 20,000 and 6,000 |
| Old | 15,000 | 5,000 | to 25,000 and 8,000 |
| Ancient | 15,000 | 5,000 | None |
| Dead | 5,000 | 1,800 | to 8,000 |
| Ancient dead | 7,000 | 2,400 | None |

Its wood may have 42 % of that: over it, it is made again coarser until it fits. Its leaves have what is left: too few for its crown, each card is bigger, so it stays as full. Its skeleton stops at 3,600
joints, its free room at 26,000 points, its tries at 6: no numbers, however odd, can make one slow or heavy. A giant has an old tree's limit.

**2. The detail goes where the eye can come.** On foot a thing 20 m up is never nearer than 18 m. So, with height, over the same shape: leaf cards bigger and fewer (as fine as needed to 5 m, 1.6 times as big from 23 m up, four
tenths as many); wood straying more from its smooth shape (1.5 cm to 5 m, 6 cm from 16 m); fewer bends and sides. The trunk, its foot, the first forks and the crown's underside keep theirs: that is
what one walks under. From a ship one is further still, and the middle level is drawn.

**3. Cards, not triangles, cost the most near.** A leaf card is two triangles but thousands of pixels, most of them empty. So: cards cut close to what they hold; few of them edge-on; nothing inside the
crown that its shell hides; depth first, then lit once a pixel, as now.

**4. Few shapes, many trees.** Its world's species, 2 to 4 main ones a wood; three ages; no second shape until phase 6, and then by mirror and stretch first.

**5. What isn't seen isn't drawn**, as now: out of view, behind hills and woods.

## Grown as the world loads, never as one walks

The owner, 2026-12-16: "the species will be generated when loading the planet, in the background or initial load, and then be displayed, they shouldn't be generated on the fly when you walk through a forest".
The owner, on the ceilings below, the same day: "I agree with your bounding suggestions".

So a world has **a short list of species, settled and grown before its forest shows**; walking only picks from it. The forest works so already (`forest.ts` `ready`, `treePlaces.ts` `poolOn`: world 3000's
75 models, 25 kinds in three ages, are grown while it loads); the grown ones take the same way in.

**1. The list is made first, and is short.** From the world's map: which roles it has room for (a wood's main tree, its lesser one, a river's, a thorn tree...) and the climate where each stands. **At most 24 species a world**, 72
models with their ages. More roles than that: the ones covering the least land share a species. The list comes from the seed and the map alone: the same at each visit, for each player.

**2. They grow beside what is slower.** 60 models took 12.7 s on one thread (0.21 s each, the worst 0.73): 72 would take some 15, **4 to 5 s shared by four workers**. The first load of Play in 3D takes nearly a minute and a later one
some 10 s, mostly its programs and its land: the trees fit inside, as today's do at about the same cost. Order: those round the arrival first, then the rest.

**3. A world neared by ship** has its species grown unseen while one flies to it, with its map (`makeAhead`), one worker, at low priority: the flight lasts longer than they take.

**4. Variety while walking costs nothing to make**: each tree standing is a model of the list turned, sized, mirrored, stretched a little, tinted its own way, as it is drawn (phase 6). No model is made for it.

**5. Every step has a ceiling**, so a world cannot be slow however its seed falls:

| | At most |
|---|---|
| Species a world; models | 24; 72, then 168 ("Every species in seven ages", below) |
| A tree's growth | 3,600 joints, 26,000 points of room, 6 tries |
| A tree's triangles | Its limit above |
| Its corners in memory | 94 MB for 60 models now, 48 bytes a corner; packed in 16 (place, normal, colour, leaf), some 40 MB for 72 |
| Its pictures | 1.6 MB far each: 115 MB for 72; the near ones 32 at a time, as now |
| A frame's trees | Worked out for a close wood, 170 a hectare: 17 trees within 18 m and 175 within 60, so under a million triangles all round, about a third of it in view |

If a frame still has too much, the distances where a tree turns simpler come in a little, smoothly, never all at once.

**6. A slow computer**: growing stops at its time, not at its count: a species not yet grown lends its place to the nearest one that is, and takes it at the next load. Never a tree changing before one's eyes.

**7. Kept for next time, if it is worth it**: the models of the last few worlds in the browser's own store, by world and by the generator's version, a hundred megabytes or so at most. A world seen before would then have its trees at
once. Only if phase 4 finds the 4 to 5 s do hold the load back; it must then be told on /legal.

## What phase 1 found

Measured in Node on the owner's machine, one thread, its other work going on:

| | Grown from a seed | Hand-made |
|---|---|---|
| Oak, grown: in full, middle | 9,200 and 3,100 triangles | 13,850 and 5,670 |
| Oak, time | 0.04 s to grow, 0.2 to 0.35 to mesh | 0.36 |
| Heaviest of 24 species | 12,000 and 4,000: the limit | |

Its wood's mesher was the slow part: 4 s for a thin tall tree, as it searched all the air of its crown. A new one looks near the wood alone (`wood.ts`): 0.1 to 0.6 s.

Growing went from 0.13 to 0.5 s down to 0.04 to 0.13, the same trees, its room searched in flat arrays.

**Still to do**: 0.21 s a tree on the whole (60 trees, three ages, five climates), as today's; nearly all of it the meshing: the wood of both levels, its simplifying. The middle
level from the first's surface, not meshed again.

## Measured when they enter the game (phase 4)

Before and after, at the same places, the same light, one game open: the trees' time at the gate, deep in a wood, at a wood's edge, 1 km up; the land's load, from click to first picture; memory. A phase that makes
any of them worse than today is not done.

## Every species in seven ages (2026-12-16)

The owner: "don't limit the new types added to only a few species, all trees should have them". So 24 species are **168 models**, not the 72 agreed before. Measured over 24 species of four lands (one thread of the owner's machine):

| Age | To grow, s | Triangles, in full and middle | MB |
|---|---|---|---|
| Young | 0.18 | 3,600 / 1,300 | 0.7 |
| Half-grown | 0.19 | 6,800 / 2,400 | 1.3 |
| Grown | 0.33 | 9,900 / 3,500 | 1.9 |
| Old | 0.32 | 12,900 / 4,500 | 2.5 |
| Ancient | 0.54 | 13,900 / 4,700 | 2.7 |
| Dead | 0.43 | 1,300 / 400 | 0.2 |
| Ancient dead | 0.37 | 2,100 / 600 | 0.4 |
| **A species** | **2.3** | | **9.8** |

**A whole world: 56 s of one thread, 14 shared by four**, 234 MB of triangles and some 270 of far pictures. Too long to wait for, so (proposed, for phase 4): the land one arrives in first, its four to six species (3 s or so by four threads),
the rest in the background, the nearest lands first; the triangles of those far from the player let go, their far pictures kept.
