# Play in 3D's frame rate: what was measured, and the owner's question

Part of [the frame rate plan](../FRAME_RATE_PLAN.md).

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
