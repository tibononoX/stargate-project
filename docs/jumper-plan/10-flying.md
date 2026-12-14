# Flying it: the plan (the owner, 2026-12-14)

The owner's words: "We will need proper controls to fly: yaw pitch roll, translation up/down left/right, and throttle forward and throttle backward";
"Make a dedicated keybinding section in the options, move keybinds there and add a "Flight" category alongside a "On foot" one"; "Bindings should be
editable, with controller axis selectable (I have a gamepad and a virpil hotas to test). It should have editable axis curves, invert setting, deadzone and
saturation to fine tune everything (like DCS World has)"; "Axis controls can be mapped on keys too, which will then gradually send 100% input over a short
period of time"; "The jumper should have mass, proper physics regarding the planet's gravity (ignore atmosphere ... for later)"; "Once you power up the
jumper from either pilot's seats (with a new Power Up binding), it doesn't start moving straight away. You need to translate UP manually to lift the
jumper, with its pods still closed. The speeds are limited when the pods are closed ... The jumper would then move up gently depending on how much
translate up axis you're inputing." Their keys: W/S forward and back, A/D left and right, Space/Left Ctrl up and down, A/E roll, the mouse as a stick for
yaw and pitch, U power. Their answers to its questions are below. Not started: each phase after the owner's OK (CLAUDE.md).

## How it behaves

- **Parked, unpowered**: as now. Sitting in either pilot's seat, U (`Power`) powers it up: its console, its lamps and its drive come up over a second or
  two; it does not move. U again powers it down, anywhere (the owner: "The player should have full control, don't prevent him to toggle power in flight: if
  he turns off the craft's power, then he'll drop like a rock, maintaining whatever inertia he had when the power went out, until he turns it back on
  again"): unpowered in the air it falls under the world's gravity alone, keeping the speed and the turning it had; powered again, its drive takes
  hold where it is, as it comes up.
- **Lifting**: powered, it stays on the ground until one translates up. Then it rises as gently as the axis is pushed: half the axis, half its climb.
  Let go, it holds where it is (its dampers: it hovers, gravity met by its drive); down lowers it the same way, and it settles on the ground softly.
- **In the air, pods closed**: it goes no faster than its pods-closed limits (below, for the owner to change), along each of its six ways: forward and back,
  left and right, up and down; it turns about its three axes, yaw, pitch and roll, no faster than its turn limits. Every input asks a speed, not a
  push: the flight computer gives each way of the drive what it needs to reach that speed, no more than the drive has, so the ship comes to it and stops
  there with its mass felt (a short ease in, a short ease out), never at once.
- **Pods out** (a later phase, its own binding): the same controls, its limits raised to flight's; the pods open in flight as the model's do now
  (`pods.ts` `podsOn`).
- **Gravity**: the world's own (globe.ts, `system.planet.gravity`, in Earth's), towards the planet's middle; the drive always meets it while powered.
  Unpowered in the air it falls (above). No air yet: no drag, no wind, no lift (later, the owner's word).
- **Mass**: a body of some 10 t to begin with (the show gives none; a helicopter of its size weighs 5 to 10 t), its turning by a box of its size
  (9.11 x 3.61 x some 2.9 m). The drive's strength is given as how fast it can change each speed, so the mass matters for what it meets (the ground,
  later the trees), not for how it handles.

### Its limits to begin with (the owner's to set: "I'll need to try and fine tune so you can build me a menu to edit those and save them as new defaults")

Its mass, these limits and how soon each speed is reached are numbers in a menu of their own while flying (the Debug page's way: a slider each, its "?"),
with "Save as new defaults" (features/SaveDefaults.tsx, its file in web/src/defaults/, its name in `EDITORS`: CLAUDE.md), the saved numbers read over
the code's own.

| | Pods closed | Pods out (later) |
|---|---|---|
| Up, down | 3 m/s, 2 m/s | 15 m/s |
| Forward, back | 12 m/s, 4 m/s | 150 m/s and more |
| Left, right | 3 m/s | 15 m/s |
| Yaw, pitch, roll | 30, 20, 40 degrees a second | 60, 45, 90 |
| Reaching a speed asked | in some 1.5 s | in some 3 s |

## The controls

**A new page of the options, "Controls"** (pause.ts `TABS`, beside Game, Graphics, Sound, Debug), in two parts, **On foot** and **Flight**; the keys now
chosen on the Game page (the use key, the address book's, the flashlight's) move there, and the walker's keys, fixed today (controls.ts: WASD by place,
Shift, Left Alt, Space, C), become choosable too.

- **Each action** has one or more bindings: a key, a mouse button or the mouse's movement, a controller's button or axis. Any connected device counts:
  the Xbox controller, the Virpil stick and throttle, each by its own name, so that two devices never mix.
- **An axis action** (the six ways and the three turns; the throttle) takes a device's axis or two keys (or buttons), one each way. On keys it is not all
  or nothing: held, it goes to 100 % over a short time (some 0.3 s, a setting), let go, back to 0 the same way, so a tap is a touch. Forward and back
  on keys spring back so too, for now (the owner: "For now make it spring back"); a throttle that stays where it was set, later.
- **Each axis binding is tuned as DCS World's are**: invert; a dead zone round its middle; saturation, how far along the axis it reaches 100 % (x) and how
  much it reaches at its end (y); a curve (one number: straight, or soft round the middle and steep at the ends); its curve drawn beside, the axis's live
  place on it, as one moves the stick.
- **The mouse as a stick** for yaw and pitch: moving it moves a point inside a circle drawn round the middle of the view; how far the point is from the
  middle is the deflection, and it stays there until the mouse brings it back (no spring), with a dead zone round the middle; its circle and point shown
  while flying. The circle's size is its sensitivity.
- **Binding**: click the action, then press the key or move the axis (the most-moved axis wins, so a stick's noise does not); a key already used in
  the same part asks before it is taken from the other action (On foot and Flight may share keys: one is never in both at once). Reset per action and
  per part.
- **Kept in the browser** (localStorage, like the other settings): so the /legal page's privacy says so (legal.test.ts). Each setting gets its "?"
  (tips.test.ts).
- **Defaults**: the owner's for keyboard and mouse (down on C); for the Xbox controller: the left stick for left/right and forward/back, the right stick for yaw and
  pitch, the bumpers for roll, the triggers for up and down, Y for power. The Virpil has none by default (bound by the owner in the page).

**Keys by their place** (as the walker's are, `KeyboardEvent.code`): W/S, A/D are where WASD is (ZQSD on a French keyboard). "Roll Left/Right: A/E"
reads as the French keyboard's A and E, the places of Q and E on an English one (`KeyQ`, `KeyE`): left is then the French Q (the English A's place),
so roll and left do not clash (the owner: "Yes").

**Left Ctrl in a browser**: Ctrl with W (forward) closes the tab, and a page cannot stop it (why the walker crouches on C). Ways round it: in the browser
only in full screen, where the page can hold the keyboard (the Keyboard Lock API, Chrome and Edge); in the desktop app, which can catch it. Until one is
chosen, down is on C (the owner: "Use C by default but let the player rebind it if he wants to"); Left Ctrl is one's own choice, the page saying
that Ctrl with W closes the tab outside full screen and the desktop app.

**The Virpil in a browser**: Chrome and Edge show such sticks to pages as gamepads with their own axes and buttons (not the Xbox's layout); how many of
its axes and buttons come through is to be seen on the owner's (phase 1 shows each device's raw axes and buttons, live). If some do not, the WebHID API
reads it whole, the browser asking the owner once; no new dependency either way.

## The phases

Phase 1 done (2026-12-14): binds.ts, bindsKept.ts, ControlsPage.tsx; Play in 3D's own walker and controls (onFoot.ts, footControls.ts, copied from the 2D
game's, which were put back as they were: "separate anything from the 2D game into the 3D's own separate version"). Seen in the browser pane: the page, its
keys named, its flight part, an axis's tuning with its curve; the options' panel held to the window's height so its long pages scroll (it had run off the
bottom). Not tried: binding by pressing, a real device (the pane's controllers are kept out).
Then: "Make sure the controllers can support more than the standard 32 buttons (some buttons on my virpil throttle don't work)": a device can be read
straight from what it sends (hid.ts, WebHID, Chrome and Edge; Options > Controls > Devices, "Read a device directly", picked once in the browser's list,
opened again as the page opens): its own layout read from its reports' items, all of its buttons by their own numbers, its axes, each hat four buttons
after them; the browser's own reading of it set aside meanwhile. Not tried with the owner's Virpil (its reports may hold what this does not read yet). The
desktop app would need its own handler for it (Electron's `select-hid-device`): not done.

1. **The Controls page**: On foot and Flight, the bindings (keys, mouse, devices' axes and buttons), the axis tuning (invert, dead zone, saturation,
   curve, drawn live), the keys' ramp, kept in the browser; the walker's keys and the Game page's keys moved there and choosable; the raw view of every
   device. Nothing flies yet; walking reads its keys from the bindings. Tests: the tuning's numbers, the keys' ramp, the binding's choice of axis, what
   is kept.
2. **The ship as a body**: where it is and how it is turned (from the planet's middle, as the free camera's flight is: flight.ts), its speed and its turning,
   its mass and how it turns, the world's gravity; resting on the ground on its belly's points (the land's height under each). Power up and down from
   either pilot's seat (U): its console lit, its lamps on, its drive's glow, its sound later. It does not move.
3. **Lifting off, pods closed**: the flight computer (speeds asked, the drive's limits, the hover), its numbers' menu with "Save as new defaults", the six
   ways and the three turns, gravity met; set down
   softly; drawn turned as it is (its pitch and roll too: its renderer, its shadow, the grass under it, its culling), the pilot seated in it as it moves,
   the view from his seat eased after the mouse (Star Citizen, as on foot); the mouse's circle. On world 18 first, flat; the land's chart following it as
   it goes (`moved`). One leaves the seat only once it has landed.
4. **Pods out**: their binding, opening and shutting in flight, the faster limits; across the land far from the gate. Done (below). Space, past its
   orbital speed and its sky's other bodies: later, the owner's word.
5. **What it meets**: the land, the trees, the rocks, the gate; settling on a slope.
6. **Later, each asked about**: the air (drag, wind), its drive's sound (through the air, as every sound), comfort (on its 0 to 100 % slider), a view from
   behind it, walking in it while it flies, flight without the computer's help.

Phases 2 and 3 done (2026-12-14), at once, the owner having said to go up to phase 3:
- **The jumper, a body of its own** (jumperFly.ts, pure): where it is, how it is turned (a quaternion), its speed and its turning, its power; its mass and a
  box's turning; its belly's six points on the land as springs with their friction (`FEET`); the world's gravity where it is (globe.ts `gravityHere`, in
  Earth's); asleep at rest and unpowered (parked, nothing of it changes; powered, it stays so till asked up); its flight computer: each way's speed asked
  reached in `reach` s at the most, each turning in `turnReach`, gravity met, nothing while it rests on the ground and nothing is asked up; powered off
  anywhere, it falls as it went. Carried with the chart as it moves (`carried`), drawn and met wherever it is, not only on the gate's chart.
- **Its frame's whole turn** (glShip.ts `Parked.m`, `turnOf`): drawn, its shadow, its cabin's lamps and meter, its seats, what is looked at, all through it;
  landed at any heading, its walls are outlines to the walker (jumperHere.ts `isSquare`, `blockOf`) and its floors ground he stands on (`floorAt`, the
  page's `earth`); the grass pressed under it at its heading (turf.ts `u_shipYaw`), none while it flies.
- **In Play in 3D**: from either pilot's seat, once sat, U powers it; the binds' flight read each beat (flyHand.ts, binds.ts `flightOf`); the mouse its stick
  (its circle in the middle of the view), Left Alt held to look round instead (binds.ts `look`: the owner, "Holding LAlt should make you move the camera
  freely with the mouse (preventing you from yawing/pitching the jumper while held)"), the head back ahead once let go; the view from the seat turned as it
  is; the far view an orbit round it (the owner: "add an orbit view around the jumper when in external camera mode/3rd person far (keep 3rd person close
  like right now)"), the mouse round it while it is not flown, Left Alt while it is, the wheel nearer or farther; both lamps lit while powered, its drive's
  glow; up from the seat only once landed ("Land first."); `?jumper&pilot` starts in the pilot's seat.
- **Its numbers**: Options > Debug > The jumper's flight, "Save as new defaults" (src/defaults/jumperFlight.ts).

Seen in the browser pane, world 18: seated by `?pilot`, its hints (power, stand up); powered and lifted 4 s by Space, its view higher, "stand up" gone;
the far view round it from behind, hovering; flown forward with the stick turned, its shadow under it on the land; powered off in the air, fallen and
come to rest on a slope at 106 degrees; stood up and walked in it there, on its floor, kept in by its walls, a seat offered to the look. World 3000:
the page without warnings once the heading's uniform was set as two numbers. Not tried by hand: the mouse and a real stick (the pane's input was sent
by script), Left Alt's looking round, the orbit's mouse and wheel, the walk out down its ramp at a heading, crossing far enough for the chart to move
with it (its heading's turn there not seen), frame time. In the third person the character sits upright in a tilted jumper.

Then: "Dashboard lights are too bright during nighttime, dim them even more when in flight at night": powered, its cockpit's lamps and console go as low
as the light outside under 1000 lux, at night a thousandth of their light (jumperHere.ts `lampsDim(outside, true)`, glTrial.ts `flies`), the aft cabin's as
before. "add a keybind for headlights in flight, Make it T by default, same as the flashlight": binds.ts `lights` (T, a controller's cross up), powered
only; its beam lights the world as his flashlight does, from its lens along its way (torch.ts `Lamp`, jumperHere.ts `HEADLAMP`: 150,000 cd, 3 to 8
degrees, its spill to 30, 600 m), his flashlight out meanwhile, T not his flashlight's then; its lens glows. "make the mouse auto-recenter in flight":
the mouse stick back to the middle as the mouse rests (binds.ts `recenter`, a slider, 0 never; 1 s by default: the owner, "Mouse stick returns in should defaults to 1.0s"). Seen in the browser pane, world 3000 at
21:40: powered, the cockpit dim, the night black; its headlight on the forest ahead, the cockpit dark beside it.
Then (with a video): "The headlights makes the whole surroundings dark when turned on": the eye's meter took its pool as the flashlight's at one's
feet, half the view lit 40 m off (28 lux), and closed for it; now where its middle and its full spill meet the land, each on its share of the view
(torch.ts `beamPool`, `BEAM_SHARE`): 140 m up 0.04 lux, near the ground a strong pool still. Seen in the browser pane, 30 m up at night: the cockpit as
bright with it as without, the forest lit ahead.
Then: "the character doesn't follow the seat properly depending on the jumper's orientation (when inside a ship, it should become your new "inertial
reference")": seated, he is posed in it as if it stood level, round as it is, then turned with it as it is tilted, his bones and his eyes (jumperFly.ts
`tiltOf`, `tilted`, `tiltedSkin`; the page's `levelOf`, `shipTilt`). Seen in the browser pane: from close behind, rolled and climbing, he sits in his seat
with the cockpit round him. "Add a keybind to close the ramp (defaults K)": binds.ts `ramp`, from either pilot's seat, up or down.
Then: "The jumper is smart, so its speed adapts to how close it is to the ground (radioaltimeter measured), current speeds are good when close to the
ground but as soon as you get above 6/7 meters it needs to start scaling up progressively": its ways' speeds as they were up to 6.5 m over the land under
it, then once more every 20 m higher, six times at most (jumperFly.ts `speedsAt`, FLIGHT `high`, in its Debug menu); its push as strong as the speed it has
to undo, so that coming down it brakes as its limit falls. In node: 18 m/s up and 72 forward high up; down from 980 m, touching the ground at 2 m/s.
Then: "Add a very minimal HUD in cockpit and outside view to see speed in m/s, altitude, radioaltitude, and a 3D diagram showing forces and intertia" (a
picture of Star Citizen's): while flown, left of the stick's circle, its speed, its height over the sea, over the land or the sea under it (its radio
altimeter, which its speeds follow too), the G felt; a small diagram of its own frame seen from behind and above, where it goes (blue, a share of its limit
there) and what pushes it but gravity (orange, a share of 2 g: 1 g up at rest or hovering, none falling) (jumperHud.ts, JumperHud.tsx; the body's `felt`).
Then: "to leave a seat, you have to press hold Y": binds.ts `leave` (Y, B on a controller), held `LEAVE_HOLD` 0.5 s in any seat of it, landed; its mark
among the hints fills as it is held; the interaction key no longer stands one up. The owner's question on flying with the horizon as its reference was
answered "Moves only", tried, then set aside: "leave the flight behavior as it was before".

Phase 4 done (2026-12-14; the owner: "let's make the pods opens ... Opening the pod activates Flight mode, which gives a forward minimum motion by default.
The Flight mode then can scale up the speed very far depending on planet's gravity well like supercruise in Elite Dangerous", "Toggle between flight mode
and hover mode should be X", "Flight mode shouldn't be able to be engaged under 7 meters", "let's keep it to planet flight mode for now, space mode will be
for later"): binds.ts `mode` (X, the left stick pressed), from 7 m over the land up (hover's speeds grow from there too); its pods out (pods.ts `podsOn`),
its limits blended from hover's to flight's as they go (jumperFly.ts `limitsAt`, FLIGHT `open`): on ahead at its least speed (30 m/s at 7 m), its throttle
a setting (binds.ts `throttleOf`: W and S move it while held, all of its way in 3 s, it stays; a device's own lever sets it where it stands; a controller's
stick moves it as the keys do), every speed once more every 50 m higher on a world of the Earth's gravity (`wellAt`), each way no faster than the world's
orbital speed (`orbitOf`, √(g·R), per way: the owner, "this is okay leave it as is"); never under 7 m, its radio altimeter looking up to 3 s ahead, rising as
hard as it must. X again: hover, its pods in, slowed to hover's limits. Then: "the jumper drifts way too much when turning": its way turned with it as it
turns (the drive meets what turning leaves behind) and what drifts past what is asked undone in `grip` 0.35 s: under 1 degree of slip while turning, in
either mode. Its HUD: an artificial horizon ("Add an artificial horizon in the hud"), its mode, a throttle bar ("so I can know how much I'm inputing").
Seen in the browser pane (world 18, input by script): X refused under 7 m, offered above; its pods out, 34 m/s by itself, W held 1.2 s left it at 40 %;
the HUD's horizon tilting as the real one rolled; 9.9 km/s at 18 km. Not right yet: from 2 km up the land fades under an even haze, and at 18 km under an
even blue (the air's own look from high up; not looked into); at some 10 km/s the frame rate halves (the chart moved some six times a second).

## What the owner answered (2026-12-14)

1. The roll keys A and E as on a French keyboard: "Yes".
2. Left Ctrl: "Use C by default but let the player rebind it if he wants to".
3. Forward and back on keys: "For now make it spring back".
4. Its mass and limits: "I'll need to try and fine tune so you can build me a menu to edit those and save them as new defaults".

Then: power toggled in flight too, it falling unpowered (above); "go ahead, start phase 1 and go up to phase 3".
Then: "don't make it flyable ONLY for one test world, the flight etc should be tied to the jumper itself, so it needs to work anywhere and react to
local conditions. See the jumper as an "entity" in GMOD": the jumper is a thing of its own (jumperFly.ts), the same by every gate of every world, its
state its own (where it is, how it is turned, its speeds, its power), each beat meeting the world where it is (its gravity, the land under it); world 18
is only where it is tried first.
