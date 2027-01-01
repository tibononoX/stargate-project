# The Tel'tak's HUD: its mockup

**Asked**, the owner, 2026-12-27: "I want you to start doing mockups of the TelTak's hud / It needs to look different than the Jumper's hud, maybe different layout too, but overall same functionalities (same bindings when
applicable etc) [...] Only mock ups for now"; then, having seen it: "I really like what you just did, what if the tablet and wings versions becomes an option in its menu for the tel'tak? [...] Keep working on it, improve it a bit"; then: "Can you make
it physsically IN the ship, like in the show? Not just an overlay fixed on the screen no matter where you look?". The game's own is made after it, since 2026-12-28 ([its page](../../rust/docs/systems/the-teltaks-hud.md); [the plan](../TELTAK_PLAN.md#the-phases), T7).

**To try it**: open [`hud/mockup.html`](hud/mockup.html) in Chrome or Edge; its "?" lists the keys, the jumper's own. It flies over the land of [the jumper's mockup](../rust-plan/16-flying-better/06-the-displays.md), round a world, and hovers.

## What it is

One thing in place of the jumper's lines along the rim: **a tablet of light**, low before the pilot, over the desk. Gold, dark red, ivory and coral; cut corners, chevrons, a pyramid; its pictures are wire on black.

| | The jumper | The Tel'tak |
|---|---|---|
| At rest | a rail along the glass's rim, two tabs on its sill | a band over the desk: how fast and the throttle on the left, the mode and where one is in the middle, how high on the right; the glass free ([picture](hud/pictures/rest.jpg)) |
| The displays | three places on the glass, two out at most | the band's plates part on one black screen or two, side by side ([two](hud/pictures/two.jpg), [a place's details](hud/pictures/details.jpg)) |
| Where to go | on the left, its details on the right | the left screen, its details the other; the same nested list and filter; away while the ship's is out |
| The ship | on the right, three pages: status, systems (their map on the left), settings | the same pages, the systems on both screens; [a wire Tel'tak](hud/pictures/ship.jpg), of our own model's curves: engine, lights, hatch (asked twice out of a hover); its wings slide by themselves |
| Reference Body | over the sill | a screen: the land ahead, the ground under it, the world and one's way round it ([picture](hud/pictures/around.jpg)); up by itself, low, in a hover ([picture](hud/pictures/hover.jpg)) and in orbit ([picture](hud/pictures/orbit.jpg)) |
| Pitch and horizon | a ladder over where it goes | two brackets, a rung every 5° along their inner edges where it truly is, heading and pitch over them, the horizon between |
| The place picked | brackets and one arrow at the edge | brackets; its name and how far either side of the pyramid; out of view, three chevrons that run towards it |
| H held | a ring | its hatch's four leaves: the one pushed to slides out ([picture](hud/pictures/ring.jpg)) |
| What is wrong | its icon at its display | red plates by the pyramid, the most pressing on the right ([picture](hud/pictures/warned.jpg)) |
| Speed, in space | bars, the floor of a tunnel | the same, notched as chevrons |

**It stands in the ship.** One looks round, or gets up, and it stays where it is: hidden by a seat's back, seen from the other seat or from behind, its light on the console, the grips and the frames ([looking aside](hud/pictures/looking-aside.jpg), [from behind the seats](hud/pictures/from-behind.jpg)). Three things, each at its own depth:

- *The sheet of light*: the band, its screens, H's leaves, 0.45 m before the pilot's eye (0.54 until 2026-12-28, the owner: "the tel'tak hud clips into the hull": a frame of the windshield cut its outer end), square to where they look when they look ahead; its ends bend in towards them, more with the screens at the sides. Thrown from the slit in the console's shelf.
- *On the glass*: the brackets, the horizon, the aim, the speed's bars, the chevrons: at the ship's way ahead, so behind the post and the frames.
- *Out there*: names, bodies' ways round: where they are, through the panes alone.

In the show it stands on the console, between the two seats, as wide as the glass. Ours stands over the console's near edge, before the seat one is in: in the middle it would hide where one flies, and its words would be smaller.
For the game: a picture of the HUD drawn apart (as the consoles' are), laid on a bent sheet of the cabin's own scene, in its depth; what is on the glass, as the jumper's.

**Two layouts, by an option**: "Screens", first in its list of options, *centre* or *sides*, changed at once and remembered. *Centre*, as in the show: both screens over the middle of the console, before the lower glass while they are out.
*Sides*: one at either end of the band, at its own height, under the glass: both windows stay free ([picture](hud/pictures/two-wings.jpg)). The screens are the same, drawn once; only where they stand differs, so it costs little to keep up.

## What is not settled

- The cockpit is the game's own model (Game - 3D design's, 2026-12-27, not merged yet), its shapes and colours written out by numbers (`hud/mockup/shape.js`); its surfaces and its light are the mockup's, plainer than the game's.
- **The seats and the balls** (the owner, 2026-12-27, over a picture of the mockup: "Seat needs to be closer to the windshields, and there's only one red ball per seat, in the middle, coming out of the dashboard"): in the mockup the seats stand 42 cm further
  fore, at z 5.84 in the ship's pictures' unit; before the middle of each, one ball 19 cm across, on a short arm out of the console's face, held by dark bands as in S05E17, 30:08 ([picture](hud/pictures/seats-and-balls.jpg)). In the game: with Game - 3D design.
- **The view from the seat** (the owner, 2026-12-27, with a picture of the mockup looked up in: "Default view "pitch" should be closer to this, and also camera even closer to the windshield, and slightly lower FOV"): level with the ship's nose (half a degree over it;
  it was 9.6 degrees down, as in the jumper), the eye at [-0.34, 0.46, 5.76] in the ship's pictures' unit (starboard: "pilot seat is on the right side, copilot is on the left side", the owner, the same day), 26 cm further fore than before, 1.40 m over the deck, 17 cm nearer the ship's middle than the seat's; 53 degrees from top to bottom in place of 58.
  Settled: of the game's own picture from there (the Model Viewer's "From its pilot's seat"), the owner: "That's the viewpoint we'll have in the game".
  The way ahead is so in the middle of the view: the screens are a row shorter to stay under it. In the game one's field of view is a setting: this would be the Tel'tak's seat's own share of it. The seat, 46 cm high now, wants to be some 15 cm higher for it. For T6, with Game - 3D design.
- Samples, not the game's: the names, the ground under a hover, the "Outside HUD" (told as an option, not drawn).
- Not proposed: the cloak and the rings, which the show's ship has and the game's does not.

## Its files

`hud/mockup/`: `hand.js` (its plates, chevrons, signs, words, its wire in depth), `ship.js` (the ship as wire), `places.js` (what it tells of), `tablet.js` (the HUD), `shape.js` (the cockpit's model), `cockpit.js` (it drawn, the eye, the sheet of light); the land and the flight are `docs/rust-plan/16-flying-better/displays/mockup`'s.
