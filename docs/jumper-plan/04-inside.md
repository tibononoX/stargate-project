# Inside the jumper (`src/tuner/ships/`: `ramp.ts`, `cabin.ts`, `room.ts`, `bulkhead.ts`, `cockpit.ts` and what stands in it)

## The ramp, down (2026-12-12)

- **Measured on the owner's clip of the set piece open in a forest**: four frames whose cameras were already solved for the back (24.5, 29.4, 30 s,
  and the close-up of it coming down), 110 readings for 56 unknowns, most within 2 pixels of 2560: its hinge, its slope, its plates, its mat and
  its rails; the aft cabin through the same cameras (how far out its benches' backs and its lamps are is not seen there: taken from our section).

| | The set piece | Ours |
|---|---|---|
| Its slope once down | 7.6° | 10.8°, on level ground 40 cm under the floor |
| How wide, how long | 2.0 m, 2.31 m | 1.68 m, 2.42 m: the print model's door as wide, 11 cm longer than the set piece's (its 2.73 m the owner found too tall; "Make the ramp a bit longer", 2026-12-14) |
| Its two plates | 4.4 and 4 cm | 9 and 5 cm (the door stands 14 cm out of the rear) |
| Its mat | three tiles of 31 cm, 1.15 m | three of 30.5 cm, 0.92 m |
| Its time down | some 12 s (6° a second) | 3 s (5 s till the owner's "The ramp animation is too slow", 2026-12-14) |

- **A mesh of its own, made shut, turned about its hinge** (`RAMP`, `rampAt`; in glShip.ts `u_turn`): the hinge is level with the cabin's floor, its
  root turns in a slot cut in the rear's rim under the doorway; it stops where its end rests on the ground (`rampDown`). It gets under way and
  comes to rest gently; called back on its way, it slows down before it turns round (`rampOn`).
- **Its inner side**: the outer plate's edge, an inner plate 2.5 cm smaller on it, a rubber mat full of holes down its middle, whole tiles (its wide part
  by the hinge gone: the owner, 2026-12-14, "Get rid of the outlined floor mat squares"), a low rail either side with two handles raised on it.
- **Its light**: the cabin's own lamps, and the day only as far as it gets in (the owner's "no light comes from nowhere"): how much of the sky each place
  sees through the doorway over the ramp and through the windshield, and the sun where nothing of the ship stands in its way (a picture of the
  ship's depths drawn from the sun, 2048 pixels square).
- **What changed a little with it shut**: the slot under the door shows as a dark line (the print model has one), the hinge's posts are 9 cm further
  out, the door's edge stands 9 cm out on a narrower foot, not 14 straight down; the cockpit, lower, is lit by the sun through the windshield.

## How the rest was measured (2026-12-12, the night)

- **What shows it**: two videos of the owner's, for the inside alone ("don't use any of the outside from this video"): in the first the camera pushes in on
  the cockpit through the windshield, then looks at its walls, its seats and its desks from close up; the second, "More interior shots, you can see the
  separation wall inside the jumper itself is ANGLED, not straight", spends an episode in the aft cabin, and walks into it through the doorway. With them the
  first film's look down into the cockpit, and the clip in the forest.
- **Both its sides are the same, so one picture shows each place twice**: where the line of sight to a place and the one to its twin, mirrored, pass nearest is
  where it is. They pass within a centimetre of one another for most. What lies flat on a wall was then read on the picture laid flat on it.
- **The set is longer than our ship**: 6.9 m from the hinge to the window's foot, 5.5 m in our hull. Across and up it is the set's own size; along it, all that
  is fore of the first post is a fifth closer together.

## Its two rooms (`room.ts`, `bulkhead.ts`, `cabin.ts`)

- **One room narrower than the hull**, the pods' housings either side of it: upright walls 1.075 m from its middle, a vault over them, trays overhead at 1.99 m.
  Bay after bay, 72 cm apart (91 in the set): a post; every other one with a strut that leaves it under its head and steps in twice as it goes down, lower in
  the aft cabin (0.9 and 1.19 m up) than in the cockpit (1.15 and 1.36 m); aft of it a lamp behind a sheet full of holes, under a shell of the vault; then a
  groove up the vault, lit from its foot, over a dark recess; under the lamp a raised band with a zigzag foot; overhead two pairs of bars of light in the tray,
  black between the trays.
- **The wall between them leans**, its head further aft than its foot: 18° from upright, as four cameras have it (17.1, 17.3 and 18.3°; the walk-in of the
  second video, through the ceiling's lights alone, 18.3 and 19.5° on its two sides). Its doorway is as wide all the way up (72 cm, 1.89 m high); it had been read as narrower at
  its head while the wall was taken for upright. It is lined with metal: a plate either side of two grooves, a fin between, a row of sunk screws down each, and
  on the floor the same without screws. Beside it, on both faces, a stepped shape **sunk** in the wall, not raised as it first was here: the walk-in shows the
  shadow its edges throw inside it.
- **The aft cabin**: padded benches down both sides, three rows of blocks in their backs, from the first post to the second strut; there they are parted, 13 cm,
  dark, then go on to the leaning wall, the last blocks ending upright under it. Rubber mats full of holes all along its aisle, three tiles wide as on the ramp (none under the benches since 2026-12-14). A handle either
  side between two trays. Over the rear doorway's head the vault and the ceiling are seen through it (the panel down to them it had, the owner had removed, 2026-12-14: "No remove the brow completely"). On each bench's end a bracket with a dark shape like an hourglass cut in
  it; by the rear doorway a blue-grey post either side, its foot jogging aft twice. Behind the benches, unseen, the floor, its mats and the wall are cut back
  round the pods' wells, and the foot of a post and of a strut over them (06-pods.md).
- **Its window's rim**: round the windshield a broad rim flares out into the cockpit to a crisp edge, the wall round it dark.
- **The door in the leaning wall** (`bulkhead.ts` `leaf`; the owner's request, 2026-12-13: "Add a double sliding door to the middle wall separating the two",
  after their film of the show, the cockpit with its door shut, 16 to 19 s): two leaves meeting in the middle, each running in one of the lining's two grooves
  (the port one fore), a centimetre past the middle so that they overlap there, a dark line down the seam; on each a long shape sunk high up, its foot slanting
  down to the middle, and a narrow one low down, its head slanting up to it, the other leaf's the same the other way round. They slide 0.4 m apart into the
  hollow wall, unseen there once open; in the viewer "Its door open" (`&door=0` shut), 1.1 s, eased as the ramp is (`DOORS`). Each face is lit by the lamps
  of the room it faces.

## What stands in the cockpit (`cockpit.ts`, `seat.ts`, `dash.ts`, `controls.ts`, `sheet.ts`)

- **Four seats**, 15 % bigger than the set's across, along and up from the cushion (`GROWN`: "The 4 cockpit seats are a little bit too small for a human", 2026-12-14), two before the desks and two behind them, 12 cm further back than the set's for leg room ("Move the two cockpit back seats a bit further back"): a back like a shield, pale, cupped, a dark field down its middle, plain cushions in pairs (one
  over each shoulder, one at each hip: the owner found the twelve smaller pads it had too much, 2026-12-13, `HIP`, `SHOULDER`), a dark roll at
  the head with a notch in it between black brackets, a black shell behind, arms on posts.
- **The dashboard**: to the window a hump with a plate of seven lit slots, ridges either side, a deck in steps with fins and rows of slots; to the seats a lit
  desk each, clear toothed discs, round knobs and plates standing on it, each desk its own, a cream one between them on the console, and the dialling board at
  the console's end, its keys amber, each split in two, one blue.
- **On either wall by the seats in front** three lit panels in frames of their own shapes, a green one between two white, the same cut sheet in all of them
  (pairs of six-sided holes, bent bars round them, channels in steps); over the green one a gauge's housing, fore of the post two slanting slots.
- **By the seats behind** a cabinet set across either corner, a hood of light along its head, under that a field cut like the sheets; before it a desk lit amber.

## Its light

- **What is by a lamp is lit by it** (`Inside.near` in room.ts): each corner of the walls, the seats and the floor keeps how much of the light of the lamps,
  the grooves, the white panels and the desks near by reaches it, the warm and the pale apart.
- **Four small lamps hung overhead throw beams straight down** (`SPOTS`; glShip.ts `beams`), 26 to 30° either side: two by the ramp, whose edges fall on it, while
  it is shut, as two arches, from which where they hang was solved, and two in the cockpit, on the leaning wall.
- **The sun's edge at the corners**: what touches a place from the sun's side counts as over it; a thin bright line ran down the corners before.
- **Each room keeps its own light** (the owner's "Separate the back of the ship's lights from the cockpit", 2026-12-13; glShip.ts `across`): the lamps overhead
  and the small ones hung there, and the day that comes in by the windshield or by the doorway over the ramp, reach the other room only through the door
  between them, as far as it is open; in the wall itself (its lining, its leaves) a place is in the room it faces. Before, the aft cabin's lamp lit the
  cockpit through the wall, and the cockpit's the aft cabin.
- **Each room's lamps on a switch of their own** (the owner's "Can I control the lights of the aft and the cockpit individually, that's what I meant by
  separate"): in the viewer "Its cockpit's lamps lit" and "Its aft cabin's lamps lit" (`&unlit=cockpit`, `&unlit=aft`; `&unlit` both); each lamp
  overhead and each hung one by its room's switch, what each corner keeps of the lamps by it, and a lamp's own face, by the room it is in (glShip.ts
  `mine`); the ramp's inner side, down, is the aft cabin's.

## What is not as in the set

- All along it a fifth closer together, the ship being shorter than its own set; the dashboard and the desks 24 to 29 cm lower and the seats some 35, at a
  chair's height, to clear our windshield's foot, which is lower than the set's.
- The door's sunk shapes are read from one shot of its cockpit side; its aft side is taken to be the same. None of the mission's gear: nets, tanks, crates,
  packs.
- The fore end of the foremost lit panel is a guess: no shot shows it. In the second video's episode, an early one, dull plaques of a honeycomb are where these
  lit panels are; the lit ones are kept, from the video the owner gave for the cockpit itself.
