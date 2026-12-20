# The wormhole opening and closing

## Job

How the wormhole opens and closes over time, as today's game has it after the show's clips and in time with its sounds: the flecks, the flares, the white disc, the unstable vortex bursting out and drawn back, the calm surface; and the open horizon's own numbers: how it fades in and out, its ripples from what touches it. Numbers by the moment, for whoever draws them.
**Not its job**: drawing them (phase 6, step e: to come); when the gate opens ([the gate's machine](the-gates-engine.md): its timings are `rules::timings`).

## Owns

- `sim/src/vortex.rs`
- `sim/src/vortex/params.rs`
- `sim/src/vortex/disc.rs`
- `sim/src/vortex/plume.rs`
- `sim/src/vortex/own.rs`
- `sim/src/vortex/behind.rs`
- `sim/src/horizon.rs`
- `sim/tests/vortex.rs`
- `sim/src/horizon/told.rs`
- `sim/src/horizon/told/picture.rs`
- `sim/tests/horizon_told.rs`
- `sim/src/vortex/told.rs`
- `sim/src/vortex/told/body.rs`
- `sim/tests/vortex_told.rs`

**Door**: `vortex`: `passage_of` (`Seen`, `Passage`), `OPEN_AT`, `WHEN`, `SHUTS`, `in_step`, `VORTEX_DEFAULTS` (`VortexParams`), `PHASES_OPENING`, `PHASES_CLOSING`; `disc` (`disc_at` and the disc's moments), `plume` (the vortex's puffs and bubbles), `own`, `behind`. `horizon`: `HORIZON`, `horizon_alpha`, `FADE_IN_MS`, `FADE_OUT_MS`, `Wave`, `wave_uniforms`, `MAX_WAVES`, `WAVE_SECONDS`, `HorizonParams`, `HORIZON_DEFAULTS`, `HORIZON_UNIFORMS`.

Door sum: `0ca671ea`

## In and out

In: what is seen of a gate (its phase and since when), the moment, ms. Out: numbers the programs are told (masks, how white, how far the vortex reaches, each puff and bubble's place), each a pure sum of the moment.

## How it is built

Today's `lib/vortex.ts` and the pure parts of `lib/eventHorizon.ts`, moved line for line. **The numbers are those the game runs by, not the code's own**: the owner's saved ones win (`web/src/defaults/wormhole.ts` and the horizon's), and are written here as they are in effect (the burst at 1,760 ms, not 1,610; 40 of the vortex's 146 numbers; the horizon's see-through and relief): `params.rs` says which. Not moved: the tuners' sliders and labels, the GLSL, the page's touch listeners.

## What is modular

Another look of the vortex: a `VortexParams`.

## What must hold

- The numbers are those the game runs by: `the_numbers_the_game_runs_by`.
- It opens and closes as today's, every 10 ms, and what is asked with a hundred other sets of numbers is answered as today's: to the bit but where a sine or a power is taken (2e-13 at the most), and two of 33,754 bubble numbers one 32-bit step off: `it_opens_and_closes_as_today`, `what_is_asked_is_answered_as_today`.
- What the card is told to draw the horizon's picture and its sheet is today's to the bit, 94 frames, 12,159 uniforms: `the_card_is_told_what_today_s_is`; its sheet: `its_sheet_is_today_s`.

## Why so

In time with the sounds, which are the show's: a moment moved is heard.

## Cost

Sums; some thousands of puffs placed at the burst.

## State

Written on 2026-12-20 (phase 6, step e's rules; ported by a helper, checked here). Drawn by nothing yet.
