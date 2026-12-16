# Flying it: what was done, then (2026-12-14)

Part of [11-flown.md](../11-flown.md), after [01-phases-1-to-4.md](01-phases-1-to-4.md). The plan is [10-flying.md](../10-flying.md); here, phase by phase, what was made of it, with the owner's words as they came, what was seen and what was not.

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
"Use those and Carter Addon Pack sounds to reproduce its flight sound" (with three clips of the show): its drive heard (lib/ambience/craft.ts,
craftVoice.ts). The show's own as a jumper flies by (2026-12-14_20-42-14, 3.6 s) has the pack's jumperengineloop.wav's tones, 0.6 % higher as it
comes: that loop is its drive; its hum the pack's jumperhoverloop.wav. Each made again of its tones and noise in thirds of an octave, fitted by
rendering them as the game plays them: the drive within 2.3 dB over its thirds and 0.7 on its 39 tones, its beating pairs kept (1547 and 1562 Hz...);
the hum within 0.5 dB on its tones, 4.8 over its thirds (its steep fall over 500 Hz, through two filters a band). How it follows it, after the show
(2026-12-14_20-54-29, its pods going in, 8.3 to 9.5 s: its whines slide down 12 %, its low tones stay): its power coming up raises it from under;
its hum as it is powered, half as loud with its pods out; its drive with its pods, 12 % lower in, louder and 6 % higher as its throttle opens.
"The jumper's sound can ignore atmosphere density and spread, make it a static sound it plays all the time ... because spaceship needs sound to sound
cool": the one sound not through the place, the same wherever the ear is and whatever the air (engine.ts craft, at the soundscape's volume), some
-25 dB in all. Seen in the game headless: built as it is powered, its hum in, its drive silent with its pods in, taken down powered off; not heard.
"Add the power-up and pods-moving sounds" (lib/ambience/craftShots.ts): after the pack's startup.mp3 and drivepods1 and 2 (a clip of the show with its
pods going in, its drive's pitch sliding down, above). Each made of parts placed in time by hand (the start-up: a rumble, a beep at 2.5 kHz and its
overtones, a burst of tones, three whooshes rising, a tone at 902 Hz; the pods: noise in every third and their tones, swelling in going out, at once
going in, held their 2.4 s), each part's level fitted to the recording window by window: the pods within some 2 dB through them, the start-up's parts
within 4.5 dB, the whole within 6 each 50 ms. Played as its drive is, at its trim, as each comes (CameraTrial.tsx, each beat). Seen in the game
headless: the start-up once as it is powered on, nothing powered off; its pods not flown there (tested). Not heard.
"Rework the sounds to match Carter Addon Pack much more, and add power down sound too": made sounds (lib/ambience/madeSound.ts), finer than the first:
their noise in every sixth of an octave every 25 ms, shaped bin by bin in the frequency domain (long frames under 400 Hz, short over: no filter's skirt,
a hum falling 80 dB in an octave falls so), their tones followed in pitch and level every 25 ms; made off the page's thread (render.ts 'made') and
played as recordings, the drive's two as loops, its pitch their rate. The fitter (scripts/made/fit.mts) makes each as the game does and puts each cell
and each tone right, round after round: all within their floor (two makings of ours apart, their noise drawn apart) or near it, cells some 4 dB, tones
1.5 to 2.5, the whole every 25 ms 1.6 to 2.9 dB, as loud as the pack's within a dB. Its loops the pack's steady parts (its loops fade in at their
start), three times over, made to loop. Its power going down (jumperpowerdown.wav) as it is powered off. "ramp needs rework too like this": the ramp
the pack's jumperreardoor.wav so, at its floor; its run to its clunk drawn out to its 3 s, its clunk as it comes to rest; played as the drive is.
"make a "muffled" effect letting mostly the lows in when in cockpit view, full sounds for when you're outside" (craft.ts MUFFLE): all of it through
one bus, cut from 600 Hz by two filters with the eye in its cabin, open outside. "The initial hum ... in hover mode should also pitch a bit higher
and react when you move in hover mode" (HOVERING): its hum 4 % higher aloft, up to 6 % higher and 40 % louder as it moves (against 12 m/s). Seen in
the game headless: its loops made by the worker and played, muffled seated, the start-up, the ramp's run and its clunk 3 s after, the power-down. Not
heard; its pods and its hover's moving not flown there (tested).
"The sounds should scale with the speed mostly", then, heard: "Revert that to how it was before and apply the ship speed thingy only to the hum in
hover mode": its drive by its throttle as before; its hum by its speed in hover alone (craft.ts HOVERING, `flight`), none in flight mode. "ramp sound is much better but a bit too
quiet": 6 dB louder (craftShots.ts SHOT_TRIM). "looking outside from the cockpit shouldn't be so damn dark" (a clip at night, hovering at 3 km, the
sky through the windshield black): powered, the eye in its cockpit metered 0.2 by its cockpit (its panels' glow) and the rest by the night outside
(jumperHere.ts CABIN.flown, cabinFor `flown`), not wholly by its panels; seen headless at 03:30: the trees through its windshield nearly as from
outside, its panels and HUD as before. Parked, as it was.
"add three knobs on the bottom left and top left of the dashboard, they need to be scrollable with the mouse to dim the cockpit lights and control HUD
brightness manually" (a picture, three circles by the brown marks at the outer end of the port seat's desk): three dimmers there (ships/controls.ts
DIMMERS), clear knobs as the desk's, their dark tops' pointers turned by the shader (glShip.ts MAT.dial, u_dials). Seated as its pilot, the use key held,
the mouse over one names it and its setting, the wheel turns it a tenth a notch, up brighter: the top its HUD (down to 0.1), then its cockpit's lamps
overhead (down to dark), lowest its panels and side lamps (down to 0.05), each as the square of its setting (jumperHere.ts DIMMED, dimmerShare); the eye
metered by them as by the rest, so lamps down, the night outside reads brighter. Kept till the page is left (nothing kept in the browser). The wheel with
the mouse out had been dropped by the hand, the nav's list never scrolled by it: now counted, and for what is under the mouse alone (hand.ts). Seen
headless: each named under the mouse, the lamps' turned to 30 % in 7 notches and its pointer with it, the HUD's to 20 %.
"The knobs turns the wrong way": up clockwise now, as a dimmer's, from about seven o'clock all down to about five all up (DIMMERS.up, sweep). "the hud
should become more transparent until disappearing at 0% brightness, not become darker", then "the kb should control all holographic panels": the top
knob, "Holo displays", fades the HUD, the nav and its card alike (glHudPane.ts, glNavPane.ts u_seen; jumperHere.ts hudSeen), gone and not drawn at
none, the nav then nothing under the mouse; their brightness the cabin's as before. The lowest is named "Desk lights". Seen headless: each named, the
displays at 20 % faint and see-through over the night.

Over to another world in place (docs/ONE_SYSTEM_PLAN.md phase 3, the page's run made again over the world ahead), the cockpit as the pilot left it, not
started again mid-flight: its dimmers, his head turned with Left Alt, the far view moved by hand, the nav's list scrolled and its target's closing speed,
the keys held and the mouse as a stick (flyHand.ts handedOn, taken as the run before let go of them), the keys' ramps, its buttons held (none read as
pressed anew); its HUD not coming on again, its power not heard coming on again (CameraTrial JumperHanded; test/jumperCarried.test.ts).
Left to start again, each made anew at once or not seen: what is looked at (the nav's row, a dimmer), the nav's card, the views' easing after it (its
chart's own), the leave key's hold (his seat is his again only once the run there has placed him), the other bodies' and moons' grounds as they were last beat.

From the owner's video of 2026-12-15 (World 3000 to its moon): "The ramp sound in the jumper shouldn't be muffled from the inside": its run and its clunk
past the muffle (craftShots.ts SHOT_CLEAR). "Getting into the pilot seat should lock your view like when the power is on and allow you to pan it by holding
LAlt", and powering off keeps it: in a pilot's seat the view is the seat's whether it is powered or not, eased ahead from where he looked as he sat
(lookRound.ts lookFrom). "sometimes it doesn't register my virpil inputs": a lever moved slowly never set the throttle, each beat's move less than its rest's
tremble; counted now from where it last set it (binds.ts throttleOf). A device read directly is heard from before its axes count (hid.ts), and a lever's place
told by its first report is no longer bound in place of the axis moved (binds.ts joined). "deadzone should be 1 by default": 1 for a device of its own; a
standard controller's stays 8, its sticks resting off their middle and always bound (binds.ts DEAD). Its HUD on the screen only while flown seen from
outside: not twice as the view changes, nor over the map; the map open, its own hint alone in the corner.
Then, its look key: "when letting go of leftAlt, the view recenters itself (without needing a tap). Simple tapping Lalt should toggle the "Free view"
instead. And when in free view mode ... the mouse inputs to control the jumper should be recentered": held, the mouse turns the view, back ahead once let
go; tapped, free view till tapped again, or held and let go, "Press Left Alt to steer again" in the corner; its stick in its middle meanwhile. From outside
the same, the view back behind the jumper. Alt+Tab is no tap (flyHand.ts `cut`).
"on the dev build .exe at least, the virpil's base buttons aren't recognized": "Read a device directly" did nothing in the desktop app, Electron having no list
of devices of its own; it has one now (desktop/hid.js). Seen with the owner's VPC Throttle MT-50CM2: 128 buttons, some held past 32. What was bound to the
browser's reading of a device goes on once it is read directly (binds.ts PadNow `aside`).
In free view its right button held zooms in three times, eased, the mouse turning it as much less ("holding right click in free view mode zooms in": lookRound.ts
`LOOK_ZOOM`, hand.ts `right`). On a world with no sea its ALT is from the height its land lies at about, not from its deepest ground (jumperHud.ts `datum`).
The pilot flickered in flight ("The player character model flickers"): from 3.5 km over the ground he is drawn from the eye's own place (farOrigin.ts `HIGH_FROM`), the
card's 32-bit steps being 2 to 4 mm at 30 km, more than lies between his uniform's layers.

The owner's night flight (a video, 2026-12-16), its first group mended, tried at 22:45 in the dev app, the old code beside the new:
- "Jumper lights turn on bright then dim right after": the eye goes by the lamps as they are asked to be (jumperHere.ts `lampsSoon`), and closes faster as they rise. Standing in the
  cabin its wall went to 40 then 15 of 255; now to 17 and stays.
- "turning on the power changes the eye adaptation to see outside": its cockpit goes over to flight by degrees as one sits down in a pilot's seat (`flownOn`, `dimFlown`, 1.5 s), so the
  outside shows before the power, and its coming on changes nothing.
- Hovering, the night darkened by some 40 %: the headlight's pool is read all over its beam, a few rays a frame, and eased by how many times (torch.ts `BeamMeter`); before, two
  rays, one meeting the land all at once. The video's own place was not flown again.
- Bands in the sky: the sky, the land, the trees and the jumper are dithered by half a step, a grain that stays still (globeGlsl.ts `DITHER_GLSL`).
- "player appear in pilot seat only if zoomed in": not the zoom. His own camera, behind him in the cabin, was still asked whether it was in his head: wherever the wall held it
  within 0.6 m he was left out (the video's debug panel: gone at 0.2 to 0.4 m, there at 0.6 and 0.7). Never asked now as the jumper is seen from outside.
- MATCHING GROUND SPIN under 20 km only from 1,500 m/s (jumperHud.ts `MATCHING_LOW`): braking over the land is no arriving.
