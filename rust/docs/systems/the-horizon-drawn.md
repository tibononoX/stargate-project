# The event horizon drawn

## Job

The open gate's water on the card: its picture, a square one of the surface drawn each frame as today's `HorizonRenderer` tells it, off a map of each place's own moment in its shimmer made once a size; and its sheet, that picture laid on a bent, waved disc in the gate, over what is behind it.
**Not its job**: what they are told ([the wormhole opening and closing](the-wormhole-opening.md): `sim::horizon::told`); when a wormhole is there ([the gate dialled](the-gate-dialled.md)).

## Owns

- `draw/src/horizon.rs`
- `draw/shaders/horizon.wgsl`
- `draw/shaders/pass/square_corners.wgsl`
- `draw/shaders/pass/horizon.wgsl`
- `draw/shaders/pass/horizonPhase.wgsl`
- `draw/shaders/pass/sheet_corners.wgsl`
- `draw/shaders/pass/sheet.wgsl`
- `desk/src/horizoned.rs`

**Door**: `draw::horizon`: `put`, `put_sheet` (a uniform laid by today's name), `BLOCK`, `SHEET`, `PHASE`, `DISC`, `FORMAT`; `Scene::horizon_put`, `horizon_has`, `horizon_sized`, `horizon_pictured`, `horizon_told`; `desk::horizoned`: `Horizoned` (`beat`, `glow`).

Door sum: `faad21c5`

## In and out

In: the gate's passage and what shows of its opening, the world's clock and the frames' own, how the gate is seen. Out: the picture drawn, the sheet in the things' pass.

## How it is built

Today's three programs translated by `tools/today/modules.mjs`: `horizon` (the surface's, `worlds/places/horizon`), `horizonPhase` (the map of moments: today's `PHASE_SHADER`, written out as `worlds/places/horizon-phase` from the program the capture names by its number, its old-style lines put as the others'), `sheet` (`worlds/places/vortex-seen`, seen from the eye as the gate is). Each of the first two is told in its own block (`hzn`, struct `Horizon`), the sheet in another (`sht`, `Sheet`), filled by today's names. The picture is drawn outside the frame's list, before it (`Scene::horizon_pictured`), at the size today's would take for how wide the gate is seen; the sheet at the end of the things' pass: where it is calm water its depth first (`sheetdeep`), then its colour where it is the nearest, laid over (`sheet`). `Horizoned` runs today's renderer's state (`Room`) on the frames' own clock, so that it fades in while a picture's world stands still.

## What is modular

Another look of the water: `HorizonParams`.

## What must hold

- Every number the picture and the sheet are told has its place in their blocks, a picture is drawn each frame and shows whole after a second: `all_it_is_told_has_its_place_in_its_blocks`.

## Why so

The picture apart from the sheet, as today's: the surface is costly by the pixel and is drawn once, however the sheet is bent and seen.

## Cost

A square of 256 to 1,536 px a side shaded each frame while a wormhole is there (2 ms said on the card at 768), and a sheet of 43,553 corners. What it is told asks for memory each frame (lists by name): to be mended before phase 6 ends.

## State

Written on 2026-12-20 (phase 6, step e). Seen on world 3000, dialled: the water in the gate. Not yet: the picture's smaller sizes (read at its first only: it may glitter from afar), the foam of the opening and its blur, the kawoosh, the small copy its light is measured on (the default look's light stands in, without its flicker), its sheet's depth where a whirlpool shows, lightning on it, the bloom.
