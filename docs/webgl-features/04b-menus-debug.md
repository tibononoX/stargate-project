# Play in 3D's features, 4b: the Debug page of the options

What the WebGL game has, as of 2026-12-21: Options > Debug, what is tuned while making the game. Its pause menu and other pages: [04-menus.md](04-menus.md).

Read from: web/src/tuner/camera/CameraTrial.tsx (the `debug` page, its GROUPS list and its World section), rig.ts (RIG_DEFAULTS), JumperFlightTuner.tsx,
jumperFly.ts (FLIGHT_DEFAULTS), Animation.tsx, BiomesHere.tsx, dayClock.ts; web/src/features/SaveDefaults.tsx; web/src/defaults/camera.ts.

Nothing on this page is kept between visits: each value is carried through the gate to the next world, and starts again from the game's defaults on a
new visit, unless the developer saved it (below). The sections are folded at first unless said.

## At its top

- **Debug info**, check box, **on by default**. The figures box in the view's bottom left corner and the frame rate in the top left (see
  [05-on-screen.md](05-on-screen.md)); how each frame's time is split, timed only while it is on. On the developer's computer it also writes the
  page's errors and, each second, the flight to a log file.
- Under it, a line of where one is, live: "1.2 km from the gate, the middle view, going 1.4 m/s (the keys: 2.2)"; flying the free camera, "flying at
  60 m/s, 120 m up, a view 60° wide" and ", rolled 12°" when rolled; "first person" through his eyes.

## On the planet (open)

- **Its biomes**, with a "?": a button for each of this world's biomes, with how much of the land it covers ("12 %", "0.4 %", or "none", greyed). A
  click takes one to its nearest place, flying or on foot, and closes the menu. Beaches, wet ground and lava are not listed. While the planet is
  still being made: "Its planet is still being made."

## The terrain, debug

Four check boxes, each with a "?", off by default, never kept:

- **Show the terrain's nodes**: the pieces the land is drawn in, outlined over the view, coloured by how fine.
- **Tint the terrain's levels**: each piece coloured by how fine it is, blending into the next.
- **Show the terrain's grid**: each piece's grid on the land, its edges red.
- **Freeze the terrain's pieces**: the pieces kept as they are wherever one goes, to fly off and see them from outside.

## The jumper's flight

Long "?". Every slider changes the jumper at once as it flies. Defaults are the game's own (none saved yet).

| Slider | Range, step | Default |
|---|---|---|
| Mass | 1000 to 40,000 kg, 500 | 10,000 kg |
| Up / Down / Forward / Back / Left and right, pods in | 0 to 20 / 20 / 60 / 30 / 20 m/s, 0.5 | 3 / 2 / 12 / 4 / 3 m/s |
| Yaw / Pitch / Roll, pods in | 0 to 120 / 120 / 180 °/s, 1 | 30 / 20 / 40 °/s |
| Faster from, and flight mode | 0 to 50 m over the land, 0.5 | 7 m |
| Once more every | 1 to 200 m higher, 1 | 20 m |
| At most | 1 to 30 times, 0.5 | 6 |
| Reaches a speed in | 0.1 to 6 s, 0.1 | 1.5 s |
| Gathers way over | 0 to 3 s, 0.1 | 0.4 s |
| Up / Down / Left and right, flight mode | 0 to 100 m/s, 1 | 15 m/s each |
| Forward, flight mode | 0 to 3000 m/s, 10 | 1000 m/s |
| On ahead at least, flight mode | 0 to 300 m/s, 5 | 30 m/s |
| Yaw / Pitch / Roll, flight mode | 0 to 180 / 180 / 360 °/s, 1 | 60 / 45 / 90 °/s |
| Reaches a speed in, flight mode | 0 to 30 s, 0.5 | 10 s |
| Gathers way over, flight mode | 0 to 8 s, 0.1 | 2 s |
| Flight mode, twice as fast at | 1000 to 100,000 m over the sea, 500 | 20,000 m |
| Flight mode, its speed rising as the altitude to the power | 1 to 4, 0.1 | 2 |
| Reaches a turning in | 0.1 to 4 s, 0.1 | 0.8 s |
| Undoes its drift in | 0.05 to 3 s, 0.05 | 0.35 s |
| Power comes up in | 0.1 to 6 s, 0.1 | 1.5 s |
| Pushes at most | 1 to 40 g, 0.5 | 12 g |

Under them: "Save as new defaults" (developer only) and **As they were** (back to the defaults).

## Character

- **Speeds**: Slowest 0.3 to 3 m/s (1); Fastest, not sprinting 1 m/s to the sprint's top (3.8); Walks below, jogs above 1.5 to 2.8 m/s (2.2);
  Slowest jog 1.5 m/s to the sprint's top (3.2); Sprint 4 to 8.4 m/s (6.7); Slower up a steep slope 0 to 80 % (40); Slower down one 0 to 80 % (25);
  Slopes that don't slow me, up to 0 to 15° (5); No sprinting uphill from 5 to 60° (18); No sprinting downhill from 5 to 60° (24); Time from one
  speed to another 0.1 to 4 s (0.9). Defaults in brackets.
- **Animations**: **Move in place** (check box, with a "?": let go of the keys and he goes on that way), then **Speed in place** 0 to 8.4 m/s
  (1.5); **Slow motion** 0.1 to 1 × (1); his traits, each with a hover text: Energy 0.3 to 1.8 ×, Step length 0.8 to 1.2 ×, Light / heavy -1 to 1,
  Narrow / broad 0.5 to 1.6 ×, Lean -10 to 15°, Elbows bent -30 to 40°, Reacts by himself 0 to 2 ×.
- **Details, pace by pace**: for walking, jogging and sprinting, 23 sliders each (Feet apart, Step length, Feet lifted, Toes out, Up and down, Hips
  higher, Hips tipping, Hips turning, Balance, Hips swing sideways, Upper body swings sideways, Leaning forward, Shoulders turning, Head up, Arm swing,
  Forearm swing, Arms further forward, Arms out, the elbows' four, Hands point in / out); standing: Feet apart 12 to 50 cm, Knees bent 0 to 40°,
  Arms out -6 to 20°.

## Camera

| Group | Sliders, range (default) |
|---|---|
| The camera | How far behind 2 to 12 m (6.5); Height it looks at 0.6 to 2.5 m (1.4); Default tilt -10 to 45° (7); As far as it looks up 0 to 85° (45); As far as it looks down 10 to 85° (60); First person, eye height 1.2 to 2 m (1.66) |
| Sideways | I drift on the screen, at most 0 to 2.5 m (0.6); Time I take to drift 0.2 to 8 s (1.5); Time to recentre, going forward 0.2 to 12 s (3.5); But stays this far off centre 0 to 1 m (0.2); Over the shoulder, at most 0 to 2 m (1); Over the shoulder from 0 to 85° (50); Wholly over it at 10 to 90° (80); Wait before it does 0 to 5 s (0.8); Time it takes 0.2 to 10 s (2.5) |
| Following | Swing back as I move, check box (on); Wait before it does 0 to 6 s (1.3); How strongly 0.1 to 5 (2); Only faster than 0 to 6 m/s (2.2); Only going within this angle of the view 0 to 180° (110); Farther back in a sprint 0 to 4 m (0.5); Wider in a jog 0 to 25° (0); Wider still in a sprint 0 to 25° (4); Time it takes to widen 0.1 to 6 s (1) |
| The map | How high 100 to 6000 m (900); How steep 35 to 89° (72) |
| Flying (the free camera) | Stay over the ground (on); Slow down near the ground (on); Keep level with the land (off); Rolling 10 to 360 °/s (90); Narrowing or widening the view 1.1 to 8 × a second (2); Flying, how wide the view is 2 to 140° (60); Flying speed, at most, a slider from 2 m/s to 100,000 km/s on a log scale (60 m/s) |

## Controls

| Group | Sliders, range (default) |
|---|---|
| Looking round | Up and down the other way, check box (off); Mouse 0.1 to 4 × (1); Stick and arrows, across 30 to 400 °/s (95); Stick and arrows, up and down 20 to 300 °/s (57); Softness (none in first person) 0.01 to 0.6 s (0.1) |
| Joystick curves | Right stick, across 0.5 to 4 (2); Right stick, up and down 0.5 to 4 (1.8); Left stick, my speed 0.5 to 4 (1.4); Right stick, dead zone 0 to 40 % (20). Each curve slider has a small drawing of its curve. |

## World

- **World**: a number field, the world's seed, with a "?". Enter opens that world afresh, at its gate (the page reloads).
- **Time**: a choice of pace, **Held, 1× (real), 10×, 60×, 300×**, its state beside it ("live", "held", "real pace, set by hand", "60 times
  faster", and ", a day in …"), long "?". Live by default: the same moment for every player, Earth's sky the real one.
- **Now**: back to the live moment at 1× (greyed while live).
- **Hour**: slider 0:00 to 23:45, step 15 minutes; greyed on a world locked to its sun ("its sun stands still").
- **Day**: slider from today to a whole year of that world ("today", "today + 40 of its 365"), with a "?": seasons, moons' phases, eclipses, snow.
- **Weather**: a choice, **A few clouds, Scattered clouds** (default), **Cloudy, Clear, Storm (its clouds only)**, with a "?" about fog and dust.
- **Dial the gate** / **Close the gate**: the gate dials a canon world by itself, or shuts.
- **Back to the gate**: puts him back at the gate.

## At its foot

- **Save as new defaults**: only in development, on the developer's computer: writes the camera, graphics, view widths and animation numbers into the
  game's code ("Saving…", "Saved", "Not saved: …"). A player never sees it.
- **Settings as they were**: back to the defaults for the camera, controls, character, graphics and view widths.
- **Copy my settings**: copies what differs from the defaults, as text, to the clipboard.
