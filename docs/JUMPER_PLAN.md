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
  shapes at the print model's height.
- **The brow as the rest** (2026-12-12): "the 'casquette' should follow the design language of the rest and keep the same angles as the
  cheeks", with a sketch and lines drawn on a picture of ours: a plate as thick all along, straight forward along the hull, no slope under
  it, as on the show's stills.
- **The nose at 37°, the back measured again** (2026-12-12): shown the nose at the print model's 44° and at the show's slope side by side,
  "37, but remeasure the back's angle as well", with a blueprint poster (RJB / Mallacore's, of David Gian-Cursio's model). Angles and
  proportions were measured on it, as on the others' models; it is not in the repo. What each source says is under "The back".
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
- **Its ramp opens** (2026-12-12): "Make the ramp openable". See "The ramp, down".
- **Pods in, for now.** The pods out come later (docs/BACKLOG.md).
- **In the 3D world's painterly light** (the trees' own: warm sun, cool shade lit by the sky, the ground's light from under).

## Its shape (`src/tuner/ships/`: shape.ts its measures, jumper.ts its hull, ramp.ts, cabin.ts, mesh.ts what they are built up with)

One tube, its numbers (`SHAPE`) measured on the print model put back together at our width (3.61 m), its sections cut by planes:

- **Its section**: an ellipse over its waist (power 2.0) and a squarer curve under it (2.5), cut flat at the floor: widest 1.05 m up,
  3.16 m wide flat under, its sides nearly upright below the waist. 3.61 m wide, 2.75 m tall from its floor (y = 0).
- **Under its floor** (the print model's floor plates set under its hull, as its maker's picture from below and the card's views from the
  side and from behind show them; missed at first, the belly was flush with the floor and the jumper 37 cm too shallow): the sides run on
  down 13 cm, the same curve, their underside flat; inside them hangs a shallow tray, its sides and its fore end sloping in to a flat
  bottom 37 cm under the floor and 2.33 m wide, its rear in the rear's own plane. 3.12 m tall in all (the card says 3 m); the viewer
  stands it on its tray.
- **Its nose**: one plane at 37.4° from the floor's front edge back 3.6 m to the roof (the print model's is at 44°; everything on the face is
  as high up as it was there). The face is set back 11.5 cm from it, out to the hull's edge; over its top the brow and either side a cheek,
  from its tip, 18 cm up, to 1.5 m up, stand 43 cm forward of it straight along the hull, their fronts in one plane beside the face's. The
  hull ends where each does, and its edge there is the sides' own: their channels run out at it, open.
- **Its back is not one slope** (`tailEnd`): the ramp's plane leans the other way at 61°, its foot 1.54 m further forward than its head; the
  roof runs on past it, 42 cm at its top and 55 cm at its edges, to an upright end; either side the plates under its shoulder run on too, to an
  end sloping at 40°, until they meet the ramp's plane over the pods' housings. They are shells there, some 7 to 9 cm thick, with the channel
  open between them: the sky shows through it, as on the show's clip.
- 9.11 m long from the cheeks' tips to the roof's rear edge (the print model's length, kept over the card's 8.6 m, the owner's choice).

### The back, as each source has it (2026-12-12)

| From the floor | The show's clip | Its stills (51, 61, 63) | The blueprint as drawn | Ours before | Ours |
|---|---|---|---|---|---|
| The ramp's plane | 60.5° | 40 to 43° (not to be trusted) | 55° | 61° | 61° |
| The plates beside the roof | 36° | 40 to 42° | 41° | 61° | 40° |
| The pods' housings' end | 71° | 67 to 70° | 67° | 73° | 71° |
| The roof past the ramp, at its edges | 0.5 m | not read | up to 0.25 m | nothing | 0.55 m |

- **The clip**: two frames of the set piece open in the forest (24.5 and 30 s). Both its sides show, so each corner is read twice, mirrored, and
  the cameras and the shape come out together with no slope assumed: 143 readings for 79 unknowns, most within 2.5 pixels of 2560. The ramp's
  plane stays between 59 and 62° whichever part is left out but one (the cut corner of the opening: 56°, on a fit four times worse). The roof's
  own end fits best leaning back some 8 cm over its height; upright here, as on the blueprint.
- **The blueprint** is longer for its height than ours (3.3 to 1, ours 2.9 to 1: the owner's "Keep 9.11 m" and "the height is fine"), so its
  slopes are shallower: at our proportions its nose is at 37 to 38°, its ramp at 59°, the plates beside the roof at 45°. The card's side view
  has the same 3.3 to 1, before it is stretched to the height its caption gives.
- **The five stills solved together with the slope left free**, which first gave the nose's 37°, come out too flat (2.2 m from the sides' foot to
  the roof, ours 2.9 m): that 37° alone would prove little. The blueprint and the card, put at our height, give it too. The clip's fit is also
  better on a flatter section (its squared errors triple when held to ours), the blueprint's front view and the card's sizes have ours: left
  as it is. Its angles are the same either way.

### The ramp, down (2026-12-12)

- **Measured on the owner's clip of the set piece open in a forest**: four frames whose cameras were already solved for the back (24.5, 29.4, 30 s,
  and the close-up of it coming down), 110 readings for 56 unknowns, most within 2 pixels of 2560: its hinge, its slope, its plates, its mat and
  its rails; the aft cabin through the same cameras (how far out its benches' backs and its lamps are is not seen there: taken from our section).

| | The set piece | Ours |
|---|---|---|
| Its slope once down | 7.6° | 9.1°, on level ground 40 cm under the floor |
| How wide, how long | 2.0 m, 2.31 m | 1.68 m, 2.73 m: the print model's door, as shut |
| Its two plates | 4.4 and 4 cm | 9 and 5 cm (the door stands 14 cm out of the rear) |
| Its mat | three tiles of 31 cm, 1.15 m | three of 30.5 cm, 0.92 m |
| Its time down | some 12 s (6° a second) | 5 s |

- **A mesh of its own, made shut, turned about its hinge** (`RAMP`, `rampAt`; in glShip.ts `u_turn`): the hinge is level with the cabin's floor, its
  root turns in a slot cut in the rear's rim under the doorway; it stops where its end rests on the ground (`rampDown`). It gets under way and
  comes to rest gently; called back on its way, it slows down before it turns round (`rampOn`).
- **Its inner side**: the outer plate's edge, an inner plate 2.5 cm smaller on it, a rubber mat full of holes, as wide as the rails by the hinge, a
  low rail either side with two handles raised on it.
- **The aft cabin**: a padded bench down either side on its base, three rolls in its back, the side's lining leaning out over it to a ledge, a vault
  on ribs, a lamp at each rib's foot, light bars overhead, the same mat by the doorway; its floor and the cockpit's 17 cm up now, not 35, level with
  the hinge.
- **Its light**: the cabin's own lamps, and the day only as far as it gets in (the owner's "no light comes from nowhere"): how much of the sky each place
  sees through the doorway over the ramp and through the windshield, and the sun where nothing of the ship stands in its way (a picture of the
  ship's depths drawn from the sun, 2048 pixels square).
- **What changed a little with it shut**: the slot under the door shows as a dark line (the print model has one), the hinge's posts are 9 cm further
  out, the door's edge stands 9 cm out on a narrower foot, not 14 straight down; the cockpit, lower, is lit by the sun through the windshield.

## What is on it, so far

- **The nose**, its shapes read in four stills of the set piece (51, 54, 63, 64) whose cameras and corners were solved together, with 61 for
  its sides: a corner read in two or three of them comes out in one place, most within 3 cm. Still 52 is of another build (its windshield's
  head has other proportions) and was left out.
  - The brow: the roof's own plates run on over the face, some 8 cm thick all along whatever their levels (`shellDeep`), its inside straight
    back along the hull to the face, its ends the roof's own walls; a seam across its front where the roof's shoulder begins. (On the stills
    it reaches some 40 cm forward of the face, the cheeks 30 to 37; here both 43, so that the cheeks' tips are the ship's front end.)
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
  base sunk 14 cm, channels 9 to 18 cm wide between them down to it; those near either end moved along the hull with it when its slope changed. Their outlines are the show's (the stills 63 and 61 laid flat
  through cameras solved together, each corner shared by the two sides; the card from above for the roof): two long channels under the
  roof's shoulder, joined by a slanting one; the six-sided plate in a channel all round it; from its aft corner the channel over the
  pod's housing, back to the rear; from its foot the one down the middle of the side and the one that steps down to the nose; aft a
  stepped recess and a smaller one before it; by the nose a recess over the cheek, a raised band, a slot low down that steps up at its end; recesses
  between the housing's upper and lower parts; a few seams and ledges as lines. Each plate is cut to the hull's ends as deep as it lies, and
  both ends' edges follow them (`sideEdge`): no channel is closed there, nothing stands over a plate.
- **The pods' housings run on past the ramp**, their upper part only (the show's stills, its clip from behind): 10 cm past it at their top
  (1.38 m up), 25 cm at their foot (0.63 m up), a shell 10 cm thick.
- **The hood** (see the back, above): the roof's recess runs on over it, 5 cm deep there and not 14, as the roof is only a shell. The ramp under it
  is darker the more of the sky it hides (`daylight`, as on the face under the brow).
- **The rear**, the ramp's face (the print model's seen square, the card from behind, the show's clip of it flying off): a rim round
  it, its edge the sides' own; the rear set back in it; the door 1.68 m wide, from 0.16 to 2.89 m up the rear,
  its top corners cut and a step in its top edge, standing 14 cm out; on it a plate like a tower, its legs splaying low down, 5 cm more;
  on that its middle, a notch at its head, a pointed arch cut out between its legs, 4 cm more (the print model's depths); under the door
  the slot of the ramp's hinge, a post at each end; slots in raised frames and lines each side of the door, not the same on both.
- **The belly**, as the print model's two floor plates show it (measured alone, set end to end from the floor's rear edge): on the tray's
  bottom a frame round a field 2 m wide sunk 13 cm up into it, from 0.47 m in front of the rear's foot to some 0.94 m short of the face (what is
  on its aft half drawn 15 % shorter than the print model's, as the ramp's foot is 42 cm further forward);
  down its middle a spine, 4 cm less deep, widening fore to the field's width; either side a channel, a block on its outer edge, slats
  across it fore, rods along it aft by the spine; on the spine a block, a ringed disc, two discs, and a bottle-shaped outline either side
  of where the plates meet, standing to the frame's level. Dark, as the clips show it in the shade (`MAT.belly`).
- **The cockpit** behind the glass, as the set's still through the windshield's opening shows it (36): the console under the window with
  its dialling keys lit in rows and small keys either side; two light grey seats; glowing six-sided panels down the walls; a bulkhead
  behind them with a doorway and two screens, the aft cabin behind it (see "The ramp, down"). Not its ceiling's lights: they are on the
  face's inside, which nothing outside can see through the glass.
- The hull an olive grey, as the clips in the forest show it in plain daylight.
- Made as relief on its surfaces (`relief.ts`), not on a lattice: each plate its own outline standing out with its walls, each groove a
  dark line laid on the surface with a pale lip along its lower side, as the sunlit stills show them. An outline inset past a sharp
  corner has its loops closed up (`inset`), so that rims and lines keep clear of the floor. Its skin is whole: from wherever it is seen no
  ray meets the back of a face first (backs are not drawn: it would be a hole on screen). `test/jumper.test.ts` casts 1,500, and draws the
  eight places either side where plates, ends and shells meet from all round, 4 mm a pixel: slivers open there once are too small for the
  rays. Each of seven faults put back on a copy fails it.

## Next

- The owner's cameras fitted again on the new hull (the camera match), to check the details against the stills picture by picture.
- The pale panels in the cockpit's walls have a lattice drawn on them on the set; here they are plain.

## What the first model taught (set aside on 2026-12-11)

It was a lattice of 9 cm cells over the card's shape, each cell at a level, its plates traced on the card's small views and, where the
card was too small, on another maker's model. The card's views are too small for the plates (a few pixels each); a lattice steps every
slanted edge. The second, fitted on the card's proportions and the stills through cameras fitted by hand on its own wrong shape, came out
too short and its face too sloped: one model measured in 3D beat both.

## What is not done

- The cameras: see Next.
- No levels of detail, no sound, nothing in the game.
