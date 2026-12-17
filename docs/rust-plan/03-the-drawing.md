# 03. The drawing

Part of [RUST_PLAN](../RUST_PLAN.md). Today's frame, pass by pass: part 01's readings and `glTrial.ts` `drawn`. The picture is today's: docs/LOOK_RULES.md holds, every step is compared with it.

## From the game: one packet

```
Packet { eye, time, worlds: [WorldView], lights: [Light], things: [Thing], people: [Pose], ships: [ShipLook], gate: GateLook, panes: [Pane], air: AirState, screen: UiList }
```
Plain values from the eye, 32-bit, each moving thing with where it was a frame ago (for motion: temporal smoothing, DLSS). Written into one ring of memory on the card in one go.

## On the card

| Group | Changes | Holds |
|---|---|---|
| 0 | a frame | eye, exposure, the lights and their squares, shadow maps (one array), air's and sky's tables, samplers (some six) |
| 1 | a world | its numbers (today's `World_`), tiles, pieces, what stands where |
| 2 | a material family | pictures: ground, bark and leaves, cards, stone |
| 3 | a pass | its inputs and outputs |
| small constants | a draw | which world, which piece |

- **Buffers for numbers, textures for what is filtered.** Pieces' heights and slopes, places, the windows of what is drawn where, lists: storage buffers, structs. The shader's structs and Rust's come from one writing,
  their bytes checked as the crate builds.
- **Aimed at Direct3D 12 and Vulkan** on today's cards (the owner, 2026-12-17: "Old GPU is to be ignored, focus on D3D12 and Vulkan"). What both have natively is used where a measure shows a gain: many draws in one call with
  its count, arrays of textures picked in the shader. Each behind one switch, with WebGPU's plain way beside it for the web version later. Mesh shaders and ray queries: the same, once wgpu calls them ready.
- **Two worlds or more**: group 1 is the world's own. No order to keep, none overwrites another.

## The frame

One static list of passes, each saying what it reads and writes; barriers, memory shared between passes and what may be skipped follow from it. A pass whose result nobody reads does not run.

| | Pass | How |
|---|---|---|
| 1 | Make: land pieces, far trees' places, grass, the aurora, the sky's and air's tables | so much a frame; by compute or drawn, **each timed both ways**: the trial's relief took twice as long by compute |
| 2 | Pick: what is in view, near enough, not hidden; its level; its draws | compute; the last frame's depth first, then the newly seen |
| 3 | Shadows: one array, near and far kept still until something moves, moving things over them | depth alone, picked by the same compute |
| 4 | Depth and surface: land, then solid things | one depth, 32-bit float reversed, no end: cockpit to other planets, with a stencil for the kinds. **Not tried**: the trial kept today's two halves of 24 bits, and what lays the land into the view allows for those |
| 5 | Sort: each square of 8 pixels by what it has (ground, snow, water, lava, near, edge, nothing) | compute, then marked in the stencil |
| 6 | Land's relief, then its colour | a small program a kind, on its squares alone: drawn through the stencil, which the trial found quicker than compute (the colours at 37 km: 8.0 to 4.7 ms on Direct3D 12, 5.9 to 4.8 on Vulkan, the same pixels). Tried with four kinds: far colours or sea, volcanoes in reach; the others not yet |
| 7 | Things, leaves, people, ships, gate | drawn, four samples, leaves by coverage as today |
| 8 | Sky, far bodies, other worlds | where depth is empty |
| 9 | Horizon, water's see-through, steam, glass, panes | blended, sorted once, all of them |
| 10 | Light's effects: shafts, bloom, kawoosh | half size and under, on linear light |
| 11 | Smoothing over time, upscaling | a place kept for it: our own, or DLSS |
| 12 | Tone, the eye's curve, dither; then the screens | once |

- **Scene in linear light** (16-bit floats), toned at the end. Today each shader tones its own colour, so four samples are mixed after tone and blends are in display light. To keep the picture: samples are resolved
  weighted by their tone, and bloom, shafts and kawoosh are tuned against today's shots. **This is the step most likely to move the look**: it comes by itself, after parity, with the owner's eyes on it.
- **Once a pixel**: the land as the trial does. Trees, people and ships stay with four samples at first. A visibility buffer for all, with smoothing over time in place of samples, suits many more
  trees and DLSS, but changes edges. **Settled as phase 4 starts, not after**: both tried on one forest, timed, shown to the owner in motion; the woods are then built once, for the one chosen.
- The surfaces' buffer: 80 bytes a pixel today, some 295 MB at 2560 x 1440. Aim: under 24, the rest read again from the piece.

## One light

- `lit(surface, light)`: the same incoming light for everything: sun through its air, its shadow, the sky's, lamps, the air up to the eye. Then the material's own answer (land's bands, leaf, stone, skin, metal): the painterly
  answers of today, kept as they are, each a small function.
- First as today, gaps included. Then, one at a time and shown to the owner: shadows on the ship, its lamps on its pilot, the DHD lit as the gate.
- **Lights by squares of the screen and depth**: lamps, torches, lava, gates, engines, as many as wanted; each pixel asks those that reach it. Ends the ten nearest fires and the eight lava lamps.
- Sun's shadows: near, far, land's, and people's, as today, in one array.

## Land

- The quadtree on the processor, split by **how big an error shows in pixels** (docs/DETAIL_PLAN.md), not by distance alone. Pieces made by compute from tiles and rules, kept 1,024 at first, their parent's shape beside them.
- Where a thing stands on the land as drawn: the same windows, in a buffer, read by the things' vertex code.
- Covers: no longer 32 by their bits. Each square says which it has; a new cover costs where it is.

## The land's surface, kept

**To be tried first in phase 3: the relief, then the colours.** Both are the place's alone, worked out again for every pixel of every frame though they never change as one looks. Put off on 2026-12-11 for its order with other work,
never tried. What each takes now, sorted (the trial, 2560 x 1440): the relief 4.9 ms at 37 km and 8.2 over the moon, the biggest part there; the buffer before it 2.4; the colours 2.3 at 1 km, their light and air in it, and the squares at
edges as much again. So from high up the relief kept is the gain, and the only one seen yet for a moon, where nothing else made it quicker.

- Each piece of land gets a page: its colour before light, its slope finer than its points, its roughness and wetness, as fine as the pixels it covers, made once as the piece is seen, so many a frame, its parent's page
  standing in meanwhile. A pixel then reads, lights, adds the air and, near, the finest grain.
- Made by the same programs a kind of ground as pass 6: kept or not is where they write, so the picture can be the same and the way back is open.
- Snow, wet and season change slowly: their share is kept apart and laid on at reading, or pages are made again a few a frame.
- Memory, a guess: 15 million points of 8 bytes at 2560 x 1440, some 120 MB. Gain, a guess: half the relief's time from high up; under 1 km, 1 to 2 ms.
- What could spoil it: flying low and fast asks for more pages than can be made (the parent's shows, softer); blur at grazing angles; a change of level seen. Judged on recorded flights, not still views. Not better by a millisecond: not kept.

## Trees, stones, grass

- Places near come from the processor (what one bumps into), far ones by compute from the same rule. All in one buffer of things: place, kind, size, turn, level.
- One indirect draw a mesh and level, some dozens. With many draws in one call where the card has it.
- What hides them is the depth, hills and woods alike. Cracks in that (a thing coming out from behind a hill a frame late) are met by the second look of pass 2.
- Levels as today: whole, middle, picture from all sides, groups, dots; fading by dither.

## Programs

- A closed list, made from a table at build time; none is asked for in play that is not in it. Aim: under 60, the longest under 1 s to compile from nothing. Far from it as translated: the colours 1.7 to 2.4 s on Vulkan and 2.7 to 4.3 on
  Direct3D 12, the near land 2.3 to 3.2 and 4.1 to 6.1. Phase 1 weighed them function by function: none is the fault, the covers are a third. Cutting the edges' two by kind made them quicker to compile and the frame 0.6 ms slower: put back. What is
  left is the covers in a pass of their own, with the land's surface kept (phase 3).
- **A variant holds only its own modules.** One whole text with constants fixed runs as fast but is compiled whole each time: four kinds took all the programs from 5-8 s to 9-17 s on Direct3D 12, from 3-4 to 4.5-6 on Vulkan.
- **A table read by an index is in a buffer, never in the shader's text**: Direct3D's new compiler made the relief three times slower for it. Held by a check of the shaders.
- Not by cutting text at run time: modules by name, joined by our own small tool (one module once); checked by naga in the build, so a wrong shader does not build.
- Compiled on the pool, the first view's first, kept on disk: on Vulkan the driver does it (0.05 s at the next start); on Direct3D 12 wgpu compiles its text again each time (3 to 6 s), so since phase 1 we make the card's code ourselves, keep it in a file, and hand it to wgpu finished (`create_shader_module_passthrough`): 0.3 s. It hangs on how wgpu numbers its registers: a test holds it.
  Shipped with the game, no player's machine needs DirectX's compiler. No pass stalls for one: it says it is not ready and the list leaves it out.
- **In development**: shaders and numbers read from files, changed in the running game.
- Direct3D 12 and Vulkan both held to the same pictures and benches. They draw as fast; Vulkan compiles and starts much quicker, Direct3D 12 is a hair nearer today's picture. **We work on Vulkan and check both**; the player's default is settled in phase 9.
- For the web later: 68 bytes a pixel and 640 tiles in one texture go over what WebGPU promises everywhere (32, 256), though not over what desktop Chrome gives: part of why the surface's buffer is to shrink. DLSS goes with Vulkan only (its wrapper for wgpu).
