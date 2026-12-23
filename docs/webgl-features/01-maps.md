# Play in 3D's features, 1: the maps

What the WebGL game, Stargate Galaxy (`/tools/camera`) has, as of 2026-12-21: the map screen and its four levels, as a player sees and uses them.

Read from: web/src/tuner/camera/MapScreen.tsx, mapLevels.ts, PoiIcon.tsx, lightWords.ts, maps/ (Maps.tsx, StarMap.tsx, you.ts, slide.ts, inTheWay.ts,
mapSpeeds.ts), hand.ts (its keys), CameraTrial.tsx (what it opens on), dive.ts; the galaxy level is the 2D game's own map, mounted as it is
(web/src/features/GalaxyMap.tsx, lib/galaxyMap.ts, its filters from features/AddressBook.tsx).

## Opening and shutting it

- **M** opens it, and shuts it again. On a controller, **Menu (Start)** does the same, and **View (Back)** shuts it.
- **Esc** shuts it, with no pause menu. When the map itself has the keyboard (after a click on it), Esc goes back one step first (see each level).
- The hint in the bottom right corner: "Press Esc to exit", or the controller's Back button drawn in place of Esc when a controller was used last.
  Clicking the hint shuts the map too.
- Opening it gives the mouse back (the view stops looking round); shutting it takes the mouse again for looking.
- It opens on the level that fits where the player is:

| Where the player is | Situation | Level it opens on |
|---|---|---|
| On foot | walking | Ground |
| Flying under 100 km over the ground | low | Ground |
| From 100 km up to 30 planet radii | orbit | Planet |
| Farther out | space | Star system |

- Opened from the jumper's nav (the map icon on a body's card), it opens at the Planet level on that body.
- Not sure: seated in the flying jumper, the code reckons the player as not flying, so M seems to open the Ground level there. A "ship" situation is
  planned ("kept for when there are") but never set.

## The level tabs

- Four icons at the top: Ground (hills and a map pin), Planet (a ringed planet), Star system (a star, two orbits, a planet on each), Galaxy (a two-armed
  spiral).
- The level shown has its name written under its icon. The level that fits where the player is has a small dot; its tooltip says "Ground: where you
  are".
- A click on a tab goes to that level at once, any level to any other, except between Planet and Ground (see "Going down and climbing up").
- Inside the deeper maps, picking a planet goes down to the Planet level; a step back up from a body goes to the Star system level; zooming out past the
  whole system goes to the Galaxy level.

## Level 1: Ground ("Round you")

The 3D view itself, raised over the player: the land round them from above, turned as they look.

- **The view**: by default 900 m over the player, looking down 72° (the camera settings "The map": "How high" 100 to 6,000 m, "How steep" 35 to 89°).
  The wheel brings it nearer or farther, 1.25 times a notch, from 150 m to 6,000 m, eased. The height chosen by the wheel stays for the session.
- **Dragging** (left button held) moves the view across the land, the land held under the mouse, up to 40 km from the player.
- **Back over you**: a round button with a crosshair, over the legend in the bottom right corner, shown once the view has been moved more than 5 m. It
  eases the view back over the player. Shutting the map does it too.
- **The player**: an orange dot with a white edge where they stand, fading in as the view rises.
- **On foot one may walk on** while the map is open.
- **Marks on the land**: an icon over each place worth going to, 4 m over its ground. Only the gate for now ("The Stargate": a dark ring, a blue middle,
  nine orange chevrons). A mark off the screen is kept 28 px in from its edge, on the side it lies. A click puts the place on the compass, or takes it
  off (tooltip "The Stargate: on the compass" / "off the compass"); a picked mark is drawn as picked.
- **The panel** (side), titled "Round you", with a "?" telling all of the above:
  - three live figures, every quarter second: **You** (latitude and longitude, two decimals, "12.34° N, 5.67° E"), **Over the sea** (metres, or km past
    1 km), **The view from** ("900 m up");
  - a checkbox **Mark the places** (on by default): shows or hides the marks on the land;
  - the list of places, each its icon and name, as a toggle button (on the compass or off it), and its distance along the ground ("850 m", "4.2 km",
    "12 km").
- **Legend**: a small button in the bottom right corner showing the gate's icon; clicked, it opens a list of each kind of mark with its name: "The
  Stargate", "You". Shown on the Ground and Planet levels.
- **The compass** at the top of the view (on foot, the map shut) shows the place picked, the way to it and how far it is. What is picked and whether
  marks show are kept for the session, not saved.

## Going down and climbing up

- Planet to Ground: the 3D camera dives from where the map draws the planet down to the land over the player, the map fading out over it (1.7 s, the
  fade 0.3 s).
- Ground to Planet: the camera climbs back up (2.4 s), the map fading in over it at the end (0.6 s); the view goes back over the player meanwhile.
- Turned back halfway, it goes back from where the camera is.
- The planet's map is made ready, hidden, 1.2 s after the map opens on the ground, so the climb starts at once.

## Levels 2 and 3: Planet and Star system

One map, drawn in 3D: the star system as its map has it, each body lit by its star, with readable sizes and distances. The Planet level is the same map
framed close on one body, filling the view; the Star system level shows the whole system. Going from one to the other is one camera movement.

**The mouse**
- Drag (left button): turns the view round what it looks at. Right or middle button held, or Shift: slides the view, what was under the pointer staying
  under it. Two fingers: pinch to zoom.
- Wheel: nearer or farther (Ctrl: faster). Rolling in over a body under the pointer, with nothing picked, picks it. Zooming far out from a picked body
  goes up to what it goes round. Zooming out past the whole system goes up to the Galaxy level.
- Click on a body: picks it (the camera flies to it). Click on empty space with one picked: back to the whole system. The pointer becomes a hand over a
  body.

**The keys** (once the map has the keyboard)
- Left and right arrows: the previous or next body among its siblings (nothing picked: the gate's world).
- Up arrow: up to what it goes round, then the whole system. Down arrow: to its first moon (nothing picked: the gate's world).
- Home: the whole system. + or =: nearer. -: farther.
- Space: stops the map's clock, or lets it run. N: back to now.
- Esc: up one step; at the whole system of another world's system, up to the Galaxy; else shuts the map.

**What it shows**
- Every body: stars, planets, moons, rings. The gate's world shows its real ground. Its system's other rocky planets show their own made grounds,
  asked for once drawn 6 px wide or more (they come in as they are made).
- **Names** beside the bodies, placed so they never overlap: always the one picked, the one under the pointer and the gate's world (styled apart); on
  a big enough map, the planets too, and moons of a body drawn big or picked.
- At the Planet level, sister moons in front of the body framed fade away while they cover it, back as they part.
- **You**: the player's orange dot where they are in the system, out in space too. Near a body it is drawn among its moons as the map spreads them; at
  true scale, where it is. Off the view, it is kept 16 px in from the edge with an arrow the way it lies; behind a body, dimmed. Its tooltip "You: in the
  pull of (body)". A click on it goes to the Ground level.
- **In the pull of (body)**: a line naming the body whose pull holds the player, with a "?".
- **On the gate's world's ball** (Planet level, once drawn 14 px wide or more): the gate's icon and the player's dot where they are on it, on the side
  facing the view only. The gate's icon toggles the compass, as on the ground; the player's dot goes to the Ground level. Framed on the gate's world,
  the camera turns to face where the player is.
- **The jumper's target**: a diamond round its body (as on the windshield), kept at the view's edge with an arrow when off it.

**The tools** (buttons over the map)
- **Bodies**: opens the list of every body, nested under what it goes round (the stars, the planets from the star out; the moons of the one picked and
  of the gate's world opened), each with its colour dot, name and short kind; the gate's world says "here" ("the gate" in another system); the
  jumper's target has a mark on its row. A click picks it.
- **Whole system**: shown when a body is picked.
- **Habitable zone** (toggle): where water could be liquid, drawn round the star.
- **True scale** (toggle): distances and sizes as they really are (a body never smaller than a dot), eased over a second.
- **Set destination / Destination set**: only when looking at another world's system (come down into from the Galaxy): lights its address on the DHD,
  or clears it.
- No Close or Enlarge button here, and no button up to the galaxy: the tabs and Esc do that.

**The map's clock**: the bodies move as they do in life, the planets going round at real speed.
- Buttons: slower then backwards; stop / let it run; faster. Speeds each way: 1 min, 10 min, 1 h, 6 h, 1 day, 10 days, 100 days, 1 year, 10 years, 100
  years a second, the fastest cut to the slowest planet going round in some 4 s.
- It reads "The scene's moment" while it follows the 3D world's clock; else how far from now ("in 3 days", a date) and the speed ("1 h a second",
  "Back 10 years a second"). **Now** brings it back.

**A body's card** (a body picked), at the side:
- Its name, and its kind ("You are here." before it on the gate's world; "The gate is here." in another system).
- **Set target / Target** (a crosshair icon): sets the body as the jumper's target, or lets it go; the cockpit's nav follows at once.
- A close button: "‹ (parent)" back to what it goes round, or "×" back to the whole system.
- Its figures, as they apply. For a star: Class, Its surface, Size, Mass, Light, Age, Turns in, Round its twin. For a planet or moon: At the gate
  (its hour and season, on the gate's world), From its star (or From (its planet), km), Its year or Goes round in, Its day or Turns in (real-life
  lengths), Size, Mass, Gravity, Warmth (or At its cloud tops), Air, Rings, Moons, People; and From the gate ("… now"), In the gate's sky (where it is,
  when it rises or sets), Now (in its planet's shadow), Nearest the gate, Next hides the sun, Next full.
- Distances across the system in km up to 5 light-seconds, then light-seconds ("195 ls"), then light-years from a tenth of one ("4.24 ly"); no AU.
- Its moons as buttons, each picks it.
- On the gate's world's card, in its own system: the places list of the Ground level (icon, name, distance; a click toggles the compass).

## Level 4: Galaxy

The 2D game's galaxy map, in the same canvas: the star systems of the address book only, each where its address puts it.

**What it shows**
- Each system a point in its star's colour. Your own system has the gate's mark; the destination two orange rings; the one picked a ring; the one under
  the pointer a fainter ring.
- **Routes**: an arc over the galaxy from your system to the destination (orange, glowing), and to the one picked (pale; fainter if it can't be
  dialled). A stem drops from each of these systems to the galaxy's plane, with a small cross where it meets it.
- **Names**, placed without overlap, in order: under the pointer, picked, destination, yours, favourites, Earth, the rest; those that can't be dialled
  greyed.
- A **scale bar** in light-years.

**The mouse and keys**
- Drag: turns it. Right button or Shift: moves it. Wheel: nearer or farther, what is under the pointer staying there (Ctrl: faster); zooming in under
  700 ly of a system pointed at or picked goes down into it. Two fingers: pinch.
- Click: picks a system; on empty space, unpicks. Double click: down into it.
- Arrows: to the next system that way on the screen. Enter: into the one picked. Home: the whole galaxy. + or =: nearer. -: farther. Esc: unpicks,
  else shuts the map.

**The tools**
- **Systems**: the list, with a search box ("Search a system or an address", by name or glyphs; Enter picks the first found, Esc empties it) and the
  address book's filter chips: One-way, Unreachable, Players', Canon, Found (if any hidden world exists), and a star for favourites only. The filters are the address
  book's own: changing one changes both. Each row: colour dot, name, and "here", "destination" or its distance in ly. "No system matches." when empty.
- **Here**: flies to your system. **Whole galaxy**: the whole of it. **Close**: shuts the map.

**A system's card** (one picked)
- Its name and kind: "You are here", "A world of the series", "A hidden world you found", "A player's planet".
- A star to bookmark it (☆/★), and × back to every system.
- **Set destination / Destination set** (disabled if your point of origin is in its address), **Star system** (down into it), **To the DHD** (once set:
  shuts the map, its symbols lit on the DHD).
- Its description if it has one; its **Address** in glyphs; Distance (ly), Gate (gone) or Route (one-way, none from here), World (biome, season or
  look, °C at the gate), There now (hour, weather), People, Star or Stars and Companion, Planets ("8, with 5 big moons").

**Going into a system and out**: one continuous movement, the system's point growing into its star; the list and card get out of the way meanwhile.
Out again (Esc at its whole system, zooming out, or the Galaxy tab), it rises from where the system's map left it.

## What is kept

- For the session: the places marked or not, the place on the compass, the Ground view's height.
- While the map stays open: the galaxy's view, what was picked there and the search, while one visits a system.
- Shut, it forgets the rest: the next opening starts on the level that fits, the deeper maps on the whole system or the gate's world, the clock on
  now. Nothing is saved in the browser by the map itself (the galaxy's filters are the address book's).

## Not settled by the code

- Which level M opens seated in a flying jumper (see above).
- Whether Esc steps back inside the deeper maps or shuts at once depends on whether the map has the keyboard (it gets it from a click on it).
- No controller control inside the map beyond opening and shutting it was found.
