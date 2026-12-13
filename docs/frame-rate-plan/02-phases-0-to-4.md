# Play in 3D's frame rate: phases 0 to 4

Part of [the frame rate plan](../FRAME_RATE_PLAN.md).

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
