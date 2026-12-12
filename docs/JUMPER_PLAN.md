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
  proportions and how deep each part lies.** For the sides' plates the show's stills lead (2026-12-12): its two sunlit ones (63 its port
  side, 61 its starboard) laid flat on our hull show one pattern, the same on both, and the print model's differs from it (the pod's slot
  open where the show has a whole six-sided plate, its channel down the side swept aft, its lower plates higher up). **For the nose's
  shapes too** (2026-12-12): "Plates under the windshield needs to be deeper, cheeks longer and the height is fine right now": the show's
  shapes at the print model's height and slope.
- **The brow as the rest** (2026-12-12): "the 'casquette' should follow the design language of the rest and keep the same angles as the
  cheeks", with a sketch and lines drawn on a picture of ours: a plate as thick all along, straight forward along the hull, no slope under
  it, as on the show's stills.
- **Cameras fitted by hand** (2026-12-11): "Make me a tool so I can fit the model to the reference by moving the camera and adjusting FOV
  myself, I'll do it for you": the camera match (/tools/match, `src/tuner/match/`): a picture opened from their computer, the model over
  it, its camera turned, slid, brought nearer, widened and its lens centre moved by hand; the cameras kept in the browser by picture and
  saved as a file for the measuring rig, whose camera it is. Fitted on the hull before the print model's measures: to fit again.
- **The card of the screen-used model** ("Stargate Now"'s: its renders from above, in front, behind and the side, pods out, and its size):
  8.6 m long, 3.6 m wide with its pods in (7 m with them out), 3 m tall. The print model, at the card's width, is 9.11 m long and 3.12 m
  tall, its belly under it: the owner found ours, at the card's proportions, "too short", and kept the print model's length over the
  card's (2026-12-12: "Keep 9.11 m"; the card's 8.6 m would have made it 3.41 m wide).
- **Set aside**: the pictures of another maker's model (renders, then a 3D print of it): "Disregard this 3d model reference, it's not
  accurate" (2026-12-11, of render 26; the others are the same model). The Carter Addon Pack's model was only ever measured.
- **Nothing of anyone's is in the repo or the game**: the pictures, the clips, the card, the print model, the blueprints drawn from them
  and the tools that measure them are kept outside it. What is here is measures, and our own mesh.
- **Pods in, for now.** The pods out, the hatch open and its ramp come later (docs/BACKLOG.md).
- **In the 3D world's painterly light** (the trees' own: warm sun, cool shade lit by the sky, the ground's light from under).

## Its shape (`src/tuner/ships/jumper.ts`)

One tube, its numbers (`SHAPE`) measured on the print model put back together at our width (3.61 m), its sections cut by planes:

- **Its section**: an ellipse over its waist (power 2.0) and a squarer curve under it (2.5), cut flat at the floor: widest 1.05 m up,
  3.16 m wide flat under, its sides nearly upright below the waist. 3.61 m wide, 2.75 m tall from its floor (y = 0).
- **Under its floor** (the print model's floor plates set under its hull, as its maker's picture from below and the card's views from the
  side and from behind show them; missed at first, the belly was flush with the floor and the jumper 37 cm too shallow): the sides run on
  down 13 cm, the same curve, their underside flat; inside them hangs a shallow tray, its sides and its fore end sloping in to a flat
  bottom 37 cm under the floor and 2.33 m wide, its rear in the rear's own plane. 3.12 m tall in all (the card says 3 m); the viewer
  stands it on its tray.
- **Its nose**: one plane at 44° from the floor's front edge back 2.85 m to the roof (the print model's). The face is set back 11.5 cm from
  it, out to the hull's edge; over its top the brow and either side a cheek, from its tip, 18 cm up, to 1.5 m up, stand 35 cm forward of it
  straight along the hull, their fronts in one plane beside the face's. The hull ends where each does, and its edge there is the sides' own:
  their channels run out at it, open.
- **Its rear** leans the other way, the roof 1.54 m further back than the floor: the ramp's face.
- 9.11 m long from the cheeks' tips to the roof's rear edge (the print model's length, kept over the card's 8.6 m, the owner's choice).

## What is on it, so far

- **The nose**, its shapes read in four stills of the set piece (51, 54, 63, 64) whose cameras and corners were solved together, with 61 for
  its sides: a corner read in two or three of them comes out in one place, most within 3 cm. Still 52 is of another build (its windshield's
  head has other proportions) and was left out.
  - The brow: the roof's own plates run on over the face, some 8 cm thick all along whatever their levels (`browDeep`), its inside straight
    back along the hull to the face, its ends the roof's own walls; a seam across its front where the roof's shoulder begins. (On the stills
    it reaches some 40 cm forward of the face, the cheeks 30 to 37.)
  - The cheeks: one wall either side, standing straight forward along the hull, from its foot up to beside the windshield's lower third. Its
    inner side is cut in steps: at its top a green panel, a notch at its foot; a ledge; a second green panel; a ledge; its body, widening to
    its tip; under the tip it slopes back to the floor at the face's foot. (The two fins and the two green blocks of the models before were
    these panels, misread.)
  - On the face: the windshield's glass 2.17 m across, its head and its foot stepped; its bronze frame round it, some 13 cm wide, 4.5 cm
    proud, glyph tiles on it (`glShip.ts`); under it one pocket sunk 7.5 cm in the face, in steps, a tongue of the face jutting into it from
    each side; along the pocket's foot a slot, its floor sloping in 8 cm deeper; over the windshield, under the brow, a smaller pocket, 5 cm
    deep, with one tongue; a line round the face from one cheek's lower ledge up and over, under the brow, to the other's.
  - The face is darker the more of the sky the brow and the cheeks hide from it (`daylight`: worked out for a place every 10 cm), as on every
    still: it is what makes the brow stand out.
  - The sides' recess over the cheeks is some 30 cm higher than on the print model: the cheeks' top is its lower edge.
- **The sides and the roof**, the same on both: plates at their own levels (from 1.5 cm proud to 4.5 cm deep, the print model's) on a
  base sunk 14 cm, channels 9 to 18 cm wide between them down to it. Their outlines are the show's (the stills 63 and 61 laid flat
  through cameras solved together, each corner shared by the two sides; the card from above for the roof): two long channels under the
  roof's shoulder, joined by a slanting one; the six-sided plate in a channel all round it; from its aft corner the channel over the
  pod's housing, back to the rear; from its foot the one down the middle of the side and the one that steps down to the nose; aft a
  stepped recess and a smaller one before it; by the nose a recess over the cheek, a raised band, a slot low down that steps up at its end; recesses
  between the housing's upper and lower parts; a few seams and ledges as lines. Each plate is cut to the hull's ends as deep as it lies, and
  both ends' edges follow them (`sideEdge`): no channel is closed there, nothing stands over a plate.
- **The pods' housings run on past the rear**, their upper part only (the show's stills, its clip from behind): in line with the shell
  over them at their top (1.38 m up), some 30 cm past the rear at their foot (0.63 m up), a shell 10 cm thick.
- **The rear**, the ramp's face (the print model's seen square, the card from behind, the show's clip of it flying off): a rim round
  it, its edge the sides' own; the rear set back in it; the door 1.68 m wide, from 0.16 to 2.89 m up the rear,
  its top corners cut and a step in its top edge, standing 14 cm out; on it a plate like a tower, its legs splaying low down, 5 cm more;
  on that its middle, a notch at its head, a pointed arch cut out between its legs, 4 cm more (the print model's depths); under the door
  the slot of the ramp's hinge, a post at each end; slots in raised frames and lines each side of the door, not the same on both.
- **The belly**, as the print model's two floor plates show it (measured alone, set end to end from the floor's rear edge): on the tray's
  bottom a frame round a field 2 m wide sunk 13 cm up into it, from 0.47 m in front of the rear's foot to some 0.96 m short of the face;
  down its middle a spine, 4 cm less deep, widening fore to the field's width; either side a channel, a block on its outer edge, slats
  across it fore, rods along it aft by the spine; on the spine a block, a ringed disc, two discs, and a bottle-shaped outline either side
  of where the plates meet, standing to the frame's level. Dark, as the clips show it in the shade (`MAT.belly`).
- **The cockpit** behind the glass, as the set's still through the windshield's opening shows it (36): the console under the window with
  its dialling keys lit in rows and small keys either side; two light grey seats; glowing six-sided panels down the walls; a bulkhead
  behind them with a doorway and two screens. Not its ceiling's lights: they are on the face's inside, which nothing outside can see
  through the glass.
- The hull an olive grey, as the clips in the forest show it in plain daylight.
- Made as relief on its surfaces (`relief.ts`), not on a lattice: each plate its own outline standing out with its walls, each groove a
  dark line laid on the surface with a pale lip along its lower side, as the sunlit stills show them. An outline inset past a sharp
  corner has its loops closed up (`inset`), so that rims and lines keep clear of the floor. Its skin is whole: from wherever it is seen no
  ray meets the back of a face first (backs are not drawn: it would be a hole on screen; `test/jumper.test.ts` casts 1,500, and some at
  slivers that were open once, 2 cm across, which so few rays miss: they were found by drawing it from all round, 4 mm a pixel).

## Next

- **The nose's slope: the owner's to choose** (asked for side by side on 2026-12-12). The show's is at some 37 to 38° from the floor, read two
  ways: the same five stills solved together (held at 44° their squared errors double or triple), and the side view of the card of the show's
  own model, its thumbnail stretched back to the height its caption gives. The print model's, and ours, is at 44°. At 37°, everything on
  the face as high as it is and the ship as long: a longer nose, its windshield lying further back, the roof's front end 70 cm further aft. (The
  model set aside on 2026-12-11, which looked too sloped, was at 31°.)
- What was written here before, that everything low on the show's ship lies 10 to 25 cm lower and its cheeks stand 50 cm forward, was wrong:
  it came from cameras held to the print model's slope and heights, and from still 52.
- The owner's cameras fitted again on the new hull (the camera match), to check the details against the stills picture by picture.
- The pale panels in the cockpit's walls have a lattice drawn on them on the set; here they are plain.

## What the first model taught (set aside on 2026-12-11)

It was a lattice of 9 cm cells over the card's shape, each cell at a level, its plates traced on the card's small views and, where the
card was too small, on another maker's model. The card's views are too small for the plates (a few pixels each); a lattice steps every
slanted edge. The second, fitted on the card's proportions and the stills through cameras fitted by hand on its own wrong shape, came out
too short and its face too sloped: one model measured in 3D beat both.

## What is not done

- The nose's slope, the cameras: see Next.
- No levels of detail, no sound, nothing in the game.
