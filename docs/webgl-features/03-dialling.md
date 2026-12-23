# Play in 3D's features, 3: the address book and dialling

What the WebGL game, Stargate Galaxy (`/tools/camera`) does, as of 2026-12-21: the DHD used by hand, the address book, the gate's dialling, the trip and its failures.

Read from: web/src/features/AddressBook.tsx, addressBook.css; web/src/lib/state.ts (address book, DHD lights); web/src/tuner/camera/dhdUse.ts, dhdHand.ts,
cursor.ts, useDialling.ts, gates.ts, voyage.ts, CameraTrial.tsx; web/src/tuner/dialler.ts; packages/shared/src/gate.ts, timings.ts; lib/wormhole/trip.ts.

## In short

- Dialling happens on the page alone: nothing is sent to the server, and no other player sees or hears it. There is no multiplayer part to dialling in 3D yet.
- The address book lists the canon worlds of the series only (with the world one is on). Players' planets are not in it.
- Every world's gate dials with its DHD (no Earth-style computer dialling in 3D), and no gate has an iris.
- The 2D game's DHD panel, its SGC display and its gate alerts (deadly world warnings) are not shown in 3D.

## The keys

| Key (default) | Controller | Name in Options > Game | What it does |
|---|---|---|---|
| F | X | Interaction key | Uses the DHD one stands at; held, brings a mouse |
| H | RB | Address book key | Opens and shuts the address book, anywhere |
| Esc | | | Leaves the view over the dial; in the search field, empties it and leaves it |

- Both keys can be changed in Options > Game ("Interaction key", "Address book key"): click, then press the new key; Esc keeps the old one. Only letters, digits
  and a few signs, never one already used (W, A, S, D, C, V, M, G, the flashlight key, the walking keys). Kept in this browser.
- Key names shown on screen follow the player's keyboard layout where the browser tells it (Chrome, Edge).

## The DHD by hand

### Reaching it
- Within 2.5 m of the DHD one is "beside" it; "within reach" is a smaller zone round its keys. Only symbols within reach can be pressed: else the middle of
  the view says "Too far to reach its symbols." for 2 s.
- Control hints show in the view's bottom right corner, only the one that applies now, written "Press F …" or "Hold F …" (the controller's button in place of
  the key when a controller was used last).

### Through his eyes (the default view)
- Within reach, a dot marks the middle of the view. What is under it is lit for pressing: a hand and the symbol's name beside it (the name after the dot
  rests 0.35 s). Only symbols that can be pressed now get the hand.
- Hints, by what the dot is on:
  - a symbol: "Press F to press the symbol";
  - the red button, the gate shut and nothing pressed: "Press F for the address book";
  - the red button otherwise: "Press F to press the red button";
  - nothing: "Hold F for the mouse".
- A tap of F (shorter than 0.22 s) presses what the dot was on as the key went down. The pressed key is seen going down for 0.13 s.
- Tapping F on the red button while the DHD is wholly idle (gate shut, no symbol pressed) opens the address book with the mouse already there (see below).
- The camera never goes over the dial in this view.

### Holding F (any view)
- Held past 0.22 s, a mouse cursor appears where one is. The view follows the cursor a little (28 % of the way to it, eased over 0.5 s), sticky, not rigid,
  in the manner of Star Citizen; the cursor stays on what it points at as the view turns.
- A click presses the symbol or red button under the cursor; A, Space or the controller's A also press there. A stick or the arrow keys move the cursor at
  700 px a second.
- With the address book open, the view stays still while F is held: the cursor moves alone, for the book.
- Letting go of F hides the cursor and gives the mouse back to looking round.

### From behind him (third person)
- Hint: "Press F to use the DHD". A tap within reach brings the camera over the dial in 0.75 s: from a little to its side, the gate seen beyond it, four of
  its chevrons in view.
- The mouse is free there: click the symbols and the red button. The address book opens by itself on the dial's left (not in windows narrower than 650 px).
- A "Back F" button (tooltip "Back (F, or Esc)") stands in the corner. One leaves the dial by F again, Esc, that button, walking away (once the walking keys
  were let go after arriving), opening the map, the free camera, or changing view.

### What is lit on the DHD
- A dialled symbol: a thin copper line round its key's edge, its symbol pale and warm.
- The next symbol of the address picked in the book: the same light in blue.
- The red button: dark; glowing low once the address has locked, waiting to be pressed (blue, as "next", when an address was picked); lit red-orange round a
  yellow heart from its press until the gate has closed.
- Symbols that can't be pressed now (already dialled, or the gate busy) get no hand under the cursor and do nothing.
- Each gate's point of origin is its own symbol, drawn from its address, and stands on its DHD among the others.

## The address book

### Opening it
| How | Where it shows | Mouse | Closes when |
|---|---|---|---|
| H, anywhere (on foot or flying) | Left of the DHD's dial | Hold F to use it | H again, its Close button, or an address picked |
| Over the dial (third person) | Same place | Free | Leaving the dial, or an address picked |
| F on the idle red button (first person) | Same place | There at once | Going out of the DHD's reach, H, Close, or an address picked |

- Its place: on the left of the view, from 30 % of its height down to the dial's foot, 210 to 1,100 px wide by the room left of the dial. It stays in the
  same place whichever way it was opened. In a window narrower than 650 px it sits over the view instead, 8 px from the left, up to 300 px wide, 60 % of the
  view's height.
- A line over it says "Hold F to use it" (opened by H) or "Pick an address" (opened at the DHD), with a "Close H" button (tooltip "Close the address book
  (H)"). Not shown while over the dial.
- The pause menu hides it while open. Picking an address always closes it.

### What it shows, top to bottom
- **Title**: "Address book" and the count: "12 addresses", or "3 of 12 addresses" while searching (the world one is on counted). The count hides in a
  narrow book.
- **Search**: a field, placeholder "Planet or address", 60 characters at most. It matches a planet's name without case or accents ("eden" finds "Éden"), or
  an address glyph for glyph as typed (glyph letters are case-sensitive). Esc empties it.
- **Filters** (chips, on or off):
  - "One-way" (orange): addresses one can go to but not come back from. Tooltip: "One-way addresses. Their point of origin is also in your current
    planet's address: you can travel to them, but not come back." On by default.
  - "Unreachable" (red): addresses that can't be dialled from here. Tooltip: "Unreachable addresses. Your point of origin is also in their address: you
    can't travel to them." Off by default.
  - "Found": hidden worlds one has been to; shown only when there are some (not sure it can ever show in 3D's canon-only list).
  - A star chip, "Favourites only": only the bookmarked addresses. Off by default.
  - The 2D game's "Players'" and "Canon" chips are not shown in 3D.
- **You are here**: the current world, pinned at the top: "You are here", its name, its address in glyphs, "Point of origin" with its own sign, and its
  star. It can't be picked.
- **The list**: bookmarked addresses first under "Favourites", then "All the others" (that heading only when there are favourites); each group sorted by
  name, A to Z, case ignored. No other sort.
- **Each address**: a card with the name, then the six glyphs, coloured by kind: green (two-way), orange with an "One-way" tag, red and faded with an
  "Unreachable" tag. A world whose gate is gone has its name struck through and a "Gate gone" tag; once picked, the reason shows under it in italics.
- **Tooltips** on a card: its name, then "Click to light its sequence on the DHD" (two-way), "One-way. … Click to light its sequence on the DHD.", or
  "Unreachable. …"; for a gone gate "Its gate is gone: dialling it fails." and why; the world's short description if it has one. The picked one says
  "Lit on the DHD: click again to clear it".
- **Empty list**: "No planet or address matches “…”." while searching; "No bookmarked address: click the star of an address to bookmark it." with
  Favourites only; else "No other address."
- Hovering a card (with the mouse or the drawn cursor) lightens it; the picked card has a blue border and glow, its glyphs pale blue.

### Using it
- **Pick**: click a card. Its whole sequence (six glyphs and this gate's point of origin) is "lit": the DHD shows its next symbol in blue. The book closes.
  Clicking the picked card again clears it. Unreachable cards can be picked too.
- **Bookmark**: the star at a card's top right (☆ / ★), also on "You are here". Tooltips "Bookmark this address" and "Bookmarked: click to remove it from
  your favourites".
- **No editing**: one can't add, name, rename or remove addresses; the list is the game's canon worlds.
- **Remembered** in this browser for this site, whatever the account, and shared with the 2D game: the bookmarks (up to 500, by planet) and the filters. The
  keys too. Not remembered: the picked address, the search, whether the book was open.
- If the list can't be loaded, the middle of the view says "The address book did not come: no gate to dial."

## Dialling

### By hand
1. Press six symbols, then the point of origin. Each press plays that chevron's DHD sound; 0.3 s later its chevron lights on the gate, with its own sound.
   The ring does not turn (DHD dialling).
2. A symbol already dialled can't be pressed again. Pressing a symbol other than the blue one clears the picked address (the press still counts).
3. On the seventh symbol the address is checked at once:
   - accepted: the lock sound 0.8 s later, the top chevron lit, the red button glowing;
   - refused: see "Failures".
4. Press the red button: it lights, the DHD's open sound, then the gate's own 0.38 s after. The wormhole forms (1.61 s), its kawoosh bursts out and is drawn
   back in (2.36 s more): about 4 s in all. The middle of the view says "The gate opens to Abydos." (the world's name).
5. The picked address goes out as the gate begins to open.

- The red button pressed before the seventh symbol gives up the dialling (see "Failures").
- Nobody can step in while it opens; anyone the kawoosh reaches dies: "The kawoosh caught you. Only your boots would be left.", with the death sound, and
  is put back some 13 m in front of the gate.

### Time limits
| What | Limit | Then |
|---|---|---|
| No new symbol while dialling | 30 s after the last press | The dialling fails and the gate resets |
| Locked, red button not pressed | 15 s | Fails and resets |
| A wormhole one opened | 38 min | Shuts by itself |
| The gate one arrives by | 6 s after one is out of it | Shut by the far side |

### The open gate
- The event horizon shines on the DHD and the land round it. Touching it makes ripples where one touches.
- The red button again shuts it: its closing sound, 2.92 s to go dark, the chevrons go out, then the gate is at rest.

### Walking through
- Into the front of a gate one opened, to another world: the screen goes white at the touch (45 % at once, all white within 0.06 s), the wormhole sound,
  then the tunnel, drawn over the whole window while the next world loads: a tube of blue cloud with bands of light, the stars closing to a slit partway, a
  band of cloud above and below, white at the end. 10 to 15 s, longer if the world isn't ready (it waits up to 60 s without word from it).
- One comes out of the gate there as far to the side as one went in, half in its horizon, and steps forward alone till some 1.1 m in front of it (1.2 s at
  most; any move ends it at once). That gate stays open behind for 6 s, then shuts. View, settings and flashlight are kept.
- To a gate of the same world (same seed): darkness for 0.28 s, then one steps out of the same gate facing it, the dark fading over 0.6 s.

### Incoming wormholes
- The only incoming wormhole is the one one arrives by. Its red button does nothing; it shuts itself.
- Walking into it: "A wormhole only goes one way. Nobody comes back from the wrong end of it." The screen darkens, one is put back 13 m in front.
- Into any open gate's back: "You went into the event horizon from behind. Nobody comes back from that." Same result.

## Failures

| Case | What is said (middle of the view, 6 s) |
|---|---|
| Seventh symbol isn't this gate's point of origin | "An address ends with the point of origin of the gate you dial from. Its red button clears the symbols." |
| No world at that address | "No gate answers at that address. Its red button clears the symbols." |
| The world's gate is gone | "<World>'s gate is gone: <its reason>" (or "it leads nowhere now.") |

- A refused lock makes no sound (as the old app). The gate waits, its chevrons still lit, the symbols still lit on the DHD.
- The red button then (or the 30 s limit) plays the fail sound; 1.2 s later the chevrons go out with their end sound and the gate is at rest.
- The red button pressed mid-dialling does the same at once.
- A busy destination can't happen in 3D: no other gate dials. Deadly-world warnings don't exist in 3D.

### What happens to the picked address
- Cleared when the gate starts to open, and when the gate comes back to rest after any failure, a give-up, a time limit or a closing.
- Not cleared by the refusal itself: after a refused seventh symbol it stays picked until the red button (or the 30 s limit) brings the gate back to rest.
- Cleared at once by pressing a symbol that isn't the next one of it, or by clicking its card again.

## Other ways to dial
- The debug panel's button "Dial the gate" (gate at rest) / "Close the gate": dials the picked address, else the first two-way gate of the book whose gate
  isn't gone, pressing a symbol every 0.7 s and the red button 0.9 s after the lock. Pressed again, it gives up or shuts.
- The page address `?dial` does the same as the game opens.
