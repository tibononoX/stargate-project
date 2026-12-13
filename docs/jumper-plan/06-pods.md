# The puddle jumper's drive pods (`src/tuner/ships/pods.ts`, `engine.ts`, `side.ts`)

Asked for by the owner on 2026-12-13, with a recording of theirs of the show (the ship folding its pods in orbit, then flying off): "Now I want you to make the
retractable pods on the side, here's a video showing it clearly"; then "make the bottom tip of the cheeks less wide, they're currently way too wide"; then "on
the last few frames, you have great detail showing the panels on the pods and just above, that are current just lines ending nowhere". Shown the pods held by
tongs, with seven pictures of the show and two others' renders: "The pod's retracting arms would be more like a hydraulic thing with pistons, or a big flat bit
wide piston with stuff on it, your current rendition isn't good (dimensions on my photos isn't great, just for reference)". In the viewer: "Its pods out"
(&pods, &pods=0.5 half way), the views "A pod, out", "How a pod is held", "Its engines, from behind".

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

## What was made

- **Its panel**: a body 13 cm thick, its outline the set piece's (stills 61 and 63), running on past the rear to its own end as the housing did, a corner cut off
  it aslant low aft. Its plates are the film's: its upper half a face flatter than the hull's curve, standing out up to 4.5 cm along a stepped line and running
  down flush (`side.ts` `standing`), a wedge cut in it, deep at its fore corner; its foot the same, lower; between them a long recess in steps (`cutIn`), deeper
  to its foot, a slot along that deepest at its fore end. Along a step's foot a dark line, as narrow as the step is low, but where it faces the nose: there its
  edge is worn pale; a recess is darker near the walls over it. Inside, a cradle: ribs, rails, boxes, the bars' pins, the piston's lugs and pin low down, a fin
  pointing in fore of the engine.
- **Over it and beside it**: on the aft plate a long recess along its foot, narrow at its fore end, and over that a face like a flag standing out along its foot;
  on the fore plate the raised band, now a face of the same kind. The lines that were drawn on the housing and the aft plate are gone.
- **What stays on the hull**: the corner its panel's diagonal leaves, a seam round it, a channel under it; the hull's own foot, which runs on unbroken from the
  fore plate to the rear, under the panel.
- **Its bay**: cut in the base behind the panel, a ledge left all round that the panel covers, straight in to 1.115 m from the middle, just outside the cabin's
  walls; dark, two rows of cylinders under its head, a strut aft, the lugs and the pin the piston turns on, low at its back. The cabin's floor and the wall
  between its rooms no longer run on behind the cabin's walls there (nothing of them showed).
- **Its engine** (`engine.ts`): a dark body between white uprights, a pale cage on its head (two frames joined by a narrow waist), a light metal shell round its
  aft end, a collar, the nozzle: a light ring round a face that glows, white in its middle, blue to its edge; forward a ribbed neck and the intakes, square,
  cut aslant, dark inside. It is made of two halves, one in the other: folded, it is 0.4 m wide, to fit beside the cabin; out, the half by the hull slides out,
  0.585 m in all, two lights side by side, as the film's two upright halves. Out and flying, its nozzles glow, seen from behind (glShip.ts pass 4).
- **How it is held**: two bars pinned on the panel's inner side and at the engine's foot, swinging up in a plane 7° in from the panel's own: the engine goes up
  and back a metre, leaning in 16° (the film's white uprights between the engine and the panel). While the engine is still by the hull they hold it level,
  whatever the panel does. A broad flat piston holds the panel (the owner's word and pictures): rails pinned low at the bay's back, and seven lengths of the hull's
  paint, one in another, from 0.86 m wide and 7 cm thick by the hull to 0.62 m and 3.4 cm at the panel, where the last one's eye turns on the panel's pin. Drawn
  out, from 0.37 m to 2 m, they step down like stairs from the hull to the panel, a collar round each one's end, as on the owner's close-up of it; it slopes down
  13° shut, 20° at most. The first length slides along the rails, open over it, so that what is on it comes out to the hull's edge: the show's two white
  cylinders side by side along it, 26 cm apart (the film sees them end on from the ship's side, the stills from behind by the hull), their rods, a box between
  them. Seven lengths because shut it has the 20 cm between the bay's floor and the folded engine, and out it must clear the bay's lower edge.
- **Its way**: 2.4 s, eased at both ends as the ramp's (ramp.ts `rampOn`, now in a time of its own); the panel's way the first 56 % of it, the engine's from 44 %
  on. The panel goes as the film has it (out, down, its top leaning out, quicker at first), its first 6 cm straight out off the hull's foot. Called back half way,
  it slows down before it turns round.
- **Only flying**: out, the panels reach 17 cm lower than the ship's belly stands over the grass; in the viewer, ticking them makes it fly, and it lands once they
  are in.

## What is not as on the show

- The engine is narrower folded (two halves), 0.8 m tall and not 0.92, its body 1.37 m long and not 1.5: the show's folded engine lies where our cabin is.
- The show's bay is open aft, a notch in the rear's outline; ours is closed by its aft wall (the rear's rim has the notch, the base's depth).
- The piston is ours, after the owner's pictures; the film shows the white cylinders and little of what is between. Its stages are as many as our bay needs, its
  slope the panel's way's.
- The panel's first 6 cm go straight out; the film has it going down from the start, which would run it into the hull's foot here.

## The cheeks

Their tips were 72 cm wide (0.95 m from the middle: read wrong on the first film). On this one, where the nose is solved with the rest, they are 39 to 43 cm
wide across, 33 square to their slant (the card: 33): 34 cm here, as wide up to their ledge, then the notch (24 cm). The line round the face starts at that ledge.

## How it is kept true

`test/jumperPods.test.ts`: the plates' depths on both sides; shut, nothing of the bay or the engine shows from outside, the foot and the channels; what folds is
outside the cabin's walls and within the bay's edges; out, the panel's top and foot within 5 cm of the film's, its turn, the engine's corners, its width, its
nozzle at the panel's end; the way against the film's frames, the engine level while by the hull; gentle, called back; every pin holding at every moment; no part
running through the hull or another but the piston's lengths one in another (a place inside something sees backs first); the piston on its two pins, in one
line, each length 6 cm in the one before at least; whole from all round in, half way and out, and close up; the starboard pod the port one turned round; the
ship's sphere holding them; lit. `test/shipRays.ts` holds what both test files look with. Twenty-four faults put back on a copy each fail it (`faults2.py`,
outside the repo).
