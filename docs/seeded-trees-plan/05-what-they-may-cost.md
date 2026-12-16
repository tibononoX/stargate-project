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
| Grown | 12,000 | 4,000 | to 20,000 and 6,000 |
| Old | 15,000 | 5,000 | to 25,000 and 8,000 |

Its wood may have 42 % of that: over it, it is made again coarser until it fits. Its leaves have what is left: too few for its crown, each card is bigger, so it stays as full. Its skeleton stops at 3,600
joints, its free room at 26,000 points, its tries at 6: no numbers, however odd, can make one slow or heavy. A giant has an old tree's limit.

**2. The detail goes where the eye can come.** On foot a thing 20 m up is never nearer than 18 m. So, with height, over the same shape: leaf cards bigger and fewer (as fine as needed to 5 m, 1.6 times as big from 23 m up, four
tenths as many); wood straying more from its smooth shape (1.5 cm to 5 m, 6 cm from 16 m); fewer bends and sides. The trunk, its foot, the first forks and the crown's underside keep theirs: that is
what one walks under. From a ship one is further still, and the middle level is drawn.

**3. Cards, not triangles, cost the most near.** A leaf card is two triangles but thousands of pixels, most of them empty. So: cards cut close to what they hold; few of them edge-on; nothing inside the
crown that its shell hides; depth first, then lit once a pixel, as now.

**4. Few shapes, many trees.** Its world's species, 2 to 4 main ones a wood; three ages; no second shape until phase 6, and then by mirror and stretch first.

**5. What isn't seen isn't drawn**, as now: out of view, behind hills and woods.

## What phase 1 found

Measured in Node on the owner's machine, one thread, its other work going on:

| | Grown from a seed | Hand-made |
|---|---|---|
| Oak, grown: in full, middle | 9,200 and 3,100 triangles | 13,850 and 5,670 |
| Oak, time | 0.04 s to grow, 0.2 to 0.35 to mesh | 0.36 |
| Heaviest of 24 species | 12,000 and 4,000: the limit | |

Its wood's mesher was the slow part: 4 s for a thin tall tree, as it searched all the air of its crown. A new one looks near the wood alone (`wood.ts`): 0.1 to 0.6 s.

Growing went from 0.13 to 0.5 s down to 0.04 to 0.13, the same trees, its room searched in flat arrays.

**Still to do**: some 0.3 s a tree, against today's mean of 0.2; nearly all of it the meshing: the wood of both levels, its simplifying. The middle
level from the first's surface, not meshed again.

## Measured when they enter the game (phase 4)

Before and after, at the same places, the same light, one game open: the trees' time at the gate, deep in a wood, at a wood's edge, 1 km up; the land's load, from click to first picture; memory. A phase that makes
any of them worse than today is not done.
