# The puddle jumper (asked for by the owner, 2026-12-10)

Atlantis's little gate ship as a 3D model made by code, as the gate, the DHD and the trees are. "Make a 3D model of this puddle jumper
spaceship, focus on the version with its pods on the side closed for now." Shown in the 3D model viewer (/tools/models, "The puddle
jumper"); not in the game or in Play in 3D yet. No new dependency.

## What was chosen (the owner, 2026-12-10)

- **Its shape is their pictures'** (sixteen renders of a maker's model of it; kept outside the repo, never committed). The first try, drawn
  from memory of the show, was a flat-sided loaf: "the shape itself is not right, it's really a cylinder with the same slanting from each
  end, with details on top. Stick to the reference pictures, don't copy it bit by bit but follow the same process as you did for the
  Stargate." So its proportions and main forms are measured on the pictures, as the gate's were; its plates, its window's outline and its
  hatch are ours, drawn in the same manner (long stepped plates, corners cut at 45°), not traced.
- **Pods in, for now.** The pods out, the hatch open and its ramp come later (docs/BACKLOG.md).
- **In the 3D world's painterly light** (the trees' own: warm sun, cool shade lit by the sky, the ground's light from under).

## What the pictures gave (`src/tuner/ships/jumper.ts`)

Read on the side view, the two closed three-quarter views, the view from above and those of its rear and underside, with a grid laid over
each:

- **A round tube**, 3.1 m across, on a low keel (0.2 m high, some 2.4 m wide, flat under): 2.7 m tall in all, 8 m long (three times as long
  as it is tall; 8 m is also the length fans give it). It goes through our gate (5.2 m across inside) with over half a metre to spare all
  round.
- **Its nose is cut aslant**, some 37° from the ground: the cut runs back 3.2 m from the blunt lip (0.3 m high) to the roof.
- **A flat board lies on that cut**, the windshield in its upper half. Its head is the tube's own cut (an arch); from its "ears" down it
  is as wide as the tube at its widest, so its lower corners stand out past the tube's round. A band runs round its edge.
- **The windshield** takes about 45 to 85 % of the way up the board and 60 % of its width, wider at its foot, a frame of small tiles
  round it. Behind it: four seats, two and two, a console with lit panels.
- **Its rear leans the same way** (its roof further back than its keel). The roof's shell ends upright, a hood; the sides' end leans a
  little, and under them steeply; the hatch is a plane of its own deep under the hood, leaning some 59°, a pod's end (its engine's face)
  at each side of it.
- **The pods, in**: each side's two covers are the tube's lower side, from the keel up to some 22° over its widest, the rear 45 % of its
  length; flush, a seam round each. A six-sided plate comes down over their upper edge at mid-length.
- **Under it**: a bay sunk in the keel, machinery in it, two red lamps.

## How it is made

- A lattice of cells some 9 cm wide over each surface (the tube and keel; the board; the hatch), each cell at a level: a plate standing
  proud is real relief with its walls. A plate is an outline on the lattice (`path`: so many cells right, up, aslant), so corners cut at 45°
  are exact. Each corner of the mesh knows which of its cell's edges is a wall's foot, a plate's rim or a seam: `glShip.ts` shades them
  (shade gathered at a foot, a rim worn pale, a seam a thin dark line), and sets the tiles round the windshield from its outline.
- The tube is cut by planes: the nose's, and two at the rear. The board's rim, its band and the rear's lip are swept along their outlines.
- About 28,000 triangles, made in a fifth of a second.
- Tests: `web/test/jumper.test.ts` (its size, that it is a round tube, that both ends lean the same way, that it goes through a gate).

## What is not done

- Checked by eye against the pictures from three matching views (side, three-quarter front, from above); no camera was solved as for the
  gate, so its measures are good to some 5 %.
- Its plates are sparser and plainer than the pictures'; the cabin is boxes; the pods' ends at the rear are our guess (no picture shows
  the rear with the pods in).
- No levels of detail, no sound, nothing in the game.
