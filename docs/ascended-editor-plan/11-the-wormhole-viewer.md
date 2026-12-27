# 11. The Wormhole Viewer

**Asked**, the owner, 2026-12-25, to the session on the wormhole's look, which passed it on: "I think you should have [Tool - Ascended Editor] add a wormhole viewer in the AE to speed up the process, we have one of the webgl
version that worked well, it can inspire itself from it". So that going in, the tunnel and coming out are judged without a trip in the game each time. The web's page ("Wormhole travel", `web/src/tuner/wormhole/WormholeTool.tsx`)
is the list of what to offer; what is drawn is the Rust game's own ([the tunnel](../../rust/docs/systems/the-tunnel.md), and [in and out of it](../wormhole-plan/in-and-out.md), by Game - Wormhole look). AW1 **done** 2026-12-25 ([how it is built](../../rust/docs/systems/the-wormhole-viewer.md)); AW2 **done** 2026-12-25 (the owner: "Start it"), theirs to try; AW3 **done** that day, on the same words.

## What it is

- **Its view**: one more choice over the View, "Wormhole": the game's own passes, never a copy of them. The tunnel takes the place of the world's picture, as in the game; in and out are seen at the gate of the world opened.
- **Its tab**, in Tools.

| | What it offers | Of the web's page |
|---|---|---|
| **The whole way on one bar** | Going in (the place behind the water, the lines), the tunnel, coming out (the white, the place, through the water, the outline closing), each marked on it; dragged to any moment, played, held, looped between two moments, slower | its bar had the tunnel alone; no loop |
| **The trip** | From, To, the way back: canon worlds, dropdowns; how long the world there takes; less motion; the way through the galaxy from above, where one is on it | the same |
| **The eye at the water** | How far before or past its plane, the way it looks, one's own eyes or from behind with the person | new |
| **The light** | Noon, low sun, midnight, on one sheet side by side, by an order; the hour by a bar | new |
| **Its numbers, live** | The tunnel's 34 in their four groups, the lines', the place's colours and streaks; each back to the game's; Saved, as the other pages have it, by the owner's hand alone | the same, but the lines and the place |
| **Its sound** | The ride heard as the bar plays, silent while held; its levels stay the Audio Tuner's | its own sliders |
| **By orders** | `wormhole "Earth" "Chulak" "6.2 s"` and the words of its tab; `wormholes in.png`: several moments, by three lights, on one sheet from one start | `?at=` and a script |

## How it can be made (2026-12-25, from the code, before building)

- A trip is worked out from its way, its seed and its numbers alone (`sim::trip::Trip`), so a moment is reached as the web's page does: made again and stepped to it, nothing drawn on the way. `desk::tunnelled::Tunnelled` draws it; it takes the
  game's `WORMHOLE` as written, and must take the numbers told, how long the world takes and less motion.
- The last view it breaks up is the world's own picture with the eye at its gate (`Scene::trip_left`), not a picture drawn by hand as the web's.
- In and out go by how far past the water the eye is, not by a clock: on the bar, that distance is moved at a walk's pace, and by hand on its own bar.
- The place's colours and the lines' numbers must reach the card as told numbers, never written in a shader's text: then a bar moves them with nothing compiled.

**The doors its piece brings** (Game - Wormhole look, 2026-12-25; merged that day):

- `Tunnelled::with(way, seed, numbers, expected, calm)`, its `numbers` and `lines` read each frame. A moment gone to: `Tunnelled::trip`, `Tunnelled::goes_to`.
- `draw::through::Look` in the block told to the card (`LOOK` today's): the place's four colours and four strengths. Its streaks' sizes and counts are still in `pass/beyond.wgsl`: asked for if bars are wanted for them. `sim::trip::Lines` (`LINES`).
- `desk::crossing::Crossing::told(&Seen, s)` gives the `Block` and the `Shown` from plain figures in the gate's frame (the water's height, one's own eyes, the eye); `within` set while the body is past the water, `leaves(limbs)` begins the outline; then `Scene::through_told`.
- The bar's marks: `sim::passing::TAKES` (1.3 m past the water, the tunnel takes one) and `STEPS_OUT`; `sim::trip::{LINES, ENTRY, ARRIVAL}`; `desk::crossing::CLOSES` (the outline, 0.6 s). A player goes in at 3.5 m/s: the bar's pace there.

**What was found in AW1** (2026-12-25): a trip that leaves Earth begins near the galaxy's middle, in the game as here: Earth alone of the show's 183 worlds has no place of its own by its seed (ticket 161; mended 2026-12-27: it is where its address is).

**AW3, done** 2026-12-25 (the owner: "Start it"):

- **The light**: the new light became the game's only one that day, so there is nothing left to turn on and off; the sheet has three lights in its place, noon, low sun and midnight. `wormholes in.png` (`ascended/src/wormhole/sheet.rs`): eight moments, or those
  named; those at the water by each light, a moment a row, the tunnel's once, since no hour changes them. The hour is a bar of the tab too.
- **Saved**: a group of the tab a file, `rust/saved/wormhole/<group>.json` (`desk/src/saved/way.rs`: `Way`, the tunnel's numbers, the lines', the place's), built into the game over the code's `WORMHOLE`, `LINES` and `LOOK`; written by the owner's hand alone.
- **Its sound**: heard while the bar plays at the game's own pace; silent held, slower, or as it is taken elsewhere (a moment gone to is walked again from its start, each step's sound with it). By the game's own hearing, with the viewer's trip in place of the game's:
  asked of Game - Sound, whose files `desk/src/heard.rs` and `desk/src/heard/water.rs` are. A copy given orders stays silent, as the owner asked.

## Its phases

| Phase | What | Done when |
|---|---|---|
| AW1, **done** 2026-12-25 | The view and the tab; the bar over the tunnel, played, held, looped; the trip and its map; its numbers live; `wormhole` by orders | a moment asked for is the moment the game shows then, by a test and in an open copy |
| AW2, **done** 2026-12-25 | In and out on the same bar, the eye anywhere round the water, the person in it; the lines' and the place's numbers | the owner has gone through the water both ways with the bar alone |
| AW3, **done** 2026-12-25 | Noon, low sun and midnight on one sheet; Saved; its sound | one start gives all the pictures |
