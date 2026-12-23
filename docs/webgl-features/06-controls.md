# Play in 3D's features, 6: cameras and controls

What the WebGL game does as of 2026-12-21, as a player sees and uses it.

Read from: web/src/tuner/camera/ (binds.ts, hand.ts, footControls.ts, flyHand.ts, lookRound.ts, rig.ts, bob.ts, torch.ts, cursor.ts, dhdUse.ts,
hid.ts, pause.ts, CameraTrial.tsx), web/src/lib/character/ (controls.ts, useKey.ts, moves.ts); docs/jumper-plan/10-flying.md.

## The views

- **Four views on foot**, in this order: near, middle and far behind him, then first person (through his eyes). V, or the controller's View button, goes to
  the next one. The page opens in first person unless the address asks otherwise (`?view=`), and a view is carried through the gate.
- **Behind him** (near, middle, far): about 6 m back at the middle distance, 0.62 of that near, 1.8 times it far; it looks at a point 1.4 m over his feet.
  It is always on him, turned round him by the mouse or the right stick, eased a little after them. Left alone for some 1.3 s while he runs, it comes
  back round behind him. Going aside for a while, it drifts over his shoulder to leave room ahead of him. Sprinting, it goes half a metre farther back
  and the view widens a little. Land behind it brings it in quickly; it goes back out gently.
- **First person**: the eyes 1.66 m up, the view a few degrees wider than behind (a setting). The mouse turns it at once, with no easing. It looks
  up and down to 86 degrees.
- **Looking back**: the mouse's middle button held, or the right stick pressed, turns the view behind him while held.
- **Head bob**: in first person the view moves with his head as he walks, jogs, sprints and lands, in step with his feet; none while he stands.
  How much: Options, Game, "Head bob", 0 to 100 %.
- **The free camera** (G, or the controller's Y, on foot): the view leaves him and flies on its own, turning about its own axes (see below). Enter puts
  him down on the ground under it, and the free camera ends; over water it says "Water there: land on dry land." G again comes back to him.
- **Seated in the puddle jumper**: in a pilot's seat only two views, first person and an outside view round the jumper (V goes between them). The outside
  view starts behind it, nearly level, 22 m off; the wheel brings it from 8 to 90 m. On a bench of the aft cabin the four views on foot remain.
  Getting into a pilot's seat sets first person and holds the view ahead.
- **Free view from the seat**: Left Alt held, the mouse turns his head (up to some 150 degrees round, 75 up or down) and not the jumper; let go, the
  view eases back ahead. Tapped, free view stays on until tapped again. The right mouse button held in free view zooms in three times. The same key
  turns the outside view round the jumper.
- **Camera inertia in flight** (Options, Game, 0 to 100 %): from outside, the view lags a little behind the jumper as it turns and is pushed back as it
  speeds up; from the cockpit, very faintly.
- **Over the DHD's dial**: the interaction key tapped beside the DHD, in a view from behind him, moves the camera over its dial, the mouse free to press
  its symbols; Back (the key again, or Esc) leaves it. In first person the camera stays where it is (see "The mouse").
- **The map**: M opens it, from the ground round him up to the galaxy, the 3D view itself rising to the ground's level; part 1 describes it.

## The mouse

- **Pointer lock**: a click on the view takes the mouse; from then on it turns the view with no cursor. Esc gives it back and opens the pause menu.
  Resume takes the mouse again (a browser may refuse so soon after Esc: then a click on the view). If the browser refuses, dragging with the left button
  still turns the view; on a touch screen a finger drags.
- **The cursor**: the interaction key (F) held, anywhere, brings a cursor where one is, drawn over the view, for the DHD and the address book; the view
  follows it a little, or stays still with the address book open. Let go, the mouse turns the view again. A controller's stick or the arrow keys move
  that cursor too. Resting on something that can be pressed, the cursor becomes a hand and names it after a moment.
- **A dot in the middle**: in first person within reach of the DHD, a dot marks the middle of the view; the interaction key tapped presses the symbol
  under it, or the red button. With the gate shut and nothing pressed yet, the red button opens the address book.
- **The wheel**: on foot it sets the keyboard's walking speed, a notch at a time, from a slow walk up to the fastest jog; in the free camera, its speed;
  seated outside the jumper, how far the view is; over the jumper's nav it scrolls the list; over one of its dimmers it turns it.
- **The mouse as the jumper's stick**: while the jumper is powered and flown from a pilot's seat, moving the mouse moves a point inside a circle round the
  middle of the view (250 px to its edge). Its distance from the middle is how much it yaws and pitches; it stays there, then comes back to the middle
  by itself in about a second (a setting; 0 keeps it there). Mouse up lifts the nose.
- **Right button**: zoom in free view from the seat (above); no menu of the browser's on the view.

## On foot

- **Going about**: forward, back and sideways on WASD (by their places, so ZQSD on a French keyboard). Keys alone make him run; the wheel sets how fast.
- **Run, walk and sprint**: Left Shift held sprints (either Shift); Left Alt tapped switches to walking until tapped again or until he sprints. On a
  controller the left stick's tilt sets the speed, slow walk to jog; the stick pressed sprints until it is let go; the left bumper toggles walking.
- **Speeds** (the owner's defaults, a setting): from 1 to 3.8 m/s without sprinting, jogging from 2.2 m/s, sprinting 6 m/s; one speed eases into the
  next in under a second.
- **Jump**: Space (A). Higher the longer it is held, and the lighter the planet. A jump pressed just before he lands, or just after he walks off an edge,
  still counts.
- **Crouch**: C (B). Slower; he stays down under anything low until he is clear of it.
- **Getting up on things**: low steps and stones are bumped up onto smoothly; higher ledges he climbs onto with his hands; steps and stairs slow him.
- **Slopes**: past 5 degrees a slope slows him, up to 40 % slower up and 25 % slower down at one in three. No sprinting up a slope of 18 degrees or more,
  nor down one of 24: he jogs. Not sure anything stops him climbing a very steep slope; nothing in the code was found that does.
- **Water**: he wades where it is at most 0.4 m deep; deeper, the shore stops him like a wall. No swimming yet (docs/BACKLOG.md).
- **The flashlight**: T (the left trigger on foot) turns it on and off. A lamp on his right shoulder strap; its beam follows where he looks in first
  person, where he faces from behind, easing after either. Faint by day, a real beam by night. It clicks when switched and is carried through the gate.
- **Use**: F (X on a controller) uses what one looks at within reach: the DHD, the jumper's ramp or side door, a seat or a bench.
- **The address book**: H (RB) opens and shuts it on the side, anywhere; one walks and looks round as usual meanwhile.
- **Seats**: F at a seat sits him there in some 0.6 s; Y held half a second stands him up again, only once the jumper is landed ("Land first."
  otherwise). The hint in the corner fills as Y is held.

## Controllers and devices

- **A standard controller** (an Xbox one, or any the browser lays out the same): read on foot, in the free camera and in the jumper, with its buttons
  as in the table below. Sticks have a dead zone round the middle and a curve, both settings.
- **Sticks, throttles and other devices**: any the browser shows as a gamepad can be bound in Options, Controls, each known by its own name so two never
  mix. "Read a device directly" (WebHID, Chrome and Edge) reads one whole, all of its buttons and hats, for devices with more buttons than the browser
  passes on (the owner's Virpil throttle). The browser asks which device once; after that it opens with the page.
- **Hints show the device last used**: a key or a click shows keyboard keys in the hints, a controller's button shows its buttons.

## Binding the controls (Options, Controls)

- **Two parts, On foot and Flight**. On foot: forward, back, left, right, sprint, walk or run, jump, crouch, plus the interaction, address book and
  flashlight keys. Flight: six axes (forward and back, left and right, up and down, yaw, pitch, roll) and seven buttons (power, hover or flight mode,
  throttle reverse, headlight, ramp, leave the seat, free view).
- **Binding**: click an action, then press the key or move the axis; the axis moved most wins. A key already used in the same part is taken from the
  other action. Esc keeps the binding there was. Keys are by their place on the keyboard, shown by what is printed on them.
- **Each axis tuned as in DCS World**: invert, dead zone, saturation (how far along the axis it reaches its most, and how much that is), and a curve,
  drawn with the axis's live place on it. A throttle may be "Full range": its whole travel for forward only, a "Throttle reverse" button switching to back.
- **Axes on keys** are ramped: held, they reach full in 0.3 s and go back as fast once let go (a setting, "Keys to full"). In flight mode forward and back
  on keys move a throttle setting that stays where it is left, its whole way in 3 s; a device's own lever sets it where the lever stands.
- **Kept in this browser**. The three keys of the Game part (use, address book, flashlight) must be letters, digits or signs nothing else has.

## The free camera

- Flies straight wherever it looks, never carried round the planet. WASD move it along the view, Space up, C down, Shift five times as fast, Left Alt tapped
  0.3 times as fast. Mouse, arrows or the right stick turn it; Q and E (the cross left and right) roll; R (the right stick pressed) brings it back level.
- Speed: the wheel, or the triggers, from 2 m/s to 100,000 km/s; it slows near the ground and near moons. + and - (the cross up and down) narrow or
  widen the view, from 2 to 140 degrees; the mouse turns it slower the narrower it is.
- **Supercruise**: J (X) goes into it, clear of every body's edge; W and S or a trigger set its throttle; J again drops out of it, or it ends by itself at
  a body's edge. Too near a body, it says how far out to go first.
- Out past 30 planet radii it holds still among the stars and the planet turns under it.

## The pause menu

- Esc opens it while playing (Resume, Options, Quit to the hub; the desktop dev app adds a server list). Esc again goes a step back: from Options to the
  menu, from the menu to the game. With the map open, Esc shuts the map; while writing in the address book, it leaves the field; over the DHD's dial,
  it leaves the dial.
- Options in five pages: Game, Controls, Graphics, Sound, Debug.

## The keys, as they are by default

| Key | Controller | What it does | Where |
|---|---|---|---|
| W / A / S / D | left stick, or the cross | go forward, left, back, right | on foot |
| Left Shift (either Shift) | left stick pressed | sprint, held | on foot |
| Left Alt, tapped | LB | walk or run | on foot |
| Space | A | jump, higher held longer | on foot |
| C | B | crouch | on foot |
| Mouse, arrows | right stick | look round | on foot, free camera |
| Middle button held | right stick pressed | look back | on foot |
| Wheel | | walking speed of the keys | on foot |
| V | View | next view (near, middle, far, first person; seated in a pilot's seat: first person, outside) | on foot, seated |
| M | Menu | open or shut the map | anywhere |
| F (picked in Options) | X | use: the DHD, a symbol, the red button, the ramp, the door, a seat; held, the cursor | on foot, seated |
| H (picked) | RB | address book, open or shut | anywhere |
| T (picked) | LT | flashlight on or off | on foot |
| G | Y | free camera on or off | on foot |
| Esc | | pause menu; or back from the map, the dial, a field | anywhere |
| W / S | left stick up and down | forward and back; in flight mode the throttle setting | flying the jumper |
| A / D | left stick across | slide left and right | flying the jumper |
| Space / C | RT / LT | up and down | flying the jumper |
| Q / E | LB / RB | roll left and right | flying the jumper |
| Mouse (as a stick) | right stick | yaw and pitch | flying the jumper |
| U | Y | power on or off | pilot's seat |
| X | left stick pressed | hover or flight mode | pilot's seat |
| T | cross up | headlight on or off | pilot's seat |
| K | | ramp up or down | pilot's seat |
| Y, held half a second | B | leave the seat | seated |
| Left Alt, held or tapped | | free view (and with it the nav); right button held zooms in | pilot's seat |
| Wheel | | outside view nearer or farther; the nav's list; a dimmer | seated |
| (none) | | throttle reverse, for a full-range throttle | flying the jumper |
| WASD, Space, C | left stick, A, B | move, up, down | free camera |
| Shift held / Left Alt tapped | | five times as fast / 0.3 times as fast | free camera |
| Wheel | RT / LT | faster, slower | free camera |
| + / - | cross up / down | view narrower, wider | free camera |
| Q / E | cross left / right | roll | free camera |
| R | right stick pressed | back to level | free camera |
| Enter | | put him down there, free camera off | free camera |
| J | X | into or out of Supercruise | free camera |
| Arrows, + / -, Space, N, Home, Esc | | the star system map's own keys (part 1) | map |
| Drag, wheel | | move the ground's view, nearer or farther (part 1) | map |

Not settled from the code:
- Whether a key pressed in the free camera while sitting in the jumper does anything (G is refused only while the mouse is the jumper's stick).
- What the controller's View and Menu buttons do while seated: the code reads them the same as on foot, so they should switch the view and open the map.
