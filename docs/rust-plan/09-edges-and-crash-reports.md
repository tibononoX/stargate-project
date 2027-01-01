# 09. Smooth edges, DLSS, crash reports, menus

Part of [RUST_PLAN](../RUST_PLAN.md). Agreed by the owner, 2026-12-17: "Yes add it to the plan. And today's method must go anyway". **Built on 2026-12-20: 1 (crash reports) and 2 with its setting (3), for the land and the sky**: what came is in part 06, "Where it stands", and in `rust/docs/systems/crash-reports.md` and `smooth-edges.md`. **5 (menus and options) came with phase 8, on 2026-12-21.** Only 4, DLSS, is not begun: in "Ready to play" ([14](14-finishing-the-game.md)), once the owner has said yes to NVIDIA's terms ("It'll wait"). Hours are guesses.

| | What | When | Time |
|---|---|---|---|
| 1 | Crash reports | first thing in phase 4 | 1 h |
| 2 | Smoothing over several frames; the four samples go | phase 4, **before the woods** | 2 to 3 h |
| 3 | The setting "Edge smoothing", changed live | its switch in phase 4, its menu in phase 8 | in 2 |
| 5 | Menus and options streamlined, what is of no use to a player left out | phase 8, in place of moving today's as they are | in phase 8's |
| 4 | DLSS | phase 9, once ships, people and gate say how they moved | 2 to 4 h |

## 1. Crash reports

A fault leaves a file on the player's own computer, in the game's folder of logs. **Nothing is sent anywhere.**

- **When**: a panic on any thread; a card lost that does not come back; a start after a run that did not end well says where its file is.
- **What**: the fault and where in the code; the build; the world's seed, the place, the way one looks, the hour, what one was doing; the card, its driver, Direct3D 12 or Vulkan; the graphics settings; the pass being drawn; the last seconds of the log, from a ring of fixed size, so that a frame still asks for no memory.
- **Not in it**: the player's name, the computer's, or paths that hold them.
- The last ten are kept. `desk --from-report=<file>` opens the game at that world, place and hour.
- **Held by**: a fault made on purpose on the main thread, on the pool's, and a card lost for good; the file is there, whole, and opens the place.

## 2. Smoothing over several frames

This answers the question phase 4 opened with (part 03, "Settled as phase 4 starts"): **one sample a pixel for everything, smoothed over time.** The four samples are not a choice in the settings, nor kept beside it.

- The eye moves by less than a pixel each frame; each frame is laid over the ones before, moved to where things are now.
- **All that is drawn says how it moved** since the last frame: land and sky from the eye alone; trees and grass by the wind; ships, people, gate by where they were (`Packet`, each `Thing`).
- What came into sight, or changed colour too far from its neighbours, does not take the old picture: that is what keeps trails away. Rain, snow, sparks, the horizon and glass are marked so that the new frame counts for more. The HUD and the menus are drawn after it.
- Its past is thrown away at a jump: a gate trip, a camera changed, a card lost.
- **What goes once it works**: `Four`, `FourDepth`, `edges`, `copy` and the sky's four samples: some 118 MB at 2560 x 1440, and their time.
- **Comparing with today's**: today's pictures have four samples. A still view, smoothed until it settles, is held to them; the bounds at edges are measured once, written down, and kept after.
- **Tried in motion before the woods are built on it**: leaves in the wind, a ridge in fast flight, rain, the land past the cockpit. The films are kept for the owner; they are shown, not waited for. Trails that cannot be mended are a reason to stop and ask.

## 3. The setting

**Edge smoothing**: Off; Simple (this frame alone); Over several frames (the default); DLSS (phase 9, where the card has it). A pass near the end of the frame list each, all ready from the start, so that changing is done between two frames. Its "?" says what each does.

## 4. DLSS

- On RTX cards, and **on Vulkan alone** with what wgpu has today. Elsewhere it is not offered, and the game's own smoothing stays.
- It takes what 2 made: the picture, the depth, how all moved, the eye's small shift. At full size for clean edges, or drawn smaller for speed.
- **First**: NVIDIA's terms for shipping its files and its name; asked of the owner if they bind the game to anything.
- The drawing's size is then no longer the screen's: passes ask the list for theirs. Held from phase 4 on, so that nothing is rewritten.
**The presets and the resolution** (the owner, 2027-01-01): "no, resolution shouldn't change by preset, maybe later with DLSS tho". Until DLSS is in, no preset changes it; once it is, ask the owner whether
the presets may set how much of the picture DLSS makes.

## 5. Menus and options

The owner, 2026-12-17: "We'll also need a rework of the menus and options, streamlining it a bit and getting rid of irrelevant settings". So phase 8 does not move today's options as they are (`tuner/camera/PauseMenu.tsx`, its pages in `CameraTrial.tsx`). Its end is then: **all a player needs of today's menus**, not all they do.

**The test of a setting**: would a player change it, and see or feel what it did? If not, it is a number of ours, and goes to the developer's panel or away.
**First in phase 8**: the whole list of today's settings, each marked kept, joined, moved or dropped, shown to the owner with the first menu made.

| Page | Holds (proposed) |
|---|---|
| Game | Width of the view (on foot, through the eyes, flying); how far the camera stays behind; comfort, 0 to 100 % (inertia, shake); language of the units |
| Graphics | **Quality** (Low, Medium, High, Ultra, Custom), then: screen and window, frame limit, drawn size, edge smoothing, land, ground up close, trees, grass and small things, shadows, sun through the leaves; Vulkan or Direct3D 12 (asks for a new start) |
| Sound | The whole, then by kind; headphones or speakers |
| Controls | Every key, pad and stick in one list, searched by name or by pressing it; speed of the mouse and sticks, dead zones, curves |

| Today | Then |
|---|---|
| "How fine far off", "As fine as can be", "Turning into the coarser", "Made a beat", "Pieces held", "The finest relief" | one choice: **Land** |
| "The ground's fine look", "The ground's depth" | one: **Ground up close** |
| "The land from 700 m up, coloured", "Its edges" | gone: one way is left |
| Keys for interaction, the address book, the flashlight, under Game | with all the others, under Controls |
| Debug: the character, his animations, some forty numbers of the camera and the walk, the world, the terrain's marks | **out of the menu**: a developer's panel on its own key, in development builds alone |

**How it is made**: as [UI_STYLE](../UI_STYLE.md) says. The control hints and the place's name at the top right too, as written there. A mockup was made with the owner, 2026-12-17: claude.ai/artifact/MLcGAz9bQMuibMwtwkngfh. One level of pages and no page that scrolls far; a change is seen at once behind the menu; each setting says what it costs (none, some, much) from a measure, not a guess; "back to the defaults" by page; a "?" for what is not plain.
The quality levels are set from benches in phase 9, the first start choosing one by the card. Settings of today's game are not brought over: the numbers the owner saved as defaults are.
