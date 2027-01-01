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

## Close up too, lighter still (the owner: "Have you optimized the base lod 0 model fully?", then "Yes, all four")

- **The sun's picture kept** (glShip.ts `sunKey`): the ship drawn from the sun, for its shadows, is drawn again only when the sun, the ship (or its level)
  or where its ramp, pods, door and weapon bays are changes; one of the three times it was drawn each frame, most frames.
- **Its inside apart, drawn only from where it shows** (cabin.ts `Rooms`; jumper.ts `outside`, `fore`, `aft`, `box`, `window`, `seen`): made in two apart
  from the hull, what shows through the windshield with the door between the rooms shut (the cockpit, the face's inside, the whole floor, the
  bulkhead's fore face: 28,723 triangles) and the aft cabin (9,083). From in what holds the hull or with the ramp down all of it is drawn; from outside,
  before the windshield's plane, what is fore, and the aft too with the door open; behind that plane, none of it. In the ship's shadow on the grass none of
  it while the ramp is shut: the hull's own covers all it would. Rays from all round, pods and weapon bays in and out, never meet it first from where it is
  not drawn, and the shadow covers the very same ground without it (to 1 cm).
- **The day's light worked out at the same places, in fewer triangles** (gone on 2026-12-29: that shade is no longer in the paint, and those faces are laid whole, [its nooks](../../rust/docs/systems/the-nooks.md); mesh.ts `shaded`, relief.ts `joined`): on a flat face (the nose's, the rear's,
  the ramp's), the pieces a cell was cut in, one for each long thin triangle of the face crossing it, are one shape again, through the corners the light was
  worked out at, but those along a cell's edge where it is what the corners either side give (`EVEN`, a thousandth). Where the face bends the cells stay
  (they follow the bend), and in the cabin too (each corner picks up its lamps' light there); a flat face with the light the same all over is laid whole.
  The faces lit so went from 13,565 triangles to some 5,000. Six views drawn before and after: 60 to 72 dB, one the same picture, a few pixels a little
  apart where the light was worked out between corners (a first try that left out every such corner darkened the inside of a notch: refused).
- **What of the seats is never seen** (seat.ts `pad`, `shut`): the undersides of the cushions that lie wholly within what they stand on (at the hips, at
  the shoulders, the strip and the dark field), 448 triangles; the others' show from below or at the cupped sides and stay. The seats the same picture.
- All told, close up 83,977 triangles where it was 90,972, seven and a half thousand fewer, nothing seen gone; 11,023 short of the 95,000 its test allows.

## Its paint, cleaner (the owner: "make the jumper's texture more uniform, clean", then "add a bit more grain/roughness", "the interior plating too")

- glShip.ts `PAINT` and `METAL`, each of what the paint did after the films (1 each, as it was): the hull's broad patches gone green or rusty at a quarter,
  its brushing at a quarter, its grain (fine, and now a coarser one that still shows from a few metres: `grained`) at 0.7, its grime low down at a fifth,
  its plates' edges rubbed at 0.6 and less unevenly (0.4), the sunk floors' hammering at 0.4, and its paint's own fine bumps (`hammered` three times
  finer) turning the light a little (0.3); the inside's bronze plating's green and gold patches at a fifth, its brushing at 0.3, grained (0.6), its own
  fine bumps 0.15 (at 0.3 they streaked along the windshield's rim).

- **In the Rust game, since 2026-12-25** (the owner: "the same texture improvements to the jumper too, both inside and out"; the stills of the set are with the show's references, tags `Jumper`,
  `Set piece`, `Cockpit`): its hull brushed and rubbed as the gate's metal is (`metal.wgsl` `metal_`), at four tenths of its strength, so that it stays uniform and clean, in place of its patches and grain
  above; its cabin the DHD's bronze (`bronze_`) at four tenths, finer up close. Its edges, its light, its colours as they were.

## Its levels of detail (`detail.ts`)

- **Made from the same code, coarser** (`makeJumper(shape, level)`, `madeAt`, `detail`): what makes it reads the level it is made at. Level 0 is the model
  as it is, all of it, for close up.

| Level | Taken while a metre of it is on the screen | Triangles, shut | What is coarser |
|---|---|---|---|
| 0 | 50 pixels or more (a centimetre half a pixel) | 83,977 | Nothing |
| 1 | 18 to 50 | 61,344 | Its section's corners every 8 cm, not 4 (the curve then strays half a millimetre); the day's light worked out twice as far apart; the seats' corners not cut, their round edges in one step; rods and boxes under 2 cm left out |
| 2 | 5 to 18 | 35,777 | Corners every 14 cm, light three times as far apart; no rubbed edges (thinner than a pixel there); in the cockpit only its walls and lit panels, no seats, desks or dashboard; the pods' cradles and the cylinders in their bays left out; what is under 5 cm left out |
| 3 | under 5 | 13,488 | Corners every 25 cm, light four times as far apart; its inside a dark lining alone; no faces standing out of the plates, no recesses, no walls to its plates, no drones; what is under 20 cm left out |

- **Which one** (`levelFor`): as many pixels as a metre of the ship takes on the screen; past a bound by 12 % either way before it changes, so that it does
  not flicker. The model viewer takes it so (`&lod=0` to `3` pins one, to look at it), each level made once when first wanted; its line under the model
  says how many triangles each is.
- **Checked by looking**: each level drawn from as near as it is taken and level 0 from there, the same view (30 m for level 1, 80 for level 2, 290 for
  level 3): 58, 52 and 57 dB alike, nothing to be seen apart once the window was kept open (below).
- **A window that shut**: at level 1 the cabin's inside, made from the coarser section, lost the hole for the windshield in its face; the camera, seeing its
  back, did not show it, but the sun's picture did, and the cockpit went dark. The inside's outline is made from the finest section at every level.
- `test/jumperLevels.test.ts`: level 0 as made; each coarser one under 75, 45 and 17 % of it (72 and 42 before level 0 got lighter); its outline from six sides the same as level 0's to 2 % of a
  grid as fine as a pixel is from as near as it is taken; its hull's curve within a quarter of a pixel of the true one (the outline alone let a section
  six times coarser by); its windshield open; all its moving parts at every level; the levels taken as the screen asks,
  with their margin. Four faults put back on a copy, each caught (`faults2.py`, outside the repo).

## Its round parts, lit round (the Rust game, 2026-12-27)

The owner: "Can you smooth out those kind of surfaces visually? Without adding more polygons?", of the Tel'tak, "There is some shading issues like this in the jumper as well (the rim of the windshield from pilot view)", then,
over a picture of the window's opening from inside: "I was mainly talking about these". That opening's side in the hull's plate was lit piece by piece, 24 flat ones round each upper corner. It is now lit as one bent face,
by `Mesh::rounded` (`rust/forms/src/jumper/mesh/rounded.rs`), and so are the frame's outer side, the engines' round corners and their necks, the round things on its belly, the lamps' bent sheets, the drones' leaves. Not
one triangle more. Left as they are: the knobs on its desks, whose facets are meant ("its edges bright, one facet more than the next"), and every edge that turns sharply.

## Not done

- The game does not draw the jumper yet; when it does, it takes these levels as the viewer does.
- Faces never seen were taken out only where that was sure (the seats' buried undersides, the inside where it cannot show): no search over the whole ship.
- How long a frame takes was not measured (the owner: "Don't measure times, just do the optimizations").
- `test/jumperRooms.test.ts` (the inside apart, where it is drawn, the rays, the shadow, the sun's picture kept) and in `jumper.test.ts` the light's
  cells (`joined`, a bent face and the cabin keeping theirs) and the paint; ten faults put back on a copy, each caught.
