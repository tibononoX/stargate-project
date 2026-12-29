# What is on the jumper (`src/tuner/ships/jumper.ts`, `windshield.ts`)

Made as relief on its surfaces, each plate its own outline; what each thing was read in, and how.

- **The nose**, its shapes read in four stills of the set piece (51, 54, 63, 64) whose cameras and corners were solved together, with 61 for
  its sides: a corner read in two or three of them comes out in one place, most within 3 cm. Still 52 is of another build (its windshield's
  head has other proportions) and was left out.
  - The brow: the roof's own plates run on over the face, some 8 cm thick all along whatever their levels (`shellDeep`), its inside straight
    back along the hull to the face, its ends the roof's own walls; a seam across its front where the roof's shoulder begins. (On the stills
    it reaches some 40 cm forward of the face, the cheeks 30 to 37; here both 43, so that the cheeks' tips are the ship's front end.)
  - The cheeks: one wall either side, standing straight forward along the hull, from its foot up to beside the windshield's lower third. Its
    inner side is cut in steps: at its top a green panel, a notch at its foot; a ledge; a second green panel; a ledge; its body, as wide down to its tip,
    1.33 m from the middle: 34 cm wide, as on the owner's film of the ship folding its pods (2026-12-13; it was 72 cm, read wrong on the first film).
  - **The windshield's surroundings, after the films** (2026-12-12). Seven frames of the set piece lit by torches and from inside, ninety corners: their
    cameras and the nose's corners solved together, then the frames and the SGC's hall still (54) laid flat on the face in metres (outside the repo), and
    ours drawn through the same cameras beside them:
    - The frame is a plate of the hull's own paint, 13.5 cm wide and 3 cm proud, not bronze. On it some seventy glyphs, few of them alike and no two
      evenly set: long slanted tiles at the corners, trapezoids along the foot, chains of small ones up the shoulders, four six-sided rings, sunk screws
      (`windshield.ts` `GLYPHS`), a dull gold. (They were an even row of tiles in the shader before.) Since 2026-12-13 they are a picture on the frame
      whose 6 mm of depth the way one looks at it tells (glShip.ts `glyphPicture`, the owner's "These can be just a texture, with the depth illusion with
      parallax or something"), the ship kept under its triangles for its weapon bays (07-weapons.md); they were triangles of their own before.
    - Under it one pocket sunk 7.5 cm in the face, in steps, a tongue of the face jutting into it from each side, its corners now within a centimetre or
      two of the film's; its floor is hammered, the tongues smooth.
    - Along the pocket's foot a slot, 1.6 m wide, its floor sloping in 14 cm deep: some 11 cm higher up than it was. A headlight in it (the owner's
      request, 2026-12-13: "make that lower part on the nose a toggleable headlight"; jumper.ts `HEADLIGHT`): a strip on its back wall, facing forward
      ("The headlight should be facing forward": it first lay on the slot's floor), 1.24 m wide, a dim lens while it is off; on (the viewer's "Its
      headlight on", `&headlight`), it glows white, a soft glow round it seen from ahead, and throws a pool of light on the ground ahead and a little down
      (glShip.ts `pool`).
    - The face ends there, at the height of the cheeks' tip (18 cm up), not at the floor: under it, 4 cm back between the cheeks, an upright chin down to the
      sides' foot.
    - Over the windshield, under the brow, a smaller pocket, 5 cm deep, with one tongue; a line round the face from one cheek's ledge up and over,
      under the brow, to the other's.
  - The face is darker the more of the sky the brow and the cheeks hide from it (since 2026-12-29 by its shape as a whole, [its nooks](../../rust/docs/systems/the-nooks.md)), as on every
    still: it is what makes the brow stand out.
  - The sides' recess over the cheeks is some 30 cm higher than on the print model: the cheeks' top is its lower edge.
- **The sides and the roof**, the same on both: plates at their own levels (from 1.5 cm proud to 4.5 cm deep, the print model's) on a
  base sunk 14 cm, channels 9 to 18 cm wide between them down to it; those near either end moved along the hull with it when its slope changed. Their outlines are the show's (the stills 63 and 61 laid flat
  through cameras solved together, each corner shared by the two sides; the card from above for the roof): two long channels under the
  roof's shoulder, joined by a slanting one; the six-sided plate in a channel all round it, each of its slanting edges parallel to the one across the
  channel (the owner, 2026-12-13: "These solid lines needs to be parallel to the dashed ones"); from its aft corner the channel over the
  pod's panel, back to the rear; from its foot the one down the middle of the side and the one that steps down to the nose; by the nose a recess over the
  cheek, a slot low down that steps up at its end; at the fore end of the roof's recess two small blocks, a step apart (the film of it flying into the gate,
  which shows the same pattern as the stills all over). Over the pod and beside it, and on the pod's panel, faces that stand out of their plates, flat, 3 cm
  all round, and recesses cut in them, after the owner's film of the pods (06-pods.md); the lines that were drawn there are gone. Each plate is cut to the hull's
  ends as deep as it lies, and both ends' edges follow them (`sideEdge`): no channel is closed there, nothing stands over a plate.
- **The pods' panels run on past the ramp** (the show's stills, its clip from behind): 10 cm past it at their top (1.38 m up), 25 cm at their foot
  (0.63 m up), 13 cm thick; under them a corner of the hull stays, and its foot. They open: 06-pods.md.
- **The hood** (see the back, above): the roof's recess runs on over it, 5 cm deep there and not 14, as the roof is only a shell. The ramp under it
  is darker the more of the sky it hides (its nooks, as on the face under the brow).
- **The rear**, the ramp's face (the print model's seen square, the card from behind, the show's clip of it flying off): a rim round
  it, its edge the sides' own; the rear set back in it; the door 1.68 m wide (the print model's; the card's within 5 %), from 0.16 to 2.58 m up the
  rear: 2.42 m long, 11 cm longer than the set piece's ramp and than the card's view from behind has the show's model, our hull drawn through its camera,
  their doors' feet level (the owner: "Make the ramp a bit longer", 2026-12-14, its doorway as much taller: "make the ramp opening fit the new ramp length too"; the print model's went on to 2.89 m: the owner found
  it too tall, 2026-12-13); round its head, 3 to 11 cm off its edge, a band 2 cm out of the rear, stepped as its head is, and over that in the middle a
  flat hexagon, 34 cm by 12 (jumper.ts `LINTEL`, `HEXAGON`: the owner, "add the losange panel above it", as on the set piece); its top corners cut and a step in its top edge, standing 14 cm out;
  on it a plate like a tower, its legs splaying low down, 5 cm more; on that its middle, a notch at its head, a pointed arch cut out between its legs, 4 cm
  more (the print model's drawing and depths, brought down with the door); under the door the slot of the ramp's hinge, a post at each end.
- **Beside the door, shapes sunk 5 cm in the rear** (`REAR_CUTS`; the film of it open at dusk, where the print model has lines): to port a wedge high up
  and one along the rim, narrow low down; to starboard a tall narrow one, its foot aslant, and one along the rim, wide low down. The print model's block with
  a dark slot on the floor of each of those along the rim is gone: the owner doubted it, and neither the card nor the clips show one (2026-12-13).
- **The belly**, its frame, its spine and what stands on that as the print model's two floor plates show them, the rest after the film of it flying over the
  camera (2026-12-12): on the tray's bottom a frame round a field 2 m wide sunk 13 cm up into it, dark; in that, the same either side: two six-sided
  panels of the hull's paint fore, a corner cut off each; eleven fins reaching out from the spine; a cylinder in three lengths; a strip along the frame
  aft. Down the middle the spine, a light metal, narrow at its fore end, 4 cm deep; on it a block, a ringed disc, two discs, and a bottle-shaped outline
  either side of where the plates meet, standing to the frame's level.
- **Its paint** (the films; `glShip.ts`): an olive brown gone verdigris in places and rusty in others, in broad soft patches, brushed on in smaller ones, a
  fine grain; kept clean since the owner's word (2026-12-13, `PAINT`, `METAL`: 08-optimised.md), a little grained and rough so as not to look flat. Every plate's edge is rubbed to a pale gold line 2 to 6 mm wide, more here than there: a strip of its own along the edge, 14 mm wide, each
  place of it saying how far in it is (`Mesh.worn`, `MAT.rim`). The floors of what is sunk in it are hammered, bumps of a centimetre or two
  (`MAT.rough`). What is too fine for a pixel fades out.
- Made as relief on its surfaces (`relief.ts`), not on a lattice: each plate its own outline standing out with its walls, each groove a
  dark line laid on the surface with a pale lip along its lower side, as the sunlit stills show them. An outline inset past a sharp
  corner has its loops closed up (`inset`), so that rims and lines keep clear of the floor. Its skin is whole: from wherever it is seen no
  ray meets the back of a face first (backs are not drawn: it would be a hole on screen; but the rubbed edges', paint 2 mm off their plates). `test/jumper.test.ts` casts 1,500, and draws the
  eight places either side where plates, ends and shells meet from all round, 4 mm a pixel: slivers open there once are too small for the
  rays. Faults put back on a copy one at a time (seven for the hull, eleven for the ramp, eight for what the films gave, twenty-four for the pods, their
  piston and the cheeks; on 2026-12-13 four for the door's length and the bare cuts beside it, six for the faces flat and the flag turned) each fail it.
