# The puddle jumper (asked for by the owner, 2026-12-10)

Atlantis's little gate ship as a 3D model made by code, as the gate, the DHD and the trees are. "Make a 3D model of this puddle jumper
spaceship, focus on the version with its pods on the side closed for now." Shown in the 3D model viewer (/tools/models, "The puddle
jumper"); not in the game or in Play in 3D yet. No new dependency.

## What was chosen (the owner, 2026-12-10 and 11)

- **The screen-used model leads** (2026-12-11): a card of it they sent, "Stargate Now"'s (its renders from above, in front, behind and
  the side, and its size "from official 3D screen used studio models"): "Refer to that to choose best", "Use the patterns and references
  from the card I sent as much as you can, it's the actual model they used in the show." **8.6 m long, 3.6 m wide with its pods in (7 m
  with them out), 2.7 m tall**: the card says 3 m, but its own pictures, its four views fitted together, give 2.70 m (below), and they
  lead. Then: "The jumper isn't good enough, make it look and match much closer to the reference. Windshield isn't the right shape or
  dimension, the front still looks a tad off, especially on its edges (missing the forward extrusion visible on the reference)".
- **Their sixteen pictures of a maker's model** (2026-12-10) for what the card is too small to show: "Stick to the reference pictures,
  don't copy it bit by bit but follow the same process as you did for the Stargate"; "The carved patterns alongside its shell/body should
  match the reference pictures as in the show." Its proportions are close to the card's.
- **Their pictures of a 3D print of the maker's model and a render of it, pods in, and a still of the set's cockpit** (2026-12-11,
  afternoon): "I don't know if that 3D printed version is 100% match but the front shape looks right and the back as well." Fitted with
  a camera too (render 37: its outline within 3.8%), the maker's model is not the screen-used one where the card shows both: its nose
  rises at some 40° from the ground (the card's at 29°, from 0.52 m up), its windshield dips three times deeper, its rear is a smooth
  collar the card's view from above does not have, and its sides' pattern sits some 0.9 m lower and 0.7 m further forward than the
  card's (its pods much smaller). So the card still leads; the print gave the rear's lean, which the card leaves free (below).
- **The Carter Addon Pack's model** (Garry's Mod; its jumper by Iziraider, CC BY-NC-SA 4.0), which they pointed to for its dimensions:
  "Just measure stuff, don't implement their 3d model into our game, but you can observe it to understand the end goal." Read into numbers
  and drawn as blueprints; it turned out a quarter longer for its height than the card's model and flatter, so it no longer gives our
  size. What it still agrees on: the nose's lean, where the six-sided plate and the pods' upper edge are.
- **Nothing of anyone's is in the repo or the game**: the pictures, the card, their model's files, the blueprints drawn from it and the
  tools that draw them are kept outside it. What is here is measures, and our own mesh.
- **Pods in, for now.** The pods out, the hatch open and its ramp come later (docs/BACKLOG.md).
- **In the 3D world's painterly light** (the trees' own: warm sun, cool shade lit by the sky, the ground's light from under).

Five shapes were thrown away on the way: one from memory of the show (too short and tall, its rear upright); one from the pictures alone
(a round tube, close, a little small); one on the Carter Addon Pack's measures (an oval 3.8 times as long as tall: too long, too flat);
one at the card's size but its front read by eye (a circle, too narrow in the shoulders, its nose's rim flat); one with its front read
pixel by pixel on one view only (its lip put at the ground, its window too low).

## Its shape (`src/tuner/ships/jumper.ts`)

Fitted to the card, not judged by eye (the owner, 2026-12-11: "Redo it, based on the TV show references and help with the other ones").
A rig kept outside the repo draws this mesh through a camera for each of the card's views (from above, in front, from the side, behind)
and sets its outline against the card's; the cameras and the shape's few numbers are fitted together, the card's window, the nose's tip
and the chin's foot read as marks as well. The card's small views are taken as they are (16:9, not squashed: a squash, tried first, only
hid a wrong height; the cameras level, as the card's renders are). Fitted together, the four views give 2.70 m tall; each height refitted
with its own cameras: 2.55 m mismatches by 0.0498, 2.7 m by 0.0479, 2.85 m by 0.0494, 3 m by 0.0529. Then each of the card's pictures is
laid flat on our own lattice through its camera, and what is on it is traced there. The nose's face is traced through a camera fitted
to the nose alone, which agrees with the front view across it (the trough centred, ±0.9 m; the window ±1.12 m); the whole view from above
is skewed there by some 9 cm. Where the two views from above still disagree (about a row on the window, more on where the face meets the
roof), a feature is placed by its neighbours: the brow's bars by the window's head, the lines under it by the lip and the window's foot.

- **Its section**: widest 1.23 m up; over that half an ellipse; under it an ellipse's lower part, cut off flat at the ground some three
  fifths as wide as the ship. It goes through our gate (5.2 m across inside) with room to spare all round.
- **Its nose**: a lip 0.52 m up, the foremost edge; the face leans back 29° to the roof, 3.81 m behind the lip; under the lip a chin runs
  0.41 m back to the ground (the card's side view; its front view shows the chin as a dark band under the face).
- **The rim** round the face is the hull's skin where the cut shows it, 0.135 m thick: twice as wide over the window as at its sides, as on
  the card, since the cut crosses the roof's skin aslant. Down each side, from the lip up to the window's foot, a **strip** stands forward
  of the face (the owner: "missing the forward extrusion visible on the reference"): 0.22 m wide, 0.18 m out, squared at its top, a joint
  across it low down and a notch in its inner side near its top, a channel 0.18 m wide sunk along its inside up to a little above it (the
  card from the front and from above: its dark gap there). Above the strips the rim stands only 0.02 m out, then from the window's head
  it stands 0.2 m out over the top, a hood: the card's side view shows the nose's outline in steps, the strips' ends and the hood's, and
  these fit it best (0.0234 off, against 0.0265 with the hood 0.09 m out from a little lower); seen aslant it is render 37's cowl over
  the window, its end a hook (the owner's outlines, 2026-12-11).
- **The face lies back under the rim** (the owner's outlines on render 37 and the print: the rim a cowl round the window, its far side two
  fins): it leans back a little more than the cut, none behind it at the lip, 0.15 m at the window's middle, more over the window, set
  back straight back so that the card's front view sees its window and lines where they were (a set-back across the cut's own slope put
  them 3 rows low). The card's outline of the nose is the rim's crest: its views fit the face so, a little better (0.0217). Seen across the
  face, the far rim's inner side stands over it as two fins, parted where the rim's inner part is cut away down to the face (rows 52-56).
  Beside the window the rim itself stands out no more: the card's outline is 7% further off at 0.06 m, 14% at 0.1 m.
- **The windshield**, read off the card's front view and its views from above: 2.24 m wide, its sides upright, its foot straight across
  but dipping a little in its middle, its head one squarish arch from side to side (a superellipse), from 1.5 to 2.23 m up. Its outline is smooth, its frame (0.14 m, pale tiles set in it all round)
  and its glass their own, not the lattice's, whose steps showed on it. The frame's front is as high as the cut, a ring standing over the
  face set back under it, its outer side rounded down to the face (0.07 m, 0.19 m down its sides). Behind it the console the card shows through it: a broad desk,
  lit left and right, a tall column in its middle; four seats, two and two.
- **Its rear** leans the same way, 68°, a little way in under the skin's edge. The card's views fit any lean from some 1 m to 1.5 m as
  well (its rear view, its camera refitted: 0.0379 at 1.06 m, 0.0389 at 1.46 m; from the side the pod hides the rear's foot): the lean
  is the maker's model's, render 37's outline fitted (1.06 m), the back the owner said looks right; the card's own drive pods, out, end as
  upright.
- **Its colour** is the card's grey olive, its red nearly as strong as its green (measured on the card's front view and its view from
  above; our warm sun adds a little yellow); the cockpit seen through the windshield grey, as on the card.

## What is carved on it

All traced on the card's pictures laid flat on our lattice, unless said otherwise.

- **On its nose** (a lattice twice as fine there, about 5 cm, as the bars over the window are a few cm): under the window, plates lying
  flush, parted by grooves: the broad band under the window with a notch in its top, stepping down to the right, a tongue under its left;
  the left plate's edge down to the trough; the band over the trough; a short one between; a trough sunk across its foot, centred. Not
  the same on both sides, as on the card. Over the window, in the brow, a long six-sided bar across its middle, a short one over its left,
  a broad plate over that, narrower at its top.
- **On its roof**: a slot each side of its middle, 0.4 m out, from the rear to a little past half way, a block at its fore end turning in;
  a long line 0.7 m out from the middle nearly the whole length, branching out a sixth of the way along and running on to the nose; a U
  round the slots' fore ends, its arms cut aslant at their rear; a crossbar ahead of it; lower down a line along each side; a notched
  plate at each rear corner; a tab beside each slot.
- **On its rear**: the hatch some 2 m wide, up to an arched lintel over it that catches the light; over that, up to the roof's end, a
  recess in shade with two small lamps; on the hatch an arch sunk a little, a narrower arch standing in that, a small plate over them; a
  plate each side, parted where the pods' arms come out when they are out.
- **On its sides**, the card's side view laid flat on our side's lattice, face on (its view from above sees these rows edge on): the
  long six-sided plate, a point fore and aft, raised with a rim, high under the roof's shoulder (1.8 to 2.25 m up) over the pod's fore
  end; a line along the side's middle from the rear to its rear point, and on from ahead of its fore point to the nose; its foot carried
  forward, stepping down, to the nose; low on the nose a long plate standing proud, stepping up over the pod's fore end, a slot sunk along
  it to the nose; a line along the side's foot. The pods in, each drive pod's outer face closes its bay flush with the hull, as the card
  shows that face with the pod out (laid flat on a plane 3.3 m out, where the pod is): from the rear to half way, 0.45 m up to over the
  waist, its fore end cut back twice at 45°, its rounded top a band, a line across it.
- A line is carved along the lattice's edges (`Sheet.carve`, `trail`): a dark groove with a pale lip, whatever lies on each side.

## How it is made

- A lattice of cells some 9 cm wide over each surface (the tube; the rear's face), 5 cm on the nose's face, each cell at a level: a plate
  standing proud is real relief with its walls. A plate is an outline on the lattice (`path`: so many cells right, up, aslant), so corners
  cut at 45° are exact. Each corner of the mesh knows which of its cell's edges is a wall's foot, a plate's rim or a seam: `glShip.ts`
  shades them (shade gathered at a foot, a rim worn pale, a seam a dark groove), and sets the tiles round the windshield from its outline.
- The tube is cut by three planes: the nose's, the chin's and the rear's; the rim is the skin between the cut through its outside and the
  cut through its inside. The strips down its sides, the windshield's frame and its glass are drawn apart from the lattice, smooth; the
  channel beside the strips is the lattice's (round the top it would show steps, so there the card's dark arc is the hood's shade).
- About 43,000 triangles.
- Tests: `web/test/jumper.test.ts` (its size, its section, both ends' lean, the lip and its chin, that it goes through a gate, the
  windshield's place, the outlines' tools).

## What is not done

- **The belly**: the card's view from under, of its nose, is too small and dark to read; the print's belly is the maker's. Ours.
- **Over each pod, behind the six-sided plate**: the card shows the pod's machinery there, the pod out: only the side's middle line runs
  through it. The details of the pod's face are too small on the card: its outline, band and one line only.
- **The maker's model's windshield and nose** (a deeper dip, a notch at its head; a steeper nose): the card's kept. Of the owner's
  outlines on render 37, two the card's side view does not allow: a cowl standing out from the hull beside the window (7 to 14% further
  off) and thinner strips low on the nose (0.12 m out instead of 0.18: 10% further off; 0.08 m: 32%).
- **Where the face meets the roof**: the views disagree on it by up to 0.3 m (the side view and the nose's own camera put it further
  forward than ours, the whole view from above where ours is). Left as fitted.
- The cabin is boxes; the steps inside the roof's slots, the lines low on the nose's sides beside the rim are not read.
- No levels of detail, no sound, nothing in the game.
