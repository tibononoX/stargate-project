# Its nav: picking a destination and steering for it (the plan, 2026-12-14)

The owner: "Work on a "Nav menu" inside the jumper to select destinations. It should be clickable by Holding F like the DHD address book, but the menu needs
to be integrated in the jumper like the Hud. It'll list everything in the system including the moons, with body nested under their parents etc. Clicking
on one will bring up the planet's information in a hud on the windshield's side, same styling, with an option to set target destination (an Icon).
Setting target will mark the destination on a projected, collimated HUD like Elite dangerous does (so only the glass can display it) so the player can see
where the destination is and steer towwards it".

What it builds on:
- the HUD on the dashboard ([11-flown.md](11-flown.md)): a pane of light in the jumper's own frame, its picture drawn with canvas 2D, in the show's style
  (glHudPane.ts, hudPicture.ts);
- the interaction key held, a mouse over the view (dhdHand.ts, cursor.ts), what of the page is under it pressed (onPage.ts), as the address book is used;
- the star system as its map has it (shared bodies.ts), each body's card (lib/starMapCards.ts `bodyCard`, read, not changed: the 2D game's), and which
  body the eye is in the pull of (space.ts, heavens.ts ids, maps/you.ts).

## Phase 1: the nav and its card (done, 2026-12-14: navList.ts, navPicture.ts, glNavPane.ts; tested, not yet seen lit in the browser)
- **The nav**: a pane of light standing in the middle of the dashboard, between the two pilots' HUDs, leaning to face them, in the HUD's style: every body
  of the system, each under what it goes round (stars, then each planet with its moons under it, the gate's world under its giant), indented; the body
  whose pull holds the jumper marked, the target marked. On while the jumper is powered, coming on with it, as the HUD.
- **Used**: seated in a pilot's seat, the interaction key held, the mouse appears (as for the address book), the view held still and the jumper's stick
  let go meanwhile; over the nav, a row is lit, a click picks it, the wheel scrolls the list.
- **Its card**: the body picked, its facts (`bodyCard`) on a second pane at the windshield's side, by the seat one sits in, in the same style; on it an icon
  to set it as the target, or to let the target go.
- Tests: the list's order and nesting from real systems; a point of the view to a row of a pane and back; the card's figures; the wiring read as text.

## Phase 2: the target on the windshield (done, 2026-12-14: navMark.ts, glNavMark.ts; tested, not yet seen lit in the browser)
- Its mark collimated, as Elite Dangerous's: drawn where the way to it from the eye crosses the windshield's glass, nowhere else, so it lies on the target
  as one looks, wherever one's head is; its name and how far it is beside it.
- Off the glass: on the glass's edge, an arrow the way to turn.
- Seen lit (2026-12-14): the glass wraps round far past the view (some 60 to 90 degrees to either side of a seat, 50 up), so an arrow by its edge
  stood out of the view. Now the mark shows only while it is in the view as well as on the glass; else its arrow stands on the glass out from the
  view's middle towards it, 0.45 of the view's half (navMark.ts `ARROW_AT`; at 0.7 a target below put it on the HUD), so it is always where
  one looks; none while one looks at no glass. Its picture laid with its left at the pane's port side, as the pilot sees it: at first it read mirrored.
- Tests: the mark where the target is seen through the glass, none past its frame; the arrow's way.
- Made so: the pane is flat (its face is), so the mark is where the line from the pilot's eyes (as drawn, his head's shove with it) along the target's way
  meets its plane (navMark.ts `markOf`); a picture laid there, as wide to the eye wherever it is (0.14 of the view's half, navMark.ts `MARK_SHARE`: at a fixed 3.4 degrees its words were some 5 px high in a wide view), each pixel off
  the glass's outline discarded, behind what of the cockpit is nearer. The target found among the sky's bodies by its map id (heavens.ts gives the moons
  and other suns theirs), the moons where the sky draws them; its distance to its surface; how long, by how fast it closed in the last half second.

## Phase 3: kept as one goes (done, 2026-12-14: tested, not yet seen lit in the browser)
- The target kept as the jumper is handed to another planet's page ([12-between-planets.md](12-between-planets.md) phase 3), and on the system map.
- How far, and at the speed it goes how long, on the HUD.
- Made so: its picked body and its target handed with the jumper (CameraTrial.tsx JumperHanded `nav`), taken from the page it leaves each beat till
  it goes over; its name, how far and how long on its HUD in any view, in the raised middle of its frame over its panels (hudPicture.ts `heading`); on
  the star system map an amber diamond round its body, kept on the room's edge with an arrow when off it (maps/StarMap.tsx `targetAt`).

## Then: used by looking at it (2026-12-14)
- The owner: "Merge the Hold LALT and Hold F in cockpit function, holding Alt should make you pan the view so you can select the menus by looking at it
  instead of having to use the mouse". The look key held (binds.ts `look`, Left Alt), the mouse turns his head as before; what the middle of the view rests
  on in the nav is lit, a left click (hand.ts `clicked`, counted while the view holds the mouse) or the interaction key picks it, the wheel scrolls the
  list under it. The interaction key held no longer brings the mouse in the cockpit (dhdHand.ts `panes` gone).

## Then: one pane, split (2026-12-14)
- The owner, with a sketch: "Split the middle panel, move the target info panel on its right side and put two buttons under it: Set Target (Sets
  destination) and Map (opens the system map on that body) Leave them as icons", "Get rid of the left side panel for now". One pane between the HUDs,
  0.58 m wide (glNavPane.ts `NAV_PANE`, short of their inner edges), its text as big as before: the list on its left, the picked body's card on its right,
  and under that a crosshair (set as the target, or let it go) and an orbit (the star system map opened on that body, at its planet's level: Maps.tsx
  `body`) (navPicture.ts `SET_ICON`, `MAP_ICON`). No card by the seat any more. The sketch's third icon, "SG", not named: left out.

## Then: the target from the star system map (2026-12-14)
- The owner: "make the target destination showed in the starmap too, and add a set target button in the starmap bod's info panel as well, synched
  with the cockpit". On the map the target's body keeps its amber diamond, and its row of the list is marked with one; a body's card has a button,
  its crosshair and "Set target" (amber, "Target", once it is), setting it or letting it go (maps/StarMap.tsx `onTarget`). The page takes it at the
  nav's next beat (CameraTrial.tsx `navTargetAsk`), and the map reads the nav's target each time it is looked at: set in either, both show it.
## Then: how far, the gate, a double click (2026-12-15)
- The owner: "The items in the nav panel should also show their distance in sl/ls/km and double clicking on an item should set is as destination. POIs like the
  stargate should also appear, nested under their planet". Each row says how far it is (navMark.ts `farTo`, twice a second): to the ground under the jumper for
  the world it is at, to its radius for another. The gate has a row under its world (navList.ts `GATE_ROW`, the first of its places): a target where it stands
  while one is on its world, its world from anywhere else. Clicked twice within 0.45 s (`NAV_TWICE`), a row is the target. Seen in the Dev app.
- The target's world is made ahead as soon as it is set, its land with it (systemWorlds.ts `aimed`).
