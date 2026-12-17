# Play in 3D on WebGPU: what it would take, and what it would give

The owner, 2026-12-16: "tell me what it would take to convert all of our 3D game to WebGPU [...] include architecture changes if needed, the way we use textures etc, and
what are the best efficient stuff we'd gain from webGPU as we complexify". Nothing is started, nothing is decided. Phase 0 below is made to settle it with figures.

## 1. What there is to convert (counted 2026-12-16, at bf895611)

| | |
|---|---|
| Files Play in 3D loads | 406, some 118,600 lines |
| Those that call WebGL | 49, some 25,800 lines, 3,600 calls |
| Those that hold shader text | 71, some 11,900 lines of GLSL without its comments |
| Programs the first load waits for | 62 (frame-rate-plan/05) |
| Drawing files the 2D game uses too | 14, 4,750 lines: the gate, the DHD, the kawoosh, the person, the program loader. Copied, never changed (CLAUDE.md, "The 2D game is a separate game") |
| Tests that read shader text | some 45 files |

The rest (the map, the rules of where things stand, flight, sound, the panels) does not know how it is drawn, and stays.

**All or nothing for a frame.** WebGL and WebGPU share neither a depth buffer nor textures, so a frame cannot be half of each. The new renderer is built beside the old one,
behind a switch, until its pictures are the same. Until then every change to the look is made twice, or waits: `tuner/camera/` had 356 commits in its first eight days.

## 2. What was measured

**Compile time**, one land-like shader made up for it (noise of 6 octaves, craters of 27 cells, many branches), the same text in both languages, never compiled before. Claude's
browser pane, Chromium 156, RTX 4060 Ti; two other sessions' games open, so the seconds are too long, and only the two sides' ratio counts.

| Its parts | WebGL (Direct3D 11) | WebGPU (Direct3D 12) |
|---|---|---|
| 4 | 0.5 s | 0.5 s |
| 12 | 1.5 s | 0.7 s |
| 30 | 7.5 and 8.7 s | 2.5 and 2.7 s |
| 60 | 28.0 and 17.7 s | 5.7 and 4.2 s |

WebGL's time grows faster than the shader, WebGPU's in step with it: the bigger the program, the more is gained. Our real shaders were not tried.

**Not measured: the frame rate.** The same sums on the same card cost about the same. Most of our frame is the land's pixels, so a plain translation gains little or nothing
there, and a first version is often slower. What gains is section 4, which WebGL cannot do.

**What this card offers** in that Chromium: 48 textures a shader (WebGL: 16; a page must ask, 16 is what every card promises), 16 samplers, 16 storage buffers of up to 2 GB,
8 storage textures read and written (texture-formats-tier2), subgroups, 16-bit floats, timestamps, 64 bytes of immediates, 4 bind groups.
**Not offered**: many draws in one call (multi-draw indirect: experimental, behind a flag), tables of any number of textures (bindless), mesh shaders, ray tracing on the card.

## 3. The architecture it asks for

| Today | With WebGPU |
|---|---|
| State set call by call, each renderer putting back what it changed | Pipelines: shader, blending, depth and formats fixed together, made ahead; passes declared in one list (a small frame graph) that says what each reads and writes |
| Some hundreds of uniforms sent one by one | Four groups by how often they change: 0 the frame and the world (today's `World_`, `Gate_`, `Torch_`, `Mounds_`, which go over nearly as they are; shadow maps; the air's tables), 1 the land's data, 2 materials, 3 the draw |
| Textures on fixed units, 32 in all, 16 a program | Bind groups: the units' bookkeeping goes, and so does the limit that kept the air's table out of the near land's program |
| GLSL composed from pieces of text, `#if` among them | WGSL composed the same way. No overloaded functions, no `? :`, no `#if`; `fwidth` and `texture()` inside a branch that differs by pixel are refused (gradients worked out before it, or a level given) |
| Transform feedback (grass), one triangle over a texture to compute something (map tiles, patches, lattices, the air) | Compute shaders |
| Reads back through fences | `mapAsync`, the same beat or two late |
| Depth cut in halves by `depthRange` | One 32-bit float depth, reversed, from the cockpit to the planets |
| `generateMipmap` | A pass of our own |

**Textures.** Only what is filtered stays one; the rest are numbers packed into pixels, and become buffers with named fields.
- **To storage buffers**: the land's patches (heights, slopes, water, craters: RGBA32UI atlases), the lattices' places, the "which patch is drawn here" windows, the tiles' lists, the planets' air
  numbers. Adding a field is then a line, not a repacking; the covers are no longer held to 32 by their bits.
- **Stay textures**: the ground's paint, the trees', grass's and things' pictures, the map's tiles, the sky and air tables (3D textures where they are flattened today).
- **Shadow maps** in one array, one binding for all.
- **Samplers apart from textures**: some six for everything.
- **The land's once-a-pixel buffers** are 80 bytes a pixel, some 295 MB at 2560 x 1440: worked out in tiles by compute, part of them need not be kept.
- **Compressed pictures (BC7)** take a quarter of the memory. WebGL can too, but ours are drawn at load: a compute shader can compress them there.

## 4. What it gives as the game grows, the most useful first

1. **The land by tiles, each with only what it needs.** What worked best lately was cutting big programs up (frame-rate-plan/05: the relief apart, 21 to 11 ms). Compute takes it to its end: each square of
   8 pixels sorted (sea, snow, forest floor, lava, near, edge), each kind coloured by its own small program, run only where it is. A new cover or biome then costs where it is seen.
2. **Trees, grass, stones chosen by the card.** Today the card works out where they stand, the page reads them back, culls by tile and sends the draws. The card can test each one against the view and
   against last frame's depth, choose its level and write its own draws, with nothing read back (but what one walks into). This is what allows many times more.
   No multi-draw: one indirect draw a mesh and level, some dozens, which is fine.
3. **Many lights and fires.** Lava, lamps, torches, gates, engines sorted by square of the screen, each pixel asking only those that reach it, in place of the ten nearest volcanoes for all.
4. **Things that live on the card**: embers, ash, rain, spray, footprints, grass that bends, the kawoosh as a fluid.
5. **Air with volume**: fog in valleys, sunbeams, clouds one flies through, kept in a 3D grid and refined over frames.
6. **The first load**: 3 to 5 times less compiling (section 2), without the 4 s the window holds still at its first draws.
7. **Work shared over frames**: the light bounced off the land, soft shadows far off, by compute at low resolution.

Not from WebGPU, and possible now: temporal anti-aliasing and upscaling, BC7, fewer programs. Also, the page's own work (4 to 5 ms a beat) is not what limits us today.

## 5. Risks

- **Small objects made every frame** (encoders, passes, views): three.js users report pauses from the memory being cleaned up. Bind groups and views kept, draws in render bundles.
- **The same picture**: rounding differs a little, and grounds made from noise can move. Each function checked by running both versions on the same numbers, then pictures held to part 08's bounds.
- **Who can play**: Chromium only already. Old cards without Direct3D 12 would lose Play in 3D, unless both renderers are kept, which means every change made twice for good.
- **Our tools**: timers (rounded to 0.1 ms unless a flag is set), `landProfile`, the shots, the shaders' tests.

## 6. Phases, if it is done

Times are Claude's own, guessed from the lines to write and the checks; the owner's looks at each phase come on top.

| | What | Time |
|---|---|---|
| **0. The trial** | The land from 700 m up alone, on real worlds, behind a switch: its passes in compute, by tiles. Measured: compile time, ms, memory, the picture | 2 to 3 h |
| 1. The ground floor | Device, pipelines, groups, frame graph, WGSL's shared pieces, the two-version checker | 1 to 2 h |
| 2. The world's data | Map tiles, patches, lattices by compute, into buffers | 2 to 3 h |
| 3. Land, sea, sky, air, shadows | The bulk of it | 4 to 6 h |
| 4. Trees, grass, things | Chosen by the card | 3 to 4 h |
| 5. Gate, kawoosh, DHD, jumper, people, panes, star map | Copied from the 2D game's where shared | 3 to 4 h |
| 6. The switch | On by default, the WebGL version of Play in 3D removed, tests and docs | 1 to 2 h |

**Go on after 0 only if** the picture is the same, the land takes no longer than now (better: a third less), and its programs compile at least twice as fast.

**To decide, by the owner:** whether to do phase 0; then, if it passes, when the look stands still for phases 1 to 6, and whether cards without WebGPU are dropped.

## 7. Or something stronger, standalone?

The owner, 2026-12-16: "Is WebGPU the best choice or is there even better? I'm not afraid of going standalone". Claude's advice: WebGPU in the desktop app, its shaders written so that a
standalone game can take them later. Not decided.

| | What it adds over WebGPU in Chromium | What it costs |
|---|---|---|
| **WebGPU in our Electron app** | Already standalone to the player. We choose Chromium's version and its flags there: multi-draw indirect could be tried (not tried yet) | Section 6 |
| **wgpu, native (Rust)** | The same shaders, WGSL. Bindless, multi-draw indirect with its count; mesh shaders (experimental), ray queries (experimental, Vulkan); DLSS by a wrapper, Vulkan only | The renderer again in Rust; then either all 118,600 lines of the game, or TypeScript kept and joined to it; panels, tools and the hub made again or left in the browser; the website no longer plays it |
| **Vulkan or Direct3D 12 by hand** | All the card has, as soon as it has it, and the finest control | As above, plus memory and synchronisation by hand: the most code, the hardest bugs |
| **Unreal, Unity, Godot** | Lighting, streaming, upscalers, editors ready made | Our worlds, made by rule on the card, written again their way; the look fought for against the engine's; no longer coded by hand |

What native alone gives is not what holds us back: our frame is the land's pixels, few triangles, few draws. Of that list DLSS would help most, and an upscaler of our own can be written in WebGPU.
**When to go native:** once the WebGPU version stands and something measured needs it (DLSS, ray-traced light, Chromium's own cost).

## 8. The three ways, timed

The owner, 2026-12-16: "Estimate how long it would take to do the Rust full conversion, the Rust partial conversion, and the WebGPU switch [...] If we rewrite the game, it's to make it future
proof, so we don't hit hard limits later on". What Play in 3D loads, without its comments, in millions of characters: rules and simulation 2.44, drawing and shaders 1.52, sound 0.62, panels
0.37; its tests 1.44 more.

Claude's own hours, guesses: writing is the small part (some 1 h for the drawing, 6 for everything), the rest is compiling, comparing pictures and numbers, mending. No Rust has been tried here.

| | WebGPU switch | Rust core in our app | All Rust, standalone |
|---|---|---|---|
| Drawing, its shaders | 16 to 24 h | 21 to 31 h | 16 to 24 h |
| Heavy sums (planets, land, trees) | stay | 9 to 14 h | with the rules |
| Rules, flight, simulation | stay | stay | 14 to 20 h |
| Sound | stays | stays | 6 to 10 h |
| Panels; tuners and testers | stay | stay | 11 to 18 h |
| Window, input, network, saves, updates | stay | stay | 4 to 6 h |
| Tests | within | within | 4 to 6 h |
| **In all** | **16 to 24 h** | **30 to 45 h** | **55 to 85 h** |
| All Rust later, on top | 50 to 80 h (its shaders kept, the rest of its drawing code written again) | 30 to 50 h | done |

**The Rust core**: the drawing and the heavy sums written in Rust with wgpu, compiled to WebAssembly and run inside today's app and site; React's panels, the sound, the flight and the tools stay in
TypeScript. The same Rust compiled for Windows is the standalone game's, and there wgpu has what Chromium has not. Its limits while inside Chromium are Chromium's (section 2).

**Advice, given that aim:** the Rust core, its trial first (phase 0 in Rust, 3 to 5 h). It replaces section 7's advice (TypeScript first), which would have the drawing code written twice on the way to
standalone. The trial's bounds stay phase 0's, with two more: a shader's change seen in the running game within a second or so, a Rust change within some ten.

## Sources

Native: [wgpu's features](https://docs.rs/wgpu/latest/wgpu/struct.FeaturesWGPU.html) (31.0.1), [dlss_wgpu](https://github.com/bevyengine/dlss_wgpu), [Dawn's multi-draw indirect](https://dawn.googlesource.com/dawn/+/refs/heads/main/docs/dawn/features/multi_draw_indirect.md).

Chrome's own: [from WebGL to WebGPU](https://developer.chrome.com/blog/from-webgl-to-webgpu) (clip space, mipmaps, pipelines), [Chrome 131](https://developer.chrome.com/blog/new-in-webgpu-131) (multi-draw
indirect), [142](https://developer.chrome.com/blog/new-in-webgpu-142) (storage textures), [149-150](https://developer.chrome.com/blog/new-in-webgpu-149-150) (immediates),
[121](https://developer.chrome.com/blog/new-in-webgpu-121) (DXC, timestamps). Users' complaints, no benchmark: [three.js forum](https://discourse.threejs.org/t/the-dawn-of-inadequacy/95624).
