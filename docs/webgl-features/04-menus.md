# Play in 3D's features, 4: menus and settings

What the WebGL game has, as of 2026-12-21: its pause menu and the Options pages a player uses (Game, Controls, Graphics, Sound). The Debug page is in
[04b-menus-debug.md](04b-menus-debug.md).

Read from: web/src/tuner/camera/PauseMenu.tsx, pause.ts, CameraTrial.tsx (the pages' contents, near its end), ControlsPage.tsx, KeyChoice.tsx, binds.ts,
bindsKept.ts, detail.ts; web/src/features/VolumeControl.tsx, HelpTip.tsx; web/src/lib/settings.ts, character/useKey.ts; web/src/defaults/camera.ts.

## Where things are kept

- **In this browser** (local storage, not per account): head bob, camera inertia in flight, the planet's sound volume, the master volume and mute, the
  interaction, address book and flashlight keys (shared with the 2D game's settings), and every binding of the Controls page.
- **Carried through the gate only**: the graphics, the gate's and the planet's sound switches, Debug info and every Debug slider go on to the next
  world reached through the gate, but a new visit starts from the game's defaults.
- **For good, by the developer only**: "Save as new defaults" (Debug page) writes them into the game's code; a player never sees it.

## The pause menu

- **Esc** while playing opens it over a dimmed view. Losing the mouse to the browser (its own Esc) opens it too. Nothing opens it while the view
  is still being prepared.
- Title "Paused" (no "?" by it), then buttons, top to bottom:
  - **Resume**: back to the game, the mouse taken again for looking round (a browser may refuse so soon after Esc: then a click on the view).
  - **Options**: the options, on the page last seen (Game the first time).
  - **Server list**: only in the desktop app's dev build: its list of the game servers on this machine (also its F2).
  - **Quit**: to the site's home page (the hub).
- Esc steps back: from an Options page to the menu, from the menu to the game. Some browsers send an Esc just after giving the mouse back: one
  within 0.4 s counts as the same press.
- Esc does other things first when something else is open: the map shuts (no menu); a text field of the address book loses the focus; at the
  DHD's dial, the view comes back from it.
- **Options** sits on the left, the view still drawn beside it, hardly dimmed, so a change shows as it is made. Its header: "‹ Back" (to the menu,
  as Esc) and "Options". Tabs: **Game, Controls, Graphics, Sound, Debug**.
- Every "?" beside an option shows its text on hover or keyboard focus; a click pins it; a second click, Esc or a click elsewhere closes it (Esc then
  closes the tip only).

## Game

| Option | Kind and range | Default | What it does |
|---|---|---|---|
| Head bob | slider 0 to 100 %, step 5 %; "none" at 0 | 100 % | In first person, how much the view moves with his head, in step with his feet, as he walks, jogs, sprints or lands. 100 % is three quarters of what his head really does. Kept in this browser. |
| Camera inertia in flight | slider 0 to 100 %, step 5 %; "none" at 0 | 100 % | Flying the puddle jumper, how much the views lag after it: from outside, a little behind as it turns and pushed back as it speeds up; from the cockpit, very faintly. Rigid at 0. Kept in this browser. |

## Controls

Three parts, top to bottom: On foot, Flight, Devices. Kept in this browser.

### On foot

A row each, its key on a button: click it, then press a key ("Press a key…"). A key another on-foot action has: "X is Forward's: press it again to
take it", and pressed again the two swap. Esc binds nothing. The three keys below may not be used here.

| Action | Default |
|---|---|
| Forward, Back, Left, Right | W, S, A, D (by the key's place: Z, S, Q, D on a French keyboard) |
| Sprint (held) | Left Shift |
| Walk or run (tapped) | Left Alt |
| Jump | Space |
| Crouch | C |

Then three keys kept with the settings, each with a long "?":

| Key | Default | Controller | What it does |
|---|---|---|---|
| Interaction key | F | X | Pressed: uses the DHD (from behind him the view goes over its dial; in first person the symbol in the middle of the view is pressed, or the red button, which opens the address book while the DHD is idle); opens or shuts the jumper's ramp or door, sits in a seat or on a bench. Held, anywhere: the mouse appears, for the DHD and the address book. In a pilot's seat it also picks in the nav (see the jumper's part). |
| Address book key | H | RB | Opens and shuts the address book on the side, anywhere; walking and looking go on meanwhile. |
| Flashlight key | T | left trigger, on foot | His flashlight on and off. |

These three are picked the same way: "Press a key…"; a key that can't be one says "Not X: another…". W, A, S, D, C, V, M and G are never
allowed, nor each other's key. Then a button **Reset the keys on foot** (the eight above, not these three).

### Flight

The puddle jumper, from either pilot's seat. "?" on the heading explains binding.

| Option | Kind and range | Default | What it does |
|---|---|---|---|
| Keys to full | slider 0 to 1 s, step 0.05 | 0.30 s | How long a key or button held takes to give all of its way, and to give it back once let go (a tap is a touch). |
| Mouse stick | slider 50 to 800 px, step 10 | 250 px | The mouse as a stick: how far from the middle of its circle is all of its way. |
| Mouse stick returns in | slider 0 to 3 s, step 0.1; "never" at 0 | 1.0 s | As the mouse rests, the stick comes back to the middle in this time, so the jumper stops turning. |

Then the six axes, each with its bindings listed (each a button: an axis's opens its tuning; "×" takes it off) and two buttons, **+ Axis** ("Move
an axis or the mouse…", the mouse counts after some 120 px) and **+ Keys** ("Back: press a key or button…", then the second way). The strongest
binding wins. A key another flight action has is taken from it if pressed again.

| Axis | Default bindings |
|---|---|
| Forward / back | S and W; controller left stick up and down |
| Left / right | A and D; left stick across |
| Up / down | C and Space; controller triggers (LT down, RT up) |
| Yaw (nose left / right) | mouse across; right stick across |
| Pitch (nose down / up) | mouse up and down (up lifts the nose); right stick up and down |
| Roll (left / right) | Q and E (A and E on a French keyboard); LB and RB |

**Tuning an axis** (as DCS World's), beside a live curve with a dot where the axis is now:

| Option | Kind and range | Default | What it does |
|---|---|---|---|
| Invert | check box | off (the pitch axes on) | The axis the other way round. |
| Full range | check box, throttle only | off | A throttle lever's whole travel one way: none at the bottom, all at the top. Brings in Throttle reverse. |
| Dead zone | slider 0 to 50 | 1 for a stick of its own, 8 for a standard controller, 3 for the mouse | Nothing round the middle (with Full range: near the bottom). |
| Saturation X | slider 5 to 100 | 100 | How far along the axis it reaches the most it gives. |
| Saturation Y | slider 0 to 100 | 100 | The most it gives at the end of its way. |
| Curve | slider -100 to 100 | 0 | 0 straight; above, soft round the middle and steep at the ends; below, the other way. |

Then the button actions, each with its keys or buttons ("×" to drop one) and **+ Key or button** ("Press a key or button…"), each with a "?":

| Action | Default | Notes |
|---|---|---|
| Power on / off | U; controller Y | Off in the air, it falls until powered again. |
| Hover / flight mode | X; left stick pressed | Flight mode from 7 m over the land. |
| Throttle reverse | none | Shows only once a throttle axis has Full range. Ahead or back, in hover; the HUD says REVERSE. |
| Headlight on / off | T; d-pad up | His flashlight goes out while it is on. |
| Ramp up / down | K | |
| Leave the seat (held) | Y; controller B | Held 1 s (LEAVE_HOLD), once landed. |
| Free view, and the nav (held; tapped, on or off) | Left Alt | The mouse looks round, the stick left as it is; used to pick in the nav. |

**Reset flight** puts back every flight binding, Keys to full and the mouse stick.

### Devices

- "?" explains. The controllers, sticks and throttles the browser sees, each named ("(standard)" for one laid out as an Xbox controller): its axes as
  "Axis 1", "Axis 2"… with a meter from -1 to 1 and its value, and "Buttons held: 3, 7" or "none", live.
- None yet: "None yet: press a button on one." A device appears once one of its buttons is pressed after the page opened.
- **Read a device directly** ("Pick…", in Chrome, Edge and the desktop app): the browser's device list, to read a stick or throttle with all its
  buttons and hats; remembered for later visits. "None picked" if the list is closed empty.

## Graphics

- **Presets**, four buttons, quality against speed: **Low, Medium, High, Ultra** (High is the game's own), with a "?". They set every slider below
  but the view's width. Not kept unless saved.
- **Drawn at**: slider 50 to 100 %, step 5, default 100 % (75 % in Low). How much of the window's resolution the view is drawn at, then stretched:
  faster, softer.
- **How far the land is detailed** (folded at first, long "?"):

| Slider | Range, step | Low / Medium / High / Ultra |
|---|---|---|
| The ground's fine look, how far | 200 to 2000 m, 10 | 200 / 230 / 270 / 400 m |
| The ground's depth, how far | 0 to 20 m, 1 | 0 / 6 / 10 / 15 m |
| The sun through the leaves | 0 to 100 %, 5 | 0 / 100 / 100 / 100 % |
| Grass, how far | 30 to 1000 m, 2 | 200 / 500 / 750 / 1000 m |
| Trees, how far | 1 to 15 km, 0.5 | 3 / 5 / 6.5 / 8 km |
| Rocks and plants, how far | 0.5 to 6 km, 0.5 | 1 / 2 / 3 / 5 km |

- **The terrain** (folded at first, long "?"):

| Option | Kind, range | Low / Medium / High / Ultra |
|---|---|---|
| How fine far off | slider 2 to 8 ×, 0.1 | 2.5 / 3 / 4 / 6 |
| As fine as can be, how far | slider 100 to 500 m, 10 | 120 / 160 / 200 / 300 m |
| Turning into the coarser | slider 0.1 to 0.5, 0.05 | 0.3 for all |
| Made a beat | slider 4 to 64, 1 | 8 / 12 / 16 / 32 pieces |
| Pieces held | slider 256 to 1024, 256 | 512 / 512 / 1024 / 1024 |
| The land's shadow, how far | slider 0 to 60 km, 5 | 0 / 25 / 40 / 60 km |
| The finest relief, pixel by pixel | check box | off / on / on / on |
| The land from 700 m up, coloured | choice: as before, at one sample a pixel, once a pixel | one sample / once / once / once |
| Its edges | choice: the card's samples, a smoothing filter | the card's samples for all |

- **The view** (open):

| Slider | Range, step | Default | What it does |
|---|---|---|---|
| How wide the view is | 35 to 95°, 1 | 35° | The field of view behind him. |
| First person, wider by | +0 to +60°, 1 | +20° | Added through his eyes. |

## Sound

| Option | Kind and range | Default | What it does |
|---|---|---|---|
| Master volume | a speaker button (mute, unmute) and a slider 0 to 100 % on an audio taper, its % beside it | 50 % (80 % on a narrow screen) | Every sound of the game. Muted, the slider shows 0; moving it unmutes. Kept in this browser, shared with the 2D game. |
| The gate's sounds | check box | on | The gate's and the DHD's sounds. Carried through the gate only. |
| The planet's sound | check box | on | The planet's soundscape. Carried through the gate only. |
| The planet's sound, its volume | slider 0 to 100 %, step 1 | 70 % | Under the master volume; greyed while the planet's sound is off. Kept in this browser. |

## Not in Play in 3D's menu

- **Frame rate limit**: none in its menu. Play in 3D runs at the game clock's 60 frames a second at most. The limit chosen in the 2D game's settings
  (30, 45, 60, 90, 120, 144 or none, kept in this browser) is only handed to the trip through the wormhole. Not sure it reaches anything else.
- **Let the browser run the animations**, the FPS counter switch and the performance log: the 2D game's settings only. Play in 3D's frame rate shows
  with Debug info.
- **The weather editor** (features/world/WeatherEditor.tsx) is not in it; the Debug page has a weather choice and the time controls.
