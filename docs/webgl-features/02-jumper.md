# Play in 3D's features, 2: the jumper, its HUD and cockpit

What the WebGL game, Stargate Galaxy (`/tools/camera`), does as of 2026-12-21, as the player sees it, for the Rust conversion to match. Plans and history: docs/jumper-plan/09 to 13.

Read from: web/src/tuner/camera/ (jumperHud.ts, hudPicture.ts, glHudPane.ts, navList.ts, navPicture.ts, navMark.ts, glNavMark.ts, jumperFly.ts,
jumperHere.ts, jumperSpace.ts, seated.ts, lookRound.ts, binds.ts, CameraTrial.tsx), web/src/tuner/ships/ (ramp.ts, bulkhead.ts, pods.ts, controls.ts).

## Where it is, walking up to it

- A puddle jumper is parked beside every gate, on flat ground clear of the gate, the DHD and the kawoosh. On a world it was flown to, it is where it landed
  (none is parked by that world's gate: it is the same jumper).
- Parked, its rear ramp is shut, the door between its two rooms open, its pods and weapon bays in, its headlight off, its lamps out.
- It is solid: one walks on its ramp and floors and is stopped by its walls. Aboard, the jumper is the player's frame: if it moves or tilts, he moves and
  tilts with it. Under anything hanging lower than his height, he crouches; inside, low things are walls.
- **Using its parts**: look at the ramp, the door or a seat, within 2 m, and a hint appears in the bottom right corner; press the use key (F by default,
  X on a controller):

| Looked at | Hint | What it does |
|---|---|---|
| The ramp | "Press F to lower the ramp" / "to raise the ramp" | It turns down about its hinge till its end rests on the ground, 3 s, eased; or back up. Works whether one stands on it or not |
| The door between the rooms | "Press F to open the door" / "to shut the door" | 1.1 s. Refused while one stands in the doorway: "Step out of the doorway first." |
| A cockpit front seat | "Press F to sit in the pilot's seat" (front left, port) or "co-pilot's seat" (front right) | Sits down (0.6 s). Both can fly it |
| A cockpit back seat | "Press F to sit in the seat" | Sits; cannot fly |
| An aft bench | "Press F to sit on the bench" | Three places on each bench, facing across; cannot fly |

- **Standing up**: hold Y (B on a controller) for 0.5 s; the hint "Hold Y to stand up" shows a mark that fills as it is held. Only once the jumper has
  landed and is nearly still; else "Land first." One stands in the aisle beside the seat, facing the way one sat.

## Its lamps

- Four groups light in stages as one comes in, each with its own sound, rising with it (some 0.5 to 0.6 s): the aft cabin's lamps overhead as one walks in
  from the ramp; the cockpit's lamps overhead past the wall between the rooms; the side lamps (both rooms) as one nears the seats; the dashboard only while
  someone sits in a pilot's seat. Once lit, each stays till one leaves the jumper; all go out 3 s after.
- Powered: all lit, the dashboard still only while a pilot's seat is taken.
- At night they dim on their own, down to some 3 % of their light; flying at night the lamps overhead go out and only the panels glow, as an airliner's
  cockpit. Seated in a pilot's seat, the eye adapts to the outside over 1.5 s, so the night outside stays visible through the windshield.
- **Three dimmers**, knobs at the outer end of the port desk, turned with the mouse wheel while looked at (see "Using the cockpit by looking"), a tenth per
  notch, clockwise brighter. Their name and setting show while looked at:

| Knob | Turns down | Lowest |
|---|---|---|
| Holo displays (top) | The HUD, the nav and the windshield's target mark: they fade, see-through, till gone | Gone, not drawn |
| Cockpit lamps | The lamps overhead | Dark |
| Desk lights (bottom) | The lit panels and side lamps | 5 % |

  Kept while the page is open, not saved.
- **Headlight**: T (cross up on a controller), powered only; a beam from its nose some 600 m long. The character's flashlight is off meanwhile, and T is
  the jumper's.

## Power, and the two views from the seat

- In a pilot's seat: U (Y on a controller), "Press U to power up" / "to power down". Its power comes up over 1.5 s, with a start-up sound; the drive's hum
  then plays always (muffled to its lows from inside, full outside); powering down has its own sound.
- Powered off in the air, it is ballistic: it falls as it was going, or stays in orbit if it was going fast enough the right way.
- V switches the view between the pilot's eyes (the cockpit) and outside. No close third person view in a pilot's seat.
  - **From the eyes**: the view is held by the seat, powered or not, ahead; faint inertia as the jumper turns and speeds up.
  - **From outside**: a chase view from behind and a little above, lagging gently behind its turns, roll and pushes; the mouse turns it round the jumper
    when not flying (Left Alt while flying), the wheel nearer or farther; once left alone 1 s while going ahead, it eases back behind.
  - Both lags are on Options > Game, "Camera inertia in flight" (0 rigid).
- **Free view (Left Alt)**: held, the mouse turns the head and the jumper is not steered; let go, the head eases back ahead. Tapped (under 0.25 s), free
  view stays on till tapped again: "Press Left Alt to steer again" in the corner. The right mouse button held in free view zooms in 3 times. From
  outside, the same, the view going back behind the jumper after.

## Flying it: the modes

- The mouse is the stick while powered: a 120 px ring in the middle of the view with a dot where the stick is. The stick stays where it is left and comes
  back to the middle by itself as the mouse rests (1 s by default, a setting).
- **Hover** (pods in): each key asks a speed, reached in a moment; nothing asked, it holds still in the air. Up 3, down 2, forward 12, back 4, sideways
  3 m/s near the ground; from 7 m over the land, all of them grow, every 20 m higher once more, up to six times (72 m/s ahead). Throttle keys ask ahead
  or back (-100 to 100 %).
- **Flight** (pods out): X (left stick pressed), only powered and from 7 m over the land: "Press X for flight mode" shows once possible; lower:
  "Climb above 7 m first." Its pods swing out (2.4 s, with their sound) and it goes on ahead at its least speed (30 m/s low down). The throttle is now a
  setting kept where it is left: W and S move it while held (all of its way in 3 s); a throttle lever sets it where it stands. It flies on its nose and
  barely drifts. Its fastest grows with its altitude over the sea, alike on every world: some 1,000 m/s near the sea (some 10 s to get there), 1,250 at
  10 km, 2,000 at 20, 5,000 at 40; held under 1.5 times the speed of sound in the air there (some 513 m/s in Earth's air at sea level; none without air).
  It never goes under 7 m over the land, looking 3 s ahead and rising as hard as it must. X again: hover, pods in, slowed to hover's limits.
- **Space** (no key): in flight mode, past the top of the world's air (an Earth's some 98 km), the mode becomes SPACE by itself, and flight again coming
  down. Its drive then adds speed past its own, as far as the bodies round it allow: more the farther from them, less heading at one, up to 2,001 c in
  open space. The throttle is a share of that most. Where the two meet, no step in speed. Powered off out there, the drive's part is gone at once and
  it coasts as gravity has it.
- **Safety, by itself**: it pushes at 12 g at most, and never closes on the ground or another body faster than it could stop from; from deep space at full
  throttle straight down, it brakes into the air and comes to rest some 7 m over the land.
- **Matching a body's motion, by itself**: coming down onto a fast-turning world it matches the ground's turning; near a moon it is carried with the
  moon, the more the nearer, wholly within its reach. Near enough, the moon is the world it flies by (its height, orbit and space edge read from the moon).
  The HUD says so (below).
- **To another planet**: fly at it; no loading, fade or cover. Its target and nav, power, mode, throttle, lamps, ramp, seat and view all go on as they were.
- **Landing**: in hover, come down; it rests on its belly. Up from the seat only once landed.
- Not in the game: its weapon bays and drones (modelled, shut, never used), a cloak, a shield, docking, heat coming down, its own look or sound in space.

## The HUD

A pane of light standing on the dash before each pilot's seat (two, the same picture), leaning to face the seated eyes, the view seen through it. Seen from
outside only through the windshield; and, flown from outside, the same picture low in the middle of the screen (a third of its width, at most 512 px),
what is said in the view lifted over it. On while powered. Coming on: a shimmer across (0.25 s), the frame snapping in with ghost streaks (0.15 s), then
its contents filling in (0.7 s): bars growing one by one, lines typed in with a blinking cursor. Off: it fades (0.25 s). Show's style, drawn anew: thin
glowing blue frame notched above and below, panels with cut corners on a dark backing, each named on a small tab under it; figures gold, graphics cyan,
words pale blue, notices amber.

| Panel (tab) | What it shows |
|---|---|
| ATTITUDE | Artificial horizon: ground tint below a cyan line, pitch marks every 15° to ±60° (dashed below), turned with roll; a fixed gold wings-and-nose mark |
| VECTOR | A small 3D diagram of the jumper's frame seen from behind and above, faint axes; cyan line where it is going (a share of its limit there); orange line what pushes it, gravity aside (a share of 2 g) |
| PLOT | Its speed over the last 6 s as 24 bars, "MAX n" over them (n in m/s, or "1.2k") |
| THR | Throttle as 20 segments, orange low to yellow high: from the bottom in flight and space; from the middle in hover, up ahead and down back |
| FLIGHT DATA | Its mode line, then six rows, below |

**Its mode line**: "HOVER MODE", "FLIGHT MODE" or "SPACE MODE"; "· REV" added when a full-range throttle is turned to back (hover only).

| Row | Says | Units |
|---|---|---|
| SPD | Its speed (with the drive's part, in space) | "12.3 m/s" under 1 km/s; "4.56 km/s"; from 1 % of light, "0.123 c", "45.6 c" |
| ALT | Height over the sea (a dry world: over its land's usual height; by a moon: over its ground) | "12.3 m" under 100 m; "456 m" under 10 km; then "12.3 km" |
| RAD | Height over the land or sea right under it (radio altimeter) | as ALT |
| MAX (in its place, in space) | The most it may go there, and the body that holds it back | "3.20 km/s, Moon" |
| AIR | Air pressure there | "1013 hPa", "4.2 hPa", "0.004 hPa", "none" |
| ORB (in its place, out of the air) | Its orbit's highest and lowest points over the sea; ∞ when it would fly off; lowest under the ground when it would fall | "412 / 380 km" |
| G | The g felt | "1.0" |
| THR | Throttle | "%", -100 to 100 in hover |

There is no compass heading and no vertical speed readout.

- **Target line**, over the panels in the raised middle of the frame, amber: a small diamond, the target's name, how far, and how long at the speed one
  closes on it ("Moon · 384,400 km · 2 h 5 min"). Shown in any view while a target is set.
- **Notice**, under the panels, amber: "MATCHING GROUND SPIN · 258 m/s · 3 s" while it matches the ground's turning (over 150 m/s still to match, its
  drive pushing that way; under 20 km only from 1,500 m/s), or "MATCHING <MOON NAME> · 58.7 km/s · 2 s" coming to a moon. Gone once matched.

## The nav

A second pane in the middle of the dash, between the two HUDs, 0.58 m wide, in the same style. On while powered and one sits in a pilot's seat.

- **Left, NAV**: every body of the star system, each under what it goes round, indented with a short joining line: the stars, each planet with its moons,
  the gate's world under its giant if it has one, and under the gate's world a "Stargate" row. Twelve rows show, the wheel scrolls, a scroll bar when
  there are more. Each row: its name (stars warm white, planets gold, moons pale blue, the gate's world and the Stargate cyan), what it is in two words
  (faint, when there is room), how far it is (right, updated twice a second), and its marks: a cyan ring with a dot on the body whose pull holds the
  jumper, an amber diamond on the target. The row picked is outlined, the one looked at lit.
- **Distances**: "850 m" under 10 km (to the ground under it for the world it is at, to the surface for others), then "384,400 km" up to 5 light-seconds,
  "195 ls", and from a tenth of a light-year "4.24 ly".
- **Right, INFO**: the picked body's card, its name in capitals, its kind, then its facts as the star system map's cards have them (see [01-maps](01-maps.md): size,
  gravity, air, day, year, orbit, from the gate...), as many rows as fit. None picked: "NO BODY PICKED". The Stargate's: "Stargate", "A place on <world>".
- **Under the card, two icons** (dim while nothing is picked): a crosshair, set this body as the target or let it go (its centre filled once it is the
  target); an orbit, opening the star system map on that body, at its planet's level.
- **Picking**: look at a row with the view's middle (below) and left click or press F: picked (again: unpicked). Two clicks on a row within 0.45 s set it
  as the target. The target is the same as the star system map's: set or let go in either, both show it.
- **The Stargate row as target**: where the gate stands while on its world, its world from anywhere else.

## Using the cockpit by looking

Hold Left Alt (or tap it for free view) and turn the head: what the middle of the view rests on in the nav lights; a left click or F picks it, the wheel
scrolls the list. The same way, a dimmer in the middle of the view is named and turned by the wheel. Meanwhile the wheel is theirs, nothing else's. No mouse
cursor in the cockpit.

## The target on the windshield

While powered, a target set and the view from the pilot's eyes: an amber diamond drawn on the windshield's glass only, where the line from the eye to the
target crosses it, so it sits on the target however the head is turned (collimated, as Elite Dangerous's). Beside it two lines: its name; how far and how
long. As big on the screen whatever the view's width. Out of the view or off the glass: an arrow on the glass, out from the view's middle towards it, the way
to turn. None when one looks at no glass. Behind nearer parts of the cockpit; faded by the Holo displays knob.

## Hints and messages

Bottom right corner, "Press" or "Hold", the key, what it does (a controller's button in place of the key when one was used last):

| When | Hint |
|---|---|
| In a pilot's seat | "Press U to power up" / "Press U to power down" |
| Powered, 7 m up or in flight mode | "Press X for flight mode" / "Press X for hover mode" |
| Free view on | "Hold Right click to zoom in"; tapped on, also "Press Left Alt to steer again" |
| Seated, landed | "Hold Y to stand up", its mark filling |
| On foot, looking at a part | "Press F to ..." (above) |

Messages in the middle: "Climb above 7 m first.", "Land first.", "Step out of the doorway first."

## Flight binds as the player sees them

All rebindable on Options > Controls, its Flight part (the page itself: [04-menus](04-menus.md)): each axis to a device axis, the mouse or a pair of keys or buttons; axes tuned
(invert, dead zone, saturation, curve, full range for a throttle); keys ramp to full in 0.3 s.

| Action | Keyboard and mouse | Controller |
|---|---|---|
| Forward / back | W / S (flight: throttle setting) | Left stick up and down |
| Left / right | A / D | Left stick across |
| Up / down | Space / C | RT / LT |
| Yaw (nose left / right) | Mouse across | Right stick across |
| Pitch (nose down / up) | Mouse up and down (mouse up lifts the nose) | Right stick up and down |
| Roll (left / right) | Q / E (A / E on a French keyboard) | LB / RB |
| Power on / off | U | Y |
| Hover / flight mode | X | Left stick pressed |
| Throttle reverse | none (offered once a throttle has full range) | none |
| Headlight on / off | T | Cross up |
| Ramp up / down | K | none |
| Leave the seat (held) | Y | B |
| Free view, and the nav (held; tapped, on or off) | Left Alt | none |
| Change view (eyes, outside) | V | View |
| Star system map | M | Menu |

Not sure: whether V and M are rebindable (they are fixed keys of the view, not on the Flight list).
