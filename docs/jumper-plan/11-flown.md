# Flying it: what was done (2026-12-14)

The plan is [10-flying.md](10-flying.md); here, phase by phase, what was made of it, with the owner's words as they came, what was seen and what was not.

Phase 1 done (2026-12-14): binds.ts, bindsKept.ts, ControlsPage.tsx; Play in 3D's own walker and controls (onFoot.ts, footControls.ts, copied from the 2D
game's, which were put back as they were: "separate anything from the 2D game into the 3D's own separate version"). Seen in the browser pane: the page, its
keys named, its flight part, an axis's tuning with its curve; the options' panel held to the window's height so its long pages scroll (it had run off the
bottom). Not tried: binding by pressing, a real device (the pane's controllers are kept out).
Then: "Make sure the controllers can support more than the standard 32 buttons (some buttons on my virpil throttle don't work)": a device can be read
straight from what it sends (hid.ts, WebHID, Chrome and Edge; Options > Controls > Devices, "Read a device directly", picked once in the browser's list,
opened again as the page opens): its own layout read from its reports' items, all of its buttons by their own numbers, its axes, each hat four buttons
after them; the browser's own reading of it set aside meanwhile. Not tried with the owner's Virpil (its reports may hold what this does not read yet). The
desktop app would need its own handler for it (Electron's `select-hid-device`): not done.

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
  freely with the mouse (preventing you from yawing/pitching the jumper while held)"), the head kept turned once let go, back ahead as Left Alt is tapped (lookRound.ts; the owner, "Holding alt while panning the mouse in cockpit view should let you pan the camera around. Quick press of Alt recenters it"); the view from the seat turned as it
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
Then: "make the speed scaling depending on the altitude not the ground distance (needs to keep same speeds through all planets, the ratio of
speed/altitude)", "At sea level the jumper should be able to reach 1000m/s But make its overall accelleration take longer": flight mode's speeds by its altitude
over the sea, alike on every world (`wellAt`, `World.sea`), 1000 m/s near the sea, twice as much every 10 km higher, reached in some 10 s (`open.reach`).
And "The jumper doesn't keep its collision with him ... when entering a ship, it should become the new reference for the player, making the world around
him move instead of him moving in the world": aboard on foot (over its floors, its ramp's too: jumperHere.ts `aboardAt`), he walks in its frame as it would
stand level, among its floors and walls alone (none of the world's ground, rocks or trees); moved, it carries him, his place, way, speed and view
(`carriedAboard`, `turnedAboard`); his body and his view turned with it as it is tilted (jumperFly.ts `tiltedSkin`, `tiltedEye`); past its floors, he is
set where he truly is. Seen in the browser pane: landed on a 2 degree slope, up from the seat, back into the aft cabin, a wall stopping him. Not done: the
GPU's own precision far up (his bones and the scene go to it in the chart's metres, its height included).
Then: "Add a "Full range" option to the throttle binding, when toggle on the full range of the throttle is for forward flight only, and a new binding
option to toggle between backward and forward is available": a throttle axis's tuning `full` (binds.ts `tuned`: its whole way 0 to 1, its dead zone at the
bottom; Options > Controls, Forward / back, Tune it, Full range), and once one has it, a "Throttle reverse" binding (none by default) turning it to back in
hover (`flightOf`'s `reversed`; the HUD says REVERSE); in flight mode it sets the throttle where the lever stands (`throttleOf`). Seen in the browser pane:
the switch, its curve from none to all, the reverse row coming and going with it.
Then (with a picture): "Move the hud down and center it": low in the middle of the view, over the cockpit's frame (camera.css `.camera-hud`, 12 % from the
bottom), what is said in the view lifted over it while it shows. Seen in the browser pane.
Then: "When in pilot or copilot seats, remove the close 3rd person camera and only keep the external one" (hand.ts `only`: from his eyes or from outside
it); "Make the camera chase the jumper in external view, following its roll, yaw, pitch etc, add in some dampening and inertia to the camera to it "lags"
behind the jumper a tiny bit to make it cinematic" (jumperFly.ts `followed`, FOLLOWS chase: its turn eased after the jumper's in 0.35 s, pushed back
0.08 m for each m/s² it speeds up, 3 m at most; the mouse still moves it round); "make first person cockpit camera view have some inertia too, bey very
faint" (FOLLOWS cockpit: 0.05 s, 2.5 mm for each m/s², 6 cm at most). Both on a comfort slider, Options > Game, "Camera inertia in flight" (lib/settings.ts
`flightInertia`, 0 rigid; on the Legal page). In node: a 30°/s turn chased 10° behind, 1.3° from the cockpit, none at 0 %. Seen in the browser pane: V
from his eyes to outside and back only; from outside, rolled with it.
Then (with a picture): "Default external view should be looking more up like this", "add much more dampening and limit a bit more the range the camera
can lag behind", "For the internal camera, make it ease-in&out, it's too sharp right now and not subtle enough", "the camera should rotate around the jumper
a bit higher, making the jumper appear a bit lower on screen": from outside nearly level (3.4°), round a point 2.4 m over it; each view turned back by
its turning times some moment (0.2 s outside, 0.03 s in the cockpit), softly no more than 6° and 1.2°, eased in and out on a spring damped just enough
(0.5 s, 0.35 s), its push too (0.04 m per m/s², 1.5 m at most; 1.2 mm, 3 cm). In node: a hover's turn chased 4.6° behind, 0.76° from the cockpit,
the same at 30, 60 and 144 frames a second. Seen in the browser pane: the jumper from behind, a little under the middle, clear of the HUD.
Then: "Make the altitude vs speed ratio non linear, it should go slower for longer when close to the ground and progressively accellerate faster and faster
as it goes up": flight mode's speeds as the altitude squared (`well.curve` 2, `well.per` 20 km: twice as fast there; both in its Debug menu): 1002 m/s at
1 km, 1250 at 10 km, 2000 at 20, 5000 at 40, its orbital speed from some 52 km.
Then: "Take the atmosphere density into account now, so that sea level flight makes the jumper go roughly 2.x the speed of sound in the atmosphere.
Atmosphereless planets won't have that limit, it should be dynamic depending on the atmo parameters": airSpeed.ts, its drive against the air's drag, as fast
as the square root of how thin the air is: 2.2 times the speed of sound (from its gases and its ground's warmth) where the air is as dense as Earth's at sea
level, faster where thinner and higher (thinning by its scale height), no limit without air; flight's limits held under it (`World.air`). Earth-like, 752
m/s at sea level; world 18 (1.7 atm) 570; seen in the browser pane on world 3000, 834.6 m/s at 1788 m, as worked out. "Show the atmosphere density in hPA
in the hud": AIR, the pressure there (829 hPa at 1560 m on world 3000). "Make the camera roll lag a bit more behind the jumper, and the left/right
translation too": its lag and push along the jumper's own axes, the roll's 0.35 s behind (10° at most: 8.8° in a roll), sideways 0.07 m per m/s² (3 m at
most). "remove the annoying "step off the ramp first" feature": the ramp moves whether he stands on it or not (the doorway's check kept).
Then: "Make the external camera auto-recenter when the jumper moves forward": once not moved round for 1 s, as it goes ahead, the view from outside eases
back behind it and to its pitch (jumperFly.ts `orbitBack`: setting off gently over 0.6 s, the faster it goes the sooner, fully from 10 m/s: from 115°
round, mostly back in a second and a half). In node only (the mouse moving it round is not sent by script).
Then: "Make it so its sea level max speed be 1.5x the speed of sound insteaeed of the current 2" (airSpeed.ts AIR_SPEED mach 1.5: 513 m/s in an
Earth-like air at sea level), "make ist accelleration curve less linear, ease it in a little bit" (its push ahead grown to all of it over `ease`, 0.4 s
pods in, 2 s out, as it speeds up, less at once; in its Debug menu): from its least speed in flight mode 36, 55, 86, 130 m/s over the first 2 s, then
100 m/s each second; hovering 0.1, 0.4, 0.9, 1.7 m/s over its first 0.4 s.
Then (with a still of the show's): "Rework the Hud to be in this style. It shouldn't obscure the view tho": a thin glowing blue frame notched above and
below, its panels cut at the corners, faintly tinted and outlined pale, figures gold, graphics cyan, small tabs (Attitude, Vector, Thr, Flight data), its
throttle a segmented level orange to yellow; nothing dark behind it (JumperHud.tsx, camera.css). Drawn here, not copied. Seen in the browser pane by day
in the cockpit.
Then, "the hud should be physicalized and "mounted"/"displayed" on the dashboard's itself", "In front of the pilot seat, but if you pilot from the
copilot, it should have its own as well", "it needs to be physically "attached" to the dashboard, aka not static on the screen": the overlay gone
(JumperHud.tsx), the HUD drawn as a picture (hudPicture.ts, canvas 2D) on a pane of light before each pilot's seat, its foot on the dash's first step,
leaning to face the seated eyes (glHudPane.ts, WebGL2, in the jumper's frame); a plot of its speed's last 6 s added. It comes on as in the owner's clip of
the show: a shimmer across, the panel snapping in streaked, then what is in it filling in, the plot's bars one by one, its lines typed in; it fades as it
powers down. From outside it is seen only through the windshield. Its top did not show over the windshield ("It's an issue with the glass, it doesn't
want to show above it"): seen through, it marks no depth, and the land and sky beyond, drawn after the near range, covered it; now drawn once all the rest
is (glTrial.ts `hudPasses`). A rail under it, tried, taken away ("the hud position is right but remove this rail"); a darker backing behind its panels and
frame, its text larger and edged dark ("make the hud more readable (more background maybe?)"). Seen in the browser pane by day, and headless at night.
At night flown, "You really need to make the cockpit light much much more dimmer at night tho", "Cockpit light should be more like ambient lights at night
than this kind of "dome light"" (with a picture of an airliner's cockpit at night): the lamps overhead and their beams out (jumperHere.ts lampsDim,
LAMPS_DIM.flying 0), its lit panels and the strips along its walls apart from them (ShipLook panels, glShip.ts u_panels) and as low as 0.001 of their light
at night (panelsDim); the eye metered by their glow where they are lit more than the lamps (cabinFor, CABIN.glow): dark round them, as in the picture.
The HUD as bright as they let it be. Then "in external view show the hud at the bottom of the screen": the same picture, low in the middle of the view,
over all the rest (glHudPane.ts drawOnScreen, ON_SCREEN), what is said moved up over it; then "Make the HUD a smaller in external view": a third of
the view's width at most, and at most 512 px. And "remove this hint at the top right corner too": no
"Menu Esc" in the corner (Esc opens the menu as before); at the DHD the way back stays there.
Its lamps in stages, with a clip of the show: "going in the aft = roof aft lights turns on / Entering the cockpit = cockpit roof lights turns on /
Approching the chairs = side lights turn on / Sitting in pilot/copilot seat = dashboard turns on" (jumperHere.ts lampsAsked: four groups, each only with
those before it, each kept till one leaves; LAMPS_AT.sides 0.8 m forward of the bulkhead, every seat beyond it); "Side lamps from the aft should be part of
the same group as cockpit side lights". Drawn apart (glShip.ts): the lamps overhead of each room and their beams (u_power), the side lamps (its bays' lamps
and grooves in both rooms, the cockpit's white panels, their warm light) and the cockpit's dashboard (its desks, its console, the dash, their pale light):
u_panels, what glows split by where it is (COCKPIT_GLOWS). "just add a toggle for each groups of light in the viewer": the 3D models' jumper, four
(?unlit=aft, cockpit, sides or dash too). Seen there, each group out in turn. "there's a gap in the model" (with a still): the wall between its rooms
left the black recess along the walls open by 1.5 cm at its heads, the sky seen through; its faces now go out to 1.125 m (bulkhead.ts OUT), seen closed.
Then, at night: "You need to rework how dim the lights are at night tho, right now it's still too bright": lower at night (LAMPS_DIM.least 0.001, down as
the light outside to the power 0.65) and, as dimming alone left the eye opening up for them, the eye metered at night by the lamps' own glow too
(cabinFor `night`, CABIN.glow): the walls dim round them; "now too dim ... bumped them up a bit more": CABIN.night 0.45 of that glow; "make the side
lights a tad warmer" (glShip.ts SIDE_WARM: their light 1, 0.8, 0.57, their faces times 1, 0.94, 0.84). "Under daylight they're too dim" (the aft cabin
lit by its lamps overhead alone till one nears the seats): its grooves' lamps, lighting its vault, kept with its lamps overhead (room.ts Tube `roof`,
the second channel the cockpit gives its desks). Seen headless at night, seated and standing aft; at noon with all lit; the aft cabin by day with its
lamps overhead alone, not seen. "Based on the video, add the sounds of each lights turning on", "Make the sounds much closer to the original
recordings" (jumperLampSounds.ts): the clip's sound measured every 50 ms against the ship's hum round it (56 and 173 Hz), each made again of tones and
bands of noise, not taken from it: the lamps overhead a swell of noise, most of it 150 to 600 Hz, a hiss at its end, stopped short at 0.6 s; the side
lamps the ship's hum coming up, then close tones from 0.9 to 1.4 kHz beating; the dashboard the hum at 176 Hz and a cluster of tones sweeping from
600 Hz to 4.5 kHz. Rendered offline in the browser as the game plays them and set beside the clip band by band: within a few dB, the lamps overhead's
highs some 5 to 10 dB over. Heard through the place (audio.ambiencePlay, a strike). "make the lamps follow the hum when they turn on, progressively":
each group's light up over its sound's swell (LAMP_RISE: 0.6, 0.5, 0.52 s), down in 0.1 s.
"inside wall makes the player crouch when too close" (a clip, by the wall between its rooms): the walker crouches under anything over him lower than his
height (lib/character moves.ts, ceilingAt); the wall leans, its head over the aft cabin's floor up to 0.6 m, and the shells and lamps under the vaults by
its walls hang at 1.71 to 1.79 m. Inside it (within its walls, from just behind its ramp's hinge to its nose) what hangs between a step and a man's
height is now taken by the walker as a wall to the floor (jumperHere.ts lowOf, INSIDE): stopped where his head would meet it. Checked on its solid built
in node: nothing new in the way down its middle, its open doorway clear, its way in with the ramp down clear (all 1.87 m and over); not walked in the game.
"the sounds aren't quite right yet", then a link to the Carter Addon Pack's jumper sounds (github.com/RafaelDeJongh/cap_resources, sound/jumper; its
licence unstated, so used only as references, kept out of the repository): its jumperwalkin2.wav is the clip's side lamps' sound and its
puddlestartup2.wav the dashboard's, clean. Measured every 50 ms (each tone, its height and level) and made again of tones: both carry a low hum the
clip's measure had taken away with the ship's own (53 Hz stepping to 76 for the side lamps, 47 stepping to 64, 88 and 70 for the dashboard, the loudest
of each), then the side lamps' close tones from 0.8 to 1.4 kHz, their middle moving, and the dashboard's sweep from 510 Hz to 2.8 kHz by 0.6 s, then
3.2. Set beside them tone by tone: within some 3 dB at each moment. The lamps overhead's has no match there (its startup.mp3 is the ship's power, its
jumperpowerdown.wav mostly hum): kept as made after the clip.
"Make the roof sounds much more inline with the lamp sounds": the lamps overhead's made of tones as the others are, no noise: the hum rising first (59
Hz, 118 over it), then close tones from 270 to 920 Hz where the clip's had its strongest, swelling, a touch of 1.94 kHz, stopped short at 0.6 s; some
-25 dB at its loudest. "the dashboard light should only be on if someone is in the front seats, if those seats are empty then the dashboard is powered
off": its dashboard lit only while a pilot's seat is taken, powered or not (lampsAsked `seated`, not kept; CameraTrial.tsx), its sound each time.
"Just make the cockpit roof sound a little bit different", "let them fade longer, they stop too abrutply": the cockpit's lamps overhead a step higher
(its hum 66 Hz, its tones 12 % higher and spread a little: roofOf), the aft's as before; every lamp sound fading over some 0.3 s at its end, no longer
cut short (rendered offline: down 25 dB in 0.2 s, gone by 0.4 s).
"from outside it looks right but as soon as I step it everything becomes overly dark" (a clip at 23:45): the eye, metered by the glow of the lamps
themselves at night (CABIN.night above), closed some eight times past what the walls they light need, them black once it had come to it. Taken away:
parked, the eye by its walls alone, their lamps at night as low as before (cabinFor; flown, its panels' glow kept). Seen headless at 23:45: its aft
cabin dim grey, its lamps bright, as the clip's first moment inside; seated in its cockpit its dashboard lit, the rest dark.
"They should light up with their color's warmth tho, not just grey": at a thousandth of their light its walls were some 0.02 cd/m², where the eye's rods
take over and every colour goes blue-grey (globeGlsl.ts asSeen). At night now 3 % (LAMPS_DIM.least; 9 lux, its walls some 0.7 cd/m²): as the eye takes its
walls as they are, warmth, hardly brightness. Seen headless at 23:45 beside 1 % and 0.1 %.
The wall between its rooms out to 1.12 m, not 1.125: at 1.125 its edge showed its back in the pod bay, its pods out (jumperPods.test.ts); the gap at its
heads still closed (seen at noon from its aft cabin). Four tests read what was before the lamps in stages and the walker's walls: made to follow.
"Add the ramp's sound", then "You have to do better than this, match it much much closer" (jumperRampSounds.ts, after the pack's jumperreardoor.wav): fitted to
it, rendered in the browser as the game plays it, each third of an octave's noise and each tone's level put right round after round: the run within 1 dB
of it, its tones within 0.6, its grain as its; its clunk a clatter of ten knocks and a tail, within 3 dB each 25 ms. Heard from its hinge (paths.ts direct).
"lights flickering" flying to a moon (found by the planets session): its sun shadow redrawn each beat and a grazed face flipping lit and shaded. Now keyed by
the sun's way rounded to 1e-3, from any side, and read off a face up to 1.2 cm more as the sun grazes it (glShip.ts SUN_SHADOW). Cabin unchanged at noon.
