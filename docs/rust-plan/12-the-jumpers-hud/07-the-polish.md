# 12, phase 8: the polish

Part of [12. The jumper's HUD](../12-the-jumpers-hud.md): the owner's notes on what the HUD looks like, and what each changed. In the game:
[the jumper's HUD](../../../rust/docs/systems/the-jumpers-hud.md) and its parts.

The owner, 2026-12-22, from the pictures of the seat in each mode:

- **"Use saturated"**, shown a mockup of the pale colours beside a saturated set: gold #ffbe2e, cyan #16d8ff, blue #2a7dff, pale #9fe0ff, white
  #ffffff, danger red-orange #ff5a36 (`hud_painter.rs`; [part 6](06-the-land.md)).
- **"Make the UI and text much less cluttered too, maybe sharper and smaller"**: the letters smaller (figures 17 points, their units 12, words 11 to
  15; `hud::SIZES`), the light round a letter a third of what it was and round a line about half, the rail's outer line thinner; the climate row shorter
  ("limestone · rain 2.1 m · 31 °C").
- **"Move the speed and altitudes readings at the bottom of the hud, alongside the lines instead of the middle of the screen"**: they are in a second
  raised tab of the sill, from 5 cm past the axis, 50 cm long: speed from its start, height from its middle, the figure under the height after it, smaller
  (`hud_edge::figures`). No dock stands on either tab (`Glass::taken`); a destination seen through the glass is laid before those docked, and keeps them
  off its words. The hologram's landing word moved past its side, over the tabs.
- **"The nose marker should go away, and the vector should be much more discreet, and a different shape than the one used by today's aviation"**: the
  nose is unmarked; where it goes is a small gold point between two brackets (`hud_edge::going`).
- **A faint background behind the words**, "more like a transparent background of the UI window ... with soft fading edges, shapes that fits the hud
  part ... more faint, more subtle", then "have it follow the curves, and the text too": a pane under a display, deep blue near black, 22 % at its middle,
  fading over 28 points inside each edge, its near side along the spine, so wide everywhere (`Painter::pane_piece`, in pieces 16 points high, the fade
  of the whole pane's top and bottom carried by each); each row's words start 34 points past the spine where it is. Each tab of the sill has one too,
  30 %, 12 points soft. A first try, a dark smudge under each line of words, was dropped.

- **"Have the hologram display all the trees around the jumper, and highlight ground that are landable around it for quick identification"**, then
  "You don't have to draw far trees at all, just keep high trees 100m around the jumper, and all trees at 35meters": the relief keeps every thing
  standing within 100 m (it had kept the tallest of each cell; `hud_relief::KEPT`); the hologram shows all of it within 35 m and the trees 15 m high or
  more out to 100 m, by their models, none farther (`hud_holo::ALL`, `HIGH`). Each cell of the block's ground where the jumper, set down on its middle
  facing as it does, would find nothing standing in its room, dry and not too steep, is green (`hud_holo::held`, `Room::holds` as its landing counts it);
  past 100 m, not known, never. Hovering 31.6 m up in the jungle: 786 things kept, the HUD laid in 0.58 ms (2.9 ms when every thing round was kept).

- **"Can you draw the impostor cards instead of the middle lod for the trees?"**: the hologram's trees are drawn by their pictures, as the forest's past
  their middle level are: a square turned as the picture of it nearest the eye's way was taken (of its 12 by 12), as wide as its ball, read off the small
  pictures the dots read, cut where it covers less than half, lit by the surface its picture keeps, in the hologram's blues (`holocards`,
  `draw/shaders/pass/holo_cards*.wgsl`; the middle level's pass `holotrees` is gone). A tree of the pool with no pictures yet is not drawn. Its pass on
  the card: 0.007 ms, 46 trees low and 316 at 31 m (the middle level's was 0.08 ms low).

- **"Don't always draw the jumper above the cards, if a tree is in front, show it in front (make the trees in front have like 80% opacity so you can
  see through a bit)"**: the jumper is drawn into the hologram's picture with the solids, before the trees, so the depth puts a tree before it before
  it; every tree's card covers 80 % of what is behind it, blended (`holo_cards.wgsl` `SEEN`), the jumper and the ground's grid seen a little through.

- **"Make the automatic zoom levels change smoothly instead of instant"**: the radius the hologram shows eases to the one the radio height asks (25 to
  400 m), in proportion, two thirds of the way in a quarter of a second (`hud_holo::Kept::zoomed`, `ZOOM`); the grid it reads switches as before.

- **"Can we extend impostors to larger radius now? Maybe make them fade out gently when high enough until they disappear (as they're irrelevant)"**:
  every tree within 200 m is shown by its card (the relief keeps 200 m, `hud_relief::KEPT`; rocks and the like still within 35 m); the trees fade from
  40 m over the ground to gone at 80 (`hud_holo::TREES_FADE`, smoothly), and above it none are laid at all. Hovering 31.6 m up in the jungle: 1,813 trees,
  their pass on the card 0.01 ms, the HUD laid in 0.9 ms (0.6 with the trees to 100 m).

- **"Drop the small far trees to keep the CPU lower and fade them out gradually too"**: past 35 m a tree must be the taller the farther it is, 30 m at
  200 m, one up to 6 m short fading (`hud_holo::tall_enough`, `TALLER`, `FADING`; how much of each is seen goes to its card, `a_how.w`); the others are
  not laid. And the CPU's own share cut where it was spent: the landable ground's check asks each thing only of the cells within its reach (0.23 ms to
  0.10), the trees are read no farther than they are kept. Hovering 31.6 m up: 1,171 trees (1,813 before), the HUD laid in 0.67 ms (1.0).

- **What waited beside the owner's look, 2026-12-23** (none of it changes the look): a frame at the controls asked for memory once as it flew on, `desk --test memory`,
  not run since the hologram kept every thing standing (010caecc). Not the HUD's own: the lists of what lies on the ground, by lots of a model, had room for today's 43 kinds or
  none, and the bushes' and the stones' several forms are more; their room is made once now, as many as there are models (`draw::strewn::LOTS`). The relief's four lists of
  what stands grew the same way, unseen by the test: made once too (`Relief::stood`). `screens` and `windshield` run again since the polish: they pass, the
  land and the sky through the glass as without it. The pages that still told of the HUD before the polish put right.

**Left, known**: the cockpit's dimmer (it cannot be turned in the Rust game yet); the orbit's sketch of the second round; 15° as too steep, a guess; a lake's
water not raised on the relief; the relief's outer edge missing a moment as its radius changed (mended 2026-12-27: the grid before is shown till the new one is read).

**Checked**: `desk --test hud`, its pictures in each mode (`out/hud-{hover,flight-land,space-orbit}.rgba`): over white cloud the display and the
figures hold; in space the docks keep off the tabs and off Planet 9's words; in hover the landing word clears the speed. The HUD laid in 0.27 ms
in flight, 0.59 hovering high (2026-12-23).
**By the owner**, 2026-12-23: "Looks good enoguh for now, we'll have a go at it on a later day", then "I'll have you test the HUd yourself soon, there's a tool to order the game
in dev, so you'll test it yourself, don't close the plan".
The phase stays open till the owner closes it.

**Tried in the open game, 2026-12-23**, by its own session, driven by orders, on the owner's go (world 3000, from 14:00 to dusk): walked aboard, sat, power (U), hover from 0 to 20 m with its
hologram, flight (X) to 500 m/s, up to space, the displays in turn (H) and gone by themselves after 10 s, a target picked with F held and let go, the outside view (V). All answer as
planned. Not tried: landing, the co-pilot's seat, the orbit's display out by itself, a place picked on the ground, a pad.
**What it showed**, to be put right (the owner, the same day: "Fix all nine"), 2 and 9 shown to the owner before they are handed over; **begun**: all nine were
written on this branch. Their trial in the game waited for the driving tool's update (the owner, the same day: "Wait for the Driver
update"), in since 15:03. The docks' test passes, the tabs' holds from the pilot's seat (it measured the co-pilot's wrongly: put right); the build with the path taken off is in line, to be flown in one open copy:
1. At 100 %, "FLIGHT" runs into "THR" in the first tab.
2. The second tab's line cuts the unit after the height; the small second height hangs outside the tab. To make: a tab long enough for both.
3. A docked mark's words crossed by the rail's line, on the pillar and on the sill. To make: the words farther in.
4. A docked mark's words under a display's spine (Moon III, the system's display out). To make: docks kept out of a display's place.
5. A bug: a destination just past the window's edge, but inside the glass's outline, is neither docked nor seen (the target kept, Moon I): `hud_places::is_docked` asks the glass
   alone, `Glass::docked` the window's edge too. To make: one rule for both.
6. The path seen end on: its chevrons pile up on the mark of where one goes. To make: those that fall on one another left out.
7. The path's line runs past the glass, down over the window's frame. To make: ended at the glass's edge.
8. Leaving for good, the lowest point is still said in red, "under the ground", though it lies behind. To make: the red for a path that meets the ground alone.
9. Over sunlit leaves the display's figures are hard to read; over sky they hold. To make: its pane darker there.

**"You can get rid of the orbital path display as is, same as the calculated ground direction/until line"** (the owner, 2026-12-23): written the same day. In space the path is no more on
the glass (its gold line, its chevrons, its highest and lowest, its X); in flight the lines on the ground every 15 s are gone ("1 min · 1.8 km"). `hud_track.rs` is no more. Kept: where it goes, the horizon
and its heading, the rail's warning before it meets the ground, ORBIT's figures until the new displays take them ([16, part 6](../16-flying-better/06-the-displays.md)). Points 6 and 7 go with the line: seven are left to try.
**"Make the lines frollow the windshield rim straight tho, avoid weird jumps like these"** (the owner, 2026-12-23, of the rail's small rise between the two tabs): written the same day. The rail runs straight along the
rim: its rise before the eye and its notches are gone; it only goes over the two tabs that hold its words.

Asked by the owner on 2026-12-24, while the feel of speed was being flown:

- **"Have the hover mode's ground hologram turn off when above 200meters in hover mode"**: **done**, flown the same day. It fades out in a third of a second over 200 m, is neither read nor drawn there, and comes back under 195 m. Since 2027-01-01 over 80 m in the jumper, 120 m in the Tel'tak, each ship's own number (the owner: "the ground holo display on hover should disappear above 80 meters, and 120 for teltak").
- **"I really want the hologram to smoothly and linearly zoom in/out as you get high, and not by steps like right now / Until maybe at 20m high it's on max zoom level"** (2027-01-01): **built**. Taken as: nearest from the ground to 20 m, then a steady zoom out to its widest where it goes off; its five steps are gone, in its width, its lines and its land's shape (`Relief::radius_for`, its height `LOW`).
  With "What is under it" out up there, that display shows the land ahead, as in flight.
- **"Yeah you can remove the minimum height limitation too to enter flight mode"**: **done**, flown the same day. X enters flight at any height, set down too: nearer the land than the 7 m flight keeps, the jumper climbs there by itself.
- **"when you seat on the jumper's pilot/copilot seat, the HUD turns on with power off (will need some UI change to visually show the player its engines are off)"**, then **"rename "power on/off" to "engine on/off",
  keep a power on/off state for the jumper tho but it's automatically controlled by the jumper itself (we'll add deeper control by player in ship's submenus later on)"**: **done**, steps 1 to 4 flown the same day; the fifth is for later:
  1. The key (U), the hints, the Controls page and the jumper's own display say "Engine", on or off; what an open copy is ordered says it too.
  2. The jumper's power is a state of its own that it holds by itself: up while anyone sits in one of its two front seats or its engine is on, down a few seconds after neither. The HUD, the headlight and the dashboard go by it.
  3. With the engine off the HUD says so at a glance: its mode's tab reads ENGINE OFF in amber, its rail is dim, no throttle, no hologram of the ground; its speed and its height stay (it may be falling), and so do
     where to go and the displays.
  4. As the engine comes on, light runs along the rail from that tab, as at a change of mode, and the rail comes up to its full strength behind it.
  5. Later, not now: the player's own say over the power, in the menus of the jumper's display.

Not the HUD's, tickets: the pilot's view left turned after looking round from another seat; the cabin pitch black in space at night.

Left as it is by the owner (2026-12-27): over bright snow in daylight the heading, the small figures and the names of peaks and glaciers are hard to read; no shade is put behind them.
