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

**Checked**: `desk --test hud`, its pictures in each mode (`out/hud-{hover,flight-land,space-orbit}.rgba`): over white cloud the display and the
figures hold; in space the docks keep off the tabs and off Planet 9's words; in hover the landing word clears the speed. The HUD laid in 0.2 to 0.4 ms.
**By the owner**: from the seat.
