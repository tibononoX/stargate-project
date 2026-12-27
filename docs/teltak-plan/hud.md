# The Tel'tak's HUD: its mockup

**Asked**, the owner, 2026-12-27: "I want you to start doing mockups of the TelTak's hud / It needs to look different than the Jumper's hud, maybe different layout too, but overall same functionalities (same bindings when
applicable etc) [...] Only mock ups for now"; then, having seen it: "I really like what you just did, what if the tablet and wings versions becomes an option in its menu for the tel'tak? [...] Keep working on it, improve it a bit". **Nothing of it is in the game**: it waits for the owner's choice, then for the ship to fly ([the plan](../TELTAK_PLAN.md#the-phases), T6 and T7).

**To try it**: open [`hud/mockup.html`](hud/mockup.html) in Chrome or Edge; its "?" lists the keys, the jumper's own. It flies over the land of [the jumper's mockup](../rust-plan/16-flying-better/06-the-displays.md), round a world, and hovers.

## What it is

One thing in place of the jumper's lines along the rim: **a tablet of light**, low before the pilot, over the desk. Gold, dark red, ivory and coral; cut corners, chevrons, a pyramid; its pictures are wire on black.

| | The jumper | The Tel'tak |
|---|---|---|
| At rest | a rail along the glass's rim, two tabs on its sill | a band over the desk: how fast and the throttle on the left, the mode and where one is in the middle, how high on the right; the glass free ([picture](hud/pictures/rest.jpg)) |
| The displays | three places on the glass, two out at most | the band's plates part on one black screen or two, side by side ([two](hud/pictures/two.jpg), [a place's details](hud/pictures/details.jpg)) |
| Where to go | on the left, its details on the right | the left screen, its details the other; the same nested list, lists and options |
| The ship | on the right | [a wire Tel'tak](hud/pictures/ship.jpg), of our own model's curves: engine, lights, hatch (asked twice out of a hover); its wings slide by themselves |
| Reference Body | over the sill | a screen: the land ahead, the ground under it, the world and one's way round it ([picture](hud/pictures/around.jpg)); up by itself, low, in a hover ([picture](hud/pictures/hover.jpg)) and in orbit ([picture](hud/pictures/orbit.jpg)) |
| Pitch and horizon | a ladder over where it goes | two brackets, a rung every 5° along their inner edges where it truly is, heading and pitch over them, the horizon between |
| The place picked | brackets and one arrow at the edge | brackets; its name and how far either side of the pyramid; out of view, three chevrons that run towards it |
| H held | a ring | its hatch's four leaves: the one pushed to slides out ([picture](hud/pictures/ring.jpg)) |
| What is wrong | its icon at its display | red plates by the pyramid, the most pressing on the right ([picture](hud/pictures/warned.jpg)) |
| Speed, in space | bars, the floor of a tunnel | the same, notched as chevrons |

**Two layouts, by an option**: "Screens", first in its list of options, *centre* or *sides*, changed at once and remembered. *Centre*, as in the show: both screens over the middle of the console, before the lower glass while they are out.
*Sides*: one at either end of the band, at its own height, under the glass: both windows stay free ([picture](hud/pictures/two-wings.jpg)). The screens are the same, drawn once; only where they stand differs, so it costs little to keep up.

## What is not settled

- The cockpit behind it is the new one, by its real places (Game - 3D design's, 2026-12-27, not merged yet), in plain faces till its picture is laid in.
- **Where the pilot's eye is**: [0.34, 0.52, 5.20] in the ship's pictures' unit, tried against five others: straight behind the seat's middle (0.47 across) the wall takes the left of the view and the post leans over the right; 17 cm nearer the
  middle, 1.48 m over the deck, its own pane is straight ahead, the other beside it. For T6.
- Samples, not the game's: the names, the ground under a hover, the "Outside HUD" (told as an option, not drawn).
- Not proposed: the cloak and the rings, which the show's ship has and the game's does not.

## Its files

`hud/mockup/`: `hand.js` (its plates, chevrons, signs, words, its wire in depth), `ship.js` (the ship as wire), `places.js` (what it tells of), `tablet.js` (the HUD), `cockpit.js` (the cockpit, laid by its real places); the land and the flight are `docs/rust-plan/16-flying-better/displays/mockup`'s.
