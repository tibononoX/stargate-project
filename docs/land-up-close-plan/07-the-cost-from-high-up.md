# 07. The land's cost from 10 km up (2026-12-11)

The owner's goal: 60 frames a second, steady, on their RTX 4060 Ti at 1920 by 1080. The covers' trial (part 04, phase 3's "Measured side by
side") found every view slower than that 10 km up, the land 15 to 26 ms there. The owner: "find the 20 ms".

## How it was found

- **A map of the work**, by three readers, two checkers (a workflow, its models in the scratchpad, not kept): what Play in 3D draws from 10 km up,
  piece by piece, vertex by vertex, pixel by pixel.
  - Above 3 km nothing but the land is drawn (glTrial.ts `BARE`); the whole frame is the land and under a millisecond.
  - Its geometry is light: some 0.4 M vertices and triangles, a tenth of a triangle a pixel.
  - Its pixels are heavy, and each is shaded some 2.7 times: the card's four samples a pixel shade a pixel again for each triangle touching
    it, and the card shades in squares of four, the ones off the triangle for nothing.
  - Above 9.9 km no piece finer than depth 10 can be chosen (`K` 4 times its side), and depth 10's slopes are 77 m apart, just over the 70 m
    where the relief finer than the mesh (glTrial.ts `finerGlsl`) begins: from 10 km up it ran on 92 % of the land's pixels, six full relief
    reads each, two by two the same lattices.
- **The profile** (scripts/bench/landProfile.mjs, a built copy, `?landtrials`, glTrial.ts LAND_TRIALS 4 to 9, `?noaa`): each part of the pixels'
  work left out in turn and timed between two times as it is, on the same frames.
  - The card's timer counts the time another program has it too. The plain colour, 0.2 ms alone, is timed before and after each round, and a
    round is thrown away when it is over a millisecond.
  - A minute's data a change is enough: 40 frames, twice.

## What it costs (the river through dry land, the slowest view)

| The land a frame | 1600 by 900 | 1920 by 1080 |
|---|---|---|
| As it is, with the relief made once | 19.0 ms | 23.4 ms |
| Its relief as it was (six full reads) | 22.9 (+4.0) | 27.9 (+4.4) |
| Without the card's four samples a pixel (`?noaa`) | 12.3 (−6.7) | 15.1 (−8.3) |
| Without the air worked out along the way (and the clouds under the eye) | 16.1 (−2.8) | 20.0 (−3.4) |
| Without the clouds under the eye | 17.4 (−1.5) | 21.6 (−1.9) |
| Its own shadow never read | −0.03 | |
| One plain colour (its vertices and triangles alone) | 0.2 to 0.3 | 0.2 |

Two parts swung from one run to the next and are not settled: the relief finer than the mesh now (−1.7 to −15 ms) and the planet's own colours
far off (0 to −5.9 ms). Each run's own times held within a few hundredths, so it is not noise; perhaps the band of pieces turning into
their parents at depth 10 sits right at the new threshold, a little higher or lower from one jump to the next.

## Done

- **The relief made once** (relief.ts `reliefOf2`, glTrial.ts `finerGlsl`): its lattices read once for the pixel's look and the mesh's, the
  same arithmetic; and none read where it fades in at under a twentieth, too faint to be seen. 4 to 6 ms saved 10 km up over mountains, 2 ms
  50 km off; the shots before and after differ by under a tenth of a level of 255 on average, 10 at most on a few pixels.

## What is left, and what would do it

- 23.4 ms at 1920 by 1080; 60 a second needs the land under some 15.
- **Shading each land pixel once** (the recommendation): the land drawn first into a cheap buffer (its point, slope and what its colour
  reads), then its colour worked out once a pixel in one pass. It drops both the four samples' second shadings and the squares' waste (2.7
  shadings a pixel to 1). It would be some 9 to 12 ms, from the samples' measured share and the readers' model. The land's skyline then needs
  its own smoothing, the card's no longer reaching it. A piece of work of its own: planned in part 08 (the owner asked for it, 2026-12-11),
  built that evening (part 09): 23.0 ms to 9.6 at 1920 by 1080, the whole frame 10.3.
- The air worked out in four steps from high up, not eight; the clouds under the eye with fewer sizes: a millisecond or two.
- Without the card's four samples alone: 15.1 ms, at the limit, and every edge in the scene jagged. Not on its own.
