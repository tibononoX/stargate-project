# The puddle jumper (asked for by the owner, 2026-12-10)

Atlantis's little gate ship as a 3D model made by code, as the gate, the DHD and the trees are. "Make a 3D model of this puddle jumper
spaceship, focus on the version with its pods on the side closed for now." Shown in the 3D model viewer (/tools/models, "The puddle
jumper"); not in the game or in Play in 3D yet. No new dependency.

## What was chosen (the owner, 2026-12-10 and 11)

- **Redone from scratch** (2026-12-11, evening): "Start from scratch. Get rid of the model you've done so far", with new references:
  fifteen stills of the show (the full-size set piece in the SGC's gate room, from in front, beside its nose, along its side; in the sand
  from both sides and in front; the windshield close; one shot in orbit) and three clips of their own (its side in the gate room, its
  rear with the ramp down and soldiers coming out of it, its underside as it flies off).
- **Its measures from a print model the owner gave as accurate** (2026-12-11, night): after "Front looks still off, Jumper looks too
  short and its back is missing details", a 3D print model (Thingiverse 1938202, Psyqjo's remix of James Robbins's SolidWorks model, CC
  BY-NC-SA): "it's pretty much accurate, dimensions looks good and details are great too". Measured as the owner asked of such models
  ("Just measure stuff, don't implement their 3d model into our game"): its printed sections put back together outside the repo, at our
  width; blueprints drawn from it there (side, front, behind, from above, its face and its rear each seen square, its sides laid flat on
  our own hull, its relief's depths); our own outlines drawn over them by hand and set against the show's stills. **It leads for the
  proportions and the details**; the show's stills check them.
- **Cameras fitted by hand** (2026-12-11): "Make me a tool so I can fit the model to the reference by moving the camera and adjusting FOV
  myself, I'll do it for you": the camera match (/tools/match, `src/tuner/match/`): a picture opened from their computer, the model over
  it, its camera turned, slid, brought nearer, widened and its lens centre moved by hand; the cameras kept in the browser by picture and
  saved as a file for the measuring rig, whose camera it is. Fitted on the hull before the print model's measures: to fit again.
- **The card of the screen-used model** ("Stargate Now"'s: its renders from above, in front, behind and the side, pods out, and its size):
  8.6 m long, 3.6 m wide with its pods in (7 m with them out), 3 m tall. The print model, at the card's width, is 9.11 m long and 2.75 m
  tall: the owner found ours, at the card's proportions, "too short", and kept the print model's length over the card's (2026-12-12:
  "Keep 9.11 m"; the card's 8.6 m would have made it 3.41 m wide).
- **Set aside**: the pictures of another maker's model (renders, then a 3D print of it): "Disregard this 3d model reference, it's not
  accurate" (2026-12-11, of render 26; the others are the same model). The Carter Addon Pack's model was only ever measured.
- **Nothing of anyone's is in the repo or the game**: the pictures, the clips, the card, the print model, the blueprints drawn from them
  and the tools that measure them are kept outside it. What is here is measures, and our own mesh.
- **Pods in, for now.** The pods out, the hatch open and its ramp come later (docs/BACKLOG.md).
- **In the 3D world's painterly light** (the trees' own: warm sun, cool shade lit by the sky, the ground's light from under).

## Its shape (`src/tuner/ships/jumper.ts`)

One tube, its numbers (`SHAPE`) measured on the print model put back together at our width (3.61 m), its sections cut by planes:

- **Its section**: an ellipse over its waist (power 2.0) and a squarer curve under it (2.5), cut flat at the floor: widest 1.05 m up,
  3.16 m wide flat under, its sides nearly upright below the waist. 3.61 m wide, 2.75 m tall.
- **Its nose**: one plane at 44° from the floor's front edge back 2.85 m to the roof, the brow's and the cheeks' (the print model's face
  mapped by its depth off that plane, 2026-12-12): the brow over the top stands in it (2 cm behind), the cheeks low down either side stand
  out of it (some 5.5 cm), the face is set back 11.5 cm from it, out to the hull's edge between them; the hull ends where each does.
- **Its rear** leans the other way, the roof 1.54 m further back than the floor: the ramp's face.
- 9.11 m long from the nose's plane to the roof's rear edge (the print model: the same both ends to the centimetre; kept over the card's
  8.6 m, the owner's choice).

## What is on it, so far

- **The nose** (the print model's face mapped by its depth, set against the stills 54 in front and 52, 51 from either side): the brow, a
  band 11 to 20 cm deep over the top, from one end at the hull's edge to the other, its foot an arch over the windshield, standing 9.5 cm
  out of the face; the cheeks, from the floor's edge up the hull's edge to some 1.2 m up, standing forward of the face along the hull (17
  cm off it), their inner edge a slant, a step out, a notch where their body ends; between them the face, out to the hull's edge. On the
  face: the windshield's glass 2.14 m across, its upper corners rounded, a block hanging from its head left of the middle, its foot
  stepped three times; its bronze frame round it, 0.13 m wide, 2.5 cm proud, glyph tiles on it (`glShip.ts`); under it one pocket sunk
  2.8 cm in the face, in steps, a tongue of the face jutting into it from each side (stepped plates, as on the set piece); along the
  pocket's foot a dark slot, its floor sloping in; a line round the face some 25 cm in from the hull's edge, under the brow at the top;
  down the starboard edge two fins, on the port edge two green blocks (the show's stills; the print model has none).
- **The sides**, the same on both (the print model's laid flat on our own hull, set against the stills 63, 61, 51): the long lines under
  the roof's shoulder and along the waist; a raised plate along the roof's side and a band under it; the pod's housing, its top edge
  diving aft, its rear end aslant; the six-sided plate over the pod's slot; the chevrons by the nose; the lines low down. Lines are cut
  where the hull ends.
- **The pods' housings run on past the rear** low down either side, as on the print model (its side panels measured alone): from the
  housing's top (1.63 m up) down to 0.9 m some 0.5 to 0.67 m past the rear's cut, under that 0.25 to 0.33 m past it, a shell 10 cm thick.
- **The rear**, the ramp's face (the print model's seen square, the card from behind, the show's clip of it flying off): the rim round it
  in pieces; the rear set back in it; the door 1.68 m wide, from 0.16 to 2.89 m up the rear, its top corners cut and a step in its top
  edge, standing 14 cm out; on it a plate like a tower, its legs splaying low down, 5 cm more; on that its middle, a notch at its head, a
  pointed arch cut out between its legs, 4 cm more (the print model's depths); under the door the slot of the ramp's hinge, a post at
  each end; slots in raised frames and lines each side of the door, not the same on both.
- **The belly**, as the print model's two floor plates show it (measured alone, set end to end from the floor's rear edge): a frame round a
  field 2 m wide sunk 13 cm up into the hull, from 0.47 m in front of the rear's cut to some 0.96 m short of the face; down its middle a
  spine, 4 cm less deep, widening fore to the field's width; either side a channel, a block on its outer edge, slats across it fore, rods
  along it aft by the spine; on the spine a block, a ringed disc, two discs, and a bottle-shaped outline either side of where the plates
  meet, standing to the frame's level. Dark, as the clips show it in the shade (`MAT.belly`).
- **The cockpit** behind the glass, as the set's still through the windshield's opening shows it (36): the console under the window with
  its dialling keys lit in rows and small keys either side; two light grey seats; glowing six-sided panels down the walls; a bulkhead
  behind them with a doorway and two screens. Not its ceiling's lights: they are on the face's inside, which nothing outside can see
  through the glass.
- The hull an olive grey, as the clips in the forest show it in plain daylight.
- Made as relief on its surfaces (`relief.ts`), not on a lattice: each plate its own outline standing out with its walls, each groove a
  dark line laid on the surface with a pale lip along its lower side, as the sunlit stills show them. An outline inset past a sharp
  corner has its loops closed up (`inset`), so that rims and lines keep clear of the floor.

## Next

- The owner's cameras fitted again on the new hull (the camera match), to check the details against the stills picture by picture.
- The sides' relief: on the print model and the stills the sides are plates at different levels (steps of 2 to 12 cm), the pod's
  housing tucked in low down; here they are lines on one smooth hull.
- The pale panels in the cockpit's walls have a lattice drawn on them on the set; here they are plain.

## What the first model taught (set aside on 2026-12-11)

It was a lattice of 9 cm cells over the card's shape, each cell at a level, its plates traced on the card's small views and, where the
card was too small, on another maker's model. The card's views are too small for the plates (a few pixels each); a lattice steps every
slanted edge. The second, fitted on the card's proportions and the stills through cameras fitted by hand on its own wrong shape, came out
too short and its face too sloped: one model measured in 3D beat both.

## What is not done

- The sides' plates and their levels, the cameras: see Next.
- No levels of detail, no sound, nothing in the game.
