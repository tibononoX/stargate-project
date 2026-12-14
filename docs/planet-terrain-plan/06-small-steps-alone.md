## Small steps alone (2026-12-12)

**Seen** while the grass was reworked, as it follows the ground's own borders: two covers' border running in regular teeth one to two metres long underfoot
(world 3000, a desert's edge at 22.4589, 57.4487), and dotted lines a pixel wide where two of the land's pieces meet, on snow, sand and the sea.

### Why

The graphics card works in 32-bit numbers. A place's way out from the planet's middle (a unit way) goes there by 0.45 m a step on a planet of 7,589 km, and a
noise read from it, its cells counted in hundreds, by up to 1.2 m. Whatever the height maker still read so trembled from one point to the next:

- **The rolling land** (`midAt`): by 2 to 9 mm. Nothing by itself; but a slope is that tremble over a step of 1.2 m, up to 0.0067 off, where the land's own
  changes by under 0.002 from one point to the next: a border laid by the big forms' slope steps aside with it. That was the teeth.
- **Where it lies** (`shapeOf`, the map read 900 m round each point): by up to 35 cm at the edges of valleys' floors, slopes 0.23 off.
- **The map itself** in the pieces coarser than depth 13 (the finer have its places worked out by the processor, `exactRead`): steep land by metres.

Each piece trembled its own way, so the points two pieces share stood apart: a few millimetres on plains, 30 cm as a rule and up to 5 m on far mountains. That was
most of the dotted lines. The rest is every mesh's: two pieces' edges meet only to the card's rounding, and a finer piece's every other point lies on a coarser
one's longer edge, a 256th of a pixel off it. The sea's did, its heights the same to the last bit. Such a gap is one of a pixel's four samples wide.

### What was done

Nothing of the land is read from a place's way out any more: the processor works out, in doubles, where a piece's middle is in each thing read, and the card goes
from there in small steps, as its relief already did (relief.ts `cellsOf`).

- **The rolling land and how cut it is**: place.ts `wideCells`, globeGlsl.ts `WIDE_GLSL`. The far land's own shader keeps `midAt` (nothing near is drawn by it).
- **The map**: terrain.ts `mapSteps`, terrainGlsl.ts `placeBy`, at any depth, across the cube's faces. From depth 13 its exact places as before, now worked out on
  the piece's own edges (two pieces read their shared points at the same places), with the six places round each corner (`ring`). The seven places a point
  reads (its own, the six round it) in one loop, compiled once.
- **Heights** counted from a whole number of metres near the piece's own (`u_high`): 32 bits then keep them to a fraction of a millimetre, not half of one.
- **What a point keeps**: its slopes in even 16-bit steps (terrain.ts `slopeKept`; half floats were eight times coarser on steep ground); its climate and where it lies in two whole numbers
  (terrain.ts `KEPT`), a step of its warmth 7 cm of height. In half floats it went by 2.4 m from 16 °C up, and a hollow's depth by whole metres, some 10 m
  of height each: a hollow's woods ended in steps 2 to 5 m long. The same room on the card.
- **Each quarter drawn a hair past its edges**, on the land beside it (terrain.ts `OVERLAP`, `overlapAt`; terrainGlsl.ts TERRAIN_VS): a 32nd of its grid's step
  where the land runs straight on (7 cm at the finest), less the more it bends there, so that no edge moves by more than a 1,024th of a step (2 mm underfoot, a
  fiftieth of a pixel far off).
- **A slope nobody read** taken out of the terrain's vertex shader: each point worked out its own from its four neighbours, for the old ring mesh's sake, and every
  pixel then took its piece's kept ones (phase 7). Not a pixel changed, a tenth of the land's time saved near the ground.
- `terrainHoles()` counts the gaps narrower than a pixel too (glTerrain.ts `gapsIn`): by whole pixels it had found none where there were hundreds.

### What it gives (world 3000, the owner's card, Direct3D)

| | Before | Now |
|---|---|---|
| The finest pieces' heights against the land in doubles, at the desert's edge: spread, worst | 2.0 mm, 8.9 mm | 0.05 mm, 0.16 mm |
| Their big forms' slopes: spread, worst | 0.0020, 0.0067 | 0.00005, 0.0002 |
| `compareTerrain()`, the finest pieces: worst, mean (the coarser the same as before: what their spacing fades) | 8.3 mm, 2.8 mm | 0.2 mm, 0.0 mm |
| Points two pieces share, the finest, on the plain | 1.3 to 7.7 mm apart | 0.04 mm |
| The same on a snowy range 4 km off (depth 12): spread, worst | 29 cm, 4.9 m | 6 mm, 7 cm |
| The land drawn against the land walked on, round one's feet at four places: worst | 0.9 to 5.2 cm | 0.2 to 0.8 mm |
| Gaps in ten views (sand, ice, sea, a coast, snow; 30 m to 2 km up) | 791 | 0 |
| Gaps in a hundred views drawn at random over mountains, from walking height to 60 km up | 3,653 | 7, six of them from over 10 km up |

Its cost: less than none. The land's time on the card at 1584 by 835, before and now: 4.18 and 3.71 ms at 12 m up, 5.58 and 5.29 at 400 m over mountains, 6.24 and 6.18 at
10 km (the overlap itself some 0.03 ms). A piece made: 88 µs on the card both, some 0.1 ms on the processor both. The maker compiled: 2.0 s and 1.6 (four copies of the map's
reading in it, one now).

Tests: web/test/terrainSteps.test.ts does the card's arithmetic again, every number rounded to 32 bits, against doubles; and sends rays between two pieces' edges.

### How far past its edges

Measured, not reasoned (two guesses were wrong): mountains seen from walking height to 60 km up, every way, each view counted with every rule in place. In 48 views: nothing
past the edges 339 gaps; a 128th of a step everywhere 8, a 64th 17, a 32nd 33, a 16th 66. Two strips over each other, each bent its own way, open slits of their own,
the wider the more; and so wide they moved sharp crests along the pieces' edges by up to 3 pixels. Less where the land bends, in 60 other views: 2, where nothing past
the edges had 357. At the high edges alone, or straight on in its own plane instead of on the land beside it: worse.
A narrow strip hung from each edge instead, under the land beside it, left none and moved nothing, but cost 0.9 ms of the land's 4 to 5: however thin, each strip is
shaded as land on every pixel it touches.

### Left (docs/backlog/02-the-worlds.md)

- **Borders stepping aside by some metres** where they cross an edge between two of the map's finest cells (600 m): its heights are read in straight lines between
  them, so the land's slope itself jumps there (by 0.02 at −23.5789, 166.6174: a border 2.3 m aside). The land's, the same in doubles.
- **The climate's year** (the summer's warmth over its mean) is read through the card's own filtering, in 256ths between two cells: steps of 0.004 °C, half a metre
  of height. Two such steps found along 3 km of one range, none at two other places: not worth four more reads a point.
