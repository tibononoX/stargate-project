# The jumper's HUD, research 1: the show, the games, real aircraft

Part of [14-hud.md](../14-hud.md). Gathered 2026-12-21 for the brainstorm. Ideas and mechanisms only: no art, no layouts to copy.
Where a point comes from memory of the show or the games rather than from a page read today, it says **(memory)**; check those against an
episode or a play session before relying on them.

---

## 1. Stargate Atlantis: the Puddle Jumper

**What the sources say**
- The Jumper is flown through a mental link that needs the ATA gene (the Ancient gene), or by its physical controls; commands go either way.
  The drones (guided missiles from two pods ahead of the engines) are launched by thought.
- Flight information comes to the pilot through a holographic heads-up display. The Stargate wiki's page on it says it appears on the main
  window, shows what the pilot is thinking about, and also comes up by itself to flag nearby ships, weapons fire or strange energy readings.
- The life-signs detector is an Ancient scanner (life signs, Wraith vs human, power sources); in "Rising, Part 2" Sheppard finds it in the
  Jumper's wall. Fan sources disagree on the markers' look (blinking squares; red for Wraith, white for humans).
- A dialing device (a built-in DHD) sits in the cockpit console, between the pilots; it dials gates in both galaxies.
- The two drive pods fold out of the hull for flight and in for landing and for passing the gate.
- The cloak makes the ship invisible to the eye and most sensors; it can be turned into a shield at a heavy power cost.
- Inertial dampers cancel g-forces in the cabin.
- The first season's console was made of clear plexiglass; later seasons changed it.

**How it looks and behaves on screen (memory)**
- The HUD materialises *in front of* the windscreen, filling part of it, translucent: line graphics over a faint tinted pane, warm (pale
  gold/amber and white) rather than military green. It is not drawn on the glass itself: it reads as a hologram hanging just inside the
  window, at the window's distance, not at infinity.
- It comes and goes with the pilot's attention: it fades/flickers in when he thinks of something (a map of the area, the gate's position,
  enemy ships, life signs as dots), and fades away when no longer needed. It shows one subject at a time, big, rather than a permanent frame
  of gauges.
- Contents seen: a schematic/wireframe of the surroundings (terrain, a planet, a hive ship and darts as icons), tracked objects with
  markers, life signs as dots on a local map, target tracking for drones. Cloak status is shown mostly by the outside effect (the ship
  shimmers and vanishes) and by the crew talking, not by a gauge.
- The physical dashboard: two pilot seats, a low console under the window with a control stick/yoke for each, small glowing panels and
  crystal-like buttons, the DHD glyph keys in the middle. It is quiet: few lights, no clutter of screens. The display is the hologram.

**Sources**
- https://stargate.fandom.com/wiki/Heads_up_display (could not open it today, HTTP 402; its summary came through search)
- https://stargate.fandom.com/wiki/Puddle_Jumper
- https://en-academic.com/dic.nsf/enwiki/11610806 (old Wikipedia "List of starships in Stargate": holographic HUD, mental or physical
  commands, plexiglass console, DHD, pods, cloak, dampers)
- https://www.gateworld.net/wiki/Ancient_scanner (life-signs detector; blocked to fetch, seen in search)

---

## 2. How games build flight HUDs and cockpit displays

Words: **diegetic** = exists in the world, the pilot sees it too (a screen on the dash). **Spatial** = drawn in the 3D scene but not
really there (a marker on a ship). **Meta** = an effect on the view itself (blood, cracks, rain). **Non-diegetic** = plain overlay.

### Star Citizen
- **Where:** two layers. The helmet visor carries the personal HUD (and the ship's flight HUD while seated); the ship's own MFDs are
  screens on the dashboard, styled per manufacturer since the 3.24.2 rework. The rework rebuilt HUD and MFDs from modular blocks and added
  pages: annunciator (warning lights), target status, comms, diagnostics, weapons, engineering, and a configuration page holding options that
  used to live in the game menu.
- **Declutter:** only "essential" markers always show (hostiles, locked/pinned/selected targets, objectives, nav points, party); the rest
  hide and come back for 10 s on a ping key. The radar sphere was shrunk.
- **Interaction:** hold F and a cursor appears in the middle, interaction points light up; look/aim at a screen and click. Releasing F
  always returns at once to normal play; right mouse zooms toward the cursor. MFDs can also be driven by keys: cycle the selected screen,
  change page, jump to a page (short press vs long press).
- **Reaction to flight:** the visor HUD is tied to the head, the head moves with G and turbulence (memory: the visor lags a little behind
  head turns and settles). Ships' seats copy the first player's options.
- **Praise / complaints:** players liked diegetic, in-world screens and the declutter; they disliked holding F to work MFDs, asked for the
  camera to move to the screen automatically, and asked for a "classic" flat HUD option. Some cockpits' screens sit too far from the eye to
  read (Starrunner) or float everywhere (100i).
- Sources: https://starcitizen.tools/Update:Star_Citizen_Alpha_3.24.2 ;
  https://robertsspaceindustries.com/comm-link/transmission/16349-Star-Citizen-Alpha-300 (interaction mode, 3.0) ;
  https://robertsspaceindustries.com/spectrum/community/SC/forum/4/thread/all-my-3-24-2-feedback-readability-settings-usabil ;
  https://robertsspaceindustries.com/spectrum/community/SC/forum/55059/thread/the-starfield-trailer-shows-some-weak-points-in-sc

### Elite Dangerous
- **Where:** everything is a hologram projected up from the dashboard, inside the cockpit. Four panels around the pilot: left (navigation,
  contacts, transactions), right (ship systems, modules), top (comms), bottom/centre (role). Under the window, the 3D scanner: an ellipse
  disc with contacts as marks on stalks, the stalk's length and direction giving height above/below the ship's plane. Left of it, a rotating
  wireframe hologram of the current target with its subsystems; right of it, own shields/hull. Target boxes and lead markers are drawn out in
  space (memory for the panel contents).
- **Interaction:** panels open by *looking* at them (head tracking/VR) or by a "focus" key that turns the view; once looked at, the panel
  grows into focus. Built from day one to work on keyboard, gamepad, HOTAS and VR, which kept it simple. The cockpit layout was the first
  thing designed and the rest followed it.
- **Colour:** a single orange tint for almost all of it. Players complain of glare and eye strain; a community colour-matrix editor (one
  3x3 matrix in a config file) and a HUD mod exist to recolour it; updates sometimes reset it to orange.
- **Praise:** holograms can be any size, free of the cockpit's geometry; VR players praised it as one of the best seated experiences.
- Sources: https://www.uxmatters.com/mt/archives/2015/09/an-interview-with-louise-mclennan-designer-of-elite-dangerous.php ;
  https://www.pcgamer.com/uk/elite-dangerous-hands-on ; https://arkku.com/elite/hud_editor ;
  https://forums.frontier.co.uk/threads/a-hud-colour-modification-that-works-in-odyssey-reduces-neon-orange.583790 ;
  https://forums.frontier.co.uk/threads/elite-dangerous-odyssey-q-a-interface-and-npcs.563794/

### Dead Space
- **Where:** no overlay. Health is a light strip along Isaac's spine (the suit's ribs make the segments), stasis on his back, ammo projected
  from the weapon as you aim, menus and the inventory as holograms in front of him while the game keeps running, the path to the goal as a
  line drawn on the floor.
- **Why:** the designer's aim was to take away the "wall of safety" between player and game: no pause, no safe menu.
- **Critique:** diegetic is not good by itself; it must still read quickly, and it can feel forced when the thing obviously exists only for
  the player.
- Sources: https://gamedeveloper.com/design/video-designing-i-dead-space-i-s-immersive-user-interface (GDC 2013, Dino Ignacio) ;
  https://80.lv/articles/the-technological-reason-behind-the-ribbed-suit-design-in-dead-space ;
  https://www.thegamer.com/dead-space-horror-ui/

### Metroid Prime
- **Where:** on the inside of the helmet visor, curved like the glass, with the frame of the helmet at the edges. It moves with Samus (lags
  and bobs when she jumps or lands).
- **Meta effects on the glass:** raindrops land when walking or looking up (not when still, under cover, or looking down); steam and heat
  fog the visor briefly; a bright explosion lights the inside so her face reflects in the glass. Damage makes the HUD flicker and static.
- **Visors as modes:** combat, scan (look at a thing, hold, it is identified and logged), thermal, X-ray; each changes the whole view, not
  only an icon.
- **Praise:** the most cited example of a HUD that makes you feel inside a suit; reviewers stop to watch the rain.
- Sources: https://www.nintendo.com/en-ca/whatsnew/getting-started-with-metroid-prime-remastered/ ;
  https://bugs.dolphin-emu.org/issues/11495 (when raindrops appear) ;
  https://medium.com/the-space-ape-games-experience/ui-breakdown-metroid-prime-c22cdfbce0bc ;
  https://waffledoodle.artstation.com/projects/g0Y4ve (Remastered face reflection, visor effects) ;
  https://raptured-reality.blogspot.com/2011/09/metroid-marathon-little-things-mp1.html

### Microsoft Flight Simulator 2020 / 2024
- **Where:** real glass cockpits: the PFD (attitude, speed and altitude tapes, heading) and MFD (map, engine, systems) of a Garmin G1000 and
  others, fully simulated and clickable; a few aircraft have real HUDs.
- **Readability:** the main problem is pixels. At 1080p the small screens are hard to read from the seat; answers are moving the head
  closer (instrument views), a narrower field of view, or popping a screen out into its own desktop window (each costs frame rate). There is
  a font-size accessibility option for the menus.
- Sources: https://flyawaysimulation.com/ask/answers/make-g1000-easier-to-read-msfs/ ;
  https://forums.flightsimulator.com/t/any-hacks-to-make-glass-cockpits-easier-to-use/616231 ;
  https://www.flightsimulator.com/accessibility-msfs-2024/

### No Man's Sky
- **Where:** a thin overlay plus a few dials and screens built into each cockpit (four basic instrument-panel types), which echo speed and
  heading. Most real interaction happens in a translucent menu over the view, which critics say makes you see the universe through the
  inventory screen.
- Sources: https://nomanssky.gamepedia.com/File:NmsShip_Instruments_aaNaa.jpg ;
  https://www.nme.com/features/no-mans-sky-and-the-six-year-struggle-against-its-own-crafting-system-3296631

### Outer Wilds
- **Where:** almost nothing floats. The ship log is a physical computer in the ship (you walk to it); the signalscope is a held tool you
  point, with its own little screen and sound; the scout launcher has a screen on the tool. In flight: lock on to a body (one key), its
  distance and closing speed show by the marker; match velocity is held, autopilot flies you near the body (it does not land).
  A landing camera shows below the ship.
- **Praise:** the bare HUD and in-world tools make the system feel physical and make you learn to fly; the mod scene shows how little the
  stock game gives (a mod adds a flight path vector; another removes lock-on and with it distances and speed).
- Sources: https://outerwilds.fandom.com/wiki/Computer?oldid=5113 ; https://nh.outerwildsmods.com/guides/ship-log ;
  https://www.mobiusdigitalgames.com/news/separating-the-signal-from-the-noise ;
  https://docs.google.com/document/d/1yElFSCsBlK216vOTSbvFQ-JUKNiYlpYTopVNLZsK-QQ/pub ;
  https://outerwildsmods.com/mods/flightpathvector/ ; https://outerwildsmods.com/mods/shipenhancements/

### Kerbal Space Program: the navball
- **What:** a ball showing sky (blue) and ground (brown) around a fixed ship symbol in its middle, so pitch, roll and heading are read
  at once. On it, markers for directions in space: prograde (where you move), retrograde (opposite), normal/antinormal, radial in/out, target
  and anti-target, the manoeuvre node. Above it, the speed, and a mode switch (surface, orbit, target) that changes what "where you move"
  is measured against.
- **Why it works:** one instrument answers the only question that matters ("where am I pointed vs where am I going vs where I want to
  go"); putting the nose on a marker is the whole skill. Its weakness: it must be learned, and players misread it when the ship is
  built backwards.
- Sources: https://forum.kerbalspaceprogram.com/topic/27861-how-to-read-the-navball ;
  https://bugs.kerbalspaceprogram.com/issues/2442 ; https://wiki.kerbalspaceprogram.com/wiki/Basic_Maneuvers

### Others
- **Halo:** a helmet display, curved like the visor (Halo 3 gave it a slight bulge to feel like glass), shield bar top, motion tracker
  bottom left with a set range. https://www.halopedia.org/Heads-up_display
- **Ace Combat:** players mostly fly third person because the first-person view only had a bare HUD; the latest offers cockpit, HUD-only
  and chase views side by side. https://acecombat.wiki.gg/wiki/HUD ;
  https://steamcommunity.com/app/895870/discussions/1/3109143313941180493
- **DCS World:** real HUDs and fully clickable cockpits; the weak point is pointing the mouse while head tracking moves the view (players
  ask for the cursor to stick to the panel surfaces). https://forum.dcs.world/topic/97437-improving-clickable-cockpit-usability-with-head-tracking
- **Everspace 2:** animated, working cockpit screens on every ship, with an option to hide the overlay HUD in the cockpit view.
  https://www.pcgamer.com/au/everspace-blasts-out-of-early-access-on-may-26/
- **Rebel Galaxy Outlaw:** damage shows in the cockpit itself: the window cracks, screens flicker on and off.
  https://gamespot.com/reviews/rebel-galaxy-outlaw-review-space-truckers/1900-6417268/
- **MechWarrior 5:** reviewers found the base HUD plain (white text and graphs) and its 2D damage diagram weak, and wished for a
  holographic model; a popular mod cracks the glass, shakes the HUD toward incoming fire and drops HUD parts when the sensors are hit.
  https://www.cgmagonline.com/reviews/mechwarrior-5-mercenaries-review-2 ; https://www.nexusmods.com/mechwarrior5mercenaries/mods/250
- **Starfield:** players praised the in-world computer screens as among the best in games, but reviewers were lost in the ship's HUD, and
  standing up from the seat to do things in the cockpit annoyed them. https://kotaku.com/starfield-release-menu-ui-starmap-inventory-xbox-review-1850797661 ;
  https://dexerto.com/starfield/starfield-players-praise-one-small-feature-as-best-in-any-game-2568769

---

## 3. Real aircraft HUDs, in short

- **Collimation:** the HUD's projector sends parallel light onto a slanted glass (the combiner), so the symbols appear focused far away,
  "out there" on the world. The eye need not refocus, and a symbol stays over the thing it marks when the head moves (within a small box
  for the eyes; leave it and the picture is cut).
- **Flight path vector:** a small circle with wings showing where the aircraft is actually *going*, not where its nose points. Pitched up
  but sinking, it sits below the horizon. On approach the pilot just puts it on the runway's touchdown point.
- **Pitch ladder:** rungs every 5 or 10 degrees, numbered, solid above the horizon and dashed below; centred on the flight path vector.
  Designers shift it down a few degrees when the top gets crowded.
- **Tapes:** speed on the left and altitude on the right as scrolling scales with the current value boxed, heading as a tape across.
- **Energy cue:** a small mark beside the flight path vector, above it when accelerating, below when slowing.
- **Declutter:** modes that strip symbols to the minimum (for landing, for combat); symbology is monochrome, so colour cannot code meaning.
- **Green:** the eye is most sensitive to yellow-green (around 550 nm; the P43 phosphor peaks at 543 nm), so green gives the most
  brightness for the power, and the combiner's coating can reflect only that band and pass the rest of the view. Brightness is turned up
  against sunlit cloud and down for night.
- Sources: https://en.wikipedia.org/wiki/Head-up_display ; https://www.flyingmag.com/how-it-works-head-up-display/ ;
  https://www.aviationtoday.com/2021/01/13/quality-considerations-aviation-head-displays-huds/ ; https://apps.dtic.mil/sti/pdfs/ADA268666.pdf (F-16 pitch ladder study) ;
  https://forum.dcs.world/topic/192705-hud-pitch-ladder

What was taken from it: [14-hud.md](../14-hud.md), "What the research says".
