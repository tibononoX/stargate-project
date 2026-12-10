# The puddle jumper (asked for by the owner, 2026-12-10)

Atlantis's little gate ship as a 3D model made by code, as the gate, the DHD and the trees are. "Make a 3D model of this puddle jumper
spaceship, focus on the version with its pods on the side closed for now." Shown in the 3D model viewer (/tools/models, "The puddle
jumper"); not in the game or in Play in 3D yet. No new dependency.

## What was chosen (the owner, 2026-12-10)

- **Its measures are the Carter Addon Pack's model's** (Garry's Mod's Stargate pack; its jumper by Iziraider, CC BY-NC-SA 4.0): "Their model
  dimensions is pretty much right, and some details too, it's just an old model." "Just measure stuff, don't implement their 3d model
  into our game, but you can observe it to understand the end goal. So use it, to make blueprints for example, and correlate those with the
  pictures I sent you earlier, to build a proper model." Nothing of theirs is in the repo or in the game: its files, the blueprints drawn
  from it and the tools that draw them are kept outside it.
- **Its details are after their pictures** (sixteen renders of a newer maker's model, kept outside the repo too): "Stick to the reference
  pictures, don't copy it bit by bit but follow the same process as you did for the Stargate." Its plates, its window's outline and its
  hatch are ours, drawn in the same manner (long stepped plates, corners cut at 45°), not traced.
- **Pods in, for now.** The pods out, the hatch open and its ramp come later (docs/BACKLOG.md).
- **In the 3D world's painterly light** (the trees' own: warm sun, cool shade lit by the sky, the ground's light from under).

Two tries were thrown away the same day: one from memory of the show (too short and tall, its rear upright), one from the pictures alone
(a round tube, too narrow: perspective hides how wide it is). The owner's words on the first: "it's really a cylinder with the same
slanting from each end, with details on top."

## What the blueprints gave (`src/tuner/ships/jumper.ts`)

Their model was read into plain numbers (its 20,828 corners, its triangles by material, its parts by bone: it stands with its pods in),
drawn flat from its side, from above, from in front and from behind with a grid in metres, and measured:

- **Its proportions**: 476 long, 182 wide, 125 tall in its own units: 3.8 times as long as tall, 1.45 times as wide as tall.
- **Our size**: 9.9 m long, 3.78 m wide, 2.6 m tall (2.08 cm a unit), chosen so that one stands inside (2.3 m under the roof) and its seats
  are a person's (1.36 m to the headrest). It goes through our gate (5.2 m across inside) with 0.7 m to spare all round. A choice, not a
  measure: `JUMPER` holds it; fans' own figure of 8 m long would make it 2.1 m tall.
- **Its section is an oval, flat under**: widest 1.22 m up (1.9 m from the middle); over that an arch a little sharper than an ellipse
  (power 1.9), under it the lower part of an ellipse 1.75 m tall, cut flat at the ground 1.36 m from the middle. `halfAt`; within 4 cm
  of theirs all round.
- **Its nose leans 41.5° from the ground**: its cut runs from a thin lip at the ground 2.9 m back to the roof. The cut's face is the
  tube's own section seen aslant; the windshield is in its upper half, 2.1 m wide, from 1.15 to 2.05 m up, its head's corners cut.
- **Its rear is one flat face leaning 59.4°**, the same way as the nose (its roof 1.5 m further back than its floor): a parallelogram
  from the side. The hatch in its middle, 1.3 m wide, nearly to the roof.
- **The pods' covers** are the tube's lower side up to 1.53 m, over the rear 46 % of its length, their front edge leaning as the rear
  does; ahead of them a lower cover (to 1.06 m, 1.85 m long) leaning the same. A six-sided plate sits over the pods' upper edge about the
  ship's middle.
- **Inside**: the floor 0.18 m up; the seats 1.5 m behind the glass; a console running forward under the glass.

## What is carved along its sides (the owner, 2026-12-10: "should match the reference pictures as in the show")

Their model's texture is nearly blank, so the show's pattern is read off the owner's picture of its side (pods in). That picture is laid
flat over our hull's side by its four corners (the roof's ends, the keel's), our lattice of cells drawn over it, bent as the hull's round
shows from where the picture was taken; each line is then read off cell by cell (`jumper.ts`, "What is carved along its sides"):

- **The six-sided plate**, long, a point fore and aft, a rim round it: 1.24 to 1.96 m up, about the ship's middle (the blueprint has one
  there too, at those heights).
- **A belt** from its rear point back to the rear, 1.5 to 1.67 m up; under it **the pod's cover**, whose front seam steps forward as it
  goes down; ahead of that **the smaller cover**, to an upright seam under the nose.
- **Long lines along the shell** over the six-sided plate, stepping up towards the rear; a box at the rear; lines running back from the
  roof's edge.
- **Low on the covers**: sunk slots, thin plates that step, long stepped lines.

A line is carved along the lattice's edges (`Sheet.carve`, `trail`): a thin dark groove with a pale lip, whatever lies on each side.

The pictures' model is shorter for its height than the blueprint's (about 3.1 times as long as tall, against 3.8): laid over ours, its
pattern is stretched along the hull by about 1.4 between the nose and the rear, so every line keeps its place among the others; the
six-sided plate is 2.3 m long for 0.7 m high. Both sides are the same. Not read yet: the roof (our own spine and ridge still), the nose's
face under the windshield, the rear's face.

## What the pictures add

A band round the nose's face and a frame of small tiles round the windshield; the skin's thick edge round the rear's face; a bay sunk
under it with machinery and two red lamps; four seats and lit panels on the console.

## How it is made

- A lattice of cells some 9 cm wide over each surface (the tube; the nose's face; the rear's), each cell at a level: a plate standing
  proud is real relief with its walls. A plate is an outline on the lattice (`path`: so many cells right, up, aslant), so corners cut at 45°
  are exact. Each corner of the mesh knows which of its cell's edges is a wall's foot, a plate's rim or a seam: `glShip.ts` shades them
  (shade gathered at a foot, a rim worn pale, a seam a thin dark line), and sets the tiles round the windshield from its outline.
- The tube is cut by the nose's plane and the rear's.
- About 37,000 triangles, made in a quarter of a second.
- Tests: `web/test/jumper.test.ts` (its size and proportions, its section against eight points of the blueprint, both ends' lean, that
  it goes through a gate).

## What is not done

- The pattern is read by eye off one picture, to about a cell (9 cm); the roof, the nose's face and the rear's are not read yet; the cabin
  is boxes.
- No levels of detail, no sound, nothing in the game.
