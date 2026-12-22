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
