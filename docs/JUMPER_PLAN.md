# The puddle jumper (asked for by the owner, 2026-12-10)

Atlantis's little gate ship as a 3D model made by code, as the gate, the DHD and the trees are. "Make a 3D model of this puddle jumper
spaceship, focus on the version with its pods on the side closed for now." Shown in the 3D model viewer (/tools/models, "The puddle
jumper"); not in the game or in Play in 3D yet. No new dependency.

## What was chosen (the owner, 2026-12-10 and 11)

- **The screen-used model leads** (2026-12-11): a card of it they sent, "Stargate Now"'s (its renders from above, in front, behind and
  the side, and its size "from official 3D screen used studio models"): "Refer to that to choose best", "Use the patterns and references
  from the card I sent as much as you can, it's the actual model they used in the show." **8.6 m long, 3.6 m wide with its pods in (7 m
  with them out), 3 m tall.**
- **Their sixteen pictures of a maker's model** (2026-12-10) for what the card is too small to show: "Stick to the reference pictures,
  don't copy it bit by bit but follow the same process as you did for the Stargate"; "The carved patterns alongside its shell/body should
  match the reference pictures as in the show." Its proportions are close to the card's.
- **The Carter Addon Pack's model** (Garry's Mod; its jumper by Iziraider, CC BY-NC-SA 4.0), which they pointed to for its dimensions:
  "Just measure stuff, don't implement their 3d model into our game, but you can observe it to understand the end goal." Read into numbers
  and drawn as blueprints; it turned out a quarter longer for its height than the card's model and flatter, so it no longer gives our
  size. What it still agrees on: the nose's lean, where the six-sided plate and the pods' upper edge are.
- **Nothing of anyone's is in the repo or the game**: the pictures, the card, their model's files, the blueprints drawn from it and the
  tools that draw them are kept outside it. What is here is measures, and our own mesh.
- **Pods in, for now.** The pods out, the hatch open and its ramp come later (docs/BACKLOG.md).
- **In the 3D world's painterly light** (the trees' own: warm sun, cool shade lit by the sky, the ground's light from under).

Three shapes were thrown away on the way: one from memory of the show (too short and tall, its rear upright); one from the pictures alone
(a round tube, close, a little small); one on the Carter Addon Pack's measures (an oval 3.8 times as long as tall: too long, too flat).

## Its shape (`src/tuner/ships/jumper.ts`)

- **A round tube, flat under**: the card's front view is 1.2 times as wide as tall, a half circle over nearly upright sides. So its section
  is a circle as wide as the ship, its middle 1.8 m under the roof (1.2 m up), cut off at the ground: 2.6 m across under it. `halfAt`.
  It goes through our gate (5.2 m across inside) with 0.7 m to spare all round.
- **Its nose**: the foremost edge is a lip 0.62 m up (the card's side view, the pictures' too); over it the cut runs 2.9 m back to the
  roof, some 39° from the ground (the pictures gave 36 to 40°, their model 41.5°); under it a chin runs back to the ground. The cut's
  face is the tube's own section seen aslant (an egg, widest just under the windshield, as on the card from above), a band round its edge.
- **Its rear** leans the same way, some 65° from the ground: one flat face, a little way in under the skin's edge, the hatch in it.
- **The windshield** (the card, in front and from above): three fifths as wide as the ship, from 1.35 to 2.3 m up, upright sides, its
  head's corners cut, a frame of small tiles round it. Behind it four seats, two and two, and a console running forward under the glass.

## What is carved on it

- **Along its sides**, read off the owner's picture of its side, pods in (the card's side view is the same pattern, too small to read):
  that picture laid flat over a hull's side by its four corners, a lattice of cells over it bent as the hull's round shows from where the
  picture was taken, each line read off cell by cell. The readings are kept as they were taken (`READ`: on the hull of the day) and put on
  today's by `placed`: as far between its two ends, as high for its height; `stepped` brings each line back to level, plumb and 45° steps.
  The long six-sided plate with its rim, about the ship's middle, half to three quarters of the way up; a belt from its rear point back
  to the rear; under it the pod's cover, its front seam stepping forward as it goes down; ahead of that the smaller cover, to an upright
  seam; long lines along the shell stepping up towards the rear; slots, thin plates and stepped lines low on the covers.
- **On its roof**, read off the card's view from above, its perspective undone (how far along, how far from the middle): a slot each side
  of the roof's middle, half a metre out, from the rear two thirds of the way to the nose, wider over its fore third; a collar round their
  fore ends, its arms running back along them.
- **On its nose**, off the same view: a wide trough sunk at its foot under a ledge; stepped lines locking into one another under the
  window, not the same on both sides; a long six-sided bar and a short one over the window.
- A line is carved along the lattice's edges (`Sheet.carve`, `trail`): a dark groove with a pale lip, whatever lies on each side.

## How it is made

- A lattice of cells some 9 cm wide over each surface (the tube; the nose's face; the rear's), each cell at a level: a plate standing
  proud is real relief with its walls. A plate is an outline on the lattice (`path`: so many cells right, up, aslant), so corners cut at 45°
  are exact. Each corner of the mesh knows which of its cell's edges is a wall's foot, a plate's rim or a seam: `glShip.ts` shades them
  (shade gathered at a foot, a rim worn pale, a seam a thin dark line), and sets the tiles round the windshield from its outline.
- The tube is cut by three planes: the nose's, the chin's and the rear's.
- About 31,000 triangles, made in a quarter of a second.
- Tests: `web/test/jumper.test.ts` (its size, its round section, both ends' lean and the chin, that it goes through a gate, the outlines'
  tools).

## What is not done

- **The rear**: the card and the pictures, pods out, show the roof's shell ending as a hood over a hatch that leans under it; ours is one
  leaning face still. No picture shows the rear with the pods in.
- The patterns are read by eye, to about a cell (9 cm); the card's view from above is in perspective, undone by reckoning. The two tick
  plates at the roof's rear, the steps inside the roof's slots and the rear's own pattern are not read; the cabin is boxes.
- No levels of detail, no sound, nothing in the game.
