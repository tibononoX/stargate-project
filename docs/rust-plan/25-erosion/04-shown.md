# 25.4. Erosion shown (ER5)

Part of [erosion](../25-erosion.md). Made on 2026-12-29: two copies of the same game, one with ER1, ER3 and ER4, one with their code as it was before them, both with the small lakes and the mended rain; the same seventeen eyes in each, at 9 in the morning, on worlds 2, 4, 14 and 3000, by the great rivers whose land came down the most. Every picture was taken once the land had settled.

## What is seen

| From | |
|---|---|
| **1,500 km** | Hardly a difference on any of the four: the coasts, ranges, snow and deserts stand where they stood |
| **60 km** | **The clearest.** Worlds 2 and 4: great rivers wind over their plains in one bed; before, they ran nearly straight, in braids between wide pale banks, as a river does on too steep a land. World 14: its quiet land holds many more small lakes. World 3000: no difference to speak of |
| **900 m, a jumper's** | Longer, lower slopes on worlds 4 and 14; worlds 2 and 3000 the same but for a clearing or a river's arm |
| **On foot** | World 4's place, a hillside before, is a level wood. The others alike |
| **World 14's glacier's valley**, from 3,000 m | One rounded trough to the horizon, its floor clean; before, a narrow cut with broken sides |

To look again: `spot "2 6.24170S 115.13780W 60000m h0 d30 t1765251700 fly"` shows the winding rivers; `spot "14 21.80000N 169.28250E 3000m h0 d14 t1765251700 fly"` is the trough's.

**Odd, seen on the way**:

- **Small lakes stand in the air on world 14**, with the erosion and without it: ticket 223, not this plan's. The erosion gives that fault more places to show, for more lakes find quiet ground.
- **A few bends of world 2's great river are sharp**, as a Z, seen from 60 km. A river's line is Rivers and lakes'.

## The figures

Seventeen worlds (`world/examples/graded.rs`), the middle one, and world 3000 beside:

| | Before | After | 3000 before | 3000 after | The Earth |
|---|---|---|---|---|---|
| Quiet land's middle height, m: 0 to 100 km from the sea | 48 | 48 | 48 | 48 | |
| 200 to 300 km | 289 | 261 | 319 | 261 | 241 |
| 300 to 500 km | 375 | 319 | 384 | 319 | 290 |
| Quiet land 0 to 100 km from a great river, m | 234 | 229 | 332 | 313 | |
| 300 to 500 km from it | 417 | 391 | 564 | 479 | |
| High ranges' middle height, m | 2,724 | 2,724 | 3,083 | 3,083 | |
| Great rivers' bed over their line, one in four more than, m | 56 | 16 | 90 | 37 | |
| A delta's reach against what its load builds | 2.4 times | 1.0 | none | none | 1 |
| A delta's reach, km | 26 | 9 | none | none | |
| A fan's reach, km | 14 | 17 | 14 | 18 | |
| Glaciers' valleys lower than their tongues came | not counted by the old code | 0 % | | 0 % | 0 |
| A glacier's trough from wall to wall, km | not counted | 3.5 | not counted | 4.0 | |
| Canyons, on all seventeen | 21 | 23 | 6 | 6 | |

Only five worlds of the seventeen have deltas at all. ER1's own table says 435 and 426 for the land 300 to 500 km from a great river: that was before the rain was mended, which moved which rivers are great.

**What it costs** ([ER4](03-the-steps.md#er4-ice-by-height)): a map 178 to 196 ms, under the 500 of the bar; nothing in a frame.

## What it does not do

- A plain as flat as the Mississippi's own beside its river: a cell of the map is wider than such a plain.
- The land from orbit reads as worn no more than it did: what is worn there, valleys and ranges, was [18](../18-where-mountains-stand.md)'s.
