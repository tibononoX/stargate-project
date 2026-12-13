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
