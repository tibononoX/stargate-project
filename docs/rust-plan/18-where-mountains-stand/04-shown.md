# 18, part 04: the mountains shown, before and after (step 7)

Part of [18. Where mountains stand](../18-where-mountains-stand.md); what steps 1 to 6 built is [part 03](03-what-was-built.md).

**A7, done on 2026-12-24. The owner, shown the pictures below and told that the new peaks are gentler than the old from 9 km: "Yes, put them in".** Four worlds' highest ranges (3000, 10, 2, 12), each at its own place then and now, from 1,500, 400, 100 and 9 km up.

## A fault the first pictures showed, mended

From 100 and 400 km the ranges had become white tables, where a lit and a shaded side was what the owner's yes to step 5 was given for. Two causes, both this
plan's own:
- **Steps 2 and 3 had halved how mountainous high land is** (over 1,500 m: 0.31 in the middle on world 3000, 0.56 before), and since step 5 that is what a ridge's height is told by. A young
  belt's crest is all mountains now; behind it ranges and basins differ more; a worn belt is as it was.
- **The smallest streams began too high**, a quarter of the relief under the summits, so that a valley's side could climb no steeper than some 8 degrees. They begin at 0.42 of it, the larger
  ones at 0.5 and 0.6. Begun so deep, they lay level with their rivers, in basins one after another (15 % of a window of world 3000, 7.6 before): each now falls by a third at least of what
  its water would have it fall.

| Their highest ranges, 84 km at 200 m | Before the plan | After A6 | Now |
|---|---|---|---|
| World 3000: mean slope; relief within 10 km | 31°; 3,140 m | 15°; 1,560 m | 19°; 1,780 m |
| World 10 | 36°; 3,820 m | 13°; 1,140 m | 16°; 1,450 m |
| World 2 | 22°; 2,060 m | 15°; 1,460 m | 21°; 1,900 m |
| World 12 | 19°; 2,200 m | 11°; 1,030 m | 14°; 1,490 m |
| Land in hollows with no way out | 23 to 37 % | 1 to 7 % | 1 to 7 % |
| Peaks 100 m over their saddle, a 1,000 km² | 53 to 82 | 6 to 16 | 7 to 21 |

## Light and shade on their snow

How much it varies within 24 pixels, the middle of all such squares that hold nothing but snow, all taken at one same moment:

| | Before the plan | After A6 | Now |
|---|---|---|---|
| World 3000, from 400 km; from 100 | 12.8 %; 9.0 % | 5.6 %; 4.7 % | 6.7 %; 5.5 % |
| World 12 | 9.1 %; 7.4 % | 4.5 %; 4.6 % | 5.7 %; 5.4 % |
| World 10 | too little snow to tell; 9.2 % | 5.2 %; 4.7 % | 6.0 %; 5.8 % |
| World 2 | too little snow to tell; 4.9 % | 3.2 %; 3.3 % | 3.9 %; 4.2 % |

So a fifth more than after step 6, and **still some half of what the old land showed**, whose sides stood at 31 and 36 degrees on the mean on two of the four. From 400 km the lit and the shaded sides are
seen on worlds 3000, 12 and 10; on world 2, its sun high, hardly. The owner took it so. If more is ever wanted: the summits' height over their land's mean (`SUMMIT`, 0.65 of the relief) is the number
to try first: the streams, begun as deep as they are, already lay in pits until they were made to fall.

**The seventeen worlds beside the Earth** are where step 6 left them: rugged land 15.4 % of the land in the middle (the Earth 23.1), low plains 22.4 % (25.9), slopes one way 0.71 (0.61), on world 3000's finer grid 0.48 (0.60).
In windows of 600 km the land in hollows is 10.6 % on world 3000 and 14.5 % on world 114 (six real ranges 4 to 16), but 158 m deep on world 114, where the real ones are 25 to 82.

## Looked at, and no fault of the mountains

- **No mountain changes its shape as one comes nearer.** Step 6 left squares of the third level up to 1,464 m off their parent, and it was feared to be seen. A piece of land reads the level of its
  own size, however far the eye is, and turns into the next over a third of its range. The flight that tells pops, from 3,000 km down over world 3000's range at -17.2, 47.2 and back up: 4 frames
  of 3,600 over 30 km, each a patch of snow at its line's edge.
- **Under 100 m the same flight has 45 frames with a pop where it had 8**: it comes down through a wood's leaves, where there was bare ground before. Shades on the ground change at once there too,
  from 80 to 60 m up (two frames looked at); woods in general were not measured.
- **Glaciers' edges are toothed** from a few km up, cell by cell of the mesh: ticket 121.

## What steps 5 to 7 cost

Alone on the machine, turn about:

| | Before step 5 | Now |
|---|---|---|
| Making a world | 146 ms | 150 ms |
| A square of 400 m cells: world 3000; world 114, where it is the most mountainous | 1; 1 | 1.13; 1.46 |
| A square of 1.6 km cells, the same | 1; 1 | 1.40; 1.83 |
| A world opened over world 3000's range, all of it | 0.93 s | 1.05 s |

- **The squares cost more than the fifth that was aimed at.** A cell that bends much is worked out again from the sixteen finer ones in it, so that far land is the mean of the near (`levels.rs`, `bent`): the steeper the
  land, the more of them. Let be: a world opens a tenth of a second later over its highest range, and less of it would have mountains change as one comes nearer. (Leaving out the streams too far off to count was tried: the very
  same land, half a hundredth sooner. Taken back out.)
- The opening's two copies differ by other sessions' work too, and so do the card's times (the land 15.2 ms a frame before the plan and 12.4 now from 100 km, 11.8 and 7.7 from 3 km, at 2560 by 1440): what of it is the
  mountains' was not told apart. Step 7 itself adds nothing to a point of land: it changes numbers alone.

**What moved**: the mountains of every world and the gates and woods on them; coasts hardly (a globe's share of land by a tenth of a hundredth at most). Tests put right with it: the tidal flat's shore looked at is another of world 53's; ground 300 m over its stream is
four times and more as often high on its side as low (eight before), its valleys being deeper.
