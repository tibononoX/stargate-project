# Play in 3D at 60 a second, steady, at 2560 by 1440

The owner's words, 2026-12-11, playing Play in 3D in its desktop window (desktop/, Vulkan): "on vulkan 60 fps doesn't feel like 60 fps,
probably because of micro stutters"; "How come our game, which still looks quite simple and not fancy at all, is struggling in 2k 60fps with my
gpu??"; then, of the causes and remedies found: "Work on all these?", and of the land: "Will this reduce the quality of our terrain or does it
just mean it gets precomputed before each frame?". This plan answers that question (section 2) and lays the work out. Nothing is started.
One phase at a time, each with the owner's OK; `npm run check` before each commit.

## 1. What was measured (2026-12-11)

Electron 45 (Chromium 156, desktop/) on the owner's RTX 4060 Ti and 144 Hz screen, the Vite dev server's Play in 3D at the gate, the camera
still; each browser frame and each of the game's beats timed for 10 s (a page hook on requestAnimationFrame and the WebGL draw calls; the
scripts were in a session's scratchpad, not kept). One run each: a direction, not a benchmark.

| Run | Beats a second | Beat to beat (ms, how often) | The page's work a beat |
|---|---|---|---|
| 1600 by 900, Direct3D 11, limit 60 | 60 | 14: 359, 21: 240 | 4.3 ms (most 7.8) |
| 1600 by 900, Vulkan, limit 60 | 60 | 14: 360, 21: 239 | 4.3 ms (most 7) |
| 1600 by 900, Vulkan, limit 144 | 55 | 21: 269, 14: 250, 28: 33 | 9.7 ms (the card is full: about 17 ms a frame) |
| 2560 by 1440 full screen, Vulkan, limit 60 | 56 | 14: 286, 21: 242, 28: 32, 35: 1, 49: 1 | 5.1 ms |

Two causes, the same in both drawings:

- **The beat can't be even.** 60 doesn't divide 144: a beat falls 2 or 3 of the screen's frames after the last (13.9 or 20.8 ms), never 16.7;
  and the beats' time is the slot's (lib/frameClock.ts `nextBeat`: whole periods), so the camera moves 16.7 ms' worth each beat
  (CameraTrial.tsx `dt`) whatever the screen shows: too fast, then too slow, some 24 times a second. On a 120 Hz screen 60 is even.
- **The card is full at 2560 by 1440.** It draws about 58 frames a second at most even at 1600 by 900; full screen, one beat in 17 comes a
  frame late or more. The camera was still: moving, with new land being made, will be worse.

Besides: Direct3D blocks some 3.9 s on its first draws at every start, its programs' caches warm or not (the Windows compiler again at first
draw); Vulkan doesn't.

Why so heavy for a plain look (the owner's question): almost nothing is a picture made beforehand. The land's relief, climate and colours, the
air along the way, the stars are worked out pixel by pixel from noise every frame; the card's four samples shade a land pixel some 2.7 times
(part 07 of LAND_UP_CLOSE_PLAN: 8.3 of 23.4 ms at 1920 by 1080, 10 km up); the screen has 1.8 times 1080p's pixels; and nothing is drawn at a
lower resolution (no upscaling, as games get from DLSS).

## 2. Does working things out beforehand cost the land its quality? (the owner's question)

No, if it is done by this rule: **what depends only on the place is made once; what depends on the eye or the hour stays a frame's work.**

- **The place's own** (its relief, slope, climate, the cover chosen, its colour before light): the same every frame. Made once a piece of
  land, at least as fine as the pixels it covers (the patches already keep their heights and slopes so, at twice their resolution), it is the
  same picture. Up close, only the finest octaves stay pixel by pixel, as they are; a piece is made again finer as one comes nearer, as now.
- **The eye's and the hour's** (light, shadow, the air's colour along the way, the season's snow on it): worked out every frame, as now, but
  where it changes slowly, on fewer points (the air in a small volume of the view, read by every pixel).
- **The check, for every phase:** scripts/bench/landShots.mjs's places and views, before and after, set side by side and compared pixel by
  pixel, held to part 08's bounds (mean at most 0.2 of a level of 255, 99.9th percentile at most 3); the relief made once (part 07) moved
  them by under a tenth of a level. A change that blurs, seams or pops is not kept.
- **What it costs instead:** memory on the card (each piece's pictures), and time when pieces are made (spread over beats, as now).

## 3. The phases

### 0. Where a frame goes at the gate (half a day)
The card's time for each part of the frame at the gate and 1 km up, 2560 by 1440 and 1920 by 1080, Vulkan and Direct3D: the land, the
forest (meshes and impostors), the grass, the things, the sky, the gate and its light, the shadows, the bloom. Play in 3D's card timer
(cardTimer.ts) times one span a frame: each part's span in turn, as landProfile.mjs times the land's changes, through
scripts/bench/browser.mjs. The figures go in this plan and decide the order of phases 2 to 6.

**Done (2026-12-11).** scripts/bench/frameProfile.mjs: nothing in the game changed; a script laid into the page before its own times every
span between two `useProgram` with the card's timer and names each program (glTrial.ts's kinds by `v_kind`, the rest by their first uniforms).
Headless Edge, the Vite dev server, seed 3000, 120 frames (bench-results/frame/frame-1440):

| Vulkan, 2560 by 1440 | At the gate | 1 km up |
|---|---|---|
| The far land (glTrial.ts, 2 draws) | 3.53 ms | 8.68 ms |
| The sky (glSky360.ts, `u_way u_sun u_moons`) | 0.07 | 1.91 |
| The trees (forest.ts, 42 and 56 draws) | 0.98 | 0.68 |
| The gate (gate3d, 28 draws) | 0.84 | - |
| The things | 0.51 | 0.36 |
| The eye's adaptation (glSky360.ts, `u_adapted`) | 0.50 | 0.64 |
| The grass | 0.42 | 0.20 |
| The whole frame | **7.9 ms** | **13.3 ms** |

- **The game's own drawing leaves room for 60 at the gate**, even at 2560 by 1440: 7.9 ms of 16.7. The full screen window's 56 a second (section
  1) is not its drawing: what is left is the page's presentation (the canvas handed to Chromium's compositor) and the uneven beat.
- **The far land is most of it**, and more as one rises: phase 5's (and part 08's phase 4, the land once a pixel under 3 km). The trees are
  about a millisecond: phase 2 is worth little at the gate and waits for a view where they cost more.
- Direct3D's timings were lost (its first draws block the page for seconds; the hook saw none at the gate): to be taken again.

**Then the window itself, full screen at 2560 by 1440** (Electron, the owner's screen set to 120 Hz by then; desktop/ draws with Direct3D by
default, the Dev app's Graphics menu with Vulkan):

| Drawing, limit | The browser's frames a second | The game's beats | Beat to beat |
|---|---|---|---|
| Direct3D 11, 60 | 120 | 60 | 16.7 ms, every one (599 of 599) |
| Vulkan, 60 | 43 | 43 | 25 ms (260), 16.7 (126), 33 (37), 42 and 67 |

- **Vulkan was the micro-stutter the owner felt**: its pictures reach Chromium's compositor (Direct3D on Windows) at some 43 a second full
  screen, the game's own drawing taking 8 ms. Direct3D holds 60 exactly. The Dev app's Vulkan stays a trial (dev.js), not for playing.
- **On a 120 Hz screen 60 is even**: with Direct3D, every beat 16.7 ms apart, not one late. On 144 Hz, phase 1's limits.
- **Direct3D's cost is at the start**: its first draws block the page 4 to 9 s at every start, the programs' cache warm or not (its Windows
  compiler at first draw, which the cache doesn't keep): phase 7.

### 1. An even beat (small; the owner's decision F1)
- Things move by the real frame's time, not the slot's: the clock gives its beats the browser's frame time (frameClock.ts `loop`), the slot
  only deciding whether to beat. It touches the 2D game too (every `onBeat`): its tests, and the kawoosh's timing on the server's clock, kept.
- Frame rates that divide the screen's (F1): the screen's rate measured from the browser's frames; Settings > Display offering, besides the
  fixed ones, "the screen's", "half the screen's", "a third" (on 144 Hz: 144, 72, 48), its "?" text, tips.test, legal.test unchanged (the same
  key). The default stays 60.

**Done (2026-12-11).** lib/frameClock.ts: the beats and the held animations get the browser's frame time (the slot still decides when);
`screenRate` measures the screen's rate from the frames' gaps (`rateOf`: their median, snapped to a usual rate). lib/settings.ts
`evenLimits`: the screen's rate and its whole fractions from 30 up (on 144 Hz: 144, 72, 48, 36); a stored limit may be any whole number
from 20 to 480. Settings > Display lists them, "even on your 144 Hz screen", its "?" text says why. Tests: test/evenBeat.test.ts. Play in 3D
moves by the real frame's time through its `onBeat` (CameraTrial.tsx `dt`), nothing changed there.

### 2. The leaves shaded less (medium) - waits: under a millisecond to gain
**Measured (2026-12-11):** the trees, meshes and impostors together, are 0.98 ms at the gate and 0.68 ms 1 km up at 2560 by 1440 (phase 0):
the most this phase could save, against a change to how the impostors' depth meets the land. Kept for a view where the forest costs more
(a dense wood up close), measured there first.

- The far trees' impostors write their own depth (forest.ts:224, glTrees.ts:316: `gl_FragDepth`), which turns off the card's early depth
  test for every pixel of them: a depth only pass first, then their colour where they won, or their depth from the quad where it is enough.
- The opaque things drawn nearest first (wood, rocks, the gate), the cut out leaves after; a depth only pre-pass for the leaf cards if phase
  0 shows their overdraw (RENDER_TRICKS.md section 1).

### 3. The air in a volume (medium) - waits: little to gain under 10 km
**Measured (2026-12-11),** the land's air along the way left out (glTrial.ts LAND_TRIALS 7, scripts/bench/frameProfile.mjs with
`{"trial":7}`), Vulkan, 2560 by 1440: the far land 3.11 to 2.86 ms at the gate, 8.09 to 6.56 ms 1 km up. A volume would save at most that,
less its own cost; 10 km up it was 3.4 ms at 1080p (LAND_UP_CLOSE_PLAN part 07). Worth it for the views from high up, where the land's
once-a-pixel already is: done with part 08's phase 4, the same shader.

The air along the way (globeGlsl.ts `airLight`, glSky360.ts: 16 steps a land pixel, 12 and 12 along the limb) worked out once a beat in a
small volume of the view (some 32 by 32 by 32, each cell from the eye to its depth, in a 3D texture drawn layer by layer: WebGL2 can), every
pixel then reading it once. Measured from 10 km up: the air was 3.4 ms of the land's 23.4 at 1080p; the volume some 0.1 to 0.3. The trees,
the gate and the people read the same volume (today they have their own, simpler air).

### 4. The stars and the sky (small; after phase 0) - not done: not worth it
**Decided (2026-12-11).** The stars are skipped by day (glSky360.ts `u_stars`), and at night some 91 % of the pixels leave at their cell's
first hash (`STAR_SHARE`); the sky's pass is 0.07 ms at the gate. Its 1.9 ms 1 km up is its air (`globeOver`'s march): phase 3's.

The stars are hashed per pixel in cells of a cube round the sky (glSky360.ts `STAR_CELLS`, some 17,800): made once a world into a cube map
turning with the sky, or drawn as points; only if phase 0 shows the sky's pass worth it (it is drawn where nothing else is). The clouds under
the eye are off in 3D for now (part 09); when they come back, their coarse octaves in a cube map, the fine ones per pixel.

### 5. The land's own made once a piece (large; with LAND_UP_CLOSE_PLAN)
Section 2's rule for the land: its climate, cover and colour before light, and the relief coarser than a few metres, made with each piece
(terrainGlsl.ts's maker, beside its heights and slopes) and read by its pixels; the finest octaves per pixel. And under 3 km the land shaded
once a pixel (part 08's phase 4, in the backlog). These are the land-up-close plan's files and rules (its phases 6 to 8 and part 10, "one
ground at every distance", change the same shaders): done in its order, by agreement, never beside it.

### 6. A resolution of its own (small; the owner's decision F2) - done
**Done (2026-12-11).** detail.ts `scale` (0.5 to 1, by 0.05): Play in 3D drawn at that share of the window's resolution along each side,
the browser stretching it to the window (camera.css: the canvas fills its stage); CameraTrial.tsx's view `dpr` times it, so every size
in pixels follows. 1 by default and in Medium to Ultra, 0.75 in Low. Graphics > "Drawn at", its "?" text figures from the setting.
Test: test/drawnAt.test.ts. Measured 1 km up, Vulkan, 2560 by 1440: at 0.75 the canvas 1920 by 1080, the far land 8.48 to 5.73 ms, the
frame 10.7 to 9.6 ms (the first run not quite settled). The sharpening filter planned is not made: the stretched picture is the
browser's own, bilinear.

Play in 3D drawn at a share of the window's pixels (100, 85, 75, 67 %), laid in with a sharpening filter; or by itself, lowered only while
beats come late. A softer picture for a steadier one: the owner's call.

### 7. Direct3D's first draws (medium; found in phase 0) - investigated: nothing to change
Every slow call of the page timed (a hook on every method of the WebGL2 context, over 20 ms), a fresh profile started three times:

| Start | Slow calls | The longest |
|---|---|---|
| First (cache empty) | 5.2 s | the eye's meter read back (glSky360.ts `metered`, getBufferSubData) 4.37 s; the trees' mesh sent (glTrees.ts bufferData) 0.81 s |
| Second | 0.17 s | the same, 59 and 56 ms |
| Third | 0.12 s | the same, 24 and 93 ms |

- **Only the first start after the shaders change**: Chromium's program cache keeps the compiled programs, their first draws' variants too;
  the 4 to 9 s seen earlier were first starts and second ones of a profile whose first had been cut short.
- **The wait is the graphics process compiling**: no draw call is slow (they are only sent); the meter's fence has passed, but reading its
  buffer is a round trip to the graphics process, which answers it only once it has compiled what the first draws asked for.
- **A warm-up under the loading bar wouldn't hide it**: the whole window is put on the screen by that same process, the loading bar with it.
  What is left: fewer and smaller programs (docs/GL_PLAN.md, test/shaderCost.test.ts), or Vulkan (none of it, but its own way to the screen
  holds 43 a second full screen: phase 0).

## Where it stands (2026-12-11, late)
Phases 0, 1 and 6 done; 4 decided against; 7 investigated, nothing to change; 2 and 3 measured and waiting (under 1.5 ms each where one
plays); 5 is the land-up-close plan's (part 08's phase 4 and its "one ground at every distance"), the far land being most of every frame.
With Direct3D on a 120 Hz screen, Play in 3D held 60 a second full screen at 2560 by 1440, every beat 16.7 ms apart (phase 0).

## 4. The owner's decisions

- **F1**: frame rates that divide the screen's in Settings > Display (phase 1)? The rule on the frame rate limit (CLAUDE.md) is kept: the
  player still chooses; the default stays 60.
- **F2**: a resolution setting for Play in 3D (phase 6), fixed or by itself?
- **F3**: the order after phase 0 (recommended: 1, then by phase 0's figures).
- Meanwhile, without code: the screen at 120 Hz (Windows' display settings) makes 60 even, which tells whether the beat is most of what is felt.

## 5. Rules that bind it

The look stays (CLAUDE.md: visuals match; section 2's check); every animation on the clock (`onBeat`); no light from nowhere; the "?" texts
true; a new number in an editor gets "Save as new defaults"; tests with each rule; WebGL2 (CLAUDE.md: WebGL only for new things). Files
another session is changing (on 2026-12-11: glTrial.ts, glTerrain.ts, terrainGlsl.ts, glLandOnce.ts, terrain.ts, CameraTrial.tsx, uncommitted)
are worked in only once its work is in.
