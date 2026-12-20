# 06. The phases

Part of [RUST_PLAN](../RUST_PLAN.md). One at a time unless the table says they can run side by side; each with the owner's OK, its figures written here when done.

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
| **4. What grows and lies** | Trees, stones, grass, things; the card's picking; before them crash reports (part 09, 1), the air measured (part 11, A1), grounds that cost only where they are and standing made quicker (08, 2 and 3), smoothing over several frames (09, 2 and 3) | the four samples gone; a forest as today, faster, nothing read back to draw | 9 to 14 h |
| **5. Play** | `sim`: walking, people, cameras, jumper, space, moons, from world to world; the worlds' clock as in life (part 04); the ground asked by place and height (08, 7) | one walks, flies, lands on a moon; a recorded flight ends at the same place each time | 3 to 7 h |
| **5b. Planets from space** | [Part 11](11-planets-from-space.md): a flight that tells pops; detail by what the eye would see, with fades one cannot find; woods that keep their height; mountains, colours, borders and water from high up; the air | the flight has no pop left; the owner has seen the pictures from 3,000, 400, 37 and 5 km | 9 to 16 h |
| **6. Gate** | Gate, DHD, kawoosh, horizon, tunnel, a trip in one program; people's and ships' drawing; each gate's own point of origin, ring and DHD (below, "What today's game has gained") | dial, go through, come out, no load seen | 3 to 5 h |
| **7. Sound** | `sound`: the groundwork of [part 10](10-sound.md): its mixer, the ways to the ear, wide sounds; on it today's gate, jumper, steps, screens, each biome's wind and animals. No weather | side by side with today's, the owner's ears | 6 to 10 h |
| **8. Screens** | HUD, nav, menus, star map, settings, binds, pads and sticks; streamlined (09, 5) | all a player needs of today's menus, the list of what is kept and dropped seen by the owner with the first one | 3 to 4 h |
| **9. Evenness** | The 30 views, the benches, what was forgotten (a list kept from phase 2 on), lost card, the installer; DLSS (09, 4) | the owner plays it in place of today's | 5 to 9 h |
| **In all, 4 to 9** | | | **38 to 65 h** |

**Likely, at the pace so far** (the owner, 2026-12-17: "taking into account the actual time the done phases took in comparison of their planned time"): phases 1 to 3 took 5.5 h of the 19.5 planned for them as each began (1.7 of 7 to 11, 1.5 of 5 to 8, 2.3 of 3 to 5), 28 %. At that pace 4 to 9 take **11 to 18 h**. The status page works it out the same way after each phase: keep each phase's `lo` and `hi` as planned when it began, and write `took`.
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

## Phase 2, done (2026-12-17)

**Made**: `rules` (what a seed is: 1,000 seeds' facts, calendar, weather, the gate's run, colours), `world` (map, plan, tiles, places, ground, a world's numbers, several worlds at once), `today` (what compares), 15 more pages. Times: a Ryzen 7 5800X3D, the pool its six threads.

| Asked | Came |
|---|---|
| Today's answers, 1,000 seeds' facts | every name, over all of them; `fromSun` to 1e-10 degrees, the rest to the last places |
| The 8 stored worlds' maps and plans | every list to the bit; the first at the game's own 96 cells too |
| A tile's time (the bet: 10 ms a core) | **3.7 ms**, lists and rule, where JavaScript takes 55 to 90; 1.7 mm from today's on average, 6 cells of 331,000 over 1 m. The processor makes them: the bet is won |
| A whole map | 160 ms with the pool, 360 on one thread; today 2,200 |
| Where the gate stands | from the seed alone 47 of 48 as today; seed 1017's elsewhere, a try being 0.999 degrees steep here and over 1 there |
| Trees, stones, small things | from the seed alone, eight worlds, eleven places each: of 14,149 trees none missing or added, 3 of another age; 75 of 37,060 big things and 4 of 21,277 small ones differ, each on the edge of a rule. 16 ms a square of 360 m, on one core |
| The ground, its water, climate, cover | 384 places, from the seed alone: 2 mm on average, 9 cm at most; two covers of some 270 differ, where today's processor and today's card do not agree |
| Several worlds | eight asked together all ready in 0.9 s; 33 MB each, and 0.35 a square. A beat asks for no memory |
| The docs | a fresh reader, six questions: 14 faults, all mended, three of them in the code (a reader of the ground kept another world's; a cache lost rooms; a number added broke the kept answers) |
| Any seed | 60 drawn at random: whole, their squares meeting to the last number |

**Not checked**: a world by its look (nothing draws one yet: phase 3); the card making tiles or places by these rules; a world without air among the eight.

(**Made one on 2026-12-20**: see "Where it stands".) **Two rules were still written twice** as phase 2 ended, against law 4: the relief in 64 bits that judges a gate's ground (`map/own.rs`), and the covers' chain of the gate's biome (`map/covers.rs`, with the lava). In 32 bits three cells of 442,000 tip over the limit of a slope, and a whole world's gate moves. Both go when today's game need no longer be matched.

## Phase 3, done (2026-12-17)

**Made**: the land drawn in pieces made by the card, its finer relief kept in pages (tried first, [part 03](03-the-drawing.md)); other planets and moons as worlds; the sky, the light and the seasons at any hour; hills' shadows, northern lights, the ground's textures; one depth from 5 cm to other planets. `desk --world=<seed>`: any world whole, from its seed alone, flown over from its ground to space or walked on. Seven more pages. Figures: RTX 4060 Ti, 2560 x 1440, Direct3D 12.

| Asked | Came |
|---|---|
| Pictures as today | eighteen views, from a seed, a place and an hour alone: 0.0007 to 0.043 of 255 from today's on average, a moon's 0.12; 99.9 % of pixels within 1, a moon's within 3 (by Vulkan 0.01 to 0.06, the moon 0.16 and within 4). Standing 2 m up, and on the giant's moon, all but the shadows of what stands there |
| | what they show: day, dusk, night, a low sun, mist, northern lights; from 2 m to 3,000 km; worlds wooded, cold, dry, a giant's moon, three suns, a moon without air |
| Every number told | the shaders' 96 names of the sky and 30 of the land, the ground's 22 textures at ten sizes: today's |
| Nothing slower | the land, ms, today's game first, with nothing standing on it: standing 11.2 and 10.8; 300 m up at dusk 13.2 and 9.8; 1 km 14.4 and 7.3; 37 km 13.2 and 8.6; 3,000 km 10.9 and 10.7; a moon 17.2 and 4.7. The sky at 1 km 1.4 and 1.9, less elsewhere: one cannot tell it in a frame, 9.2 against 15.8 |
| A beat | 1.1 ms of the processor's, 1.7 at most in a flight to space and back; it asks for no memory |
| A world there | 0.6 s its land's facts and its gate, 1 to 1.5 s all it shows, programs kept |

**Not told apart**: the time pieces, pages and shadows take in the frames that make them.

**Put off, with its reason**: squares packed to half their room (45 MB in all: not worth their reading slower); one budget for squares, pieces and trees (with the trees, phase 4).

## Where it stands: at work again since Sunday 20 December 2026, 05:04

Phase 3 is done; phase 4 began on 2026-12-20. Done since, in order:

- **`rebuild` merged in** at 56a2dc10 (f149ee7d), the plan copied over from the main folder (8f606c9b): this branch's copy is the true one from then on.
- **The rules written twice are one** (2026-12-20). The relief that judged a gate's ground in 64 bits, the covers' chain, their shares (a third copy, `numbers/weights.rs`), the shores, the feet and the cut of the land at the gate: all gone, the land's own rules asked in their place, eight places at a time (`world/rules/gateLand.wgsl`, `mapCover.wgsl`; `rust/docs/systems/the-gates-place.md`). **What moved**: 3 cells of 442,368 on the other side of the gate's 1° on the eight kept worlds; 126 map cells of 228,096 with their neighbour's cover (those that stand on a border: now as the card draws them); so 9 gates of 40 drawn elsewhere than today's, seed 161's among the eight, and a world's trees a little other (a species' size by thousandths, here and there another species for a kind). Our own gates are kept (`world/tests/given/map/ours.jsonl`). **What is compared with today's at a gate says where today's stood** (`Stand::At`; `desk --gate`, told by `whole.mjs` and the tests from today's answers): the ten whole views and the land's numbers are held as before, the dry world's (161) too. Nothing slower: eight worlds together 1.4 to 1.6 s where the commit before takes 1.8 to 2.1 on the same morning.
- **Still held twice, each with its reason**: the rolling land (`mid_of`, 64 bits): the search for where it slopes least under a gate takes differences over 200 m, which 32 bits cannot tell at its noise's size; what it finds is a number the rule reads. The trees' kinds (`numbers/kinds.rs` and the card's `pass_grown.wgsl`): the card's has no door to be asked by; made one as phase 4 moves the trees. The map's own making (plates, climate, rivers) is the processor's alone and is no rule of land.

- **Phase 3's fresh reader** (2026-12-20): six tasks tried from its seven pages and their recipes alone. Nine faults, all in the pages, all mended: a pass left out of MAP's frame; the recipes of a frame's number said nothing of a whole world, whose block `Over::at` fills and `Scene::told` writes; two doors that named what is private or left out what is called; no way in for a new texture of the ground; `--shot` and `--from` not told; when the hills' shadow is drawn again, in part.
- **Phase 4, crash reports** (part 09, 1; 2026-12-20): done. A fault on any thread, or an error that ends a run, leaves `rust/logs/fault-<ms>.txt`: the fault, the build, the world, the eye, the moment, the card and its driver, the settings, the pass being drawn, the log's last lines, the trace; nobody's name in it; the last ten kept. `desk --from-report=<file>` opens the same world, place and moment: the same picture. A run that ends without a word is said at the next start. Its page: `rust/docs/systems/crash-reports.md`.

- **Phase 4, the air measured** (part 11, A1; 2026-12-20): no plain fault, nothing mended, the picture stays today's. The Earth's air by our sums sends up what the Earth's does (0.026, 0.051, 0.110 of a white ground's light, straight down at noon). World 3000 is veiled by its own haze, by any air's blue over dark woods, and by the eye, 44 % more open at 3,000 km than on the ground: the figures and what phase 5b does of them are in part 11, A.

- **Nothing could be timed from 06:20 to 06:50 on 2026-12-20**: a game left running took 98 % of the graphics card, and every time came out four to six times too long. Before any timing, look: `nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader`; a card in use by another program gives no figure worth keeping, and a run just after one drifts by up to a millisecond: time the two things compared one after the other, twice.
- **Standing on the ground, pass by pass** (2560 x 1440, Direct3D 12, 2026-12-20): 11.0 ms, of which `edges` 9.3 (the near ground by its own triangles, every pixel of it, with its textures and its parallax), `pack` 1.25, the smoothing 0.24, the sky 0.29, the rest 0.2. So nothing but the near ground's own cost counts there: part 08, 3. **What the 9.3 are made of** (tried by turning each off, 2026-12-20): the ground's parallax 0.8 ms, its near textures 1.1, and **7.3 for all the rest**: the same covers, light and air as the far land's, but worked out the slow way, each near pixel by its own triangles (drawn a second time: `pack` has them already), its finer slopes read again, fourteen numbers carried across each triangle. The far land's way does a whole window of it in 2.3 to 4.7 ms. So of part 08, 3: step 1 (the near ground coloured from what `pack` laid, in sorted squares) is worth some 3 ms of the 11; the parallax and the textures together under 2; the rest is for the covers (2) and the ground kept in rings (3).
- **How step 1 is to be done** (read in `draw/shaders/made/pass_near.wgsl` against `pass_colour.wgsl`, which differ by some 360 lines, most of them the near ground's own block): a kind of tile more in `sort` (near: within `u_nearTo`), its program the far colour's with that block in it, its numbers from `fromG` in the place of what the triangles carried. What does not come over as it is: (a) the near program takes its finer slopes, its craters and its water from its pieces' pages at each pixel (`slopesAt`, `riversOver`): `pack` already lays the slopes; the rivers drawn over are to be laid by it too, or read again from the page by the pixel's place in its piece, which `pack` must then keep; (b) it takes how fast the ground's place changes from one pixel to the next (`dpdx(v_at)`, `fwidth`) for its textures and its parallax: from the packed picture these are wrong where a hill stands before another, and are to be worked out from the pixel's width (`g_L`) and its slope instead. Held by our own pictures before and after (standing, 300 m, the gate's berm in view), not by today's.
- **Phase 4, edges smoothed over several frames** (part 09, 2 and 3; 2026-12-20): done for the land and the sky, taken before the grounds because the near ground's quick way needs it. One sample a pixel; each frame seen a hair aside, laid over the picture before, carried to where things are now from the eye alone and held within what its neighbours show. `Four`, `FourDepth` and `copy` are gone (16 bytes a pixel less in all). The setting, changed live: over several frames (the default), in each frame alone, not at all (`--edges`, E in the window). Against today's pictures, which have four samples: not smoothed 0.01 to 0.19 of 255 and 0.16 % of pixels over 3 at most; smoothed 0.04 to 0.28 and 0.9 % at most (a kilometre up: the ground's grain and the dither are smoothed too): the new bounds of the ten whole views, both held. Flying fast and turning leaves no trail, by a test that fails when the past is not carried. Timed once the card was free: it costs nothing (0.24 ms where the four samples' pass took 0.30; the land standing 11.0 ms before and after, 7.4 and 7.3 a kilometre up, 8.65 and 8.55 at 37 km). Its page: `rust/docs/systems/smooth-edges.md`. **Still to do of it**: `edges` still draws the squares that cross an edge by their own triangles, which nothing needs any more (it goes with the near ground's quick way, below); what moves by itself says how it moved as each comes (leaves, ships, people, gate); the films in motion for the owner, when there is something that moves to film; Vulkan by the tests.

- **Phase 4, the near ground the quick way** (part 08, 3, step 1; 2026-12-20): done. A near kind of tile in `sort` (four more kinds, eight in all); its colour is today's near program with its numbers read from the packed picture (`made/near_packed`, made by `tools/today/nearPacked.mjs` from today's two); `classify` no longer marks near land. 2560 x 1440, Direct3D 12, ms: **standing 11.0 to 9.1, 300 m up 12.2 to 7.95**, 1 km (7.3) and 37 km (8.6) as before. The same pictures: 0.01 to 0.05 of 255 from those before, on three worlds; the ten whole views against today's as they were. Tried first with the near pixels sent down the far colour's way as it is: 3.6 ms standing, so **the near ground's own block is what is left: some 5.5 ms** (its eleven materials chosen and read, 3.5; their depth, 1.1; its near textures, 0.9), and that is what the ground kept in rings (step 3) takes away. With it, in passing: one group of bindings for all the kinds of a program; 17 pictures a program asked of the card where 16 were; a program's kept code made in files of its maker's own (two makers of the same text took each other's half-made file: a test failed by it once); a scope of the card's errors closed in order on every path.
- **To know of it**: the four near kinds' programs take 4.5 to 5.0 s each to compile from nothing by Direct3D's compiler (kept after), as `near` did alone: the first start of all is longer by them, till the covers have their own pass (part 08, 2).

- **Phase 4, no square drawn apart for its edges** (2026-12-20): tried, and kept. `classify`, `edges` and the two programs that drew the land by its own triangles are gone (with them the longest program to compile but the near kinds'); `sort` takes the first land pixel of each square of four, or a ridge against the sky had holes. Ms, before and after: **1 km up 7.3 to 5.1**, standing 9.1 to 8.7, 300 m 8.0 to 7.6, 37 km 8.6 to 8.35. The pictures: 0.0001 to 0.02 of 255 from those before, 0.05 % of pixels over 12 at most, a pixel's row along near skylines where a border between covers is softer; smoothed over several frames it cannot be told by eye. The ten whole views against today's as they were. **So, since this morning: standing 11.0 to 8.7 ms, 300 m 12.2 to 7.6, 1 km 7.3 to 5.1.** Left: `pack` still lays a picture (`OneOverW`, 4 bytes a pixel) that nothing reads now.

- **Standing, what is left and why the rings are not built yet** (2026-12-20, each part of the near colour switched off in turn; 2560 x 1440, the colour's pass 6.7 ms of the land's 8.7): the ground's own block 3.5 ms, of which reading its two materials' textures 2.5 (three sizes each, up to three hexagons a size) and their depth and their choice 1.0; all the rest of the near colour 3.2, where the far colour does the same pixels in 1.4. The shadows of what stands there cost nothing yet. Reading the textures without following the view's slant gains nothing: it is how many are read, not how.
  **What the rings must be** (worked out before building): to be as sharp as today's a ring needs about the window's own resolution (a pixel 10 m off is 8 mm wide; a ring that reaches it at 512 points a side has points of 4 cm). So each material cannot be kept apart (eleven of them: over 500 MB at 1,024 a side); the rings must hold the ground as it is, its materials chosen and blended, which hangs on its covers, its slopes, its water: **the near land drawn from straight above through `pack` and the near colour, its light, its air and what the eye's way changes left out**, into some eight rings of 2,048 points (colour, height, slope: some 270 MB). Then a near pixel reads two rings and steps its depth on one picture. It should bring standing to some 5.5 ms; under 5 needs the rest of the near colour looked at too. A system of its own (a view from above, what is repainted as one walks or as the season turns, seams between rings): **not begun; it is the next thing for the ground**, some hours, and nothing that follows waits for it.

- **Phase 4, the near ground kept in rings** (part 08, 3, step 3; 2026-12-20): built. Measured first: the near ground's base colour is 1.7 ms beside its block's 3.5, and both hang on the place alone. So it is painted once from straight above, by the land's own passes, into six rings of 2,048 points round whoever walks (4 m each way to 128 m), each tile at its own place so that walking paints only what comes in; a near pixel reads its ring, and steps its depth through one picture. **Standing 8.7 to 4.05 ms on world 3000, 3.4 to 3.6 elsewhere on it and on two other worlds, 2.95 on a cold one: 11.0 this morning; the plan's aim was under 5.** (5.6 with the rings alone; then, where a ring is read, the place's covers and its ground's tones are no longer worked out at all, which they were for nothing: 1.5 ms.) 300 m up, out of the rings' reach, 7.1 (7.6). 250 MB on the card. The picture is the one before to the eye, blade for blade; by number 1.7 to 3.3 of 255 from it on average: **for the owner's eyes**. Its page: `rust/docs/systems/a-world-on-the-card.md`. Not done of it: painted again as the season turns or the ground gets wet; the seam of sharpness where a ring gives way to the next; a smaller set for small cards.

Next, in this order (phase 4's row):

2. The grounds that cost only where they are (part 08, 2). **Measured before building** (2026-12-20, the far colour with each part off): the covers are 0.9 ms of its 2.5 at 1 km and 1.4 of its 4.9 at 37 km; its water 0.6 and 0.9; its far colours 0.2 and 1.3. Standing they cost nothing any more. So their own pass is for the far land and for the time shaders take to compile (the near kinds' 4.5 to 5 s each), not for standing.
   **Not built, and why** (2026-12-20): the covers' own pass would gain the far land a millisecond at most now, and standing nothing; what it is still for is the shaders' time to compile and the limit of 32 covers. It asks `coversHere` and all that reads the covers' shares to be cut apart by hand: left till new grounds are wanted (part 08, 10), or till a shader's change is too slow to work with. **Said to the owner on the status page**, not asked.
4. **The trees, in this order** (today's seeded ones: [SEEDED_TREES_PLAN](../SEEDED_TREES_PLAN.md), its parts 05 and 09; some 2,800 lines of `web/src/tuner/trees/` to move, the hand-made ones' `kinds.ts` and `make.ts` left behind; their drawing, `glTrees.ts`, 1,400 more):
   a. A crate `forms`: what is left of a species (its boughs, fronds, needles, colours, its year, its seven ages), held to today's answers (`tools/today/answers/trees.ts`, more of it written out). **Done, 2026-12-20**: `forms::species::whole_of` and `Whole::at(age)`; of 66 worlds, the 1,281 species and their 8,967 ages are today's to the last places (`species.jsonl`, `ages.jsonl`; `the_plants_of_a_world_are_today_s`). A world keeps each species whole beside what it tells of it (`WorldTrees.wholes`).
   b. Grown: the grower (`growth.ts`), the conifers', palms', ferns' and forked ones' builders, ageing and breaking; each tree's skeleton held to today's, joint for joint. **Done, 2026-12-20**: `forms::grow` (`one::grown`); 2,891 trees of the 1,281 species (each as described; one in eight at all seven ages, three trees of it) are today's to the last places, the ancient and the dead too (`grown.jsonl`; `a_species_trees_are_grown_as_today_s`). An ancient tree's dying boughs are sorted by a rule that draws at each asking: the browser's own way of sorting is written out for it (`grow/order.rs`). Some 50 ms a tree, as today's.
   c. Meshed: wood, leaves' cards, bark, the four levels and their limits, corners packed in 20 bytes. **Done, 2026-12-20**: `forms::mesh` (`tree::made`, `Made::packed`: 20 bytes a corner, each once); 888 trees (one species in four as described; one in sixteen at all seven ages) are today's to the bit at both levels, with their bounds, crowns, leaf and bark numbers, and packed as the game keeps them (`meshed.jsonl`; `a_species_trees_are_meshed_as_today_s`). Some 76 ms a tree, grown and meshed.
   d. Views of today's game written out with its trees (those there are were taken bare), their shaders through the translator. **Under way, 2026-12-20**: `tools/today/shots.mjs` (a dev server of today's game on 5191, the Dev app of the main folder's `desktop/dist`) takes each view again with its trees (`worlds/<view>/trees.rgba`: the land, the sky and the forest's programs alone) and with all the game draws (`all.rgba`), and writes the forest's programs' own texts as the game compiles them (`worlds/places/forest-*.vert|frag`: trees in full, their pictures, their dots, those for the shadows, what makes the pictures). Taken so far with trees: ground, 1km, dusk, late, cold (and 1500m, 2500m, 37km, night, dry, suns, giant asked for). Tried through the translator as they are (`out/try_forest.mjs`): the trees' meshes, their shadows', what makes their pictures and their groups', and the pictures' corners pass; what it does not know yet: `gl_DepthRange` (the pictures' own depth), `gl_PointSize` and `gl_PointCoord` (the dots: squares of our own in their place, the card has no wide points). **Done, 2026-12-20**: the meshes' two texts through `modules.mjs` (`made/flora`, `made/pass_trees`, `made/pass_trees_corners`; a tree's own numbers in a block `Tree`, bound as `tr`; no module of the land's moved), twelve views taken with their trees. **Step e, what is left, in this order** (each read in today's code, so that none need be read again): (1) wrappers `pass/trees_corners.wgsl` and `pass/trees.wgsl` (as `pass/pack*.wgsl`), a row `draw trees ...` in `programs.txt`, the block `tr` bound in group 3; a corner is 20 bytes (`forms::mesh::packed`: place 4 x i16 normalised, normal and material 4 x i8 normalised, colour 10-10-10-2 unsigned normalised, uv 2 half floats), a tree standing 12 floats (`a_place`: x, y, z, size; `a_how`: turn, light, its share of the dither from, to; `a_how2`: lies 0/1, south 0/1, its ground's slope along x and z). (2) drawn twice, as today's: its depth alone first (`tr.u_early` 1, no colour), then lit where its depth is the nearest (depth equal, not written): two blocks a tree, or two pipelines. (3) the pool: `FOREST_KINDS` x 7 ages (kind * 7 + age, 9 bits); a world's species by kind are `WorldTrees.wholes`; each drawn as its tree 0 at each age (`forms::mesh::tree::made(species, 0, age).packed()`), on the jobs' pool; bamboo and the column cactus are today's two hand-made kinds: left out till their own makers are moved. (4) a kept cell is four words (`world::patch::stand`, today's `RAW`): its place in its block (16 bits each way: `((w & 65535) + 0.5) / 32768 - 1` across, the same of `w >> 16`), its foot's height (a float's bits), then size in 7 bits (x 0.01), which of the pool in the next 9, whose leaves in 3 and the south's seasons in 1; then its ground's climb along its face's two ways, a byte each (`(b - 128) / 64`), and the wood's thickness. Its turn and its light by `drawOf(place, 1)`: `(h & 1023) / 1024` of a turn, `0.82 + 0.34 * ((h >> 10) & 1023) / 1023`. (5) its level by `far = off * zoom / (size * seenBig(radius))`, `zoom = 900 / focal px`, `seenBig = clamp(radius / 10, 0.4, 1.1)`: full under 15, full and middle faded from 15 to 21, middle to 54, middle and picture faded from 54 to 66 (`levelsAt`); from its ball's middle (its model's `centre` turned and sized); only those whose ball is in view. (6) its year: `treeYear.ts` `forestLooks` gives each kind's look now for the north and the south (two tones, how many leaves, bloom, fruit, buds: `u_toneAs` ... `u_budsOf`); a dead one has no leaf. (7) a young tree on two dead ones in five (`nursed`), a lying one's slope from end to end (`leanAt`): after the first picture. **Done, 2026-12-20, (1) and (3) to (6)**: the pass `trees` between `colour` and `sky` (`draw/src/trees.rs`, [trees drawn](../../rust/docs/systems/trees-drawn.md)); the pool grown on the jobs' threads and the near trees listed each beat (`desk/src/pool.rs`, `forest.rs`; `world::woods`). World 3000's wood stands at its gate tree for tree as in today's game: `node tools/today/whole.mjs ground`, then `node tools/today/compare.mjs ground out/ground-whole.rgba trees.rgba` (mean 19 of 255: what is left is below). A corner is placed from the eye: the Rust's `u_see` takes places from the eye, today's forest's took them from the chart's middle. The trees the gate keeps off are left out (`world::woods`, today's `gateClear`). Their depth first (`early`, then `trees` where depth is equal): 11.6 ms to 3.6 at world 3000's gate. **Left of e**: (7) the young tree on dead ones, a lying one's slope; the tiles across a face's edge; the two kinds by hand. **Seen on the way, not mended**: a whole world waited for over thousands of beats of a second each (as when its trees were waited for inside the settling beats) has its near ground drawn white but for two discs: something of the ground's own state grows with its clock though the clock is held; the trees are now waited for before those beats, so it does not show. **How e to g are to be built** (read in `camera/forest.ts`, `glWoods.ts`, `trees/glTrees.ts`): a world's species are grown and packed on the pool (`forms::mesh`, some 20 species in 7 ages: 10 s of one thread), each tree of the pool (kind and age) a mesh at two levels; near trees' places from the processor's own lists (`world::patch::stand`), as the plan's part 03 has it, twelve numbers a tree (its foot, how big, its turn, how light, its share of the dither; whether it lies, its half of the planet, its ground's slope); their level by their size on the screen (`LEVEL_AT` 18 and 60 m for a tree of 10 m seen at 900 px a metre, faded over 6 and 12 by the dither); then their pictures from 12 by 12 sides (made on the card by the trees' own program, one layer a tree of two arrays), their dots and groups, their shadows.
   e. Drawn near and in the middle distance, by the card's own picking from the places it already works out (`world/rules/made/pass_grown`): nothing read back. The trees' kinds made one rule there (`numbers/kinds.rs` gone).
   f. Far: their pictures from all sides, groups, dots; the woods' colour from afar read off them (till now taken from a view of today's: `--crowns`).
   g. Their shadows; what they hide is not coloured (their depth first).
   h. Stones, grass, things (`thingPlaces.ts`, `grassCards.ts`, `rock.ts`, `glThings.ts`: 5,000 lines).
   i. The phase's pages, its fresh reader, its figures.

(Dropped by the owner, 2026-12-17: "this is to be disregarded". A moon by Vulkan had 0.165 % of its pixels over 3 of 255, the bound being 0.1. Phase 5b's flight looks at the same place for anything the eye would see.)

**Phase 4's trees are today's latest** (the owner, 2026-12-20): each world's own species, grown from its seed, as [SEEDED_TREES_PLAN](../SEEDED_TREES_PLAN.md) has them, its part 09 (into the game) above all. The old hand-made trees, whose code is still in today's game, are not moved. That plan's phases 5 to 7 (glowing trees, no twins, all that grows) were never built: not in phase 4.

To see where things are: `rust/docs/MAP.md`; `desk --world=3000`; `node tools/today/whole.mjs all` (the views are in `rust/worlds/`, out of git, on this machine).

## Left for later, by phase

| Phase | What |
|---|---|
| 4 | The one budget shared by squares, pieces and trees; the woods' colour from afar, read off their trees' pictures (a first guess till then); trees' shadows; a species' making (boughs, leaves, its year, its ages); a world's autumn, its barks' tints, its flowers' colours (today's `forms.ts`); what the gate keeps off it |
| 5 | Two worlds drawn at once, near a moon (today's `otherWorld.ts`); other planets' grounds in the sky, seen from space (`u_planetGrounds`, `u_planetNear`): plain balls till then |
| 6 | Today's answers dial by modes its engine does not know (`dial.ts`): to be written again by the true ones; the show's tables of addresses |
| 8 | The graphics options' own numbers (`world/src/moment/under.rs`); the glyphs' labels; the map's numbers set by hand |
| 9 | Which is right, to choose when today's need no longer be matched: the land near passes no mountains to its covers (`coverWeights`' `belts`), the map's covers and the gate's biome do, as today's. What today's game changes after 0f9e809b: the table "What today's game has gained", below. What looks like a fault of today's, kept as it is, for the owner to say: other galaxies a quarter turn away from the stars; three of the ground's cracks fainter than written, by the browser's compiler; a moon seen from 12 km has its ground in two tones with hard edges |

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

**The status page** shows each phase by itself (the owner, 2026-12-17). Its `phases/pN` holds `plain`, `lo`, `hi`, `startedAt`, `endedAt`, `took`, and three lists of short plain sentences: `brings` (before), `results` (what came, with figures) and `left` (to watch, or left for later). As a phase ends, write `results`, `left` and `guess` (the hours first planned).

**Effort** (the owner, 2026-12-17: "if you deem it's necessary to switch to High, inform me on the dashboard"): the work starts on medium. Where it struggles, write in `status/now` the field `advice`, one plain sentence with its reason, e.g. "Switch the Rust session to High effort: smoothing over several frames has failed its checks three times." It shows in amber, not red, and nothing waits for it: go on meanwhile. Clear it (`advice: ""`) once the effort is changed or the trouble is past. When: the same step failing its checks three times, a phase past its highest hours, or a fault one cannot find the cause of after an hour. Not for a step that is merely long. Switching back to medium afterwards: advised the same way.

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
- **A result that differs from today's is no fault by itself**: "we're converting our engine, if the result differ it's not important" (of a gate that stands elsewhere). Today's answers and pictures are a means to find mistakes: a difference is understood, then kept if ours is as good. Never a rule twice, nor code made worse, to match them.

## Is it the most efficient? (asked by the owner, 2026-12-17)

No plan can promise it; what is measured decides. **Sure**: worlds as values, one position, rules once, the fixed beat, nothing asked for in a frame, the land sorted by kind (the trial's figure). **Bets, each with its test and its way back**:
the land's relief and colours kept, tiles on the processor, our generator of rules, smoothing over time. **Left aside knowingly**: Vulkan or Direct3D 12 by hand for all (more code and harder faults for little, since our frame
is the land's pixels); work that gains under 0.3 ms, until phase 9's benches name it.
