# The puddle jumper (asked for by the owner, 2026-12-10)

Atlantis's little gate ship as a 3D model made by code, as the gate, the DHD and the trees are. "Make a 3D model of this puddle jumper
spaceship, focus on the version with its pods on the side closed for now." Shown in the 3D model viewer (/tools/models, "The puddle
jumper"); not in the game or in Play in 3D yet. No new dependency.

## What was chosen (the owner, 2026-12-10 and 11)

- **Redone from scratch** (2026-12-11, evening): "Start from scratch. Get rid of the model you've done so far", with new references:
  fifteen stills of the show (the full-size set piece in the SGC's gate room, from in front, beside its nose, along its side; in the sand
  from both sides and in front; the windshield close; one shot in orbit) and three clips of their own (its side in the gate room, its
  rear with the ramp down and soldiers coming out of it, its underside as it flies off). **The show's own pictures lead** for whatever
  they show; the card of the screen-used model (below) for what only it shows.
- **Cameras fitted by hand** (2026-12-11): "Make me a tool so I can fit the model to the reference by moving the camera and adjusting FOV
  myself, I'll do it for you": the camera match (/tools/match, `src/tuner/match/`): a picture opened from their computer, the model over
  it, its camera turned, slid, brought nearer, widened and its lens centre moved by hand; the cameras kept in the browser by picture and
  saved as a file for the measuring rig, whose camera it is.
- **The card of the screen-used model** ("Stargate Now"'s: its renders from above, in front, behind and the side, pods out, and its size):
  8.6 m long, 3.6 m wide with its pods in (7 m with them out), 3 m tall; its own pictures, fitted together, give some 2.7 m.
- **Set aside**: the pictures of another maker's model (renders, then a 3D print of it): "Disregard this 3d model reference, it's not
  accurate" (2026-12-11, of render 26; the others are the same model). Its nose rises steeper, its windshield dips deeper, its rear has a
  collar and its sides' pattern sits lower than the card's. The Carter Addon Pack's model was only ever measured ("Just measure stuff,
  don't implement their 3d model into our game"): a quarter longer for its height than the card's.
- **Nothing of anyone's is in the repo or the game**: the pictures, the clips, the card and the tools that measure them are kept outside
  it. What is here is measures, and our own mesh.
- **Pods in, for now.** The pods out, the hatch open and its ramp come later (docs/BACKLOG.md).
- **In the 3D world's painterly light** (the trees' own: warm sun, cool shade lit by the sky, the ground's light from under).

## Its shape (`src/tuner/ships/jumper.ts`)

One tube, its numbers (`SHAPE`) fitted through cameras, not judged by eye: a rig kept outside the repo draws the mesh through a camera for
each view and sets its outline against the picture's, the cameras and the shape fitted together.

- **Its section**: a superellipse over its waist (power 1.87) and another under it (1.86), cut flat at the floor: widest 1.24 m up,
  1.76 m wide flat under. 3.61 m wide, 2.73 m tall. It goes through our gate with room to spare all round.
- **Its nose**: its face a plane from a lip 0.59 m up, its foremost edge, back 3.53 m to the roof (some 58° from upright); under the lip a
  chin back 0.42 m to the floor.
- **Its rear** leans the other way, the roof 1.17 m further back than the floor (some 67° from level): the ramp's face.
- 8.68 m long from the lip to the roof's rear edge.
- Fitted on the card's four views (their outlines within 3.3% from the side, 3.7% behind, 4.4% from above, 5.7% in front: its pods are
  out there, masked), then checked on two stills from the sand, their cameras alone fitted: 1.2% each.

## What is on it, so far

The owner matched 20 of the pictures by hand in the camera match ("I had a lot of trouble lining most of them up so don't treat it as
perfect"). Refined automatically on each picture's own edges, the hull's outline went onto the window frame and the plates in two of
them: set aside, their cameras are used as given. Through them each picture is laid flat on the hull (the tube unrolled along and round
it, the face seen square) and what is on it traced there, its dark grooves found by a rig outside the repo, then read in metres.

- **The face** (still 54 from in front, checked on 51 and 64 from either side): the rim, the skin where the nose is cut, 0.15 m wide,
  a dark line inside it; the face set 3 cm back in it; the windshield's glass, 2.1 m wide and from some 1.15 to 2.1 m up, its head and
  its foot stepped (a dip in each, left of the middle), in its bronze frame, its head bulging over the middle, 4.5 cm proud, glyph tiles
  round it (`glShip.ts`, bronze); three grooves across the face under it, stepped at 45°; two plates over it; the hood, a band 0.26 m
  deep along the face's top from 0.9 m right of the middle to 1.05 m left of it, carrying the roof 0.22 m straight forward, its ends cut
  aslant (its foot 0.18 m shorter each end than its top); down the
  starboard edge two fins, on the port edge two blocks, their faces green. Not the same on both sides, as the set piece is not.
- **The sides**, the same on both (63 from the port side, checked on 61 from the starboard side): the long lines under the roof's
  shoulder, the six-sided plate standing out over the pod's fore end (3.3 to 4.85 m from the rear), the lines fore and aft of it, the
  pod's seam running down from it.
- **The roof**, the same on both halves (63 and 51, the card from above): the lines just under its middle, the diagonals off the
  shoulder line. More of the sides' lines found as dark lines on 63 by the rig, those not already placed and long enough; then those
  it found on two of the three clearest stills of the sides at least (63 and 51 from the port side, 61 from the starboard side), so that
  stains, dents and burns on one still are left out.
- **The rear**, the ramp's face (the card from behind, the show's clip of it flying off seen from behind): a rim round it as the face's,
  the door standing out (1.64 m wide, up to 2.32 m along the rear), in it a tall pointed outline and, low in its middle, a pointed panel
  standing out further; an arched band over the door under the roof; the ramp's hinge line across its foot.
- **The chin** under the lip dark, as on the set piece; the hull an olive grey, as the clips in the forest show it in plain daylight.
- **The cockpit** behind the glass, as the set's still through the windshield's opening shows it (36): the skin's inside, its floor; the
  console under the window, the cabin's width, in its middle a raised block, its top the dialling keys lit in rows, small blue and pale
  keys either side; two light grey seats, high backed, a headrest and two arms each; down each wall six-sided panels glowing, blue-violet
  and pale, where the sloping face leaves wall over them; behind the seats a bulkhead, a doorway in its middle, a lit screen either side.
  Not its ceiling's light strips: they are on the face's inside, which no line of sight through the glass reaches from outside.
- Made as relief on its surfaces (`relief.ts`), not on a lattice: each plate its own outline standing out with its walls, each groove a
  dark line laid on the surface with a pale lip along its lower side: the groove's wall that faces up catching the light, as the sunlit
  stills show every one of them. The pod's seam runs down to 1.3 m round the side (61 from the starboard side).

## Next

- The belly: the clips see it only far off, as it flies away; a nearer picture of it is wanted.
- The pale panels in the cockpit's walls have a lattice drawn on them on the set; here they are plain.
- The sides' lower half: the stills from the sand see it buried or edge on; only the pod's seam and a line under the rear plates are
  placed. The sunlit stills show the sides' plates flush, parted by grooves, not raised: the grooves' pale lips draw them.

## What the first model taught (set aside on 2026-12-11)

It was a lattice of 9 cm cells over the card's shape, each cell at a level, its plates traced on the card's small views and, where the
card was too small, on the other maker's model. The card's views are too small for the plates (a few pixels each); the other maker's
model differs from the show's; a lattice steps every slanted edge. The show's stills, the clips and a camera per picture replace all
three.

## What is not done

- The belly, the sides' lower half: see Next.
- The stills are not mirrored: laid flat through their cameras, the plates under the window fall the same way from in front (54) and
  from either side (51, 64). What looked like the port blocks on the starboard edge in 51 is the starboard fins' inner faces.
- No levels of detail, no sound, nothing in the game.
