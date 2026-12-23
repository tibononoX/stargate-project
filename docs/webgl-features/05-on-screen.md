# Play in 3D's features, 5: the on-screen info

What the WebGL game has, as of 2026-12-21: everything drawn over the view outside the menus and the maps. The jumper's HUD and nav are in its own part;
the map screen's own hints and boxes in [01-maps.md](01-maps.md).

Read from: web/src/tuner/camera/CameraTrial.tsx (its `say(...)` and `hint(...)` calls, the figures box, the JSX at its end), dhdUse.ts (`dhdHints`),
gates.ts (`saidOf`), useDialling.ts, jumperHere.ts (`doesTo`), seated.ts, Compass.tsx, mapLevels.ts, CursorShapes.tsx, cursor.ts, frameSplit.ts,
debugLog.ts, nodesView.ts, firefox.tsx, camera.css; web/src/tuner/cameraMain.tsx; web/src/features/FpsCounter.tsx, HelpTip.tsx.

## Before the game

- **The Firefox page**: Firefox and the browsers made from it (Floorp, LibreWolf, Waterfox) get a dark page in the game's place, nothing made: title
  "Stargate Galaxy doesn't run in Firefox for now", then "Open it in a Chromium browser: Chrome, Edge, Brave, Opera or Vivaldi." and a link "Back to the
  hub".
- **"Making the planet…"**: centred, light grey on near black, while the planet is made, before the 3D view exists.
- **"Preparing the 3D view…"**: black over the view, the words some 40 % down, a thin bar under them filling from the left as the shaders compile;
  the land is drawn behind it half made. Nothing opens the menu meanwhile.
- **The trip through the wormhole**: the tunnel is drawn while the next world loads; no words. On a gate that leads nowhere, or going in from
  behind, the view fades to black and back as he is put out again.
- **An error**: if the 3D view breaks, its message in white text in the middle of the view.

## The told line (messages)

One line at a time, white on a dark translucent box, centred, some 12 % up from the bottom. A new one replaces the last. Each shows for the time
given, then goes.

| Text | When | For |
|---|---|---|
| The world's name ("Abydos"; another planet of a system: "Abydos's system, planet 3"; a moon: "Abydos's system, Moon b") | Arriving, and each time the jumper hands one over to another world | 6 s |
| The planet's name | Coming out of the gate after a trip | 6 s |
| "The gate opens to Chulak." | An outgoing wormhole opens | 6 s |
| "An address ends with the point of origin of the gate you dial from. Its red button clears the symbols." | A dial fails for the last symbol | 6 s |
| "No gate answers at that address. Its red button clears the symbols." | A dial fails | 6 s |
| "Name's gate is gone: why." (or "…: it leads nowhere now.") | Dialling a gate that is gone | 6 s |
| "The address book did not come: no gate to dial." | The address list could not be loaded | 6 s |
| "The kawoosh caught you. Only your boots would be left." | Standing in the vortex as the gate opens; he is put back near the gate | 5 s |
| "A wormhole only goes one way. Nobody comes back from the wrong end of it." | Stepping into an incoming wormhole | 5 s |
| "You went into the event horizon from behind. Nobody comes back from that." | Walking into the back of the event horizon | 5 s |
| "Climb above 7 m first." | Flight mode asked for too low | 2 s |
| "Land first." | Leave the seat held while the jumper is in the air | 2 s |
| "Step out of the doorway first." | Shutting the jumper's door while standing in it | 2.5 s |
| "Water there: land on dry land." | Setting him down from the free camera over water | 3 s |
| "Supercruise." / "Out of Supercruise." | J (controller X) in the free camera, out in space | 2.5 s |
| "Too near the planet for Supercruise: out past 120 km over it first." | Asked too near a body | 3.5 s |
| "Out of Supercruise, by its moon 1." | Dropped out on reaching a body's edge | 3.5 s |

## Key hints (bottom right)

- A column in the view's bottom right corner, light text with a dark outline, each row "Press [key] to …" or "Hold [key] to …", the key in a small
  key cap. Only what its key would do right now shows, never a full list. None while the map is open (it has its own).
- When a controller was used last, the controller's button shows in place of the key.
- What shows, by situation:

| Situation | Rows |
|---|---|
| At the DHD, from behind him | Press F to use the DHD |
| At the DHD, first person, a symbol in the middle | Press F to press the symbol |
| First person, on the red button | Press F for the address book (the DHD idle), else Press F to press the red button |
| First person by the DHD, nothing aimed | Hold F for the mouse |
| Looking at the jumper's ramp or door, within reach | Press F to lower the ramp / to raise the ramp / to open the door / to shut the door |
| Looking at a seat | Press F to sit in the pilot's seat / the co-pilot's seat / the seat / Press F to sit on the bench |
| In a pilot's seat | Press U to power up, or to power down (controller Y) |
| Powered, 7 m up or in flight mode | Press X for flight mode, or for hover mode (left stick pressed) |
| Free view on | Hold Right click to zoom in; Press Left Alt to steer again |
| Seated, landed | Hold Y to stand up: its row fills as the key is held, 1 s |
| Free camera, clear of every body | Press J to go into Supercruise |
| In Supercruise | Hold W or S for more or less of it (a trigger); Press J to drop out of Supercruise |

- The keys shown are the player's own bindings (Options, Controls).

## The compass (top middle)

- On foot (not in the free camera, not on the map): a band 360 px wide at the top of the view, 120° of it seen, fading at its ends. Ticks every 5°,
  a figure every 15°, N, NE, E, SE, S, SW, W, NW named; the heading in degrees under its middle.
- The place picked on the map (the Stargate for now) shows on it with its icon and how far ("850 m", "2.4 km"), held at the band's edge when it is
  behind.

## Other marks over the view

- **The mouse stick**: in a pilot's seat, a thin circle 120 px wide in the middle of the view, a dot inside it where the mouse as a stick is,
  coming back to the middle as the mouse rests.
- **His pin**: an orange dot ringed white over him, fading in as the view rises over him towards the map. Not sure of every case it shows.
- **"Back F"**: a button in the top right corner while the view is over the DHD's dial; it, the interaction key or Esc brings the view back. No other
  menu button shows in that corner.
- **The address book's strip**: over the address book on the side, "Pick an address" (opened at the DHD) or "Hold F to use it", and a button
  "Close H".

## The cursor

While the view holds the mouse, a cursor is drawn over the view in its place:

- **Arrow**, white, the usual pointer, moved by the mouse, a controller's stick or the arrows.
- **Hand**, over what can be pressed (a DHD symbol, the red button, a button of the address book); resting on something some 0.35 s, its name shows
  beside it (a symbol's name), on its left near the view's right edge, above near its foot.
- **Aim mark**, through his eyes at the DHD, with no cursor out: a dot in the middle of the view; a ring round it when what is there can be pressed.
- Where the view does not hold the mouse, the browser's own cursor is used.

## The "?" help tips

- A small "?" beside an option's name, in the menus and the address book. Hovered or focused, its text shows under the row, as wide as it. A click
  pins it; a second click, Esc or a click elsewhere closes it. No "?" by the menu's "Paused".

## Debug info (Options, Debug; on by default)

- **Frame rate**: top left corner, small bold monospace, "58 fps", counted each second, from red at 10 or less to white at 60.
- **The figures box**: bottom left, a dark translucent box at most 440 px wide, its values updated ten times a second, under headings:
  - **The world**: Planet (its name and seed), Where ("at the gate, temperate forest", "in the air, 120 m over grassland", "under the sea, over …",
    "in space", or "water", "ice over water", "a salt flat", "a gravel bed", "hot springs", "ash"), On the planet (latitude and longitude, 3
    decimals), Local time ("14:32, the gate's 15:10, day 2041"), From the gate, then each other world of the system held and how it is drawn.
  - **Him** on foot: Doing (standing, walking, jogging, sprinting, crouched, jumping, falling, climbing), Speed (m/s and km/h, and asked), Legs,
    Speeding up, Keys and stick, Heading and slope, Place. Or **The flight** in the free camera: Height, Flying at (in m/s, km/s, or c near light's
    speed), Out in space, Supercruise (its throttle and top speed), View.
  - **The camera**: which view, how far back, the shoulder and drift; where it looks.
  - **The card**: frames a second and the longest; **the frame split**: Processor, its time a beat and each task's share, then Graphics card, its
    time a frame and each pass's share, and "Waiting, the rest" ("no timer in this browser", or "timing…" at first); the terrain's nodes,
    patches, triangles, memory and what waits to be made.
  - **The sound**: the gate (distance, delay, dB, behind how much land), the DHD, his steps, the land's echoes, the air.
- With the address book or an Options page open, the box moves to the bottom right corner so it is not covered.
- **The log** (developer's computer only): the page's errors and the flight each second written to a file; nothing on screen.

## Terrain overlays (Options, Debug, The terrain)

- **The terrain's nodes**: the pieces the land is drawn in round him, outlined over the view, coloured by depth; the figures box then counts them.
- The tint and the grid are drawn on the land itself, not over the view.

## Not in Play in 3D

- No chat and no list of players; no other players drawn (none found in its code). No always-on "where am I" line: the world's name is told on arrival, and the
  rest is in the figures box and on the maps. No performance overlay (that is the 2D game's).
