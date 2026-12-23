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
water not raised on the relief; the relief's outer edge missing a moment as its radius changes, most as it zooms in.

**Checked**: `desk --test hud`, its pictures in each mode (`out/hud-{hover,flight-land,space-orbit}.rgba`): over white cloud the display and the
figures hold; in space the docks keep off the tabs and off Planet 9's words; in hover the landing word clears the speed. The HUD laid in 0.27 ms
in flight, 0.59 hovering high (2026-12-23).
**By the owner**, 2026-12-23: "Looks good enoguh for now, we'll have a go at it on a later day", then "I'll have you test the HUd yourself soon, there's a tool to order the game
in dev, so you'll test it yourself, don't close the plan". **Next**, on their word: the HUD tried by its own session in the open game, driven by that tool: the keys (U, X, H, F held) and
each mode, which only a test has flown so far. One thing to judge there: on the sill, the tab's line crosses the unit after the height, and the figure after it hangs past the tab.
The phase stays open till the owner closes it.
