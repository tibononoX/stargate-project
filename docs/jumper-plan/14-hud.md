# The jumper's HUD, made anew: the brainstorm and the owner's pick (2026-12-21, second round 2026-12-22)

Asked through the optimisation session: the owner wants "a better UI and a HUD better built into the Jumper itself", seen first as examples. This holds what is
there now, what the show, the games and the research on HUDs say, the first round of five directions, the owner's answers, the direction they picked, and its second
round after their word on it, drawn over pictures of the game. **Nothing is built**: the pick waits for its plan and its phases, in the Rust game (its phase 8, the screens, has the HUD left to do).

| Part | What it holds | Lines |
|---|---|---|
| [14-hud/01-the-show-and-games.md](14-hud/01-the-show-and-games.md) | The jumper's HUD in the show (what the sources say, what is from memory); how Star Citizen, Elite Dangerous, Dead Space, Metroid Prime, Flight Simulator, No Man's Sky, Outer Wilds, Kerbal and others build theirs, what players liked and did not; real aircraft HUDs; every point with its source | 193 |
| [14-hud/02-readable.md](14-hud/02-readable.md) | What makes a HUD readable, with figures and sources: depth and focus, attention, contrast against sky and ground, motion, text and numbers, placement | 191 |
| [14-hud/edge.html](14-hud/edge.html) | The second round, built into the glass's edge: hover, flight, space, two displays called, the flow; open it in a browser, a click shows a picture whole | page |
| [14-hud/mockups.html](14-hud/mockups.html) | The first pick drawn over the game's pictures, today's HUD beside | page |
| [14-hud/pictures/](14-hud/pictures/) | The game's pictures they are drawn over (`flight`, `space`, `ground`), today's HUD (`today-*`), the first pick (`pick-*`), the second round (`edge-*`) | |

## What is there now

- **Today's game** (WebGL, `web/src/tuner/camera/`): `jumperHud.ts` its figures, `hudPicture.ts` its picture (canvas 2D, in the show's style: a blue frame
  notched above and below, five panels cut at the corners, figures gold, graphics cyan, coming on with a shimmer), `glHudPane.ts` it on the dashboard before each
  pilot's seat (the owner, 2026-12-14: "It shouldn't obscure the view tho", "the hud should be physicalized and mounted/displayed on the dashboard's itself").
  Its panels: ATTITUDE, VECTOR (where it goes and what pushes it), PLOT (its speed's last moments), THR, FLIGHT DATA (mode, speed, height over the sea, radio
  height, the air, g, throttle; in space MAX and ORB; MATCHING). The nav is a pane of its own in the middle of the dashboard (13-nav.md), its target marked on
  the windscreen, collimated as Elite's. Its dimmers fade it all.
- **The Rust game**: no HUD yet. Phase 8 left "its HUD and its nav" (rust/docs/systems/play.md); the Rust plan said they "stay as they are"
  (docs/rust-plan/06-the-phases.md), which the owner reopened.
- **Seen in the game** (`today-flight`, `today-space`, `today-ground`): it reads, but sits over the low middle of the view, where one looks to land; its words are
  some 7 to 9 px at 1584 by 861; all of it shows all the time, parked, flying or in space; nothing but the target points at the world.

The pictures: 2026-12-21, a copy of Stargate 3D Dev of its own ("Jumper HUD brainstorm", closed after), world 3000, the pilot's seat,
`?jumper&pilot&now=1765000000000&day=0&hour=14&nodebug` with `&aloft=2.5&orbit=0.012&pitch=-12` (the air, 2.4 km up) or `&aloft=400&pitch=-40` (space,
390 km), first unpowered (no HUD: what the mockups are drawn over), then powered (U) in flight mode (X). The view from outside was not pictured.

## What the research says

From the show (01, part 1, and the owner's two clips of it, 2026-12-21, kept outside the repository): one wide hologram floating in front of the windscreen at the
horizon, called by the pilot's thought, one subject at a time; a bright blue edge, doubled, notched at its top; warm amber panes one sees the world through, pale
gold figures, cyan bar plots, rows each with a glowing node and a line ending in an arrow, a large clear window inside it; it comes on with a blue streak across.

From the games (01, part 2): called when wanted, one subject at a time, up by itself for what needs the pilot (the show; Star Citizen's ping); marks on far things
pinned to the world at infinity, what is read fixed to the ship (Elite's target, real HUDs); a mark for where it goes beside its nose, and for where it should go
(Kerbal's navball answers all three); screens looked at to be used, the camera never moved, F held for the cursor (Star Citizen); less at once (Outer Wilds); one
colour that can be changed (Elite's single orange tired players' eyes); Elite's hologram of the ground under it with its gear down.

From the research on readability (02), the rules the HUD keeps:
1. **Two layers, never mixed**: what points at the world is drawn at infinity and stays on it; what is read is fixed to the ship. Marks laid over what they mean
   cut path error by some 30 % and the time to see the unexpected by about 2 s (Wickens and Long).
2. **The middle clear**: nothing to read within some 8° of where it goes (reading there draws the eye into it: Dowell); figures 5 to 15° under the line of sight.
3. **A dark edge on every mark**, at least 2:1 against what is round it; glow only added on top (light added to a white sky is lost).
4. **Brightness follows the scene**, eased over some 2 s; dim at night so the stars and a dark landing place show.
5. **One colour for what is normal**, amber for care, red for the alert alone; six colours at most; a shape or a word says it too.
6. **Letters at least 20 arc-minutes, 30 for what matters** (about 13 and 20 px on a 27" screen at 70 cm); sized in pixels; a scale setting.
7. **Tapes for what changes, figures for what is set**; a figure read changes at most once a second, of one width.
8. **It never shakes on its own**; marks lag the world by 100 ms at most; any shake or lag of the view on a 0 to 100 % slider.
9. **Less when less is needed**: at least two steps of less, by key and by what one does.
10. **Tried over the worst**: sunlit snow, a white cloud, the sun beside the mark, a night without lights, black space.

## The first round

Five directions, shown on the canvas's "First round" page: A, the show's glass (displays called one at a time on the windscreen); B, a fighter's collimated HUD
(pitch ladder, tapes); C, built into the dashboard (a lit strip on the sill, screens in the console); D, a ring of figures round the aim and a navball over the
console; E, drawn on the world (the path and the ground under it, the orbit on the planet). Then three more, after the owner's clips: the show's frame, panels round
the glass as Elite's, everything on the world.

The owner's answers, 2026-12-21: "I don't want a fighter jet style hud but a futuristic one, more like Elite Dangerous"; "the windshield itself should be the display,
but what's written on it shouldn't be flat on it, it should be collimated like a hud (with the UI looking like it's in front of the jumper)"; "I like the ideas of
E and A"; "Drawn on the land is really nice and we'll need that anyway since I want to be able to display specific planetary informations coming straight out of
the planet generation system too"; "Don't reproduce that screen EXACTLY, it's unpractical, but the tone, shapes ect should be respecting the show's"; "in hover I want
a hologram of the ground relief under me (kinda like elite does when gears are down), in flight mode I want an artificial horizon draw on the land ..., and space
mode should show orbital trajectory etc"; "Destinations should always be visible".

## The pick: the show's displays over a world drawn on

A and E together. The whole windscreen is the display, and all it shows is collimated: drawn at infinity, out in front of the jumper, never flat on the glass.
Pictures `pick-hover`, `pick-flight`, `pick-land`, `pick-space`, `pick-orbit`; the figures are today's HUD's at the same moments, the land's names and heights and
the hover's relief are samples.

- **Collimated**: marks stay on what they mark (a destination, the gate, a ridge, the path, the orbit); the displays are fixed to the jumper's nose at infinity,
  so looking round (Left Alt) or the head's bob leaves them where they are, and they slide behind the windscreen's frame, cut where the glass ends. From outside
  the jumper, the same, flat on the view.
- **By its mode**: hover, a hologram of the ground's relief under it, hung low in front, the jumper over it, its height, how fast it comes down, how level it is
  (as Elite's with its gear down); flight, the horizon drawn on the land with the compass on it, the path ahead and the ground under it by distance and time; space,
  its trajectory and orbit, where it meets the ground, its apses, small at the low left. As the mode changes, one gives way to the next.
- **Destinations always in sight**, in every mode: each marked on what it is, its name, how far and, closing on it, how long; out of the view, an arrow at the
  glass's edge.
- **Always there**: where it goes, its nose; speed and height either side of it, outside the clear middle; the land's places that matter here; a small card low
  left for mode, throttle and g.
- **The land's information**, from the planet's making (the generation's own data, the owner's wish): biomes and what grows, ranges and their heights, rivers,
  seas, the rock, the air and the weather where it is; laid on the land where it is, hidden behind hills as the world is, fewer as one climbs (seas and ranges
  from orbit).
- **Displays called** (H, one at a time, beside the way ahead, never over it): the land (what is under it, the air, the ground ahead against its height, rows
  leading out to their marks), the orbit, the target, the system (today's nav). One fades some 10 s after it is no longer looked at; one comes up by itself for
  what needs the pilot (the orbit into the ground, a ground's spin to match). F held brings the cursor to its rows; the camera never moves.
- **The show's tone, not its screen**: a glowing blue edge with a notch, corners cut, warm amber panes one sees through, pale gold figures, cyan plots, rows with a
  node and an arrow; loose panes rather than one big frame; it comes on with a blue streak, its panes filled in one by one, and fades going.
- **Kept from before**: the HUD's dimmer; key hints at the bottom right; help behind a "?"; docs/UI_STYLE.md's letters where it is a screen rather than light.
- **Cost**, estimated, not timed: 0.1 to 0.3 ms a frame (the marks and the path laid on the land with its depth, a pane or two). Work high: the path ahead from
  `sim`'s flight; the land's places from the planet's making; marks hidden as the world hides them (culled as the rest: CLAUDE.md); the displays' pictures; the
  hover's relief from the land's heights under it.

## The second round: built into the glass's edge (2026-12-22)

The owner on the pick as drawn, 2026-12-21: "These looks a bit too cluttered, I'm no sure about the plain boxes too. You can make use of the windshield's edge shapes
too, adding some accent lines for look etc. I like this idea overall but work more on the UX and flow."

Four variants were drawn over the same pictures, each looked over by a critic and mended, then scored by three judges (the owner's taste, readability, the flow):
the glass's edge as the HUD's home; look to reveal (places open only near where one looks); the show's tone without boxes; one element that changes shape with the
mode. The edge won with all three (56, 55 and 54 of 70; the others 47 to 54); what they agreed to take from the others is in. Its pictures, `edge-hover`,
`edge-flight`, `edge-flight-display`, `edge-space`, `edge-space-display`, `edge-flow`; the figures are today's HUD's, the places, the relief, the weather, the ground
ahead and the orbit sketch's planet are samples.

- **The edge**: a lit line in the frame, the show's blue, doubled and notched, along the pillar and the stepped sill; its root a node at the corner where they meet.
  The mode sits level in a raised notch of the sill, with the throttle (`FLIGHT  THR 0 %`). Nothing else rides the sill but destinations docked out of sight.
- **No boxes**: a display has no pane; its lines share one left edge with a soft dark smoke behind each; it hangs on a spine parallel to the pillar.
- **Beside the nose**, always: speed, and height with its companion under it (radio height in flight, the height over the sea in hover, the apoapsis in space),
  gold, outside the clear middle. Where it goes, and the nose.
- **By mode**: hover, the ground's relief as a mesh hologram on a beam out of the sill's middle notch, brighter where higher, too steep to set down hatched amber
  (never colour alone), the gate on it where it is; flight, the horizon on the land out of the pillar's level tick, the heading under where it goes, the ground
  under its path as a flat line across it every 15 s, the minute named with its distance; space, where it goes docked on the view's edge, its path down to where it meets the
  ground, amber.
- **Places** (the planet's making): far from where one looks, a bare mark; near the middle, or when it matters, its name and one fact; dangers and destinations
  never fold; while a display is out, names only.
- **Colours ranked**: gold the jumper and its destinations, white names, cyan the land and the displays' figures, blue the frame, amber danger only.
- **The flow** (`edge-flow`): H, the rail lights at the pillar where a display will leave, its tab rises naming it and, faintly, what H brings next, then its rows;
  F held moves a lit node, the row's line running on, dashed, to its place, bracketed; about 10 s unlooked at, it slides back. By itself: a path into the ground
  warns first (the X and the rail's stretch pulse amber), then the orbit's display comes out the same way. Coming on (U), a blue streak from the corner along the
  rail; changing mode, the relief sinks into the notch and the horizon draws out of the pillar.
- **Cost**, estimated, not timed: as the first pick's, a little less (no panes).

## Not checked

- The show's HUD is partly from memory and from the owner's two clips; nothing of it is copied.
- Nothing was tried in the game; the pictures are drawings over stills. How it reads in motion, at night, over snow and from outside is not seen.
- What the planet's making can tell of a place (names, the rock, the weather) was not looked at: the pictures' places are samples.

## Next

The owner's word on the second round, then its plan: its phases in the Rust game (the painter of marks at infinity first, then each mode's layer, then the
displays, then the land's information), each with its tests.
