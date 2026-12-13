# Made lighter, and its levels of detail (2026-12-13)

The owner, once the model was whole: "I consider the model complete in its features. Can you optimize it as much as you can, without sacrificing any
details up close? It'll need LODs too."

## Where its cost was (measured)

- 94,851 triangles shut, sent as 284,553 corners (each triangle its own three), of which only 98,504 differ; 31 parts, each drawn in several passes; built
  in under a second.
- By where they are made: its inside 42,000 (the four seats 17,160, the cabin's walls and floor 8,211, the cockpit's desks and panels 6,408, the controls
  4,851, the leaning wall and its door 3,446, the dashboard 1,104, the lit sheets 928), its hull 29,487, its pods with their bays 19,431, its weapon bays
  1,605, its ramp 1,475, the windshield's frame 745.
- 1,223 of the hull's triangles are under a square millimetre: slivers where surfaces are cut along the hull's bends.

## Nothing seen changed

- **Each corner once** (mesh.ts `indexed`, glShip.ts `upload`): a part goes to the graphics card as its corners, each once (the same in every float as
  another, it is that one), and the triangles as which corners they are; those with no area (two corners the same, or three on a line) are left out. 99,089
  corners where there were 284,553, 7.4 MB where there were 18.2; 298 triangles fewer drawn. Done once when the ship is first drawn, 86 ms. A view rendered
  before and after: the same picture (no pixel differs in one, a pixel or two in the other).

- **Plainer seats** (the owner, after: "Simplify the seats, the cushion's details are too much"; seat.ts `HIP`, `SHOULDER`): each back's twelve small pads
  became one cushion over each shoulder and one at each hip, either side of its dark field; 3,816 triangles fewer, the ship 90,972 close up.

## Its levels of detail (`detail.ts`)

- **Made from the same code, coarser** (`makeJumper(shape, level)`, `madeAt`, `detail`): what makes it reads the level it is made at. Level 0 is the model
  as it is, all of it, for close up.

| Level | Taken while a metre of it is on the screen | Triangles, shut | What is coarser |
|---|---|---|---|
| 0 | 50 pixels or more (a centimetre half a pixel) | 90,972 | Nothing |
| 1 | 18 to 50 | 64,509 | Its section's corners every 8 cm, not 4 (the curve then strays half a millimetre); the day's light worked out twice as far apart; the seats' corners not cut, their round edges in one step; rods and boxes under 2 cm left out |
| 2 | 5 to 18 | 37,245 | Corners every 14 cm, light three times as far apart; no rubbed edges (thinner than a pixel there); in the cockpit only its walls and lit panels, no seats, desks or dashboard; the pods' cradles and the cylinders in their bays left out; what is under 5 cm left out |
| 3 | under 5 | 14,472 | Corners every 25 cm, light four times as far apart; its inside a dark lining alone; no faces standing out of the plates, no recesses, no walls to its plates, no drones; what is under 20 cm left out |

- **Which one** (`levelFor`): as many pixels as a metre of the ship takes on the screen; past a bound by 12 % either way before it changes, so that it does
  not flicker. The model viewer takes it so (`&lod=0` to `3` pins one, to look at it), each level made once when first wanted; its line under the model
  says how many triangles each is.
- **Checked by looking**: each level drawn from as near as it is taken and level 0 from there, the same view (30 m for level 1, 80 for level 2, 290 for
  level 3): 58, 52 and 57 dB alike, nothing to be seen apart once the window was kept open (below).
- **A window that shut**: at level 1 the cabin's inside, made from the coarser section, lost the hole for the windshield in its face; the camera, seeing its
  back, did not show it, but the sun's picture did, and the cockpit went dark. The inside's outline is made from the finest section at every level.
- `test/jumperLevels.test.ts`: level 0 as made; each coarser one under 72, 42 and 17 % of it; its outline from six sides the same as level 0's to 2 % of a
  grid as fine as a pixel is from as near as it is taken; its hull's curve within a quarter of a pixel of the true one (the outline alone let a section
  six times coarser by); its windshield open; all its moving parts at every level; the levels taken as the screen asks,
  with their margin. Four faults put back on a copy, each caught (`faults2.py`, outside the repo).

## Not done

- The game does not draw the jumper yet; when it does, it takes these levels as the viewer does.
- Faces never seen were not taken out: nothing showed them to be worth it beside the levels, and what the sun's picture needs had to stay.
