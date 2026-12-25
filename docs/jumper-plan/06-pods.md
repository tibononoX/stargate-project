# The puddle jumper's drive pods (`src/tuner/ships/pods.ts`, `engine.ts`, `side.ts`)

Asked for by the owner on 2026-12-13, with a recording of theirs of the show (the ship folding its pods in orbit, then flying off): "Now I want you to make the
retractable pods on the side, here's a video showing it clearly"; then "make the bottom tip of the cheeks less wide, they're currently way too wide"; then "on
the last few frames, you have great detail showing the panels on the pods and just above, that are current just lines ending nowhere". Shown the pods held by
tongs, with seven pictures of the show and two others' renders: "The pod's retracting arms would be more like a hydraulic thing with pistons, or a big flat bit
wide piston with stuff on it, your current rendition isn't good (dimensions on my photos isn't great, just for reference)". Then, with two more clips of the
episodes: "The pods opens a bit too wide I think, and they're not quite right yet", "Some more references to add, not sure it'll help much". Asked whether to
make the piston level and higher on the panel, as the show's arm: "Yes, level it"; then "What about this whole space under the seats? Could be used for the arm?
We can't see it from inside anyway"; "Make the arm look wider and a bit thicker, or add visual reinforcement to it, it looks too weak to hold an engine pod
right now"; "And I also think it should be attached lower", drawing it over the view from behind. In the viewer: "Its pods out" (&pods, &pods=0.5 half way),
the views "A pod, out", "How a pod is held", "Its engines, from behind".

## In the Rust game, since 2026-12-22

Asked by the owner with new pictures of the show, tagged in the frame tiles: "rework the Jumper's pods with the new references added and tagged with the frame
tiles tool", "focus mostly on the pods arms and the weapon bay", "redo the mecanism too with that", then "Engine's two halves nested needs more work, they just
clip into each others right now". It is in `rust/forms/src/jumper/pods/` and `engine.rs`; the rest of this page is the web game's pod, which is as it was.

- **The arm** (`arm.rs`): level all the way, low, four lengths one out of another (`SLIDES`): a broad casing out of the well under the bench, its inner end still
  in there when it is out; out of that a flare, as broad at its root, drawn in to the knuckle's section, more forward than aft, where the hull's corner is; out of
  that the knuckle, a faceted block with a pale band round it, open at its outer end; out of that a flat plate, narrow by the knuckle, its edges arched out to a
  frame along the panel, two white rams lying on it. No carriage, no socket, no slope: the web's piston went down 11 degrees shut. Till 2026-12-25 only a thin
  tray stood behind the knuckle, whose inner end was past the hull's side ("the pod's arms base should go IN the casement and go wider at its base"). For it the
  well (`WELL`) is longer along the ship, out of sight behind the bench, and the knuckle 1.4 cm lower.
- **How it moves** (`places.rs`): in the frame's outer edge two pinions on one axle run on two toothed racks round the panel's inner curve. As the arm goes out
  they roll up the racks, which carries the panel down round the arm's end and leans its top out; they roll without slipping. How far it goes is one number,
  `REACH`, 1.45 m.
- **The panel's inner side** (`inside.rs`): the racks, a fairing under the engine's foot, a tray of frames and boxes, the bars' pins in lugs.
- **The engine** (`engine.rs`): the half by the panel is a hollow sleeve, open towards the hull; the other is a smaller body that lies wholly in it with 1 cm to
  spare, slides out 24 cm, then comes aft until their ends are level. Out, they make one nozzle: a rim round a slate plate, two upright strips of separate lights.
  Its two bars lie side by side, so that neither goes through the other's pin.
- **The bay** (`bay.rs`): open at the hull's rear, as on the show; the cabin's rear wall stops short of it.
- **Closed at the back** (`closing.rs`, the owner, 2026-12-25: "needs to fully enclose on the back", then "make the shapes match and fit into themselves
  properly"): on the panel a block that is the very piece of the rear cut out for the bay's mouth, 8 mm of seam all round: the rear's rim runs on over it, its
  step and the dark line at that's foot, then what is set back, in the same light (`rear_day`, `rim_inside`). The mouth's upper inner corner is cut off (`CUT`),
  where the raised engine's foot comes over the block. On its way the block comes as low as 4 mm over the bay's floor: what is laid there is lower.
- **Checked** by `rust/forms/tests/jumper_ways.rs`: at twelve moments of its way no part goes through the hull or another part, but what is held together.

## How the film was read (outside the repo)

- The show's 24 frames a second are in a 60 a second recording: 68 frames of one shot, 2.8 s. Some ninety corners of the hull were followed through it, each held
  to a smooth field of the hull's movement (the first tracking let a third of them slide along their channels); the cameras and the hull solved from the shot
  alone, every corner counted alike, then turned to the ship's axes: every corner within 1 to 2 px, on our section within 1 to 5 cm. The show's digital model
  there is as wide as ours, 8 % lower over its waist and 5 to 10 % longer: it is put on ours through the pod's corners.
- **The panel's way**: its corners followed frame by frame, moved and turned about a line along the ship: fully out it is 1.78 m further out, 0.70 to 0.73 m
  lower, its top leaning out 21°, nothing along the ship. The engine folds first (at least 0.65 s), then the panel comes in over a second along a line rising
  22°, turning back as it comes, quicker at first, easing at both ends.
- **The engine**: its long edges, each a line of sight in the plane across the ship in each frame, solved as a flat problem (free triangulation ran off: the
  lines were nearly parallel); with the card's view of the show's own model from behind: a long upright box some 0.62 m wide and 0.92 m tall, its top leaning in
  16°, its foot level with the panel's top edge, its nozzle's aft end level with the panel's; folding, it goes down and forward beside the panel, hardly turning.
- **The plates**: the last frames, which see the side square in the sun, laid flat on our hull, several averaged, a picture in metres (`lay.mts`); the plates
  over the pod and the fore plate's the same way. Their steps read by their light: what faces the nose is lit, as by a sun ahead, so a pale edge is a wall
  facing forward, a dark line one facing up or aft.

## How the episodes' clips were read (outside the repo)

- One shot sees the ship fly off over trees from behind, black on the sky: a silhouette, its pods out (the second clip, 9.2 s on). Our mesh drawn into a mask
  through a camera, the camera fitted so the hull's outline matches the show's (24 m off, behind and a little below; 93 % overlap; the clip is a player's window,
  its picture's middle off the frame's), then the panel and the engine each moved as a whole until the pods' outlines match too, the ship's bank (6.6°) with
  them. The panel comes out 1.33 m (the film had 1.78), 0.45 m down (0.69), its engine 0.21 m further in, as high: half the gap between the outlines. The turn
  the silhouette barely tells (12 to 21° fit a little better than 32°, 42° worse); the lit shots from behind over the ice (16 to 20 s) see the panel's chord
  leaning some 41°: 32° here, the chord at 40°.
- Those lit shots and the first clip's close one from above (3.7 s) see each engine sitting on its panel's top edge, which juts a hand's breadth beyond it, the
  panel hanging under it, its lower part curving in, a short arm from the hull's lower side to its inner side, the two white cylinders at the hull's edge. The
  film's scale, solved from one shot alone, was the less sure: its way keeps its shape here, scaled to where the episodes have it end.

## How the card's view from behind was read, for the arm (outside the repo)

The camera fitted to the hull in the card's view of the show's model from behind (its silhouette within 4 %) projects our arm onto it. On each side two rows
of white blobs, white, dark with a little white in its middle, white, some 13 px of the card: two rams 34 cm long lying along the arm, from 2.08 to 2.43 m
out; the rows 3.5 px apart up the picture, as two places some 0.75 m apart along the ship are. Between them and the hull's edge a pale box, 6 by 4 px, from
1.67 to 1.84 m out. Our arm's lengths, drawn out evenly, put the second one there, its first ending at 1.87 m: hence `SHARES`.

## What was made

- **Its panel**: a body 13 cm thick, its outline the set piece's (stills 61 and 63), running on past the rear to its own end as the housing did, a corner cut off
  it aslant low aft. Its plates are the film's: its upper half a face standing out of it, flat on it, 3 cm all round (`side.ts` `standing`, `STAND`: the
  film's ran down flush from a stepped line, which the owner saw sinking into the hull: "should lay flat on the hull's shape"; the film's triangle cut in it
  is gone: "That triangle on the pods plates needs to go"); its foot the same, lower; between them a long recess in steps (`cutIn`), deeper
  to its foot, a slot along that deepest at its fore end. In the upper face and the recess what runs along the hull runs straight along it and each slant
  is as steep as the others leaning its way ("Same for these", "And right under it", 2026-12-13: the film's were a few millimetres off, the upper face's aft
  end in two slants); the foot's one edge along the hull straight too, its slants as they were. Along a step's foot a dark line, as narrow as the step is low, but where it faces the nose: there its
  edge is worn pale; a recess is darker near the walls over it. Inside, a cradle: ribs, rails, boxes, the bars' pins, two grooves the piston's carriage rides
  up, a fin pointing in fore of the engine.
- **Over it and beside it**: on the aft plate a long recess along its foot, narrow at its fore end, and over that a face like a flag, standing out as flat, its
  foot straight along the hull as the face on the panel under it (the film had it turned 2.5°, its fore end higher: "isn't parallel to the one below");
  its head and the edge across its notch straight along it too, its edge up the notch upright, its long slant parallel to the plate's own head where that
  slants down fore of it, and the recess's long edges straight along the hull ("Same for this panel", 2026-12-13: they were 1 to 2 cm off); its aft end a
  point, the slant under its head running straight up to it, where it had an upright edge ("the back panel pointy instead");
  on the fore plate the raised band, now a face of the same kind, its fore end one straight slant where it was two ("Make those straighter too"); trimmed
  aft ("the front side panel needs to be trimmed and its lines adjusted too", drawn over it): it ends 0.8 m sooner, just past its step down, its end in line
  with the end of the slot under it, both parallel to its fore end, as is the step where the upper plate comes down to the nose, over it; its step up
  parallel to the channel's slant over it (jumper.ts `NOSE_LEAN`, `FORE_FACE`). Then a strip of what was trimmed put back along its top ("Re-add that
  part"): 13 cm high, from the foot of its step down to 0.65 m aft of it, some 17 cm short of the channel down the side, its end as steep as that step
  (`STRIP`). The lines that were drawn on the housing and the aft plate are gone.
- **What stays on the hull**: the corner its panel's diagonal leaves, a seam round it, a channel under it; the hull's own foot, which runs on unbroken from the
  fore plate to the rear, under the panel.
- **Its bay**: cut in the base behind the panel, a ledge left all round that the panel covers, straight in to 1.115 m from the middle, just outside the cabin's
  walls; dark, two rows of cylinders under its head, a strut aft, a hole low in its back to the well where the piston's root is. The cabin's floor and the wall
  between its rooms no longer run on behind the cabin's walls there (nothing of them showed).
- **The well under the bench**: dark, 0.45 m in from the bay's back, 1.05 m along, 0.12 to 0.385 m up, two tracks down its back for the root's socket. Round it,
  all behind the bench, where nothing of the cabin sees (the owner's "We can't see it from inside anyway"): the cabin's floor and its mats cut back, its wall
  open, the foot of a post and of a strut cut off over it, the bench's two ends at its gap stopped at the dark between its halves.
- **Its engine** (`engine.ts`): a dark body between white uprights, a pale cage on its head (two frames joined by a narrow waist), a light metal shell round its
  aft end, a collar, the nozzle: a light ring round a face that glows, white in its middle, blue to its edge; forward a ribbed neck and the intakes, square,
  cut aslant, dark inside. It is made of two halves, one in the other: folded, it is 0.4 m wide, to fit beside the cabin; out, the half by the hull slides out,
  0.585 m in all, two lights side by side, as the film's two upright halves. Out and flying, its nozzles glow, seen from behind (glShip.ts pass 4).
- **How it is held**: two bars 0.81 m long pinned on the panel's inner side and at the engine's foot, swinging up almost in the panel's own plane, along its
  inner side: the engine goes up and back 0.86 m, leaning in 16°, and comes to sit on the panel's top edge, 13 cm further in than the silhouette has it so as to
  clear the panel's top corner. While the engine is still by the hull they hold it level, whatever the panel does. Folded, it lies 5.5 cm higher and as much
  further aft than it is made (`engine.ts` `FOLDED`, the owner's choice: "Raise the folded engine"), 1.6 cm over the white rams on the piston under it and
  1.4 cm under the cylinders under the bay's head (raised 1.3 cm for it); its bars are as much shorter and pinned as much higher, so that out it is where it was.
- **The piston**: broad and flat (the owner's word and pictures): rails pinned on a socket in the well under the bench, and three lengths of the hull's paint,
  one in another, each a beam ("it looks too weak to hold an engine pod"): its top and its foot full width, its sides sunk 12 mm between them with a rib across
  every 14 cm, a band round its end; from 0.90 m wide and 9.2 cm thick by the hull to 0.68 m and 7.2 cm at the panel, where the last one's broad body stops
  8.5 cm short of its eye, its web alone going on between the carriage's lugs to the carriage's pin. Drawn out, from 0.79 m to 1.95 m, they step down from the
  hull to the panel, each so far (`SHARES`): the first slides along the rails (27 cm shorter than it, so that they pass over the bay's floor and shut stop
  short of the box round its end), open over it, until its end is just past the hull's edge, a pale box round it there, wider than it and deeper under its
  foot (`HEAD`: the card's "root of the arm", 1.63 to 1.84 m out); the second carries the show's two white rams, one by each edge, 0.72 m apart, 34 cm long,
  a dark band round the middle of each and a white clamp in that (`RAMS`), mid-way between the hull and the panel, 2.08 to 2.42 m out, where the card's view
  of the show's model from behind has them; shut they lie in two slots along the first one's top. Shut it slopes down 11° from its root, 32 cm up, under the
  folded engine to the carriage low on the panel. As the panel goes out, the carriage rides up the panel's inner face, its shoes sunk in the grooves, keeping
  the panel's pin as high as it was, and the socket slides down its well, so that the piston straightens in step with the panel and never bends further down
  (the owner's word: "more synched so the arms don't have to bend downwards initially"): to 6° by a third of the way, as little as it can while its first
  length and the box round its end pass over the bay floor's outer edge and the bars still lie over the carriage, then level, the carriage taking the rest of
  its 31 cm as the bars swing up, the socket the rest of its 14 cm. Out, the piston is level, 18 cm up, a third of the way up the panel, where the owner drew
  it ("it should be attached lower"). A pin fixed on the panel could not end so: where the piston meets the panel, the panel drops a quarter of a metre on its
  way, and shut the folded engine and its bars, which lie a centimetre off the panel's inner face, fill the bay over it.
- **Its way**: 2.4 s, eased at both ends as the ramp's (ramp.ts `rampOn`, now in a time of its own); the panel's way the first 56 % of it, the engine's from 44 %
  on. The panel goes as the film has it (out, down, its top leaning out, quicker at first), its first 6 cm straight out off the hull's foot, to 1.33 m out, 0.45 m
  down and 32° round. The carriage and the root move with it from the first, the carriage's last part behind the bars as they rise. Called back half way, it
  slows down before it turns round.
- **Only flying**, as the show opens them: in the viewer, ticking them makes it fly, and it lands once they are in.

## What is not as on the show

- The engine is narrower folded (two halves), 0.8 m tall and not 0.92, its body 1.37 m long and not 1.5: the show's folded engine lies where our cabin is.
- The show's bay is open aft, a notch in the rear's outline; ours is closed by its aft wall (the rear's rim has the notch, the base's depth).
- The piston is ours, after the owner's pictures and words; the clips show the white cylinders and little of what is between, nor how it folds: its root under
  the bench, its carriage and its socket are ours, for it to end level where the owner drew it. The card's arm is some 0.2 m higher on the hull than ours,
  which is where the owner drew it.
- The engine sits 13 cm further in than the silhouette has it, beside the panel's top corner, which would run into it.
- The panel's first 6 cm go straight out; the film has it going down from the start, which would run it into the hull's foot here.

## The cheeks

Their tips were 72 cm wide (0.95 m from the middle: read wrong on the first film). On this one, where the nose is solved with the rest, they are 39 to 43 cm
wide across, 33 square to their slant (the card: 33): 34 cm here, as wide up to their ledge, then the notch (24 cm). The line round the face starts at that ledge.

## How it is kept true

`test/jumperPods.test.ts`: the plates' depths on both sides; shut, nothing of the bay or the engine shows from outside, the foot and the channels; what folds is
outside the cabin's walls and within the bay's edges, but for the piston's root, in its well; out, the panel's top and foot within 5 cm of where the silhouette
has them, its turn, the engine's middle within 15 cm, its width, its nozzle by the panel's end; the way against the film's frames scaled so, the engine level
while by the hull; gentle, called back; every pin holding at every moment; the piston on the socket's pin and the carriage's, in one line, each length 6 cm in
the one before at least, the carriage straight up the panel and the socket straight down, the piston never steeper than a moment before; out, the piston
level, a third of the way up the panel, as thick and broad as the owner asked; the rams where the card has them, their band, the box round the first length's
end, how the lengths share the way; shut and on the way the rams in their slots, the box clear of the rails; folded, the engine a centimetre at least over the
rams and under the bay's head, the nozzles' glow with it; from wherever one stands or sits in the cabin, the bench met before the well; no part running
through the hull or another but the piston's lengths one in another (a place inside something sees backs first); whole from all round in, half way and out,
and close up, the well too; the starboard pod the port one turned round; the ship's sphere holding them; lit. `test/shipRays.ts` holds what both test files
look with. Eighty-eight faults put back on a copy each fail one of the two (`faults2.py`, outside the repo; the forty-five the arm's last round touched run again, and the thirteen of the faces' edges). The whole ship, shut, is 94,850 triangles of the 95,000 its test
allows (`jumper.test.ts`): the ribs and the well's tracks are drawn with the faces that show only.
