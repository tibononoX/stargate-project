# The Tel'tak

**Asked**, the owner, 2026-12-27: "Here are references you can save for a new ship called "Tel'Tak" / I want you to start the 3D model of it based on those, I'll
give you more refs later on". The same day: "Don't hand it over for merging until the model's done, so keep working on it with what you have for noww": all of the
model (T1 to T4) was made on its own branch (`claude/forest-trees`), and merged once it was done, the same day. The Goa'uld cargo ship, for the Rust game. More pictures will come: what they change goes here first, then in the model.

**Paused, then on again**, the owner, 2026-12-27: "Needs more work, pause it for now I'll give you more refs"; then "I've tagged a little bit more refs for the tel'tak, not fully what you
requested but it should help". It stayed on its branch until the model was done, the same day.

## Its references

Twenty pictures, in the owner's folder of the show, never in this repository (`node scripts/showRef.mjs --find="Tel'tak"`; their files begin with `teltak-`):

| Which | What it gives |
|---|---|
| `teltak-front`, `-side` (three), `-back`: five views of one model | the outside, measured (below); its inlays, its engraved lines |
| `teltak-card` | the plan from above and behind, what is under it, its size as the card says it: 14.7 m |
| `teltak-ice` (two), `-desert`, `-runway`, `-hangar` | the show's: its underside, its hatch in the side with people by it, it as it stands, its wings in |
| `teltak-plan`, `-set-drawing`, `-cockpit`, `-hold` | its inside, for later |
| `teltak-hyperspace` (two), `-forest`, `-barn` | its colours in the show's light |

And 3,458 frames of its shots, from the owner's own copies (2026-12-27; tagged Landed, Hatch, Unfolding Wings, Pod Room, Hold, Cockpit...; the best of each has a note). 1,059 of them, all of
S04E14, came with their words: "There's a long traveling showing a lot of the inside, I hope this helps"; the last 262, all of S05E17, with "I just added new entry hatch of the Teltak refs":

| Shot | What it gives |
|---|---|
| S03E07, 37:01 and 37:17 | it on the ground, from its back and its side, men by it: how high it stands, the open bay, the ribbed skirt, the gold of each panel |
| S03E07, 37:24 | taking off: the panel that shuts the bay, then the wings sliding out from under the lip, its underside from behind |
| S03E07, 5:01 | the hatch opening |
| S03E07, 5:16; S03E12, 6:53 | the pod room, a pod from close, the cockpit whole, the hatch from within |
| S03E13, 40:07; S04E12, 24:37 and 24:52 | the hold: the rings' plate, the door in its three leaves, the chests, the lit niches |
| S03E13, 39:01; S04E12, 28:18 | the cockpit from in front, through the windshield |
| S03E12, 11:06; S04E12, 28:12 | it in hyperspace, from every side |
| S04E14, 12:21 to 12:26 | it on a runway, its hatch out, men by it |
| S04E14, 12:26 to 12:55 | one move through all its inside: the hold and its aft wall, the pod room, the step up, the console from behind, the cockpit's panes |
| S04E14, 37:01 to 37:04 | it in space, its underside from behind; the pilot's side of the cockpit |
| S05E17, 30:08 to 30:11 | the cockpit: the red ball in its cup, the seats' backs, the desk's gold, the panel under the windshield |
| S05E17, 30:11 to 30:18 | the hatch from in front, shut, then opening leaf by leaf; the bay round it; the passage behind it |
| S05E17, 7:20 to 13:36 (2,264 frames, 2026-12-28, the owner's) | the console from in front, its hood open; one move from it to the pods, the hatch and the hold's door; the ball under the hood, out, then lit green; the red ball from close; the rose light up the cockpit's walls; the counters by the seats |
| S04E14, 12:44 to 12:52 | the ship powered up: a hand on the green ball, then the rose light comes up the walls |
| The owner's three stills (2026-12-28) | the golden light on the console from behind; the hold's door set back, its panel at its left, a pod from close; the green ball and its ring from close |

## Measured

Its shape, its hatch, its inside, its surfaces, how it lies on the ground, each with the owner's words: [measured](teltak-plan/measured.md); its cockpit, its light and the panels by its doors: [its cockpit and its light](teltak-plan/cockpit.md). What it sounds of, after the owner's cut of the show: [its sounds](teltak-plan/sounds.md).

## The phases

| Phase | What | Done when | How it stands |
|---|---|---|---|
| T1 | Its outside, whole, its underside too, its wings out as in flight; stone, gold, engraved lines, windows; four levels of detail; in the Model Viewer | it lies on the five pictures, and is looked at from every side | Done, 2026-12-27: laid on the pictures, looked at from every side |
| T2 | What the owner's next pictures and words correct | the owner says so | Done, 2026-12-27, but for what they say next: their words on the wings, the skids, the hatch, the port side, the nose and the canopy are in; the gold made again in its two patterns |
| T3 | How it stands on the ground: its wings slid in, its panel drawn back, its hatch open | all go their way through nothing | Done, 2026-12-27: its skids, its one low floor, its hatch of one size, its wings' new way in, by the owner's words |
| T4 | Its inside: the cockpit, the pod room, the hold, their doors, the rings' plate, their light | the plan's rooms, seen | Done, 2026-12-27, made again by the owner's words ("Its inside again", "Its lines", above), looked at room by room in the Model Viewer. Not in it: the second door at the end of the hatch's passage, the rings' plate raised and lit |
| T4b | Its surfaces ("Its surfaces", above): the signs with real depth, gold, steel and floor as real metals, the hull, its lines and its inlays in more detail | each room and the outside looked at from close and from far | Done, 2026-12-27, looked at in the Model Viewer room by room and from outside, near and far. Its cost a frame is not known: the timing was left out by the owner's word ("Skip the texture timings") |
| T4c | Its windshield as large as the show's from inside, the canopy round it, the console right under it ("Its windshield and the console under it", above) | looked at from the seats and from outside | Done, 2026-12-27: its roof softened, its seats closer, one red ball a seat, by the owner's words as they came; looked at in the Model Viewer from by the seats, from the pilot's eye and from outside |
| T4d | A tenth bigger, its rooms wider, its pods made again, open, a person's size, in five bays between arches ("The pods' wall", above), no false doorway to port, a way to its seats ("A tenth bigger, its rooms wider", above), its hatch cut in a wall that goes straight on ("The hatch's wall", above) | looked at room by room, and walked from the hatch to the seats in the game | Done, 2026-12-28 |
| T4e | Its nose down on the ground, 23 m long, some of its belly kept, one step in by its hatch and one to its deck, no stair ("Nose down, and smaller", in [measured](teltak-plan/measured.md)) | it lies on the runway's still better than now, one walks from its hatch to its seats, the owner has seen it | Built on 2026-12-28: tested, looked at in the Model Viewer and walked through in the game; the owner has it to look at |
| T4f | Its console as the show's, a V whose arms run aft; its hood, that opens on a green ball; the counters by its seats and the rose light on the walls; a golden light on it; its foot on the lower floor, the step to its two sides alone; the hold's door set back, its panel on the wall to its left; the green ball, the red ones and the lights lit only with its power, that comes up from the seat, or by the green ball; the whole ship's light dimmer and warm, in pools (the owner, 2026-12-28: "it's really more dimmer, ambient and warm then the bright/global one we have right now") ; the panels by its hatch and its hold's door after the prop's photo, one more under the console's prow; the door's three crossing lines; the ball's housing after the prop, restored; its seats, its walls' paint and its gold boards after a still from behind (the owner, 2026-12-28: "Have a look at the seats and wall panels too, look at the textures, detailing and how the "gold bars"/frames are"); every texture sharp from close by, its hood polished, more room to walk past its console (the owner, the same day) ([its cockpit and its light](teltak-plan/cockpit.md)) | looked at in the Model Viewer from by the seats, from behind and from in front; in the game, powered up by hand, dark before | Built on 2026-12-28, by Game - 3D design: looked at in the Model Viewer and walked in the game, powered up by hand; 18 cm to spare at the least past its console, 6 before; the owner has it to look at |
| T4g | Its gold in the model's two patterns, smooth and without a seam; its wings and its sliding panels one shape with its hull; those panels on both its sides, two a side, each on its rail; its landing gear, the skids and those panels, on a key of its own, apart from its wings (the owner, 2026-12-28: "The outside golden parts needs rework too", "rework the wings and the sliding part to match the whole shape better too", "both sides do slide back", "I would add a new binding: landing gear"; its shells over one another, its parts in one another, "make it match 1:1", its little wings fixed; "The nose and cockpit from outside might need readjustment too", both shells' fore edges round; its dashboard's patterns: [its hull by the model's lines](teltak-plan/hull.md); [measured](teltak-plan/measured.md)) | beside the model's pictures by their own cameras; its gear worked by its key in the game, hovering and landing | Built on 2026-12-28, by Game - 3D design: its lines compared with the model's and with the owner's recordings; its gear on J, tried in the game hovering, landing and in flight mode; no daylight at its shut hatch, by its doorstep, by its walls' foot; the owner has it to look at |
| T4h | The eye by what is on screen (the owner, 2026-12-28: "It only changes based on where you are, not on where you look, which is an issue"; "I don't think you should brighten them as it's looking good when you're in the back"): aboard either ship it settles by how much of its view is the outside, through the windshield or what stands open, and by the rooms that fill the rest | the same place looked at both ways, in both ships; its rooms from their middle as they were | Done, 2026-12-29, by Game - 3D design (`sim::aboard::in_view`): from its console, turned to its hold, the eye opens as it does in its pod room, where it was as open as by the windshield; by its open hatch it settles between the room and the day, by how much of each it sees. The ground keeps its eye (2026-12-29, to World - New light: "on the ground it looks right, it's really just in the ships that it still looks off"); that session squeezes the range of light for the whole game and sets this one's numbers against it after |
| T5 | It stands by the gate, on its left side, as the jumper does on its right: solid, walked round and in, its doors opening and shutting as they do in the Model Viewer. Not flown, no sound yet | one walks in by its hatch and through to its cockpit | Asked on 2026-12-27; in hand, by Game - Spaceships: it stands there solid and lit, walked in, its hatch and its hold's door worked by the use key, seen in the game by day and at night. Its new rooms, its door's new rule and T4b's surfaces are fitted, its tests pass: up its stair to its cockpit, into its hold and out, its hatch that waits for one in its way (2026-12-27; T4b merged (the owner: "Wait for the new tel tak texture work to be merge to test it again")); left: its cost timed (`desk --views --time`), then its hand-over. Its cockpit is being made again to its right size, by Game - 3D design (the owner's ask, 2026-12-27), its seats nearer the windshield and one red ball a seat, out of the console (their ask over the HUD's mockup, the same day: the places in teltak-plan/hud.md): its floor, stair and seats are fitted again after it, then climbed in the game and timed |
| T6 | Flown as the jumper is, from its seat; heard | flown from its seat, heard | Asked on 2026-12-27: "To make it fly, you can just copy the behavior of the jumper, just make it "heavier" both in feel and actual weight"; flown by the owner on 2026-12-28: "Tel'tak works fine too". Then, the same day: "make the ship a bit slower than the jumper, it needs to accellerate slower as well / Its flight mode also shouldn't have a minimum speed (so that basically flight mode just lifts the hover speed limit and retract the skids and deploys the wings)": four fifths of the jumper's speeds, near the ground and in space, about a third of its push, no least speed (`sim/src/craft/teltak.rs`, `flight`); built the same day. Having flown it: "Still accelerates too fast, and the jump in speed is too high between hover and flight mode, it should be much much smoothed out / And turn ground avoidance off by default because it shot it right up as soon as it entered flight mode": it speeds up as gently as hovering at first, harder the faster it goes (`Flight::builds`), slows no harder; into flight mode, its throttle is set to the speed it has; ground avoidance is each ship's own choice, off at first for the Tel'tak (the jumper's stays on, asked on 2026-12-25). The owner: "That's really good, now I think it's accellerating a tiny bit too slow now, just bring it up a little bit and I think we'll be good", then "Bring it up a sixth again and that'll be it": done, its feel settled. It does not go backwards in flight mode. Heard: the jumper's sound stands in; its own made on 2026-12-28 by Game - Sound, from the owner's cut of the show ([its sounds](teltak-plan/sounds.md)) |
| T7 | Its own HUD. Mockups first, nothing of it in the game before the owner has chosen ("Its HUD", below) | the owner has tried the mockups and chosen; then built with T6 | Asked on 2026-12-27; its mockup made the same day, in two layouts, by Game - Spaceships: the owner, the same day: "I really like what you just did", both layouts kept as an option of its menu; its viewpoint settled ("That's the viewpoint we'll have in the game"), its pilot on the right. The game's own begun on 2026-12-27 ("Start working on the actual in game hud for the tel'tak"); coded on 2026-12-28 (`desk/src/displays/tablet.rs` and what it calls), smaller and fainter from outside by their word, tried by them the same night: "Tel'tak works fine too, I think everything is ready for merge" |
| T8 | Every ship one of its own, by an ID: each gate its own jumper and its own Tel'tak, each where it was left, from one run of the game to the next too | a jumper flown from world A to world B stands there beside B's own, and A has none till it is brought back | Done, 2026-12-28 (below): the owner found two jumpers at the gate they came out of |
| T9 | The jumper flown through the gate | flown into the open gate from its seat, one comes out of the gate there in it | Done, 2026-12-28 (below), the owner: "Jumper through the gate works fine". The Tel'tak is wider than the ring |
| T10 | Respawn begins the whole game again | from anywhere, a ship away or in the air, a gate open: on foot by the gate of the world the run began on, every ship back by its own gate, nothing dialled, the HUD, the lamps and the clock as at first | Asked on 2026-12-28: "Make sure the respawn button resets the whole game properly, including ships, your current planet, all states etc"; done, 2026-12-28 (`desk/src/anew.rs`): tried from orbit; from another planet by its test alone. The settings, the bindings and one's own marks stay |

T5, the owner, 2026-12-27: "When you're done, have Game - Spaceships place the Tel'Tak on the left side of the Gate, as the jumper is on the right / Tell it to not make it fly yet, but doors animations should
work, no sound just yet either"; then: "Make sure it has collisions too ofc". T6, flying it: begun on their word, 2026-12-27. And, the same day: "Make the spaceships coding modular, we'll add more ships in the future so make it with scaling in mind": what is a ship's own is in one file of
its own (`rust/sim/src/craft/`: its size, its weight, how it flies, its seats, its doors, its model, where it is parked), and the flight, the walking, the drawing and the HUDs ask that file, never which ship it is.

T8, the owner, 2026-12-28: "Make each ship unique in the game: if I fly a jumper on planet A, cross the gate to planet B, I should find another one, unique next to the gate / Same for the tel'tak, make the ships unique entities with an ID". T9, the same day:
"Ships don't cross worlds yet, however you could make a quick patch to let the jumper cross the stargate". How: a ship's ID is the gate it was first by, its craft, a number (`3000-jumper-1`: `sim::craft::ShipId`); `desk/src/fleet.rs` knows where each was left, `rust/ships.txt` keeps
where each last stood; `desk/src/berths.rs` has those of the world one is on, any number of them. A ship left in the air as the game is shut is where it stood before it flew. Through the gate, one flies in hover mode, its pods in, at the ring's middle: the owner flew it through that night ("Yes, it went
through!") and asked: "the actual wormhole trip should start once the jumper is fully passed through the event horizon / Same as it comes out on the arrival gate, it should go out nose first": so the water takes it once its tail is through (`sim/src/flown_through.rs`,
`desk/src/watered.rs`), the ride is the one on foot, and it is carried out of the water there nose first, 6 to 14 m/s, then its pilot's again. Not in it yet: the gate dialled from inside the jumper (the owner, for later).

The Tel'tak, the same night: "Orbit mode in the tel'tak should keep its wings out" (`Spec::orbits_open`; the jumper's pods still go in); "external HUD is too big and not discreet enough"; "the default external view should point a bit more up so we can distinguish its underside" (a picture of it
from right behind, its keel and its lip seen under its back: `Spec::outside`). The owner tried them by their own hand: "Tel'tak works fine too, I think everything is ready for merge".

**Its new sizes fitted** (2026-12-28, merged at 23 m, nose down): what it stands on, takes up and strikes with, its seats, its pilot's eye (as far from its windshield as the owner settled it), its lamps, its little one on the HUD (`sim/src/craft/teltak.rs`);
its landing gear's panels are out of its hatch's way before that moves, solid too (`Rooms::gear`); its seats are taken only from in its rooms, its windshield being as high as one's eyes outside. It flies with its frame level, so its nose hangs by 4 degrees in flight as on the ground: its wings, its keel and its
floor are level so, and its pilot looks straight ahead; to have its nose level instead, its whole frame would lean back by as much. For the owner to look at. To look at too: one frame of 0.24 s in their copy of 2026-12-28, 0.22 of it "the ships": mended the same day (its meshes were given to the card in one frame; now by the jobs). Its cost: 0.2 to 0.4 ms of the card, its HUD 0.4.

### For later

What the show has of it and ours has not, none of it asked for yet but the first (the owner, 2026-12-28, of the green ball: "surrounded by red lights spinning when the ship is in self destruct"): those red lights; a second door at the end of the hatch's passage, as an airlock's; the rings' plate raised and lit from under as the rings come; the hold's lit niches; two lamps in the recess over the hatch, a small dark recess under the nose; the double lines and the clasps of the arches' plates; the hood's own sound as it opens.

## Its HUD

**In the ship, not on the screen** (the owner, 2026-12-27: "Can you make it physsically IN the ship, like in the show? Not just an overlay fixed on the screen no matter where you look?"): it is a thing that stands in
the cockpit: a sheet of light thrown from the slit in the console's shelf. It keeps its place when one looks aside or gets up, is hidden by what stands before it, and lights what is near. In the mockup, then in the game (T6).

**Both layouts, by an option** (the owner, 2026-12-27: "what if the tablet and wings versions becomes an option in its menu for the tel'tak? Or would that be annoying to maintain?", "Keep working on it, improve it a bit"): "Screens",
*centre* or *sides*, first in its list of options, remembered as the others are. Little to keep up: the same screens, drawn once; only where they stand differs (`place` and `shown` in the mockup's `tablet.js`).

The owner, 2026-12-27: "I want you to start doing mockups of the TelTak's hud / It needs to look different than the Jumper's hud, maybe different layout too, but overall same functionalities (same bindings when applicable
etc) / Check for some refs in the frames tiles tool, I think I tagged a shot of the tel tak hud in the show / Only mock ups for now, like you did for the jumper earlier".

**The show's** (S05E17, 12:44 to 12:51, 168 frames tagged `HUD`, in the owner's folder: `sg1-s05e17_12-44.640_cockpit-hud` and on): not lines on the glass's rim but one thing that floats low in the middle of the windshield, just over
the desk, for both seats: a tablet of light. Outermost two brown brackets, see-through, their corners cut, edged by double cream lines, joined under it by bars with a point in their middle; within, dark red plates with thick cream gold
corners, stacks of chevrons either side, a pyramid at the top between two small boxes of figures, a cartouche of signs at the foot; in its middle a black screen of two pictures side by side, over a white grid in perspective: wire shapes in
coral with a gold cone, layers in cyan, red and violet; scales from 10 to 90 down both sides. Ours is drawn anew from that idea, none of it copied.

**The mockup**: [`teltak-plan/hud/mockup.html`](teltak-plan/hud/mockup.html), tried with the jumper's own keys; how it is laid out and what of the jumper's HUD is where: [its page](teltak-plan/hud.md).

## For who goes on with it

- New pictures: kept by `scripts/showRef.mjs`, their cameras fitted on the model as it is, then `shape.rs` and `low.rs` put right by them. The scripts that did it for the first twenty, on
  the owner's computer: `F:/devWeb/stargate-build/3d-design/teltak-measure` (`sfm.mjs` cameras and points together, `cam.mjs` one camera, `cast.mjs` a traced line cast on the shape,
  `see.mjs` the triangles of `dump.rs` drawn alone).
- The model: `forms/src/teltak.rs` (what it is put together of), `teltak/shape.rs` (every measure, in the pictures' unit), `teltak/marks.rs` (what is laid on its sheets, in shares of
  each), `teltak/sheet.rs` (a sheet cut to triangles with its marks in it), `teltak/paint.rs` (its colours). Its surfaces, in `rust/draw/shaders`: `teltak.wgsl` (its patterns, how a metal is worn),
  `teltak_room.wgsl` (its signs' depth, its floor, its lamps), `teltak_lit.wgsl` (the light on them, by a material's number: `forms::jumper::mesh::mat`, 21 to 42).
- In the Model Viewer: its views, `TELTAK` in `rust/ascended/src/models/mod.rs`; its times and its look, `models/teltak.rs`.
- Its underside: `teltak/low.rs`. What moves, how far and how fast: `teltak/moves.rs`; the hatch: `teltak/hatch.rs`, its outlines `FACE`, `WITHIN`, `REAR`. Its inside: `teltak/room.rs`, `teltak/cockpit.rs`, `teltak/console.rs`; its walls' signs: `teltak/writing.rs`.
- It is told as a `Jumper`: its inside its `fore`, its wings and hatch its `moved`, so that the jumper's passes draw it (`desk::shipped::Craft`).
- What of it is solid: `teltak/solid.rs`, worked out from its own triangles once the model changes; a try of the room one has past its console, by the numbers alone: `teltak-measure/spare.mjs`. What moves, by which number from 0 to 1 and in how long:
  `moves::{WINGS, GEAR, HATCH, DOOR, HOOD}`, `place_of`; the ways of its panels were found by a search that keeps them out of the hull and of each other (`teltak-measure/panels3.mjs`, `put.py` writes them), its picture laid beside the show's frame by `showcam2.mjs`.
- Where it stands, its seats, how it flies: `rust/sim/src/craft/teltak.rs`; its floors and its step: `room::{FLOOR, UP, STEP}`; how the Model Viewer tells it: `rust/ascended/src/models/teltak.rs`.
- It throws its shade on the land, and none on itself: the jumper's passes give that to its cabin alone.
