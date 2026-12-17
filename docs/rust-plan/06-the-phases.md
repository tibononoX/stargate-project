# 06. The phases

Part of [RUST_PLAN](../RUST_PLAN.md). One at a time unless the table says they can run side by side; each with the owner's OK, its figures written here when done.

## What it covers

Play in 3D alone. The 2D game, its server and the hub stay as they are, in TypeScript. Playing together is **not a goal of these phases** (the owner, 2026-12-17); what must be right from the first day for it to come later
without a rewrite is kept: the fixed beat, asks apart from rules, the same ground for all to the bit, places with their frame, gates through a `GateAuthority`, others in the same table as oneself.

## The order

Claude's own hours. Put right after phase 1: the trial took 2 h of the 3 to 5 guessed, phase 1 under 2 of its 7 to 11. The rest, guessed then at 67 to 96 h, is cut to a little under a half: both were building anew, held by tests; moving rules until they give today's answers, and looks
until they match, may go slower. The owner's looks and the time between sessions are not in it.

| | What | Ends when | Time |
|---|---|---|---|
| 0 | The trial: **done, 2026-12-17** (`rust-conversion`, 9125815e; WEBGPU_PLAN section 9) | the same picture; the land 30 to 34 % quicker from 1 to 2.5 km, 4 % at 37, the same over a moon; compiled 6 to 19 times faster; a big shader's change in 2 to 5 s, not one | guessed 3 to 5 h, took 2 |
| **1. Ground floor: done, 2026-12-17** (below) | The crates; `base`; jobs; one position; the rules' generator; shader structs from one writing; the passes' list; window, reload, profiler; today's answers; the docs' checks and limits, `MAP.md`; GitHub's checks | one rule runs on both sides and agrees; the trial's land drawn by the new frame list; a file too long or without a page fails the tests | guessed 7 to 11 h, took 1 h 50 |
| **2. Worlds** | `rules`, `world`: facts to tiles, relief, water, climate, covers, places | today's answers met for the 8 stored worlds and 1,000 seeds' facts; a tile's time known | 5 to 8 h |
| **3. Land and sky** | Pieces, land near to far, sea, sky, air, aurora, shadows | the land's surface kept, tried first; a free camera from the ground to space over any seed, and one walks on it, plainly; pictures as today | 4 to 6 h |
| **4. What grows and lies** | Trees, stones, grass, things; the card's picking | edges settled first (four samples, or smoothing over time); a forest as today, faster, nothing read back to draw | 4 to 6 h |
| **5. Play** | `sim`: walking, people, cameras, jumper, space, moons, from world to world | one walks, flies, lands on a moon; a recorded flight ends at the same place each time | 5 to 8 h |
| **6. Gate** | Gate, DHD, kawoosh, horizon, tunnel, a trip in one program; people's and ships' drawing | dial, go through, come out, no load seen | 3 to 5 h |
| **7. Sound** | `sound`, its mixer, every sound | side by side with today's, the owner's ears | 4 to 7 h |
| **8. Screens** | HUD, nav, menus, star map, settings, binds, pads and sticks | everything today's menus do | 4 to 6 h |
| **9. Evenness** | The 30 views, the benches, what was forgotten (a list kept from phase 2 on), lost card, the installer | the owner plays it in place of today's | 4 to 6 h |
| **In all, 2 to 9** | | | **33 to 52 h** |
| 10. Gains that move the look | One tone at the end, the same light on all, smoothing over time, more trees; each shown alone | the owner's yes on each | apart |
| 11. The web | `site`: WebAssembly in Chromium; today's 3D code removed, its viewers on `world` | the site plays it | 4 to 6 h |
| Later | Playing together; missions; buildings and caves; volume in clouds | plans of their own | |


**Moved first, made better after.** Shaders come over by the trial's translator (`toWgsl.mjs`), which gave the same picture in an evening; then each is cut, sorted and kept as part 03 says, against a picture that already matches. Never
both at once: a wrong pixel would have two causes. The same for rules: ported to today's answers, then made eight at a time.

**One thing to play from phase 3 on**: the program always runs, and each phase adds to it. What does not fit together shows at once, not at phase 9.

**Every phase ends with its systems' pages and recipes written, and a fresh reader's trial of them** (part 07): in the hours above.

**Linear light comes in phase 10, not 3**: until then each shader tones as today and the picture can be compared number by number. The frame list keeps its place.

**Side by side**, each in its own session and crate, once 1 is done: 2, 7, 8, and 4's shapes (`forms`). Then 3 and 5 on 2; 4 and 6 on 3. With three sessions, the hours fall on about half as many days; the owner's looks set the pace.

## Phase 1, done (2026-12-17)

**Made**: seven crates (`base`, `make`, `world`, `packet`, `draw`, `desk`, `tools`), 20 system pages, 10 recipes, the docs' check. What each is: `rust/docs/MAP.md`. Figures: RTX 4060 Ti, 2560 x 1440.

| Asked | Came |
|---|---|
| A rule on both sides from one text | the relief and its craters, 100,000 points: 0.2 mm apart on average, 6.4 at most (craters: one point in 100,000 at 34 cm). Eight at a time give the same bits as one. A point: 318 ns alone, 68 by eights; craters 2,433 and 807 |
| | against today's TypeScript on the eight kept worlds: 0.2 mm on average, 3.2 at most |
| The trial's five views, as near and no slower | the same: 0.009 of 255 at most on average by Direct3D 12, 0.066 by Vulkan; 7.9, 8.3, 8.9, 13.0, 17.3 ms (the trial 7.9, 8.4, 9.0, 13.0, 17.2) |
| Programs kept between starts on Direct3D 12 | yes, by us: 5.7 s the first time, 0.3 after |
| A shader changed, towards one second | in part. Vulkan: 0.25 to 0.6 s the relief and the sky, 1.2 to 2.2 the colours and the near land; Direct3D 12: 0.3 to 4.6. A table of numbers: 0.07 s. The covers in a pass of their own, phase 3, are what is left |
| A lost card | met, the same picture to the last number: 0.3 to 0.4 s |
| A frame asks for no memory | ours none, held by a test; wgpu some 260 small pieces, told in part 05 |
| Today's answers | written in 3 min 16 s: 1,000 seeds, eight worlds' maps whole, 48 places on each, a dialled gate. Flight, walking, binds are to be added by the phases that move them |
| The docs' checks | a file too long, one without a page, a door changed alone: each tried on the real tree, each fails |

**Not checked**: GitHub's job has not run (nothing is pushed), though its WebAssembly build was made here; a page itself; another card; a card lost by its driver. The job pool, the cache, the tables and the frames are tested alone: no phase uses them in play yet.

## Going on (the owner, 2026-12-17)

**By itself to the next phase, to the end of 9**, when what the table says is there, tested, its figures here, its pages and recipes made, the fresh reader's faults mended, all committed; the picture today's within its bounds, nothing slower than today's game; no bet failed
beyond what "Risks" answers. Then the next hours put right, its part of the plan read again.

**Stopped, and the owner asked**, when a law or what a phase holds would change; the look would change where it can be seen, or the choice is their eyes' or ears' (the edges as phase 4 starts; left and right of sound; the first menu, once); a phase takes over half again its
highest hours; a permission is refused; money, another computer, or work that could be lost. 10 and 11 are not in it.

**Screens** are made as `docs/UI_STYLE.md` says (the gate room's computer, the owner's baseline since 2026-12-17); the HUD and the nav on the jumper's glass stay as they are.

## Today's game meanwhile

Every change to it after phase 2 starts is made twice. Advice: from the start of phase 2, Play in 3D takes mended bugs only, each noted in the list for phase 9; its state at that commit is what Rust is held to. New biomes, trees
and flight wait for Rust or are done before.

## Risks

| Risk | Seen when | Then |
|---|---|---|
| Tiles too slow on the processor | phase 2 | the card makes them from the processor's plan and choices; a player's reach stays on the processor |
| The rules' generator meets what it cannot do | phase 1, on the hardest rule first (relief, with its craters) | the rule is cut in two; `naga-rust` looked at again |
| Trees at the edge of a rule differ between near and far | phase 4, counted over a million | choice made in whole numbers; the near list wins |
| The look drifts by small steps | every phase | the 30 views; the owner sees pairs, not words |
| HRTF or echoes sound otherwise | phase 7, tried in its first hours | another free set; the owner chooses |
| The web needs what Chromium lacks (threads need special headers; no disk cache of ours) | phase 11, but a build for it runs on GitHub from phase 1 | found the day it breaks, not at the end |
| wgpu changes its ways each few months | any | one version held through the move |
| wgpu itself costs, or keeps something from us (work for the card side by side, mesh shaders ready) | phase 9's benches | `draw` speaks to it at one thin place: a pass alone can go to Direct3D 12 or Vulkan directly, not the game |
| It all takes longer than said | the first phase's real time | said at once, the rest put right |

## What the owner decides

1. **When Play in 3D stops taking new things** (advice: at the start of phase 2).
2. **One change of the worlds at the move**, if the last bits cannot be had as in JavaScript (the owner's rule already lets it).
3. CLAUDE.md's "WebGL only for new things" and "Chromium only" then speak of the 2D game and of today's 3D alone: to be reworded when phase 1 starts.

## Decided by the owner, 2026-12-17

- **"Old GPU is to be ignored, focus on D3D12 and Vulkan"**: no work for cards without them.
- **"Free libs are fine, add what you need"**: no asking library by library in `rust/`. Each is free to use and to ship (MIT, Apache, BSD, zlib or the like), does one thing at an edge or in sums, is named with its reason in its system's
  page, and is credited where the game credits others. In use since phase 1: wgpu and its naga, winit, pollster, glam (vectors), bytemuck (numbers to bytes), libm (sums), crossbeam-queue (jobs), web-time (the clock); to build and check alone: syn, quote,
  proc-macro2. Known to come: cpal (the sound device), hidapi (sticks), gilrs (pads), egui (menus, tuners), tungstenite (the network, later).
  The game's own systems stay ours.
- **Every system documented, as our own framework**: part 07.
- **Play in 3D alone; playing together planned for, not built.**

## Is it the most efficient? (asked by the owner, 2026-12-17)

No plan can promise it; what is measured decides. **Sure**: worlds as values, one position, rules once, the fixed beat, nothing asked for in a frame, the land sorted by kind (the trial's figure). **Bets, each with its test and its way back**:
the land's relief and colours kept, tiles on the processor, our generator of rules, smoothing over time. **Left aside knowingly**: Vulkan or Direct3D 12 by hand for all (more code and harder faults for little, since our frame
is the land's pixels); work that gains under 0.3 ms, until phase 9's benches name it.
