# 13. One flow of detail: what was built, step by step

Part of [13](../13-one-flow-from-space.md), whose design and steps are there. Each step as it was built, with its figures.

**Step 0, done 2026-12-22** (the owner: "start the plan"; `desk --reference=...`, [benches and pictures](../../../rust/docs/systems/benches-and-pictures.md)): the reference drawn
on the card from the map's finest level everywhere, 4 x 4 as fine, by parts of the window as its squares fit the room. World 3000's shelf, 0.71 N, 41.05 W, straight down,
1280 x 720, ΔE of 144 parts:

| km | 37 | 100 | 250 | 400 | 700 | 1,100 |
|---|---|---|---|---|---|---|
| the parts' means; their points | 0.05; 0.40 | 0.14; 0.49 | 0.67; 1.18 | 0.68; 1.37 | 0.68; 1.32 | 0.66; 1.42 |
| parts over 3; its time | 0; 7 s | 0; 8 s | 13; 34 s | 9; 77 s | 8; 251 s | 13; 716 s (6,659 squares) |

Here, since 947ad670, what is drawn is within the aim on the whole at every height: the shelf keeps its place and width (the owner to fly it again). The worst parts
are the star's glint on the sea and, from 1,100 km, snow. Found with it: the finest level's squares meet along their edges to the bit (`world/tests/edges.rs`); held
alone, the finest leave the mesh's pieces waiting for the coarser levels, and the coarsest pieces stand in with the base map's sea. Not measured: 3,000 km (some
50,000 squares, an hour); a wide view's reference waits for pages that hold the finest truth (step 2).

**Step 1, done 2026-12-22** (the owner: "Start step 1"; `world/src/tiles/levels.rs`, [tiles of the map](../../../rust/docs/systems/tiles-of-the-map.md)): a cell of each level is the
mean of its sixteen in the next one, so the planet has one land read at four sizes; `tiles/shelves.rs`, which only pulled the shelves together, is gone. The second
level is the root: its cells its own rule read finer where the land bends; the first is their mean; the third and the finest are held to their parent, what is left
over given to the steep cells first, where it shows least. Every world's land moves (the finest level 17.5 m rms on world 3000, half of it under 0.4 m). Against the
same reference, the same place and size as step 0's:

| km | 37 | 100 | 250 | 400 | 700 | 1,100 |
|---|---|---|---|---|---|---|
| the parts' means; their points, before | 0.05; 0.40 | 0.14; 0.49 | 0.67; 1.18 | 0.68; 1.37 | 0.68; 1.32 | 0.66; 1.42 |
| the same, now | 0.06; 0.38 | 0.08; 0.39 | 0.15; 0.51 | 0.14; 0.55 | 0.47; 1.13 | 0.62; 1.35 |
| parts over 3, before; now | 0; 0 | 0; 0 | 13; 0 | 9; 0 | 8; 5 | 13; 13 |

From 250 to 400 km the error is under a quarter of what it was and no part stands out; the shelf is its reference's at every height. Higher it is less changed, and
what is left is seen elsewhere in the pictures: at 700 km the star's glint on the sea, at 1,100 km a range's snow line and the woods under it, drawn browner than
their truth, and some dry river beds (step 2's to look at, the glint step 5's). Not held: some of the finest level's cells by a river's bed, which stays where its rule puts it (161 parents
of 6,144 on world 3000, 11.8 m off at most; 21 on world 66, 26.8 m). Checked by `world/tests/levels.rs`. In the Planet Viewer: "What a level adds" and "Its coast by
level", any level held over the same view.

**Step 2, done 2026-12-22 but for one thing** (the owner: "Start step 2"; [the land baked for afar](../../../rust/docs/systems/the-land-baked-for-afar.md)):
- **The pages keep what lies there and what stands there apart**, each lit as itself: the ground as ground, the woods' crowns as crowns in their own trees' colours
  (12 bytes a point, 134 MB of the card's, 67 before).
- **The far live rules are gone from the land**: the near land's rules draw it from the ground to orbit, a page over them once a pixel is as wide as its points; no border
  at 210 to 400 km from the eye any more, where one set of rules gave way to another. With no page at all the near rules draw the same land from 2,500 km (1.95 ΔE by
  points), so a page that comes late changes nothing one sees. The far rules are left to the bake, the sea and the star map's ball.
- **The heights' spread is not kept**: the pages are baked again as the season turns, so their lines come out as exact means without it.

Against the reference, at noon and at the same place and size, coming down from 700 km (a fairer light than step 1's low sun, which hid part of the error; 700 km's reference
drawn before the far rules went; no trees from 250 km up):

| km | 3 | 10 | 37 | 100 | 250 | 400 | 700 |
|---|---|---|---|---|---|---|---|
| the parts' means; their points | 0.06; 0.45 | 0.03; 0.41 | 0.02; 0.40 | 0.13; 0.47 | 0.54; 0.90 | 0.38; 0.98 | 0.29; 1.00 |
| parts over 3 | 0 | 0 | 0 | 0 | 4 | 2 | 0 |

**What is left**: the shelf's outer edge, some 5 km short of its reference's from about 180 to 700 km up (the four parts at 250 km; step 1's game has them too at noon: its "at every
height" said too much). The map is read there from its second level, cells of 7.4 km, each a mean: a cell half shelf and half deep sea is drawn deep. The third level (1.9 km)
only reaches 280 km from the eye, and the card's list of squares has no room for more (a byte a square). Step 3's pages, baked from the finest truth and read from lower, mend it. The other
part over 3 at 400 km is broad rivers in a corner, told by the finest level alone. The flight down and back finds no pop, before or after. Not measured: 1,100 km with these pages, 3,000 km.

**Step 3, done 2026-12-22** (the owner: "Yes let it finish the space to ground plan"; [the land baked for afar](../../../rust/docs/systems/the-land-baked-for-afar.md)):
- **Six levels of pages** where there were four, down to 0.24 km a point, from the map's third and finest levels, in a room of squares of their own.
- **A page is a piece of the land**: each place worked out by the pieces' own rule. Before, by the far rules': its coasts frayed, its rivers and its salt missing.
- **Two faults of the far rules mended with it**: their climate read where the map is not (up to 114 km aside), so covers changed their borders on the way down; and
  no valley, ridge or sunny side in their covers.
- **No finer than 0.24 km**: below, the near rules draw the same land live, within the aim at every height (the table), and the walker's rings paint it from 128 m.
  Pages down to some metres would be for speed alone, some 300 m up; they wait for the speed pass, with its figures (N1).
- **Not made once a world and saved**: the coarse are baked as they are seen, some 6 s of flight for a whole view (386 beats), over a land that is already right without them.

| km | 3 | 10 | 37 | 100 | 250 | 400 | 700 |
|---|---|---|---|---|---|---|---|
| the parts' means; their points | 0.06; 0.45 | 0.07; 0.42 | 0.26; 0.47 | 0.32; 0.54 | 0.47; 1.00 | 0.43; 1.15 | 0.28; 1.14 |
| parts over 3 | 0 | 0 | 0 | 0 | 3 | 5 | 3 |

The shelf's outer edge is now where the finest map has it. The parts still over 3 (4.3 at the worst) are coasts and rivers the reference's own mesh draws from points some
2 km apart (its land is read finely, its mesh is not), which the pages have finer: a river whole where the reference has pieces of it. The pop flight, 3,000 km to standing and
back: nothing over the shelf nor on world 66; by the gate of world 3000 one part by 4 of 255 at 55 km, and under 300 m the clearing's own pops (BUGS.md, before this step).
Not tried: a flight by night (it ran out of time beside the tests).

**Step 4, done 2026-12-23** ([the land's shadow](../../../rust/docs/systems/the-lands-shadow.md), [the land's pieces](../../../rust/docs/systems/the-lands-pieces.md)). Built otherwise than designed: neither the
basis of light nor the horizons, for what was missing was measured first, and it was simpler than either.
- **The land's own shadow map reaches as far as one sees**: 1.4 times the eye's height, 2,600 km at the most (it stopped at 40 km and was gone by 200 km up). Mountains throw
  their shade over their valleys from 1,000 km and more, at any low sun; past that the forms a pixel hides shade the land, as before.
- **The mesh is up to three times finer from high up** (from 500 m, all of it at 1.5 km): its points were some ten pixels apart, so valleys, rivers and ridges of 0.5 to 2 km had
  neither slopes nor shade nor outline of their own. The part of step 5 ("the mesh by screen error") that mattered here. As fine by distance, not by each piece's own error.
- **The reference was unfair**, and hid it: drawn with the same coarse mesh as the game, and its small pixels lit by the near rule. Its mesh is now four times finer, its light the window's.
- **What stands behind one throws its true shade**: it was drawn from whatever coarse shape the way there had left.
- **The slopes' spread is not kept**: with the finer mesh the light is within the aim on the means; a fourth picture a page (44 MB) would hold it, should the points ask for it.

At a low sun (its sine 0.18) straight down over world 3000's mountains (22.7 N, 40.9 W), the parts' means; their points. Before: the same measure, on step 3's mesh with the wide shadow
(without it the land had no thrown shade at all from 200 km up):

| km | 3 | 10 | 37 | 100 | 250 | 400 |
|---|---|---|---|---|---|---|
| before | 0.31; 0.93 | 0.58; 1.76 | 0.92; 3.53 | 1.03; 5.12 | 1.25; 5.97 | not measured |
| now | 1.07; 1.10 | 0.85; 0.98 | 0.99; 1.32 | 0.74; 3.36 | 0.58; 2.88 | 0.72; 4.41 |

The means are within the aim at every height; by points, crests a pixel or two wide lie a pixel aside in 63 to 113 of the 144 parts from 100 km up: to the eye the two are the same picture. At noon over
the shelf nothing moved to 100 km (0.58; 0.70 there, no part over 3); 0.93; 1.40 at 250 km and 0.76; 1.47 at 400, with 5 and 8 parts over 3 (3 and 5 at step 3), coasts and
rivers as before. The first height of a run is off by the eye's opening, not yet settled: list one before it. The pop flight at that low sun: 5 frames of 3,600, 6 parts, as many as
before the step; none over 13 km up, the most by 13 of 255.

**Its cost, roughly** (2560 by 1440, RTX 4060 Ti, another session at work): the land 13.0 ms a frame before and 14.5 now straight down from 100 km over nothing but mountains, 9.9 and 10.4
from 20 km up looking out, none near the ground. The colour of the land takes some 10 of them, before and after: over the 10 ms budget by itself, for the speed pass.
In the Planet Viewer: "Its relief by a low star".

**Step 5, done 2026-12-23** ([the sea as it is seen](../../../rust/docs/systems/the-sea-seen.md), [trees drawn](../../../rust/docs/systems/trees-drawn.md),
[the land baked for afar](../../../rust/docs/systems/the-land-baked-for-afar.md)). The woods were in the pages since step 2 and the mesh made finer in step 4; measured on five worlds, what was
left was this:
- **The sea and near lakes and rivers under waves**, one light from standing to orbit (`sea.wgsl`): waves wider than a pixel lean the surface, narrower ones make it rough
  (Bruneton, Neyret and Holzschuch 2010; Cox and Munk 1954). Before, a dead mirror under 20 km and orbit's glint above it.
- **Far woods as light as near ones**: a page's crowns had the wood floor's shade on them besides their own, dark blocks from 120 to 180 km (world 114); groups of trees lit by the shade
  law's mean and seen at each one's own angle.
- **Bare worlds the same from afar**: their craters baked as the near land has them, rock by the slope over one fixed width at every level, bare ground's mean tint past 2.6 m a pixel.
- **Three bugs found by the pictures**: notches of sky along the horizon (over the mountains from 60 km too), deep sea left out near the horizon, pale squares of ice on open sea.

At noon, straight down, 1280 x 720, the parts' means; their points; parts over 3 (100 km and up baked pages, worlds 6, 66, 114 and 161 by their gates, 3000 over its shelf). Worlds 6 and 114
against references drawn before the sea and the bare ground's tint, the others after:

| km | 3 | 10 | 37 | 100 | 250 |
|---|---|---|---|---|---|
| 3000 | 0.10; 0.58; 2 | 0.43; 0.51; 0 | 0.55; 0.56; 0 | 0.47; 0.59; 0 | 0.57; 1.09; 4 |
| 114 (woods) | 0.23; 2.97 | 0.46 | 0.41 | 0.41 | 0.61; 2 over (3.55 before) |
| 6 | 0.14; 0 | 0.46; 0 | 0.38; 0 | 0.48; 0 | 0.20; 0 |
| 161 (no air, craters) | 2.02; 2.42; 8 (6.46 before) | 0.32; 0.53 | 1.03; 1.58 | 1.01; 1.97; 0 | 1.73; 2.89; 56 (3.41 before) |
| 66 | 1.70; 1.80; 43 | 0.16; 0.91 | 0.12; 1.09 | 0.37; 2.61; 41 | not measured |

The means are within the aim of 3 everywhere. Left as they are: crater rims and small streams a pixel aside by points (161, 66); world 66 at 3 km, wet grass's darker tone, told only near.
**The mesh by each piece's own error on the screen** is not made: step 4's finer mesh met the aim without it. What it would still give is speed (flat sea and plains split less), so it
waits with the speed pass. Its cost, with step 6's: at the end of step 6.

**Step 6, built 2026-12-23** (the ground underfoot):
- **Gullies down every slope** (N2; [the shapes water makes](../../../rust/docs/systems/water-s-shapes.md)): five sizes from 1,240 to 60 m, small ones running into large ones, by a rule
  of the place alone, on the card and the processor alike. Before, dimples from 12 km up and blobs of rock and grass from the ground. Every world with air has its land moved by them.
  Against the reference over world 3000's mountains (22.7 N, 40.9 W, noon), 1 to 100 km: 0.56 to 2.25 by the parts' means, 0.58 to 2.24 before.
- **Rock ledges, the slopes of fallen stones under them, and fans** (N2, the same page): steep slopes have hard layers of rock, tilted and broken off, never a line round a hill; a gully that
  reaches flat ground goes on as a low fan. The rivers' beds, banks and bars were there already (9a). The relief's height and its slope are now one function's (`laid_`), where they were two
  written side by side. Against the reference at the same place: 0.61 to 2.30 by the parts' means, 1 to 100 km.
- **The ground by what made it** (N3, and N6's wet by its water; [the ground](../../../rust/docs/systems/ground.md)): covers meet along the land's own hollows and rises down to a stride, not in
  round patches with cut edges; steep slopes are stony, near and from afar alike; the patches underfoot crumble at their edges; the ground is wet and silted by its water. Materials were met by
  their heights already. Against the reference at the same place: 0.44 to 2.32 by the parts' means, 1 to 100 km (10 km: 1.63 before, 0.44 now).
- **Its relief lit truly** (N4) and **wet ground** (N6): the ground's crevices see less of the sky, by the heights kept in its rings, as light on the whole as before; wet ground is darker and glossy,
  the sky and the star given back by its slant, where it was a paler patch. Its bumps are seen by parallax as before (the owner, 2026-12-13: no mesh moved).
- **What lies on it from the same truth** (N5): stones gather where a slope is painted stony and under its cliffs, grass thins there; a river's pebbles on its gravel and dead wood in the woods were placed
  so already by the plants' own rules.
- **Its rings the finest pages** (N1): each ring is the mean of the finer one, measured: within 0.3 % at three places, so nothing was to be corrected. **Not done, a change to the plan**: the band
  from 130 m to 1 km read from more rings, a gain of speed alone. Past 130 m the land's colour hangs on how one looks at it (its crowns hide its floor by the slant), which no picture painted from
  above keeps; it waits with the speed pass.
- **What steps 5 and 6 cost** (the land's colour, ms a frame; world 3000, 2560 by 1440, RTX 4060 Ti, 2026-12-23):

  | | before step 5 | after step 5 | after step 6 |
  |---|---|---|---|
  | standing at a river's bank | 4.3 (its river as ice) | 5.8 (its river as ice) | 9.8 |
  | standing on a mountain's gravel | | 6.2 | 7.0 |
  | mountains from 1 km up | | 6.5 | 7.1 |
  | open sea from 1 km up | 19.1 | 21.3 | not timed again |

  At the bank all 4 ms came with the last of step 6's commits (`bbb77adb`), which also made the river water where it had been drawn as ice: its waves are 1.3 of them, some 0.7 is what the dry
  ground costs more everywhere, and **some 2 are not explained yet**. It was 10.8 at first: a river's covers are now worked out only as deep as wet ground reaches. The open sea alone is over the
  budget of 10 ms, before these steps too. Both for the speed pass.
- **The speed pass on them** ([14](../14-finishing-the-game.md), its phase "Speed"; 2026-12-23), the land's colour, ms a frame, 2560 by 1440, RTX 4060 Ti, nothing else open, before and after from one start of the game:

  | | before | after | what was saved |
  |---|---|---|---|
  | open sea from 1 km up | 24.4 | 5.7 | its near land and its planet, worked out under it: a small program of its own ([the sea](../../../rust/docs/systems/the-sea-seen.md)) |
  | standing at a river's bank | 9.8 | 8.6 | the waves' groups dividing whole numbers (0.8); the covers' tones mixed near its water where a ring holds the ground (0.3) |
  | mountains from 1 km up | 7.1 | 6.9 | the relief's rise read twice |
  | mountains from 100 km up | 12.3 | 10.6 | the same |
  | a coast from 400 km up | 22.2 | 4.5 | near land worked out under the pages baked for afar, which hide all of it ([the land](../../../rust/docs/systems/land.md)) |
  | from 1,100 km up | 21.7 | 4.1 | the same |
  | from 4,000 km up | 14.0 | 2.9 | the same |

  At the same instant no pixel over 1 of 255 from the game before, in fourteen views. The bank's 2 ms not explained were its covers, worked out again near its water where a ring holds the ground: 1.7 of them
  are left, as its season and its wet ground are asked there. From 100 km up is the one of these still over the budget of 10 ms: its slopes, finer than its mesh.
- **What costs most, on foot, low and high** (the same day, p6-03), as above, each in the game of that noon and in the same with these pieces:

  | World 3000 | colour before | after | the whole frame, frames a second |
  |---|---|---|---|
  | a jungle from 300 m up | 13.7 | 4.7 | 47 to 84 |
  | a wet forest, on foot | 14.3 | 6.0 | 44 to 70 |
  | a wood, on foot | 8.3 | 3.1 | 55 to 74 |
  | a heath, on foot | 9.8 | 6.9 | 55 to 67 |
  | wooded slopes from 200 m up | 16.5 | 10.5 | 47 to 60 |
  | mountains from 60 km up | 11.4 | 7.4 | 57 to 83 |
  | a steep slope of snow, on foot | 18.2 | 15.4 | 44 to 51 |

  What was saved: ground under trees, bushes, grass, stones, the gate and the jumper, worked out and then hidden (they are drawn first now: [the frame's list](../../../rust/docs/systems/frame-list.md));
  the noises of each place read several times over; the land's fine height, worked out again in each pixel where its page holds it ([the land on the card](../../../rust/docs/systems/the-land-on-the-card.md));
  grass and crowns under bare rock and snow that hide them whole. The picture: within 2 of 255 in the near views, from 60 km up 0.16 % of the pixels by more than 1. The steep snow was still well over
  the budget, the wooded slopes just over it: the steep ground is taken up next. Left as it is, since mending it changes the look: from some 40 km up over half the land seen has no page of its own, so coarser relief than it should (a ticket).
- **Steep ground** (the same day, p6-03): past 35 degrees the ground was painted anew every frame, three planes of it, and so was all of a square of 2 m round each rock. Now read from the kept paint, up to 45
  degrees and up to the rock's own lip of soil ([a world on the card](../../../rust/docs/systems/a-world-on-the-card.md)). World 3000, 2560x1440, on foot:

  | | colour before | after | the whole frame, frames a second |
  |---|---|---|---|
  | the steep slope of snow above (on trial, before the mountains moved it) | 15.5 | 4.1 | 52 to 127 |
  | a steep moor among rocks | 13.2 | 8.2 | 59 to 85 |
  | three slopes of ice, a polar desert | 4.8 to 5.7 | 4.6 to 5.5 | 104 to 113, as before |
  | steep scree, two places | 14.3, 20.8 | the same | 54 and 41, as before |

  The picture: the same to the eye side by side, the mean 0.1 to 0.7 of 255 (the snow of the trial 1.8). **Steep scree was left over the budget**, since
  its look changes a little: read from the kept paint, its stones lose their faint doubles and their cracks are softer. The owner, 2026-12-24: "Use the new version". On the land its streams leave, a slope of 41 degrees
  with deep stones went from 71 to 175 frames a second (13.7 to 5.4 ms of land); by day its picture is 5 of 255 apart on the mean, its stones where they were. Where the bumps are shallower than 9 cm nothing changes, to the bit. Past 45 degrees nothing is to be gained (0.2 ms), and it is visibly softer.
- **Flying low** (the same day): every timing had been of a still view, and none had what is painted as one moves. Flying, the near ground's finest rings were painted again and again, too fine to be seen from
  there, and past 130 m up none of them is read at all. Now only what can be seen from so high is painted, each tile from the pieces under it, two a frame ([a world on the card](../../../rust/docs/systems/a-world-on-the-card.md)).
  World 3000, 2560x1440, what a beat takes the card, ms (half of them under, 99 % under):

  | | before | after |
  |---|---|---|
  | a moor, 60 m up at 60 m/s | 19.7, 21.7 | 12.7, 15.8 |
  | a savanna, 60 m up at 60 m/s | 14.1, 16.1 | 10.7, 12.8 |
  | the moor, 200 m up at 100 m/s | 18.2, 19.9 | 14.7, 16.3 |
  | the moor, 10 m up at 20 m/s | 10.8, 15.8 | 10.9, 14.3 |

  The picture: the same to the bit, on foot, at 25, 30 and 60 m up, and all six rings.
- **The land's shape** (the same day): the pass `pack`, in every view. Its cost is what it writes, hardly what it draws: the half of the land behind one's back left out, the same time to a hundredth, so
  that was not kept. Its fifth layer, how far each pixel is, had been read by nobody since the edges are smoothed over the frames (2026-12-20): gone, from the painter of the near ground too
  ([the land](../../../rust/docs/systems/land.md)). World 3000, 2560x1440, ms a frame:

  | | before | after |
  |---|---|---|
  | on foot, a moor | 2.3 | 1.7 |
  | on foot, a savanna, half of it sky | 1.4 | 1.0 |
  | 200 m up, wooded slopes | 2.7 | 1.8 |
  | 400 m up, looking down | 2.1 | 1.2 |
  | 12 km up | 3.1 | 2.2 |
  | 900 km up | 3.7 | 2.3 |

  The picture: the same to the bit in four of the six; the grass's own sway on foot, one value in a hundred thousand apart by 1 of 255 from 12 km. The four layers left could be three (48 bytes: 0.2 to 0.3 ms
  more), each pixel's place worked out again from its depth: not made, that would move the grain of the ground by a hair.
- **The land's colours past the near ground** (2026-12-24): a program that holds the near ground's rings, colours and depth is slower on land that uses none of them, so the tiles wholly past it have one without
  ([the land](../../../rust/docs/systems/land.md)); from 4.5 km up, where the far air alone is seen, the near air is no longer worked out under it; and no size of the woods that is lost in its pixel is. World 3000,
  2560x1440, ms a frame of the pass `colour`:

  | | before | after |
  |---|---|---|
  | on foot, a moor | 5.6 | 5.4 |
  | 200 m up, wooded slopes | 8.2 | 7.8 |
  | 400 m up, looking down | 11.1 | 9.9 |
  | 1.5 km up | 5.3 | 5.2 |
  | 12 km up | 9.7 | 8.7 |

  The picture: the same in all seven views looked at, two values in a million apart by 1 of 255 at most. Tried and not kept: the noises' numbers made another way (no quicker); its water, craters, lamps and
  waves left out in turn (0.1 ms at most each). The trees do not cut the land up into slivers dear to draw: 3 to 7 % more points worked out than seen.
- **The land's fine relief from high up** (2026-12-24): from some 900 m up more pages of it were wanted than there are, and the nearest ground had none: its light lost its finest slopes, its young craters
  their pale dust, and each pixel worked its height out again. From there a page holds a whole piece, not a quarter of one ([the land's pieces](../../../rust/docs/systems/the-lands-pieces.md)): as sharp on
  the screen, four times fewer. Seed 3000 and its airless moon, 2560x1440, frames a second with nothing to wait for:

  | | before | after |
  |---|---|---|
  | 1.5 km up | 122 | 133 |
  | 12 km up | 75 | 104 |
  | 40 km up | 70 | 91 |
  | 150 km up | 105 | 115 |
  | the moon, 3 km up | 162 | 169 |
  | the moon, 30 km up | 119 | 140 |

  On foot and at 4 km, the same as before. The look: the same but where a page was missing, whose relief and dust are back. Flown from 3,000 km to the ground and back in a minute: 24 frames of 3,600 with a jump, 21
  before, none where the pages change sort.
- **The near ground's colours, from one's feet to 700 m up** (2026-12-24): its program held all of the planet's rules from afar in tiles that show none of it, and the card worked on fewer pixels at once for that,
  though none of it was ever run; and from 500 m up each of its pixels summed the far air in eight steps, which the far land reads from a picture ([the land](../../../rust/docs/systems/land.md)). 2560x1440, frames a
  second with nothing to wait for:

  | | before | after |
  |---|---|---|
  | on foot, a moor | 87 | 101 |
  | on foot, a meadow by the sea | 117 | 122 |
  | on foot, a desert (seed 66) | 171 | 189 |
  | 200 m up, wooded slopes | 85 | 100 |
  | 400 m up, looking down | 75 | 103 |
  | 600 m up | 72 | 119 |

  From 1 km up, over the sea and on the airless moon, the same as before (the moon 167 to 171 from 600 m). The picture: the same to 1 of 255, but for the waves, which are never twice the same. A sliver of sea along
  a shore, some 200 pixels of a picture, could fall in a tile told to have none, as it already could farther off: `sort` now goes by the lowest of each four pixels (0.06 ms).
- **The fifteen slowest places of the first survey, timed again** (2026-12-24): all of them quicker, from 1.0 to 2.5 times; the slowest is now the floor of a wet forest. 2560x1440, frames a second:

  | | first | now |
  |---|---|---|
  | a wet forest from 200 m up | 48 | 105 |
  | a jungle from 300 m up | 49 | 97 |
  | a wet forest, on foot | 55 | 92 |
  | snow from 300 m up | 58 | 139 |
  | mountains from 20 km | 63 | 104 |
  | tall grass | 72 | 139 |
  | a savanna | 75 | 178 |
  | mountains from 5 km | 82 | 127 |
  | a bog with pools | 85 | 134 |
  | scree | 94 | 209 |

  The last of it: the wet forest's trees drawn the nearest first (86 to 92: [trees drawn](../../../rust/docs/systems/trees-drawn.md)), and the rivers' carving, which each pixel within 220 m of a river works out, its
  numbers unpacked where they are read, not all at once (0.1 to 0.3 ms in every view, the picture the same to the bit from 200 m up to 40 km).
- **The sea without its floor where it cannot show** (2026-12-24; [the sea](../../../rust/docs/systems/the-sea-seen.md)): more than half of what open sea cost was its floor's hills, a kilometre and more under water. They
  are told to lie within some tens of metres before any is worked out, and by that left out. Frames a second, 2560x1440: standing by a cold sea 151 to 205, 106 to 138 over it from 1 km, 119 to 193
  over a warm one, 115 to 174 over a frozen one, 125 to 161 from 900 km; by the edges of its ice as before. The picture is the same, compared in sixteen views.
- **Grass and tree crowns seen from afar** (2026-12-24; [the land](../../../rust/docs/systems/land.md)): what each cover's are seen as was written out for all fourteen covers with grass and all eleven kinds of
  crowns, where a place has one or two covers. Now only those there are are summed. World 3000, 2560x1440, ms a frame of the pass `colour`:

  | | before | after |
  |---|---|---|
  | 12 km up | 5.4 | 5.0 |
  | 40 km up | 5.5 | 5.1 |
  | 200 m up, wooded slopes | 3.5 | 3.3 |
  | a jungle from 400 m up | 6.3 | 5.9 |
  | a savanna from 300 m up | 4.2 | 3.7 |
  | a meadow from 600 m up | 6.2 | 5.8 |
  | a steppe from 1.5 km up | 5.4 | 5.1 |

  From 900 km up as before. The picture: the same to 1 of 255 in all eight. Tried and not kept: the covers' shares worked out with one division in place of many, and left early where one takes all (under 0.1 ms, on some views none).
- **Near worlds, lighter** (2026-12-24; [a world flown over](../../../rust/docs/systems/a-world-flown-over.md)): each world drawn beside one's own drew the picture of its far air every beat, 0.43 ms, on a moon
  without air too, where nothing reads it: none is drawn there now. And its scene is drawn only in the part of the window its ball and its air take. On the card at 1600x900, seed 107's small moon from
  1,500 km 0.54 to 0.12-0.28 ms a frame (two timings), its middle moon from 3,000 km 0.82 to 0.41-0.44, all of it by the air; the part of the window saves world 3000 from its moon, 9,000 km off, 0.3 ms of its sky (5.05 to 4.75 in all; 11.4 to 10.7 at 2560x1440), a moon nothing. Where there is air, the picture's two halves (its light, what it lets through) come of one sum, no longer each of its own.
- **A near planet with its far land prepared** (2026-12-24, the owner: "Yes, give it"; [the land baked for afar](../../../rust/docs/systems/the-land-baked-for-afar.md)): a planet drawn beside one's own world looks as from its
  own orbit, and costs half: world 3000 from its moon, 9,000 km off, 4.24 to 2.17 ms a frame at 1600x900, 9.26 to 4.67 at 2560x1440, for some 210 MB more of the card's memory; a moon without air has it only as one nears it. Flying over
  to it, both worlds keep what was prepared. On the same way two late frames mended, one there before: the first beat of a world drawn beside took its eye from a place not worked out yet (222 ms, its whole
  far land looked through), and the world left had all its map's squares sent to the card again (60 ms): 47 ms at most now, on that test's flight.
- **From world to world without late frames** (2026-12-25; [a world flown over](../../../rust/docs/systems/a-world-flown-over.md)): the scene of a world drawn beside one's own is opened on a job's thread (40 ms of a frame
  before), so is that of the world one leaves, as its switch comes near; what a world begins with is worked out on one, and a moon's map goes on the card four squares a frame. From the planet to seed 107's small
  moon, 1600x900: the switch 55 to 6 ms, the slowest frame 126 to 39. All the worlds drawn in a frame are drawn in the same pictures but for their colour and their depth: some 120 MB less of the card's memory a near
  world, 280 at 2560x1440. The picture the same.
  The day's second part: the grounds of the other planets of one's sky, 13 to 23 ms of a frame each, are made on a job's thread, their mean taken from a table, and one come in no longer has every
  planet's light worked out again; a world drawn beside has its far land asked for once all it needs to be drawn whole is there; at the switch the other planets' balls keep their ground (for one frame they stood
  plain, without their bands). That flight timed alone: half its frames in 2.2 ms, the switch 7.8, three over 14 on the way (34, 27, 17), one after another.
- **A small moon of ice white from afar and near** (2026-12-25; [the land's plates and its sea](../../../rust/docs/systems/plates-and-sea.md)): it went dark, then dark in patches, as one came near: its lumps stand kilometres over its
  sphere, and the near land took all of it for mountains, bare rock over its ice (`ground.wgsl` `coversHere`). And a moon whose ice begins under -200 degC had none of it near (`KEPT_COLDEST_`).
- **The far planet's colours** (2026-12-24): its covers' tones summed over those there are, not all 32 each time: 0.1 ms less from 12 km up and over wooded slopes. The picture the same to 1 of 255.
- In the Planet Viewer: "Its ground underfoot", a square of 0.5 to 5 km round the place clicked: by a low star, by what made it, by how wet it is.
- **Water one walks through** (not in the plan; the owner, 2026-12-23: "have the player walk through the water for now, no collision with it, so that underwater land can be seen too";
  [the sea](../../../rust/docs/systems/the-sea-seen.md)): on foot or flying free, one goes down through rivers, lakes and the sea to the bed, down to 250 m under its top, its floor level from
  there. The beds were land already, kept with their depths. From under the water they are drawn as land, each colour lost by its way through it. Not made: waves seen from below, what grows there,
  swimming, its sounds; from over it the water hides one's legs as before.
