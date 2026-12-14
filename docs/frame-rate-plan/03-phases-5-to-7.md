# Play in 3D's frame rate: phases 5 to 7, where it stands

Part of [the frame rate plan](../FRAME_RATE_PLAN.md).

### 5. The land's own made once a piece (large; with LAND_UP_CLOSE_PLAN)
**Measured (2026-12-11),** the far land with one part of its pixels' work left out at a time, in place (frameProfile.mjs with a list,
bench-results/frame/land-parts), Vulkan, 2560 by 1440; the same view timed at the start and the end differed by 0.7 ms (1 km up), so only
more than that counts:

| The far land | At the gate | 1 km up |
|---|---|---|
| As it is (start, end) | 2.82 ms, 3.08 | 8.03 ms, 8.70 |
| One plain colour: its triangles alone (trial 4) | 0.80 | 0.39 |
| No air along the way (trial 7) | 2.53 | 7.20 (some 1.2 saved) |
| No finer relief pixel by pixel (`relief` 0) | 3.07 | 7.34 (some 1) |
| No planet's own colours far off (trial 8) | 3.25 | 7.93 (some 0.4) |
| No choosing field of the covers (trial 3) | 2.74 | 8.09 (none) |
| Its own shadow never read (trial 9) | 3.34 | 9.31 (none seen) |

- **Its triangles cost little**; its pixels most: some 2 ms at the gate, some 7.6 ms 1 km up, and no one part over 1.2 ms of it. The rest,
  some 5 ms 1 km up, is the colour itself (the covers' tones, the look's noises, the woods, the lines; near, the strewn shapes) and its light,
  worked out for every pixel and again on the card's samples at triangles' edges and squares of four.
- So the levers are how often a pixel is shaded and how much of it is the place's own, not one part to cut: the land once a pixel under 3 km
  (part 08's phase 4, step 1 there), the place's coarse colours made with each piece (below), the air in a volume (phase 3).
- What a piece can hold: its slopes are kept at twice its points (65 a side), some 5 times a pixel's size where the quadtree chooses it
  (K 4: a piece a quarter of its distance wide); so only what is coarser than a few of those texels is made once (the covers' tones, the
  climate's lines, the soil, the woods' share, the meadow's tint by its 47 m and coarser noises); the finer noises stay pixel by pixel, as
  `nearGround`'s detail does. An RGBA8 picture beside the slopes: some 17 kB a piece, 17 MB for the 1,024 held.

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

## Where it stands (2026-12-12)
Phases 0, 1 and 6 done; 4 decided against; 7 investigated, nothing to change; 2 and 3 measured and waiting (under 1.5 ms each where one
plays); 5 is the land-up-close plan's (part 08's phase 4 and its "one ground at every distance"), the far land being most of every frame.
With Direct3D on a 120 Hz screen, Play in 3D held 60 a second full screen at 2560 by 1440, every beat 16.7 ms apart (phase 0).
Phase 5's two levers, the place's coarse colours made once a piece and the land once a pixel under 3 km, were asked for on 2026-12-11 to
follow the land-up-close plan's phase 2, then put off by the owner on 2026-12-12 ("Cancel your plan for now"): nothing of them started.
