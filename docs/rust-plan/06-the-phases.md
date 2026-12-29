# 06. The phases

Part of [RUST_PLAN](../RUST_PLAN.md). One at a time unless the table says they can run side by side; each with the owner's OK, its figures written here when done.

**This page is the conversion's record.** Phases 0 to 8, 9a and 9b are done (2026-12-23). What was left of 9c, 10 and 11 is in [Finishing the game](14-finishing-the-game.md), which says its order and whose it is; where the two differ, that page wins.

| Part | What it holds |
|---|---|
| This page | What the phases cover, their order and hours, what is left for later, how one phase goes on to the next, risks, the owner's decisions |
| [1](06-the-phases/01-phases-1-to-3-7-and-8.md) | Phases 1 to 3 (ground floor, worlds, land and sky), 7 (sound) and 8 (screens): what each made, its figures |
| [2](06-the-phases/02-from-20-december.md) | The work from 20 December 2026 on, step by step: phase 4 (what grows and lies), 5 (play), 5b, 6 (the gate) |
| [3](06-the-phases/03-phase-9.md) | Phase 9: small moons and near worlds (9a), planets from space (9b), evenness (9c), item by item |

## What it covers

Play in 3D alone. The 2D game, its server and the hub stay as they are, in TypeScript. Playing together is **not a goal of these phases** (the owner, 2026-12-17); what must be right from the first day for it to come later
without a rewrite is kept: the fixed beat, asks apart from rules, the same ground for all to the bit, places with their frame, gates through a `GateAuthority`, others in the same table as oneself.

## The order

Claude's own hours. Put right after phase 2: the trial took 2 h of the 3 to 5 guessed, phase 1 under 2 of 7 to 11, phase 2 an hour and a half of 5 to 8. The rest, then at 28 to 44 h, is cut by a third only: what came so far is held by numbers; looks until they match, and what is felt in the hand, may go slower. The owner's looks and the time between sessions are not in it.

| | What | Ends when | Time |
|---|---|---|---|
| 0 | The trial: **done, 2026-12-17** (`rust-conversion`, 9125815e; WEBGPU_PLAN section 9) | the same picture; the land 30 to 34 % quicker from 1 to 2.5 km, 4 % at 37, the same over a moon; compiled 6 to 19 times faster; a big shader's change in 2 to 5 s, not one | guessed 3 to 5 h, took 2 |
| **1. Ground floor: done, 2026-12-17** (below) | The crates; `base`; jobs; one position; the rules' generator; shader structs from one writing; the passes' list; window, reload, profiler; today's answers; the docs' checks and limits, `MAP.md`; GitHub's checks | one rule runs on both sides and agrees; the trial's land drawn by the new frame list; a file too long or without a page fails the tests | guessed 7 to 11 h, took 1 h 50 |
| **2. Worlds: done, 2026-12-17** (below) | `rules`, `world`: facts to tiles, relief, water, climate, covers, places | today's answers met for the 8 stored worlds and 1,000 seeds' facts; a tile's time known | guessed 5 to 8 h, took 1 h 30 |
| **3. Land and sky: done, 2026-12-17** (below) | Pieces, land near to far, sea, sky, air, aurora, shadows | the land's surface kept, tried first; a free camera from the ground to space over any seed, and one walks on it, plainly; pictures as today | guessed 3 to 5 h, took 2 h 30 |
| **4. What grows and lies: done** (below) | Trees, stones, grass, things; the card's picking; before them crash reports (part 09, 1), the air measured (part 11, A1), grounds that cost only where they are and standing made quicker (08, 2 and 3), smoothing over several frames (09, 2 and 3) | the four samples gone; a forest as today, faster, nothing read back to draw | 9 to 14 h |
| **5. Play: done** (below) | `sim`: walking, people, cameras, jumper, space, moons, from world to world; the worlds' clock as in life (part 04); the ground asked by place and height (08, 7) | one walks, flies, lands on a moon; a recorded flight ends at the same place each time | 3 to 7 h |
| **5b. Planets from space: done** (its rest, 9b, 2026-12-23) | [Part 11](11-planets-from-space.md): a flight that tells pops; detail by what the eye would see, with fades one cannot find; woods that keep their height; mountains, colours, borders and water from high up; the air | the flight has no pop left; the owner has seen the pictures from 3,000, 400, 37 and 5 km | 9 to 16 h |
| **6. Gate: done** (below) | Gate, DHD, kawoosh, horizon, tunnel, a trip in one program; people's and ships' drawing; each gate's own point of origin, ring and DHD (below, "What today's game has gained") | dial, go through, come out, no load seen | 3 to 5 h |
| **7. Sound: done, 2026-12-21** (below) | `sound`: the groundwork of [part 10](10-sound.md): its mixer, the ways to the ear, wide sounds; on it today's gate, jumper, steps, screens, each biome's wind and animals. No weather | side by side with today's, the owner's ears | 6 to 10 h |
| **8. Screens: done, 2026-12-21** (below) | HUD, nav, menus, star map, settings, binds, pads and sticks; streamlined (09, 5) | all a player needs of today's menus, the list of what is kept and dropped seen by the owner with the first one | 3 to 4 h |
| **9. Evenness**: 9a and 9b done; 9c is now "Speed" and "Ready to play" ([14](14-finishing-the-game.md)) | The benches (not the 30 views against today's: the owner, 2026-12-21, "Skip that step for phase 9"), what was forgotten (a list kept from phase 2 on), lost card, the installer; DLSS (09, 4) | the owner plays it in place of today's | 5 to 9 h |
| **In all, 4 to 9** | | | **38 to 65 h** |

**Likely, at the pace so far** (the owner, 2026-12-17: "taking into account the actual time the done phases took in comparison of their planned time"): phases 1 to 3 took 5.5 h of the 19.5 planned for them as each began (1.7 of 7 to 11, 1.5 of 5 to 8, 2.3 of 3 to 5), 28 %. At that pace 4 to 9 take **11 to 18 h**. The status page works it out the same way after each phase: keep each phase's `lo` and `hi` as planned when it began, and write `took`.
| 10. Gains that move the look: now "The new light" ([15](15-the-new-light.md)) | One tone at the end, the same light on all, smoothing over time; each shown alone | the owner's yes on each | apart |
| 11. The web: now "In the browser", the plan of Game - Browser version | `site`: WebAssembly in Chromium; today's 3D code removed, its viewers on `world` | the site plays it | 4 to 6 h |
| Later | Playing together; missions; buildings and caves; volume in clouds | plans of their own | |


**Moved first, made better after.** Shaders come over by the trial's translator (`toWgsl.mjs`), which gave the same picture in an evening; then each is cut, sorted and kept as part 03 says, against a picture that already matches. Never
both at once: a wrong pixel would have two causes. The same for rules: ported to today's answers, then made eight at a time.

**One thing to play from phase 3 on**: the program always runs, and each phase adds to it. What does not fit together shows at once, not at phase 9.

**Every phase ends with its systems' pages and recipes written, and a fresh reader's trial of them** (part 07): in the hours above.

**Linear light comes in phase 10, not 3**: until then each shader tones as today and the picture can be compared number by number. The frame list keeps its place.

**Side by side**, each in its own session and crate, once 1 is done: 2, 7, 8, and 4's shapes (`forms`). Then 3 and 5 on 2; 4 and 6 on 3. With three sessions, the hours fall on about half as many days; the owner's looks set the pace.

## Left for later, by phase

**Read again on 2026-12-29** (F1 of [Finishing the game](14-finishing-the-game.md#the-finishing-touches), on hold by the owner). Done since, by other plans: trees' shadows, a species' making and a world's autumn (phase 4); the shade in the air between peaks (9: L4a); clouds from orbit, with the weather; the sun reworked (19). Still left: the one budget shared by squares, pieces and trees; what the row of phase 5 says; the dial's old answers, let go with the old game (2026-12-26); the glyphs' labels, not looked for in the code.

| Phase | What |
|---|---|
| 4 | The one budget shared by squares, pieces and trees; the woods' colour from afar, read off their trees' pictures (a first guess till then); trees' shadows; a species' making (boughs, leaves, its year, its ages); a world's autumn, its barks' tints, its flowers' colours (today's `forms.ts`); what the gate keeps off it |
| 5 | (The small moons and two worlds drawn at once: sub-phase 9a.) Other planets' grounds in the sky, seen from space (`u_planetGrounds`, `u_planetNear`): plain balls till then |
| 6 | Today's answers dial by modes its engine does not know (`dial.ts`): to be written again by the true ones; the show's tables of addresses |
| 8 | The glyphs' labels; the map's numbers set by hand (the graphics options' own numbers: done, `Reach`) |
| 9 | Shade in the air between peaks (part 11, B3; the owner, 2026-12-21: "Leave it for phase 9"). Which is right, to choose when today's need no longer be matched: the land near passes no mountains to its covers (`coverWeights`' `belts`), the map's covers and the gate's biome do, as today's. What today's game changes after 0f9e809b: the table "What today's game has gained", below. What looks like a fault of today's, kept as it is, for the owner to say: other galaxies a quarter turn away from the stars; three of the ground's cracks fainter than written, by the browser's compiler; a moon seen from 12 km has its ground in two tones with hard edges |

**Not now** (the owner, 2026-12-21): "We won't need human marks for now" (cities, fields, greenhouses seen from orbit); "Clouds for later" (clouds and their shade, with the weather).

**To do after the culling** (done for the bake, 2026-12-22: 9b, h) (the owner, 2026-12-21: "It'll need improvement but all that matters is that the consistency of the planet hold until it's not visible anymore (becomes a dot as we're far away), so put it on the list of things to do"): today's `surface.ts`'s two gains brought into the one land shader every world is baked with (phase 8's globed, from each world's own cubes): mixing by how much the ground rises within a pixel (snow lines, coasts and plains crisp, ranges mottled), and edges a texel wide, never stairs; so the world one is on, the others, the sky's balls and the star map get them at once, and a planet stays one planet from the ground to a dot.

**To do after phase 9** (the owner, 2026-12-21): rework the sun as it is drawn, its colour and its light in space, and how it lights the ground; here realism may give way a little, for worlds that look more of science fiction (some artistic liberty).

## What today's game has gained since 0f9e809b

Read at 56a2dc10 (2026-12-17). More may come before Sunday: `git log 56a2dc10..rebuild`, each read and given its row here.

| Commit | What | In Rust |
|---|---|---|
| 7659c158, 56a2dc10 | **Each gate its own point of origin**, drawn from its address (`packages/shared/src/origin.ts`, `originGlyphs.ts`), one glyph to the rules (41), in no address; where each symbol is on a gate's ring and DHD, by its address (`ring.ts`), read by the dialling too; the ring stands with it on top. Worlds whose own the show tells keep it. Every gate reaches every other | `rules` was moved before it: `address.rs`, `glyphs.rs`, `gate.rs` and `gate/run.rs` put right, `origin` and `ring` added, the dialling's answers written again. First thing in phase 6. Its symbol drawn on the ring in relief, on the DHD and in the address book |
| 0818cf13 | **1x on the clock is real life**, and the default; its moment the real date's; Held, 1x, 10x, 60x, 300x | As part 04 has it: `dayClock.ts` is what to hold it to (phase 5) |
| 2c6074d2 | **The star map counts its speeds from real life**, up to a hundred years a second; days and rounds told in life's own lengths (`maps/mapSpeeds.ts`, `lightWords.ts`) | With the star map, phase 8 |
| 59da32f5 | The land spiky at take-off: the HUD's picture left on a unit the land reads | Nothing: pictures are bound by name, none is shared |
| eeede8d5 | The ground gone coming down from space: a choice kept from the beat before | Nothing of its code. The case is kept: phase 5b's flight comes down over K'Tau too, from space to under 1,000 m |
| Docs alone | Naming the planets in the show's way, kept for later ([PLANET_NAMES](../PLANET_NAMES.md)); how the points of origin are drawn (`docs/point-of-origin/`) | Names: not begun; they will come from a world's address, so leave them one place to be asked from (`rules`) |

## Going on (the owner, 2026-12-17)

**By itself to the next phase, to the end of 9**, when what the table says is there, tested, its figures here, its pages and recipes made, the fresh reader's faults mended, all committed; the picture today's within its bounds, nothing slower than today's game; no bet failed
beyond what "Risks" answers. Then the next hours put right, its part of the plan read again.

**Stopped, and the owner asked**, when a law or what a phase holds would change; the look would change where it can be seen (but as parts 08, 09 and 11 say, agreed), or the choice is their eyes' or ears' (trails of the new smoothing that cannot be mended; left and right of sound; the first menu, once); a phase takes over half again its
highest hours; a permission is refused; money, another computer, or work that could be lost. 10 and 11 are not in it.

**From the owner, 2026-12-20**, through the session that started this one:

- **How exact** ("The gate's machinism needs to be 1:1, Jumper too, but for trees and rocks etc, it can differ, as long as it looks good and coherent"): the gate's machine (dialling, rules, kawoosh, horizon, trip) and the jumper stay today's to the bit. What is drawn of nature (trees, rocks, plants, grass, and what is left of them: the hand-made kinds, a lying tree's slope, far woods' pops) is ported the most efficient way, judged by looking right and coherent: no answers to the bit, no long comparisons there.
- **Heavy tests once a phase** ("heavy tests only once per phase", "speed up"): desk's all, the whole pictures, memory and world's all run at a phase's end; between steps only the step's own tests, clippy on what changed, the docs' check.
- **Spend with care** (74 % of the week's use gone; "skip the pictures comparisons for ME and to be conservative about the tokens"): no pictures or side by sides made for the owner, no asking for their eyes; a test's own pictures stay. Read only the part of a file that is needed, short outputs, a helper only when it saves more than it costs.
- **The gate's lights much dimmer** ("the gate's lights (chevrons & kawoosh/event horizon) should be much dimmer than the current webgl version, as it's too bright right now (during the night at least)"): a wanted difference from today's. The machine stays exact; the light the chevrons, the kawoosh and the open horizon give (their glow, their bloom, what they cast on the land) is multiplied down overall by a few numbers in one place, laid over the exact port after it is checked, and judged from the numbers. No rule of its own for the night (corrected the same day: "Just make its light behave realistically, don't make a special rule for the night, just dim it overall"): a real source of light, the same at any hour, that only looks stronger when the rest is dark.
- **Planets from space after phase 6** (the owner, 2026-12-20, replacing "after phase 9": "Phase 5 isn't finished, have it finish it after finishing phase 6, then start phase 7 and continue on"): the rest of phase 5b (part 11, steps 2 to 6, each world's air true to life by its own composition and density) comes once phase 6 is done, then phase 7 and on.
- **Phases 7 and 8 apart** (the owner, 2026-12-21: "let our current one keep working on planet from space", "start two new sessions in parallel for 7 & 8"): phase 7 (sound) and phase 8 (screens) are done by two other sessions, each in its own worktree cut from `rust-conversion` (branches `rust-phase7-sound`, `rust-phase8-screens`), merged later only with the owner's OK. This branch does the rest of 5b, then the leftovers of phases 4 to 6 (~~the jumper's other seats~~, ~~walking near the jumper asking for memory each beat~~ (both done 2026-12-21), ~~hands clear of rocks~~, ~~the map view among the cameras~~ (both done 2026-12-21: today's `clearOfWalls`; the map open takes the camera on foot up to its map view, as today's M); not the woman: the owner, 2026-12-21, "not bother with the woman character") until 7 and 8 are back; its edits to shared files (desk's frame and window, Cargo.toml, MAP.md, this part) kept small.

(The status page of the next two paragraphs was stopped on 2026-12-23: the overview has its place, [WORKFLOW](../WORKFLOW.md), 8.)

**The status page** shows each phase by itself (the owner, 2026-12-17). Its `phases/pN` holds `plain`, `lo`, `hi`, `startedAt`, `endedAt`, `took`, and three lists of short plain sentences: `brings` (before), `results` (what came, with figures) and `left` (to watch, or left for later). As a phase ends, write `results`, `left` and `guess` (the hours first planned).

**Effort** (the owner, 2026-12-17: "if you deem it's necessary to switch to High, inform me on the dashboard"): the work starts on medium. Where it struggles, write in `status/now` the field `advice`, one plain sentence with its reason, e.g. "Switch the Rust session to High effort: smoothing over several frames has failed its checks three times." It shows in amber, not red, and nothing waits for it: go on meanwhile. Clear it (`advice: ""`) once the effort is changed or the trouble is past. When: the same step failing its checks three times, a phase past its highest hours, or a fault one cannot find the cause of after an hour. Not for a step that is merely long. Switching back to medium afterwards: advised the same way.

**Screens** are made as `docs/UI_STYLE.md` says (the gate room's computer, the owner's baseline since 2026-12-17); the HUD on the jumper's glass is made anew, [part 12](12-the-jumpers-hud.md) (the owner reopened it, 2026-12-21).

## Today's game meanwhile

Every change to it after phase 2 starts is made twice. Advice: from the start of phase 2, Play in 3D takes mended bugs only, each noted in the list for phase 9; its state at that commit is what Rust is held to. New biomes, trees
and flight wait for Rust or are done before.

## Risks

| Risk | Seen when | Then |
|---|---|---|
| Tiles too slow on the processor | phase 2 | the card makes them from the processor's plan and choices; a player's reach stays on the processor |
| The rules' generator meets what it cannot do | phase 1, on the hardest rule first (relief, with its craters) | the rule is cut in two; `naga-rust` looked at again |
| Trees at the edge of a rule differ between near and far | phase 4, counted over a million | choice made in whole numbers; the near list wins |
| The look drifts by small steps | every phase | each phase's own pictures and tests; no 30 views against today's in phase 9 (the owner, 2026-12-21) |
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
- **A result that differs from today's is no fault by itself**: "we're converting our engine, if the result differ it's not important" (of a gate that stands elsewhere). Today's answers and pictures are a means to find mistakes: a difference is understood, then kept if ours is as good. Never a rule twice, nor code made worse, to match them.

## Is it the most efficient? (asked by the owner, 2026-12-17)

No plan can promise it; what is measured decides. **Sure**: worlds as values, one position, rules once, the fixed beat, nothing asked for in a frame, the land sorted by kind (the trial's figure). **Bets, each with its test and its way back**:
the land's relief and colours kept, tiles on the processor, our generator of rules, smoothing over time. **Left aside knowingly**: Vulkan or Direct3D 12 by hand for all (more code and harder faults for little, since our frame
is the land's pixels); work that gains under 0.3 ms, until phase 9's benches name it.
